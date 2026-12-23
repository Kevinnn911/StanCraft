// File: apps/beyondcraft/src-tauri/src/hibernation.rs

use serde::{Deserialize, Serialize};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

const ESTIMATED_RAM_PER_HIBERNATED_TAB_BYTES: u64 = 95 * 1024 * 1024;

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

pub fn collect_browser_memory_snapshot(
    active_tabs: usize,
    hibernated_tabs: usize,
    total_tabs: usize,
) -> BrowserMemorySnapshot {
    let self_pid = Pid::from_u32(std::process::id());
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );

    let host_memory_bytes = sys
        .process(self_pid)
        .map(|p| p.memory())
        .unwrap_or(0);

    // Sum all msedgewebview2.exe processes belonging to our process tree (or matching our profile)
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

    let mut webview_memory_bytes = 0u64;
    let mut webview_process_count = 0usize;
    for (pid, proc_info) in sys.processes() {
        if *pid == self_pid {
            continue;
        }
        let pname = proc_info.name().to_string_lossy();
        if tree_pids.contains(pid) && pname.eq_ignore_ascii_case("msedgewebview2.exe") {
            webview_memory_bytes = webview_memory_bytes.saturating_add(proc_info.memory());
            webview_process_count += 1;
        }
    }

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
}
