// File: apps/beyondcraft/src-tauri/src/hibernation.rs

use serde::{Deserialize, Serialize};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

const ESTIMATED_RAM_PER_HIBERNATED_TAB_BYTES: u64 = 95 * 1024 * 1024;
const MEMORY_CACHE_TTL: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HibernationCandidateInput {
    pub tab_id: String,
    pub is_active: bool,
    pub is_pinned: bool,
    pub is_audible: bool,
    pub is_hibernated: bool,
    pub is_internal: bool,
    pub idle_seconds: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BrowserMemorySnapshot {
    pub total_memory_bytes: u64,
    pub host_memory_bytes: u64,
    pub webview_memory_bytes: u64,
    pub webview_process_count: usize,
    pub active_tabs: usize,
    pub hibernated_tabs: usize,
    pub total_tabs: usize,
    pub estimated_saved_bytes: u64,
}

pub fn select_hibernation_candidates(
    tabs: &[HibernationCandidateInput],
    timeout_seconds: u64,
) -> Vec<String> {
    if timeout_seconds == 0 {
        return Vec::new();
    }
    tabs.iter()
        .filter(|t| {
            !t.is_active
                && !t.is_pinned
                && !t.is_audible
                && !t.is_hibernated
                && !t.is_internal
                && t.idle_seconds >= timeout_seconds
        })
        .map(|t| t.tab_id.clone())
        .collect()
}

/// Queries true Windows Private Working Set (matching Task Manager's "Memory" column,
/// without double-counting shared read-only DLLs like `msedge.dll` across child processes).
#[cfg(windows)]
fn query_process_private_working_set(pid: u32) -> Option<u64> {
    use std::mem::size_of;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX2,
    };
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut counters = PROCESS_MEMORY_COUNTERS_EX2 {
            cb: size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32,
            ..Default::default()
        };
        let res = GetProcessMemoryInfo(
            handle,
            (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX2).cast::<PROCESS_MEMORY_COUNTERS>(),
            size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32,
        );
        let _ = CloseHandle(handle);
        if res.is_ok() {
            if counters.PrivateWorkingSetSize > 0 {
                return Some(counters.PrivateWorkingSetSize as u64);
            }
            if counters.PrivateUsage > 0 {
                return Some(counters.PrivateUsage as u64);
            }
        }
        None
    }
}

#[cfg(not(windows))]
fn query_process_private_working_set(_pid: u32) -> Option<u64> {
    None
}

struct CachedMemorySample {
    sampled_at: Instant,
    host_memory_bytes: u64,
    webview_memory_bytes: u64,
    webview_process_count: usize,
}

static MEMORY_CACHE: OnceLock<Mutex<Option<CachedMemorySample>>> = OnceLock::new();
static SHARED_SYSTEM: OnceLock<Mutex<System>> = OnceLock::new();

fn collect_tree_pids(sys: &System, self_pid: Pid) -> std::collections::HashSet<Pid> {
    let mut tree_pids = std::collections::HashSet::new();
    tree_pids.insert(self_pid);
    for _ in 0..4 {
        let mut added = false;
        for (pid, proc_info) in sys.processes() {
            if let Some(parent) = proc_info.parent() {
                if tree_pids.contains(&parent) && tree_pids.insert(*pid) {
                    added = true;
                }
            }
        }
        if !added {
            break;
        }
    }
    tree_pids
}

