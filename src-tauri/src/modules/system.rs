use std::collections::HashMap;
use std::ffi::CString;
use std::path::{Component, Path};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use sysinfo::{Disks, Networks, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tauri::{AppHandle, Manager, State};

use crate::error::{AppError, AppResult, ErrorCode};
use crate::modules::storage;
use crate::preferences::{self, ModuleId};
use crate::tray::{self, TitleSlot};

const SETTINGS_FILE: &str = "system-settings.json";
const TRAY_REFRESH_INTERVAL: Duration = Duration::from_secs(2);
const MIN_SAMPLE_GAP: Duration = Duration::from_millis(900);
const PHYSICAL_INTERFACE_PREFIX: &str = "en";
const ROOT_MOUNT: &str = "/";

#[derive(Serialize, Deserialize, Clone, Copy, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct TrayMetrics {
    cpu: bool,
    memory: bool,
}

impl TrayMetrics {
    fn any(self) -> bool {
        self.cpu || self.memory
    }
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum MemoryPressure {
    Normal,
    Warning,
    Critical,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Metrics {
    cpu_percent: f32,
    cpu_cores: usize,
    memory_used: u64,
    memory_total: u64,
    swap_used: u64,
    memory_pressure: MemoryPressure,
    disk_used: u64,
    disk_total: u64,
    network_down_per_sec: u64,
    network_up_per_sec: u64,
    uptime_secs: u64,
}

impl Metrics {
    fn memory_percent(&self) -> f64 {
        percent(self.memory_used, self.memory_total)
    }
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppUsage {
    name: String,
    pids: Vec<u32>,
    cpu_percent: f32,
    memory: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemSnapshot {
    metrics: Metrics,
    apps: Vec<AppUsage>,
}

struct Sampler {
    system: System,
    networks: Networks,
    disks: Disks,
    last: Option<(Instant, Metrics)>,
}

impl Sampler {
    fn new() -> Option<Self> {
        let mut system = System::new().ok()?;
        system.refresh_cpu_usage();
        Some(Self {
            system,
            networks: Networks::new_with_refreshed_list().ok()?,
            disks: Disks::new_with_refreshed_list().ok()?,
            last: None,
        })
    }

    fn metrics(&mut self) -> Metrics {
        let now = Instant::now();
        if let Some((sampled_at, metrics)) = &self.last
            && now.duration_since(*sampled_at) < MIN_SAMPLE_GAP
        {
            return metrics.clone();
        }

        let elapsed = self.last.as_ref().map(|(sampled_at, _)| now.duration_since(*sampled_at));
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.networks.refresh(true);
        self.disks.refresh(false);

        let (received, transmitted) = self
            .networks
            .iter()
            .filter(|(name, _)| name.to_string_lossy().starts_with(PHYSICAL_INTERFACE_PREFIX))
            .fold((0, 0), |(down, up), (_, data)| (down + data.received(), up + data.transmitted()));
        let per_second = |bytes: u64| match elapsed {
            Some(elapsed) if !elapsed.is_zero() => (bytes as f64 / elapsed.as_secs_f64()) as u64,
            _ => 0,
        };
        let (disk_total, disk_available) = self
            .disks
            .iter()
            .find(|disk| disk.mount_point() == Path::new(ROOT_MOUNT))
            .map_or((0, 0), |disk| (disk.total_space(), disk.available_space()));

        let metrics = Metrics {
            cpu_percent: self.system.global_cpu_usage(),
            cpu_cores: self.system.cpus().len(),
            memory_used: self.system.used_memory(),
            memory_total: self.system.total_memory(),
            swap_used: self.system.used_swap(),
            memory_pressure: memory_pressure(),
            disk_used: disk_total.saturating_sub(disk_available),
            disk_total,
            network_down_per_sec: per_second(received),
            network_up_per_sec: per_second(transmitted),
            uptime_secs: System::uptime().unwrap_or(0),
        };
        self.last = Some((now, metrics.clone()));
        metrics
    }

    fn apps(&mut self) -> Vec<AppUsage> {
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory().with_exe(UpdateKind::OnlyIfNotSet),
        );
        let processes = self.system.processes().values().map(|process| ProcessSample {
            pid: process.pid().as_u32(),
            name: process.name().to_string_lossy().into_owned(),
            exe: process.exe().map(Path::to_path_buf),
            cpu_percent: process.cpu_usage(),
            memory: process.memory(),
        });
        group_by_app(processes)
    }
}

struct ProcessSample {
    pid: u32,
    name: String,
    exe: Option<std::path::PathBuf>,
    cpu_percent: f32,
    memory: u64,
}

fn group_by_app(processes: impl Iterator<Item = ProcessSample>) -> Vec<AppUsage> {
    let mut groups: HashMap<String, AppUsage> = HashMap::new();
    for process in processes {
        let name = process.exe.as_deref().and_then(outermost_app_name).unwrap_or(process.name);
        let group = groups.entry(name.clone()).or_insert_with(|| AppUsage {
            name,
            pids: Vec::new(),
            cpu_percent: 0.0,
            memory: 0,
        });
        group.pids.push(process.pid);
        group.cpu_percent += process.cpu_percent;
        group.memory += process.memory;
    }
    let mut apps: Vec<AppUsage> = groups.into_values().collect();
    for app in &mut apps {
        app.pids.sort_unstable();
    }
    apps.sort_by(|a, b| b.cpu_percent.total_cmp(&a.cpu_percent));
    apps
}

fn outermost_app_name(exe: &Path) -> Option<String> {
    exe.components().find_map(|component| match component {
        Component::Normal(part) => part.to_str()?.strip_suffix(".app").map(str::to_owned),
        _ => None,
    })
}

fn memory_pressure() -> MemoryPressure {
    let name = CString::new("kern.memorystatus_vm_pressure_level").unwrap();
    let mut level: libc::c_int = 0;
    let mut size = size_of::<libc::c_int>();
    let status =
        unsafe { libc::sysctlbyname(name.as_ptr(), (&raw mut level).cast(), &mut size, std::ptr::null_mut(), 0) };
    match (status, level) {
        (0, 4) => MemoryPressure::Critical,
        (0, 2) => MemoryPressure::Warning,
        _ => MemoryPressure::Normal,
    }
}

fn percent(part: u64, whole: u64) -> f64 {
    if whole == 0 { 0.0 } else { part as f64 * 100.0 / whole as f64 }
}

fn whole_percent(value: f64) -> String {
    format!("{}%", value.round() as u32)
}

fn tray_title(metrics: &Metrics, shown: TrayMetrics) -> Option<String> {
    let mut parts = Vec::new();
    if shown.cpu {
        parts.push(format!("CPU {}", whole_percent(metrics.cpu_percent as f64)));
    }
    if shown.memory {
        parts.push(format!("RAM {}", whole_percent(metrics.memory_percent())));
    }
    (!parts.is_empty()).then(|| parts.join("  "))
}

pub struct SystemState {
    sampler: Option<Mutex<Sampler>>,
    tray: Mutex<TrayMetrics>,
}

impl SystemState {
    fn sampler(&self) -> AppResult<std::sync::MutexGuard<'_, Sampler>> {
        self.sampler.as_ref().map(|sampler| sampler.lock().unwrap()).ok_or(ErrorCode::SystemStatsUnavailable.into())
    }
}

/// 0.1 showed both by default and saved nothing until they were changed; new installs start with the icon.
pub fn keep_menu_bar_stats_from_0_1(app: &AppHandle) {
    if !storage::exists(app, SETTINGS_FILE) {
        let _ = storage::save(app, SETTINGS_FILE, &TrayMetrics { cpu: true, memory: true });
    }
}

pub fn start(app: &AppHandle) {
    app.manage(SystemState {
        sampler: Sampler::new().map(Mutex::new),
        tray: Mutex::new(storage::load(app, SETTINGS_FILE)),
    });
    let app = app.clone();
    thread::spawn(move || {
        loop {
            refresh_tray(&app);
            thread::sleep(TRAY_REFRESH_INTERVAL);
        }
    });
}

/// The part of the menu bar text to keep up to date, which is none of it while the module is off.
fn shown_in_tray(module_enabled: bool, chosen: TrayMetrics) -> Option<TrayMetrics> {
    (module_enabled && chosen.any()).then_some(chosen)
}

pub fn refresh_tray(app: &AppHandle) {
    let state = app.state::<SystemState>();
    let module_enabled = preferences::current(app).is_enabled(ModuleId::System);
    let shown = shown_in_tray(module_enabled, *state.tray.lock().unwrap());
    let title = shown.and_then(|shown| tray_title(&state.sampler().ok()?.metrics(), shown));
    tray::set_title_part(app, TitleSlot::System, title);
}

#[tauri::command]
pub async fn system_snapshot(app: AppHandle) -> AppResult<SystemSnapshot> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<SystemState>();
        let mut sampler = state.sampler()?;
        Ok(SystemSnapshot { metrics: sampler.metrics(), apps: sampler.apps() })
    })
    .await
    .map_err(|error| AppError::with_detail(ErrorCode::Internal, error))?
}

