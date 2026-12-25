use serde::Serialize;

use crate::error::{AppError, AppResult, ErrorCode};
use crate::platform::ports::{is_protected, listening, stop};

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ListeningPort {
    pub port: u16,
    pub addresses: Vec<String>,
    pub pid: i32,
    pub process: String,
    pub user: String,
    pub executable: String,
    pub command: String,
    pub cwd: Option<String>,
    pub is_system: bool,
}

#[tauri::command]
pub async fn list_ports() -> AppResult<Vec<ListeningPort>> {
    tauri::async_runtime::spawn_blocking(listening)
        .await
        .map_err(|error| AppError::with_detail(ErrorCode::Internal, error))?
}

#[tauri::command]
pub fn kill_process(pid: i32, force: bool) -> AppResult<()> {
    if is_protected(pid) || pid as u32 == std::process::id() {
        return Err(ErrorCode::ProcessProtected.into());
    }
    stop(pid, force)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_to_kill_system_wide_targets_and_devkit_itself() {
        for pid in [-1, 0, 1, std::process::id() as i32] {
            assert_eq!(kill_process(pid, false), Err(ErrorCode::ProcessProtected.into()), "{pid}");
        }
    }
}