fn sample_process_tree_memory() -> (u64, u64, usize) {
    let cache = MEMORY_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = cache.lock() {
        if let Some(entry) = guard.as_ref() {
            if entry.sampled_at.elapsed() < MEMORY_CACHE_TTL {
                return (
                    entry.host_memory_bytes,
                    entry.webview_memory_bytes,
                    entry.webview_process_count,
                );
            }
        }
    }

    let self_pid_u32 = std::process::id();
    let self_pid = Pid::from_u32(self_pid_u32);
    let sys_mutex = SHARED_SYSTEM.get_or_init(|| Mutex::new(System::new()));
    let (host_memory_bytes, webview_memory_bytes, webview_process_count) = {
        let mut sys = sys_mutex.lock().expect("sys lock");
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_memory(),
        );

        let host_mem = query_process_private_working_set(self_pid_u32)
            .or_else(|| sys.process(self_pid).map(|p| p.memory()))
            .unwrap_or(0);

        let tree_pids = collect_tree_pids(&sys, self_pid);

        let mut wv_mem = 0u64;
        let mut wv_count = 0usize;
        for (pid, proc_info) in sys.processes() {
            if *pid == self_pid {
                continue;
            }
            let pname = proc_info.name().to_string_lossy();
            if tree_pids.contains(pid) && pname.eq_ignore_ascii_case("msedgewebview2.exe") {
                let mem = query_process_private_working_set(pid.as_u32())
                    .unwrap_or_else(|| proc_info.memory());
                wv_mem = wv_mem.saturating_add(mem);
                wv_count += 1;
            }
        }
        (host_mem, wv_mem, wv_count)
    };

    if let Ok(mut guard) = cache.lock() {
        *guard = Some(CachedMemorySample {
            sampled_at: Instant::now(),
            host_memory_bytes,
            webview_memory_bytes,
            webview_process_count,
        });
    }

    (host_memory_bytes, webview_memory_bytes, webview_process_count)
}

/// Enables or disables Windows 11 Efficiency Mode (EcoQoS + BELOW_NORMAL priority) on BeyondCraft
/// and its child WebView2 processes when the window is minimized/backgrounded, cutting idle CPU & battery to ~0%.
#[cfg(windows)]
pub fn set_process_tree_efficiency_mode(enabled: bool) -> usize {
    use std::ffi::c_void;
    use std::mem::size_of;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, ProcessPowerThrottling, SetPriorityClass, SetProcessInformation,
        BELOW_NORMAL_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
        PROCESS_POWER_THROTTLING_STATE, PROCESS_SET_INFORMATION,
    };

    let self_pid = Pid::from_u32(std::process::id());
    let sys_mutex = SHARED_SYSTEM.get_or_init(|| Mutex::new(System::new()));
    let tree_pids = {
        let mut sys = sys_mutex.lock().expect("sys lock");
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
        collect_tree_pids(&sys, self_pid)
    };

    let mask = PROCESS_POWER_THROTTLING_EXECUTION_SPEED | PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION;
    let state = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: mask,
        StateMask: if enabled { mask } else { 0 },
    };
    let priority = if enabled {
        BELOW_NORMAL_PRIORITY_CLASS
    } else {
        NORMAL_PRIORITY_CLASS
    };

    let mut updated = 0usize;
    for pid in tree_pids {
        unsafe {
            if let Ok(handle) = OpenProcess(PROCESS_SET_INFORMATION, false, pid.as_u32()) {
                let _ = SetPriorityClass(handle, priority);
                if SetProcessInformation(
                    handle,
                    ProcessPowerThrottling,
                    (&state as *const PROCESS_POWER_THROTTLING_STATE).cast::<c_void>(),
                    size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
                )
                .is_ok()
                {
                    updated += 1;
                }
                let _ = CloseHandle(handle);
            }
        }
    }
    updated
}

#[cfg(not(windows))]
pub fn set_process_tree_efficiency_mode(_enabled: bool) -> usize {
    0
}

