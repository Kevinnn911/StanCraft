// File: crates/stancraft-core/src/monitor.rs

use crate::error::{CoreError, CoreResult};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::{Command, Stdio};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProcessStats {
    pub is_running: bool,
    pub pids: Vec<u32>,
    pub memory_bytes: u64,
    pub cpu_percent: f32,
}

fn normalize_name(path: &Path) -> Option<String> {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_ascii_lowercase())
}

pub fn inspect_app_process(executable_path: &Path) -> ProcessStats {
    let target_name = match normalize_name(executable_path) {
        Some(n) => n,
        None => return ProcessStats::default(),
    };

    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory().with_cpu().with_exe(sysinfo::UpdateKind::OnlyIfNotSet),
    );

    let mut stats = ProcessStats::default();
    let canonical_target = executable_path.canonicalize().ok();

    for (pid, proc_info) in sys.processes() {
        let name_matches = proc_info
            .name()
            .to_string_lossy()
            .eq_ignore_ascii_case(&target_name);
        let exe_matches = canonical_target
            .as_ref()
            .and_then(|ct| proc_info.exe().and_then(|e| e.canonicalize().ok()).map(|ce| ce == *ct))
            .unwrap_or(false);

        if name_matches || exe_matches {
            stats.is_running = true;
            stats.pids.push(pid.as_u32());
            stats.memory_bytes = stats.memory_bytes.saturating_add(proc_info.memory());
            stats.cpu_percent += proc_info.cpu_usage();
        }
    }

    stats
}

pub fn inspect_process_tree_by_names(process_names: &[&str]) -> ProcessStats {
    let lowered: Vec<String> = process_names
        .iter()
        .map(|n| n.to_ascii_lowercase())
        .collect();

    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory().with_cpu(),
    );

    let mut stats = ProcessStats::default();
    for (pid, proc_info) in sys.processes() {
        let pname = proc_info.name().to_string_lossy().to_ascii_lowercase();
        if lowered.contains(&pname) {
            stats.is_running = true;
            stats.pids.push(pid.as_u32());
            stats.memory_bytes = stats.memory_bytes.saturating_add(proc_info.memory());
            stats.cpu_percent += proc_info.cpu_usage();
        }
    }

    stats
}

pub fn launch_executable(executable_path: &Path, args: &[String]) -> CoreResult<u32> {
    if !executable_path.exists() {
        return Err(CoreError::NotFound(format!(
            "Executable not found: {}",
            executable_path.display()
        )));
    }

    let mut cmd = Command::new(executable_path);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    if let Some(parent) = executable_path.parent() {
        cmd.current_dir(parent);
    }

    let child = cmd.spawn()?;
    Ok(child.id())
}

pub fn stop_pids(pids: &[u32]) -> CoreResult<usize> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let mut stopped = 0usize;
    for raw_pid in pids {
        if let Some(proc_info) = sys.process(Pid::from_u32(*raw_pid)) {
            if proc_info.kill() {
                stopped += 1;
            }
        }
    }
    Ok(stopped)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn monitor_reports_not_running_for_nonexistent_exe() {
        let stats = inspect_app_process(&PathBuf::from(
            "C:\\NonExistent\\definitely-not-running-99999.exe",
        ));
        assert!(!stats.is_running);
        assert!(stats.pids.is_empty());
        assert_eq!(stats.memory_bytes, 0);
    }
}
