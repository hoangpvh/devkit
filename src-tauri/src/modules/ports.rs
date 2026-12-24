use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::process::Command;

use serde::Serialize;

use crate::error::{AppError, AppResult, ErrorCode};

const LSOF: &str = "/usr/sbin/lsof";
const PS: &str = "/bin/ps";
const SYSTEM_PATH_PREFIXES: &[&str] = &["/System/", "/usr/libexec/", "/usr/sbin/", "/Library/Apple/"];

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ListeningPort {
    port: u16,
    addresses: Vec<String>,
    pid: i32,
    process: String,
    user: String,
    executable: String,
    command: String,
    cwd: Option<String>,
    is_system: bool,
}

#[tauri::command]
pub async fn list_ports() -> AppResult<Vec<ListeningPort>> {
    tauri::async_runtime::spawn_blocking(scan_listening_ports)
        .await
        .map_err(|error| AppError::with_detail(ErrorCode::Internal, error))?
}

#[tauri::command]
pub fn kill_process(pid: i32, force: bool) -> AppResult<()> {
    if pid <= 1 || pid as u32 == std::process::id() {
        return Err(ErrorCode::ProcessProtected.into());
    }
    let signal = if force { libc::SIGKILL } else { libc::SIGTERM };
    if unsafe { libc::kill(pid, signal) } == 0 {
        return Ok(());
    }
    let error = std::io::Error::last_os_error();
    Err(match error.raw_os_error() {
        Some(libc::EPERM) => ErrorCode::ProcessNotPermitted.into(),
        Some(libc::ESRCH) => ErrorCode::ProcessGone.into(),
        _ => AppError::with_detail(ErrorCode::Internal, error),
    })
}

fn scan_listening_ports() -> AppResult<Vec<ListeningPort>> {
    let lsof_output = run(LSOF, &["-nP", "-iTCP", "-sTCP:LISTEN", "-F", "pcLn"])?;
    let mut ports = parse_listening_sockets(&lsof_output);
    if ports.is_empty() {
        return Ok(ports);
    }

    let pid_list = unique_pids(&ports);
    let executables = parse_pid_columns(&run(PS, &["-o", "pid=,comm=", "-p", &pid_list])?);
    let commands = parse_pid_columns(&run(PS, &["-o", "pid=,args=", "-p", &pid_list])?);
    let cwds = parse_cwds(&run(LSOF, &["-a", "-d", "cwd", "-p", &pid_list, "-F", "pn"])?);

    for port in &mut ports {
        if let Some(executable) = executables.get(&port.pid) {
            port.executable = executable.clone();
            port.process = executable_name(executable);
            port.is_system = is_system_path(executable);
        }
        if let Some(command) = commands.get(&port.pid) {
            port.command = command.clone();
        }
        port.cwd = cwds.get(&port.pid).filter(|cwd| cwd.as_str() != "/").cloned();
    }
    Ok(ports)
}

fn run(program: &str, args: &[&str]) -> AppResult<String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| AppError::with_detail(ErrorCode::CommandFailed, format!("{program}: {error}")))?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn parse_listening_sockets(lsof_output: &str) -> Vec<ListeningPort> {
    let mut by_port_and_pid: BTreeMap<(u16, i32), ListeningPort> = BTreeMap::new();
    let mut pid = 0;
    let mut process = String::new();
    let mut user = String::new();

    for line in lsof_output.lines().filter(|line| !line.is_empty()) {
        let (field, value) = line.split_at(1);
        match field {
            "p" => pid = value.parse().unwrap_or(0),
            "c" => process = value.to_string(),
            "L" => user = value.to_string(),
            "n" => {
                let Some((address, port)) = split_address(value) else {
                    continue;
                };
                let entry = by_port_and_pid.entry((port, pid)).or_insert_with(|| ListeningPort {
                    port,
                    addresses: Vec::new(),
                    pid,
                    process: process.clone(),
                    user: user.clone(),
                    executable: String::new(),
                    command: String::new(),
                    cwd: None,
                    is_system: false,
                });
                if !entry.addresses.contains(&address) {
                    entry.addresses.push(address);
                }
            }
            _ => {}
        }
    }
    by_port_and_pid.into_values().collect()
}

fn split_address(name: &str) -> Option<(String, u16)> {
    let (host, port) = name.rsplit_once(':')?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    Some((host.to_string(), port.parse().ok()?))
}

fn unique_pids(ports: &[ListeningPort]) -> String {
    let mut pids: Vec<i32> = ports.iter().map(|port| port.pid).collect();
    pids.sort_unstable();
    pids.dedup();
    pids.iter().map(i32::to_string).collect::<Vec<_>>().join(",")
}

fn parse_pid_columns(ps_output: &str) -> HashMap<i32, String> {
    ps_output
        .lines()
        .filter_map(|line| {
            let (pid, rest) = line.trim_start().split_once(' ')?;
            Some((pid.parse().ok()?, rest.trim().to_string()))
        })
        .collect()
}

fn parse_cwds(lsof_output: &str) -> HashMap<i32, String> {
    let mut cwds = HashMap::new();
    let mut pid = 0;
    for line in lsof_output.lines().filter(|line| !line.is_empty()) {
        let (field, value) = line.split_at(1);
        match field {
            "p" => pid = value.parse().unwrap_or(0),
            "n" => {
                cwds.insert(pid, value.to_string());
            }
            _ => {}
        }
    }
    cwds
}

fn executable_name(executable: &str) -> String {
    Path::new(executable)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| executable.to_string())
}

fn is_system_path(executable: &str) -> bool {
    SYSTEM_PATH_PREFIXES.iter().any(|prefix| executable.starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_ipv4_and_ipv6_sockets_of_the_same_process() {
        let output = "p501\ncnode\nLdev\nf20\nn*:3000\nf21\nn[::1]:3000\np77\ncpostgres\nLdev\nf5\nn127.0.0.1:5432\n";
        let ports = parse_listening_sockets(output);

        assert_eq!(ports.len(), 2);
        assert_eq!(ports[0].port, 3000);
        assert_eq!(ports[0].pid, 501);
        assert_eq!(ports[0].addresses, vec!["*", "::1"]);
        assert_eq!(ports[1].port, 5432);
        assert_eq!(ports[1].process, "postgres");
    }

    #[test]
    fn parses_ps_columns_with_spaces_in_paths() {
        let output =
            "  501 /Applications/Google Chrome.app/Contents/MacOS/Google Chrome\n   77 /opt/homebrew/bin/postgres\n";
        let columns = parse_pid_columns(output);

        assert_eq!(columns.get(&501).unwrap(), "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome");
        assert_eq!(columns.get(&77).unwrap(), "/opt/homebrew/bin/postgres");
    }

    #[test]
    fn refuses_to_kill_system_wide_targets_and_devkit_itself() {
        for pid in [-1, 0, 1, std::process::id() as i32] {
            assert_eq!(kill_process(pid, false), Err(ErrorCode::ProcessProtected.into()), "{pid}");
        }
    }

    #[test]
    fn flags_apple_system_binaries() {
        assert!(is_system_path("/System/Library/CoreServices/ControlCenter.app/Contents/MacOS/ControlCenter"));
        assert!(!is_system_path("/opt/homebrew/bin/node"));
    }
}