/// Trims unused physical working-set pages from BeyondCraft and its child WebView2 processes
/// via Win32 `K32EmptyWorkingSet` and invalidates the memory sample cache.
#[cfg(windows)]
pub fn purge_process_tree_working_set() -> usize {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::ProcessStatus::K32EmptyWorkingSet;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
    };

    let self_pid = Pid::from_u32(std::process::id());
    let sys_mutex = SHARED_SYSTEM.get_or_init(|| Mutex::new(System::new()));
    let tree_pids = {
        let mut sys = sys_mutex.lock().expect("sys lock");
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
        collect_tree_pids(&sys, self_pid)
    };

    let mut trimmed = 0usize;
    for pid in tree_pids {
        unsafe {
            if let Ok(handle) = OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA,
                false,
                pid.as_u32(),
            ) {
                if K32EmptyWorkingSet(handle).as_bool() {
                    trimmed += 1;
                }
                let _ = CloseHandle(handle);
            }
        }
    }

    if let Some(cache) = MEMORY_CACHE.get() {
        if let Ok(mut guard) = cache.lock() {
            *guard = None;
        }
    }

    trimmed
}

#[cfg(not(windows))]
pub fn purge_process_tree_working_set() -> usize {
    0
}

pub fn collect_browser_memory_snapshot(
    active_tabs: usize,
    hibernated_tabs: usize,
    total_tabs: usize,
) -> BrowserMemorySnapshot {
    let (host_memory_bytes, webview_memory_bytes, webview_process_count) =
        sample_process_tree_memory();

    BrowserMemorySnapshot {
        total_memory_bytes: host_memory_bytes.saturating_add(webview_memory_bytes),
        host_memory_bytes,
        webview_memory_bytes,
        webview_process_count,
        active_tabs,
        hibernated_tabs,
        total_tabs,
        estimated_saved_bytes: (hibernated_tabs as u64)
            .saturating_mul(ESTIMATED_RAM_PER_HIBERNATED_TAB_BYTES),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hibernation_selects_only_idle_inactive_unpinned_non_audible_tabs() {
        let tabs = vec![
            HibernationCandidateInput {
                tab_id: "active".into(),
                is_active: true,
                is_pinned: false,
                is_audible: false,
                is_hibernated: false,
                is_internal: false,
                idle_seconds: 999,
            },
            HibernationCandidateInput {
                tab_id: "pinned".into(),
                is_active: false,
                is_pinned: true,
                is_audible: false,
                is_hibernated: false,
                is_internal: false,
                idle_seconds: 999,
            },
            HibernationCandidateInput {
                tab_id: "audible".into(),
                is_active: false,
                is_pinned: false,
                is_audible: true,
                is_hibernated: false,
                is_internal: false,
                idle_seconds: 999,
            },
            HibernationCandidateInput {
                tab_id: "fresh".into(),
                is_active: false,
                is_pinned: false,
                is_audible: false,
                is_hibernated: false,
                is_internal: false,
                idle_seconds: 60,
            },
            HibernationCandidateInput {
                tab_id: "eligible".into(),
                is_active: false,
                is_pinned: false,
                is_audible: false,
                is_hibernated: false,
                is_internal: false,
                idle_seconds: 700,
            },
        ];

        assert_eq!(select_hibernation_candidates(&tabs, 600), vec!["eligible"]);
        assert!(select_hibernation_candidates(&tabs, 0).is_empty());
    }

    #[test]
    fn collect_browser_memory_snapshot_reports_non_zero_private_host_memory() {
        let snap = collect_browser_memory_snapshot(1, 0, 1);
        assert!(snap.host_memory_bytes > 0);
        assert!(snap.total_memory_bytes >= snap.host_memory_bytes);
    }

    #[test]
    fn purge_process_tree_working_set_trims_current_process_safely() {
        let trimmed = purge_process_tree_working_set();
        #[cfg(windows)]
        assert!(trimmed >= 1);
        #[cfg(not(windows))]
        assert_eq!(trimmed, 0);
    }

    #[test]
    fn efficiency_mode_toggle_succeeds_safely_on_current_process() {
        let on = set_process_tree_efficiency_mode(true);
        let off = set_process_tree_efficiency_mode(false);
        #[cfg(windows)]
        {
            assert!(on >= 1);
            assert!(off >= 1);
        }
        #[cfg(not(windows))]
        {
            assert_eq!(on, 0);
            assert_eq!(off, 0);
        }
    }
}