#[tauri::command]
pub fn system_tray_metrics(state: State<SystemState>) -> TrayMetrics {
    *state.tray.lock().unwrap()
}

#[tauri::command]
pub fn system_set_tray_metrics(app: AppHandle, state: State<SystemState>, metrics: TrayMetrics) -> AppResult<()> {
    *state.tray.lock().unwrap() = metrics;
    refresh_tray(&app);
    storage::save(&app, SETTINGS_FILE, &metrics)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(pid: u32, name: &str, exe: Option<&str>, cpu: f32, memory: u64) -> ProcessSample {
        ProcessSample { pid, name: name.into(), exe: exe.map(Into::into), cpu_percent: cpu, memory }
    }

    #[test]
    fn the_menu_bar_text_goes_away_with_the_module() {
        let chosen = TrayMetrics { cpu: true, memory: false };
        assert!(shown_in_tray(true, chosen).is_some());
        assert!(shown_in_tray(false, chosen).is_none());
        assert!(shown_in_tray(true, TrayMetrics::default()).is_none());
    }

    #[test]
    fn helpers_are_grouped_under_their_outermost_app() {
        let apps = group_by_app(
            [
                sample(10, "Google Chrome", Some("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"), 5.0, 100),
                sample(
                    11,
                    "Google Chrome Helper (Renderer)",
                    Some("/Applications/Google Chrome.app/Contents/Frameworks/Google Chrome Framework.framework/Helpers/Google Chrome Helper (Renderer).app/Contents/MacOS/Google Chrome Helper (Renderer)"),
                    20.0,
                    300,
                ),
                sample(20, "node", Some("/opt/homebrew/bin/node"), 40.0, 50),
                sample(30, "launchd", None, 0.1, 10),
            ]
            .into_iter(),
        );

        assert_eq!(apps[0], AppUsage { name: "node".into(), pids: vec![20], cpu_percent: 40.0, memory: 50 });
        assert_eq!(
            apps[1],
            AppUsage { name: "Google Chrome".into(), pids: vec![10, 11], cpu_percent: 25.0, memory: 400 }
        );
        assert_eq!(apps[2].name, "launchd");
    }

    #[test]
    fn tray_title_shows_only_chosen_metrics() {
        let metrics = Metrics {
            cpu_percent: 7.4,
            cpu_cores: 8,
            memory_used: 6,
            memory_total: 8,
            swap_used: 0,
            memory_pressure: MemoryPressure::Normal,
            disk_used: 0,
            disk_total: 0,
            network_down_per_sec: 0,
            network_up_per_sec: 0,
            uptime_secs: 0,
        };
        assert_eq!(tray_title(&metrics, TrayMetrics { cpu: true, memory: true }).unwrap(), "CPU 7%  RAM 75%");
        assert_eq!(tray_title(&metrics, TrayMetrics { cpu: false, memory: true }).unwrap(), "RAM 75%");
        assert_eq!(tray_title(&metrics, TrayMetrics { cpu: false, memory: false }), None);
    }

    #[test]
    fn live_sampler_reports_plausible_values() {
        let mut sampler = Sampler::new().unwrap();
        thread::sleep(MIN_SAMPLE_GAP);
        let metrics = sampler.metrics();
        assert!(metrics.memory_total > 0 && metrics.memory_used <= metrics.memory_total);
        assert!(metrics.disk_total > 0 && metrics.disk_used <= metrics.disk_total);
        assert!(metrics.cpu_cores > 0);
        assert!(!sampler.apps().is_empty());
    }
}
