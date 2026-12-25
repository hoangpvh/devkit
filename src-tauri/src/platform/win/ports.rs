use std::collections::BTreeMap;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::Path;

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind, Users};
use windows::Win32::Foundation::{
    E_ACCESSDENIED, ERROR_INSUFFICIENT_BUFFER, ERROR_INVALID_PARAMETER, HWND, LPARAM, NO_ERROR, STILL_ACTIVE, WPARAM,
};
use windows::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, MIB_TCP6ROW_OWNER_PID, MIB_TCP6TABLE_OWNER_PID, MIB_TCPROW_OWNER_PID, MIB_TCPTABLE_OWNER_PID,
    TCP_TABLE_OWNER_PID_LISTENER,
};
use windows::Win32::Networking::WinSock::{ADDRESS_FAMILY, AF_INET, AF_INET6};
use windows::Win32::System::Threading::{
    GetExitCodeProcess, IsProcessCritical, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, TerminateProcess,
};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
use windows::core::BOOL;

use super::apps::{app_windows, process_id};
use super::process::{Process, without_extension};
use crate::error::{AppError, AppResult, ErrorCode};
use crate::modules::ports::ListeningPort;

const KERNEL: i32 = 4;
const EXIT_CODE: u32 = 1;
const READ_ATTEMPTS: usize = 5;
// DevKit runs without administrator rights, so Windows does not say where these programs live.
const WINDOWS_PROGRAMS: [&str; 11] = [
    "system", "svchost", "lsass", "wininit", "services", "spoolsv", "csrss", "winlogon", "smss", "registry", "dashost",
];

struct Listener {
    port: u16,
    address: String,
    pid: u32,
}

pub fn is_protected(pid: i32) -> bool {
    pid <= KERNEL
}

/// Windows has no SIGTERM: programs with windows are asked to close, all others can only be ended.
pub fn stop(pid: i32, force: bool) -> AppResult<()> {
    let pid = pid as u32;
    let process = Process::open(pid, PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION).map_err(stop_error)?;
    if is_critical(&process) {
        return Err(ErrorCode::ProcessProtected.into());
    }
    if !force && ask_to_close(pid) {
        return Ok(());
    }
    unsafe { TerminateProcess(process.handle(), EXIT_CODE) }
        .map_err(|error| if has_ended(&process) { ErrorCode::ProcessGone.into() } else { stop_error(error) })
}

/// Windows keeps an ended process around while another program holds on to it, and refuses to end it again.
fn has_ended(process: &Process) -> bool {
    let mut code = 0;
    unsafe { GetExitCodeProcess(process.handle(), &mut code) }.is_ok() && code != STILL_ACTIVE.0 as u32
}

/// Ending one of these stops Windows itself with a blue screen.
fn is_critical(process: &Process) -> bool {
    let mut critical = BOOL::default();
    unsafe { IsProcessCritical(process.handle(), &mut critical) }.is_ok() && critical.as_bool()
}

fn ask_to_close(pid: u32) -> bool {
    let windows: Vec<HWND> = app_windows().into_iter().filter(|window| process_id(*window) == Some(pid)).collect();
    let asked = windows.iter().filter(|window| {
        let window = Some(**window);
        unsafe { PostMessageW(window, WM_CLOSE, WPARAM(0), LPARAM(0)) }.is_ok()
    });
    asked.count() > 0
}

fn stop_error(error: windows::core::Error) -> AppError {
    if error.code() == E_ACCESSDENIED {
        ErrorCode::ProcessNotPermitted.into()
    } else if error.code() == ERROR_INVALID_PARAMETER.to_hresult() {
        ErrorCode::ProcessGone.into()
    } else {
        AppError::with_detail(ErrorCode::Internal, error)
    }
}

pub fn listening() -> AppResult<Vec<ListeningPort>> {
    let mut listeners = Vec::new();
    for family in [AF_INET, AF_INET6] {
        listeners.extend(read_listeners(family)?);
    }
    let pids: Vec<Pid> = listeners.iter().map(|listener| Pid::from_u32(listener.pid)).collect();
    let mut system = System::new().map_err(|error| AppError::with_detail(ErrorCode::SystemStatsUnavailable, error))?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&pids),
        true,
        ProcessRefreshKind::nothing()
            .with_exe(UpdateKind::Always)
            .with_cmd(UpdateKind::Always)
            .with_cwd(UpdateKind::Always)
            .with_user(UpdateKind::Always),
    );
    let users = Users::new_with_refreshed_list().ok();

    Ok(group(listeners)
        .into_iter()
        .map(|((port, pid), addresses)| describe(port, pid, addresses, &system, users.as_ref()))
        .collect())
}

fn group(listeners: Vec<Listener>) -> BTreeMap<(u16, u32), Vec<String>> {
    let mut grouped: BTreeMap<(u16, u32), Vec<String>> = BTreeMap::new();
    for Listener { port, address, pid } in listeners {
        let addresses = grouped.entry((port, pid)).or_default();
        if !addresses.contains(&address) {
            addresses.push(address);
        }
    }
    grouped
}

fn describe(port: u16, pid: u32, addresses: Vec<String>, system: &System, users: Option<&Users>) -> ListeningPort {
    let process = system.process(Pid::from_u32(pid));
    let text = |path: Option<&Path>| path.map(|path| path.to_string_lossy().into_owned());
    let executable = text(process.and_then(|process| process.exe())).unwrap_or_default();
    let name = process.map_or("System".into(), |process| process.name().to_string_lossy().into_owned());
    let command: Vec<String> = process
        .map(|process| process.cmd().iter().map(|part| part.to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    let user = process.and_then(|process| process.user_id()).and_then(|id| users?.get_user_by_id(id));
    ListeningPort {
        port,
        addresses,
        pid: pid as i32,
        process: without_extension(&name).to_owned(),
        user: user.map(|user| user.name().to_owned()).unwrap_or_default(),
        is_system: belongs_to_windows(&executable, &name),
        executable,
        command: command.join(" "),
        cwd: text(process.and_then(|process| process.cwd())).map(|folder| folder.trim_end_matches('\\').to_owned()),
    }
}

fn belongs_to_windows(executable: &str, name: &str) -> bool {
    if executable.is_empty() {
        return WINDOWS_PROGRAMS.contains(&without_extension(name).to_lowercase().as_str());
    }
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()).to_lowercase();
    executable.to_lowercase().starts_with(&format!("{windows}\\"))
}

fn read_listeners(family: ADDRESS_FAMILY) -> AppResult<Vec<Listener>> {
    let table = read_table(family)?;
    Ok(if family == AF_INET {
        rows::<MIB_TCPTABLE_OWNER_PID, MIB_TCPROW_OWNER_PID>(&table).iter().map(from_v4).collect()
    } else {
        rows::<MIB_TCP6TABLE_OWNER_PID, MIB_TCP6ROW_OWNER_PID>(&table).iter().map(from_v6).collect()
    })
}

/// The table can grow between asking for its size and reading it. Kept as `u32`, the alignment of every row.
fn read_table(family: ADDRESS_FAMILY) -> AppResult<Vec<u32>> {
    let mut table: Vec<u32> = Vec::new();
    let mut last_error = NO_ERROR.0;
    for _ in 0..READ_ATTEMPTS {
        let mut size = (table.len() * size_of::<u32>()) as u32;
        let buffer = (!table.is_empty()).then(|| table.as_mut_ptr().cast());
        last_error =
            unsafe { GetExtendedTcpTable(buffer, &mut size, false, family.0.into(), TCP_TABLE_OWNER_PID_LISTENER, 0) };
        if last_error == NO_ERROR.0 && !table.is_empty() {
            return Ok(table);
        }
        if last_error != ERROR_INSUFFICIENT_BUFFER.0 && last_error != NO_ERROR.0 {
            break;
        }
        table.resize((size as usize).div_ceil(size_of::<u32>()).max(1), 0);
    }
    Err(AppError::with_detail(ErrorCode::CommandFailed, format!("GetExtendedTcpTable: {last_error}")))
}

/// Both tables are a row count followed by that many rows.
fn rows<Table, Row>(table: &[u32]) -> &[Row] {
    let offset = size_of::<Table>() - size_of::<Row>();
    let count = table.first().map_or(0, |count| *count as usize);
    let available = (size_of_val(table).saturating_sub(offset)) / size_of::<Row>();
    unsafe { std::slice::from_raw_parts(table.as_ptr().byte_add(offset).cast::<Row>(), count.min(available)) }
}

fn from_v4(row: &MIB_TCPROW_OWNER_PID) -> Listener {
    let address = Ipv4Addr::from(row.dwLocalAddr.to_ne_bytes());
    Listener { port: port_number(row.dwLocalPort), address: address.to_string(), pid: row.dwOwningPid }
}

fn from_v6(row: &MIB_TCP6ROW_OWNER_PID) -> Listener {
    let address = Ipv6Addr::from(row.ucLocalAddr);
    Listener { port: port_number(row.dwLocalPort), address: address.to_string(), pid: row.dwOwningPid }
}

/// Windows stores the port in network byte order in the low half.
fn port_number(raw: u32) -> u16 {
    u16::from_be(raw as u16)
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::process::{Command, Stdio};

    use super::*;

    #[test]
    fn finds_a_port_this_process_listens_on() {
        let v4 = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = v4.local_addr().unwrap().port();
        let _v6 = TcpListener::bind(("::1", port)).unwrap();

        let found = listening().unwrap().into_iter().find(|listener| listener.port == port).unwrap();
        assert_eq!(found.pid as u32, std::process::id());
        assert_eq!(found.addresses, ["127.0.0.1", "::1"]);
        assert_eq!(found.executable, std::env::current_exe().unwrap().to_string_lossy());
        assert_eq!(found.cwd.as_deref(), std::env::current_dir().unwrap().to_str());
        assert!(!found.command.is_empty() && !found.user.is_empty() && !found.is_system);
    }

    #[test]
    fn stops_a_program_without_windows() {
        let mut child = Command::new("ping").args(["-n", "60", "127.0.0.1"]).stdout(Stdio::null()).spawn().unwrap();
        let pid = child.id() as i32;
        stop(pid, false).unwrap();
        assert_eq!(child.wait().unwrap().code(), Some(EXIT_CODE as i32));
        assert_eq!(stop(pid, false), Err(ErrorCode::ProcessGone.into()));
    }

    #[test]
    fn tells_windows_programs_from_the_rest() {
        let windows = std::env::var("SystemRoot").unwrap();
        assert!(belongs_to_windows(&format!(r"{windows}\System32\svchost.exe"), "svchost.exe"));
        assert!(belongs_to_windows("", "svchost.exe"));
        assert!(!belongs_to_windows("", "postgres.exe"));
        assert!(!belongs_to_windows(r"C:\Program Files\nodejs\node.exe", "node.exe"));
    }
}
