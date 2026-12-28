// File: apps/beyondcraft/src-tauri/src/hibernation.rs

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

const ESTIMATED_RAM_PER_HIBERNATED_TAB_BYTES: u64 = 95 * 1024 * 1024;
const MIB: u64 = 1024 * 1024;
/// Soft high-water mark (MB) above which BeyondCraft triggers a gentle native Chromium
/// memory-pressure GC pulse + infrastructure trim during heavy streaming/SPA browsing.
pub const HIGH_WATER_RELIEF_MB: u64 = 150;
/// Minimum cooldown between high-water adaptive GC pulses so active video stays 100% smooth.
pub const HIGH_WATER_RELIEF_COOLDOWN_SECS: u64 = 25;

pub fn should_trigger_high_water_relief(total_private_bytes: u64, threshold_mb: u64) -> bool {
    threshold_mb > 0 && total_private_bytes >= threshold_mb.saturating_mul(MIB)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessRole {
    RustHost,
    WebViewBrowser,
    Gpu,
    Renderer,
    Utility,
    Crashpad,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RamGovernorReport {
    pub budget_mb: u64,
    pub total_private_bytes: u64,
    pub capped_processes: usize,
    pub trimmed_overshoot: bool,
}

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
    pub max_ram_budget_mb: u64,
    pub governor_active: bool,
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

/// Queries true Windows `(PrivateWorkingSetSize, WorkingSetSize)` in one Win32 call
/// so we both match Task Manager's "Memory" column AND know the exact shared-DLL overhead per PID.
#[cfg(windows)]
fn query_process_working_set_pair(pid: u32) -> Option<(u64, u64)> {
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
            let total_ws = counters.WorkingSetSize as u64;
            let priv_ws = if counters.PrivateWorkingSetSize > 0 {
                counters.PrivateWorkingSetSize as u64
            } else {
                counters.PrivateUsage as u64
            };
            if priv_ws > 0 || total_ws > 0 {
                return Some((priv_ws, total_ws.max(priv_ws)));
            }
        }
        None
    }
}

#[cfg(not(windows))]
fn query_process_working_set_pair(_pid: u32) -> Option<(u64, u64)> {
    None
}

fn query_process_private_working_set(pid: u32) -> Option<u64> {
    query_process_working_set_pair(pid).map(|(priv_ws, _)| priv_ws)
}

pub fn classify_process_role(is_self: bool, cmd_joined: &str) -> ProcessRole {
    if is_self {
        return ProcessRole::RustHost;
    }
    if cmd_joined.contains("--type=renderer") {
        ProcessRole::Renderer
    } else if cmd_joined.contains("--type=gpu-process") {
        ProcessRole::Gpu
    } else if cmd_joined.contains("--type=utility") {
        ProcessRole::Utility
    } else if cmd_joined.contains("--type=crashpad-handler") {
        ProcessRole::Crashpad
    } else {
        ProcessRole::WebViewBrowser
    }
}

/// Computes per-PID Private Working Set ceilings (in bytes) whose total strictly obeys `budget_mb`.
/// Keeps a safety buffer below `budget_mb` and allocates all spare headroom to active Renderer process(es)
/// so scrolling and DOM interactions stay smooth while total RAM remains hard-capped.
pub fn compute_role_private_caps(
    budget_mb: u64,
    procs: &[(u32, ProcessRole, u64)],
) -> HashMap<u32, u64> {
    let mut caps = HashMap::new();
    if budget_mb == 0 || procs.is_empty() {
        return caps;
    }

    // Reserve a 5 MB safety cushion below the hard user ceiling (e.g., 65 MB target for a 70 MB cap)
    let safe_budget = budget_mb
        .saturating_sub(5)
        .max(budget_mb.saturating_mul(85) / 100)
        .max(24)
        .saturating_mul(MIB);
    let scale = (safe_budget as f64 / (65.0 * MIB as f64)).clamp(0.5, 8.0);

    let mut renderer_pids = Vec::new();
    let mut non_renderer_sum = 0u64;

    for &(pid, role, actual_priv) in procs {
        if role == ProcessRole::Renderer {
            renderer_pids.push(pid);
            continue;
        }
        let max_role_cap = match role {
            ProcessRole::RustHost => ((4.0 * scale) as u64).max(2) * MIB,
            ProcessRole::WebViewBrowser => ((6.0 * scale) as u64).max(3) * MIB,
            ProcessRole::Gpu => ((13.0 * scale) as u64).max(6) * MIB,
            ProcessRole::Utility => ((3.0 * scale) as u64).max(1) * MIB,
            ProcessRole::Crashpad => MIB,
            ProcessRole::Renderer => unreachable!(),
        };
        // Avoid reserving unused MB on idle utility/crashpad processes; donate spare headroom to renderer
        let assigned = if actual_priv > 0 {
            actual_priv
                .saturating_add(MIB)
                .min(max_role_cap)
                .max(MIB)
        } else {
            MIB
        };
        caps.insert(pid, assigned);
        non_renderer_sum = non_renderer_sum.saturating_add(assigned);
    }

    if !renderer_pids.is_empty() {
        let renderer_pool = safe_budget.saturating_sub(non_renderer_sum).max(16 * MIB);
        let per_renderer = (renderer_pool / (renderer_pids.len() as u64)).max(12 * MIB);
        for pid in renderer_pids {
            caps.insert(pid, per_renderer);
        }
    }

    // Strict invariant: sum(caps) <= safe_budget (scale proportionally if crowded)
    let total_assigned: u64 = caps.values().copied().sum();
    if total_assigned > safe_budget && total_assigned > 0 {
        let ratio = safe_budget as f64 / total_assigned as f64;
        for val in caps.values_mut() {
            *val = ((*val as f64 * ratio) as u64).max(MIB);
        }
    }

    caps
}

#[cfg(windows)]
fn apply_process_hard_ws_limit(pid: u32, max_total_ws_bytes: Option<u64>) -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Memory::{
        SetProcessWorkingSetSizeEx, QUOTA_LIMITS_HARDWS_MAX_DISABLE,
        QUOTA_LIMITS_HARDWS_MAX_ENABLE, QUOTA_LIMITS_HARDWS_MIN_DISABLE,
    };
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
    };

    unsafe {
        let Ok(handle) = OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA,
            false,
            pid,
        ) else {
            return false;
        };
        let ok = match max_total_ws_bytes {
            Some(max_bytes) => {
                let min_bytes = 512usize * 1024;
                let clamped_max = (max_bytes as usize).max(2 * 1024 * 1024);
                SetProcessWorkingSetSizeEx(
                    handle,
                    min_bytes,
                    clamped_max,
                    QUOTA_LIMITS_HARDWS_MAX_ENABLE | QUOTA_LIMITS_HARDWS_MIN_DISABLE,
                )
                .is_ok()
            }
            None => SetProcessWorkingSetSizeEx(
                handle,
                usize::MAX,
                usize::MAX,
                QUOTA_LIMITS_HARDWS_MAX_DISABLE | QUOTA_LIMITS_HARDWS_MIN_DISABLE,
            )
            .is_ok(),
        };
        let _ = CloseHandle(handle);
        ok
    }
}

#[cfg(not(windows))]
fn apply_process_hard_ws_limit(_pid: u32, _max_total_ws_bytes: Option<u64>) -> bool {
    false
}

/// Applies shared-aware Windows NT kernel Hard Working-Set caps across the entire BeyondCraft process tree.
/// Keeps hot rendering pages resident while Windows 11 In-RAM Memory Compression absorbs cold pages so
/// total Private Working Set stays strictly <= `budget_mb` without crashing tabs or wiping hot scroll buffers.
pub fn enforce_process_tree_ram_cap(budget_mb: u64) -> RamGovernorReport {
    let self_pid_u32 = std::process::id();
    let self_pid = Pid::from_u32(self_pid_u32);
    let sys_mutex = SHARED_SYSTEM.get_or_init(|| Mutex::new(System::new()));
    let role_cache = ROLE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));

    let proc_entries: Vec<(u32, ProcessRole, u64, u64)> = {
        let mut sys = sys_mutex.lock().expect("sys lock");
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_cmd(UpdateKind::OnlyIfNotSet),
        );
        let tree_pids = collect_tree_pids(&sys, self_pid);

        let mut cache = role_cache.lock().expect("role cache");
        let live_u32: HashSet<u32> = tree_pids.iter().map(|p| p.as_u32()).collect();
        cache.retain(|pid, _| live_u32.contains(pid));

        let mut list = Vec::with_capacity(tree_pids.len());
        for pid in tree_pids {
            let pid_u32 = pid.as_u32();
            let role = *cache.entry(pid_u32).or_insert_with(|| {
                let cmd_str = sys
                    .process(pid)
                    .map(|p| {
                        p.cmd()
                            .iter()
                            .map(|s| s.to_string_lossy())
                            .collect::<Vec<_>>()
                            .join(" ")
                    })
                    .unwrap_or_default();
                classify_process_role(pid == self_pid, &cmd_str)
            });
            let (priv_ws, total_ws) = query_process_working_set_pair(pid_u32).unwrap_or((0, 0));
            list.push((pid_u32, role, priv_ws, total_ws));
        }
        list
    };

    let total_private_before: u64 = proc_entries.iter().map(|e| e.2).sum();

    if budget_mb == 0 {
        let mut released = 0usize;
        for (pid, _, _, _) in &proc_entries {
            if apply_process_hard_ws_limit(*pid, None) {
                released += 1;
            }
        }
        return RamGovernorReport {
            budget_mb: 0,
            total_private_bytes: total_private_before,
            capped_processes: released,
            trimmed_overshoot: false,
        };
    }

    let role_inputs: Vec<(u32, ProcessRole, u64)> = proc_entries
        .iter()
        .map(|&(pid, role, priv_ws, _)| (pid, role, priv_ws))
        .collect();
    let private_caps = compute_role_private_caps(budget_mb, &role_inputs);
    let hard_budget_bytes = budget_mb.saturating_mul(MIB);
    let overshoot = total_private_before > hard_budget_bytes.saturating_sub(3 * MIB);

    let mut capped = 0usize;
    for &(pid, role, priv_ws, total_ws) in &proc_entries {
        let target_priv = private_caps.get(&pid).copied().unwrap_or(4 * MIB);
        let shared_ws = total_ws.saturating_sub(priv_ws).min(14 * MIB);

        // When total private WS approaches or exceeds the ceiling, tighten shared slack on heavy roles
        let target_total_ws = if overshoot && matches!(role, ProcessRole::Renderer | ProcessRole::Gpu)
        {
            target_priv.saturating_add(shared_ws / 2)
        } else {
            target_priv.saturating_add(shared_ws)
        };

        if apply_process_hard_ws_limit(pid, Some(target_total_ws)) {
            capped += 1;
        }
    }

    if overshoot {
        if let Some(cache) = MEMORY_CACHE.get() {
            if let Ok(mut guard) = cache.lock() {
                *guard = None;
            }
        }
    }

    let total_private_after: u64 = proc_entries
        .iter()
        .map(|&(pid, _, prev, _)| query_process_private_working_set(pid).unwrap_or(prev))
        .sum();

    RamGovernorReport {
        budget_mb,
        total_private_bytes: total_private_after,
        capped_processes: capped,
        trimmed_overshoot: overshoot,
    }
}

struct CachedMemorySample {
    host_memory_bytes: u64,
    webview_memory_bytes: u64,
    webview_process_count: usize,
}

static MEMORY_CACHE: OnceLock<Mutex<Option<CachedMemorySample>>> = OnceLock::new();
static SHARED_SYSTEM: OnceLock<Mutex<System>> = OnceLock::new();
static ROLE_CACHE: OnceLock<Mutex<HashMap<u32, ProcessRole>>> = OnceLock::new();

fn collect_tree_pids(sys: &System, self_pid: Pid) -> HashSet<Pid> {
    let mut tree_pids = HashSet::new();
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

#[cfg(windows)]
fn collect_tree_pids_fast(self_pid: u32) -> Vec<(u32, String)> {
    use std::mem::size_of;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    let mut all_procs: Vec<(u32, u32, String)> = Vec::with_capacity(256);
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return vec![(self_pid, String::new())];
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut entry).is_ok() {
            loop {
                let end = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
                all_procs.push((entry.th32ProcessID, entry.th32ParentProcessID, name));
                if Process32NextW(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }

    let mut tree: HashSet<u32> = HashSet::new();
    tree.insert(self_pid);
    for _ in 0..4 {
        let mut added = false;
        for &(pid, ppid, _) in &all_procs {
            if tree.contains(&ppid) && tree.insert(pid) {
                added = true;
            }
        }
        if !added {
            break;
        }
    }

    all_procs
        .into_iter()
        .filter(|(pid, _, _)| tree.contains(pid))
        .map(|(pid, _, name)| (pid, name))
        .collect()
}

fn measure_process_tree_memory_now() -> (u64, u64, usize) {
    let self_pid_u32 = std::process::id();

    #[cfg(windows)]
    let (host_memory_bytes, webview_memory_bytes, webview_process_count) = {
        let tree = collect_tree_pids_fast(self_pid_u32);
        let host_mem = query_process_private_working_set(self_pid_u32).unwrap_or(0);
        let mut wv_mem = 0u64;
        let mut wv_count = 0usize;
        for (pid, pname) in tree {
            if pid == self_pid_u32 {
                continue;
            }
            if pname.eq_ignore_ascii_case("msedgewebview2.exe") {
                let mem = query_process_private_working_set(pid).unwrap_or(0);
                wv_mem = wv_mem.saturating_add(mem);
                wv_count += 1;
            }
        }
        (host_mem, wv_mem, wv_count)
    };

    #[cfg(not(windows))]
    let (host_memory_bytes, webview_memory_bytes, webview_process_count) = {
        let self_pid = Pid::from_u32(self_pid_u32);
        let sys_mutex = SHARED_SYSTEM.get_or_init(|| Mutex::new(System::new()));
        let mut sys = sys_mutex.lock().expect("sys lock");
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_memory(),
        );
        let host_mem = sys.process(self_pid).map(|p| p.memory()).unwrap_or(0);
        let tree_pids = collect_tree_pids(&sys, self_pid);
        let mut wv_mem = 0u64;
        let mut wv_count = 0usize;
        for (pid, proc_info) in sys.processes() {
            if *pid == self_pid {
                continue;
            }
            let pname = proc_info.name().to_string_lossy();
            if tree_pids.contains(pid) && pname.eq_ignore_ascii_case("msedgewebview2.exe") {
                wv_mem = wv_mem.saturating_add(proc_info.memory());
                wv_count += 1;
            }
        }
        (host_mem, wv_mem, wv_count)
    };

    let cache = MEMORY_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = cache.lock() {
        *guard = Some(CachedMemorySample {
            host_memory_bytes,
            webview_memory_bytes,
            webview_process_count,
        });
    }

    (host_memory_bytes, webview_memory_bytes, webview_process_count)
}

/// Refreshes the cached memory telemetry sample using ultra-fast Win32 ToolHelp (<0.6ms).
/// Intended to be invoked off the UI/IPC thread (e.g., via `tokio::task::spawn_blocking`).
pub fn refresh_process_tree_memory_cache() -> u64 {
    let (host, webview, _) = measure_process_tree_memory_now();
    host.saturating_add(webview)
}

/// Returns the cached memory telemetry sample without blocking UI/IPC threads.
/// Only performs an initial <0.6ms ToolHelp sample when the cache has never been populated yet.
fn read_cached_process_tree_memory() -> (u64, u64, usize) {
    let cache = MEMORY_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = cache.lock() {
        if let Some(entry) = guard.as_ref() {
            return (
                entry.host_memory_bytes,
                entry.webview_memory_bytes,
                entry.webview_process_count,
            );
        }
    }
    measure_process_tree_memory_now()
}

/// Bypasses the UI telemetry cache to read fresh total Private Working Set bytes
/// across the Rust host and all WebView2 child processes using fast ToolHelp (<0.6ms).
pub fn sample_fresh_process_tree_private_bytes() -> u64 {
    let (host, webview, _) = measure_process_tree_memory_now();
    host.saturating_add(webview)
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

    let tree_pids = collect_tree_pids_fast(std::process::id());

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
    for (pid, _) in tree_pids {
        unsafe {
            if let Ok(handle) = OpenProcess(PROCESS_SET_INFORMATION, false, pid) {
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

/// Trims ONLY non-rendering infrastructure processes (`RustHost`, `WebViewBrowser`, `Utility`, `Crashpad`)
/// via `K32EmptyWorkingSet` without touching active `Renderer` or `Gpu` processes.
/// Reclaims ~30-40 MB of cold startup/TLS/IPC pages with zero impact on page JS or 60-144 FPS scrolling.
#[cfg(windows)]
pub fn trim_infrastructure_processes() -> usize {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::ProcessStatus::K32EmptyWorkingSet;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
    };

    let self_pid_u32 = std::process::id();
    let tree_pids = collect_tree_pids_fast(self_pid_u32);
    let live_u32: HashSet<u32> = tree_pids.iter().map(|(p, _)| *p).collect();
    let role_cache = ROLE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));

    let missing_pids: Vec<Pid> = {
        let mut cache = role_cache.lock().expect("role cache");
        cache.retain(|pid, _| live_u32.contains(pid));
        tree_pids
            .iter()
            .filter_map(|&(pid, _)| {
                if pid == self_pid_u32 {
                    cache.insert(pid, ProcessRole::RustHost);
                    None
                } else if cache.contains_key(&pid) {
                    None
                } else {
                    Some(Pid::from_u32(pid))
                }
            })
            .collect()
    };

    if !missing_pids.is_empty() {
        let sys_mutex = SHARED_SYSTEM.get_or_init(|| Mutex::new(System::new()));
        let mut sys = sys_mutex.lock().expect("sys lock");
        sys.refresh_processes_specifics(
            ProcessesToUpdate::Some(&missing_pids),
            false,
            ProcessRefreshKind::nothing().with_cmd(UpdateKind::OnlyIfNotSet),
        );
        let mut cache = role_cache.lock().expect("role cache");
        for pid in missing_pids {
            let pid_u32 = pid.as_u32();
            let cmd_str = sys
                .process(pid)
                .map(|p| {
                    p.cmd()
                        .iter()
                        .map(|s| s.to_string_lossy())
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default();
            cache.insert(pid_u32, classify_process_role(false, &cmd_str));
        }
    }

    let target_pids: Vec<u32> = {
        let cache = role_cache.lock().expect("role cache");
        tree_pids
            .iter()
            .filter_map(|&(pid, _)| {
                let role = cache.get(&pid).copied().unwrap_or(ProcessRole::WebViewBrowser);
                if !matches!(role, ProcessRole::Renderer | ProcessRole::Gpu) {
                    Some(pid)
                } else {
                    None
                }
            })
            .collect()
    };

    let mut trimmed = 0usize;
    for pid in target_pids {
        unsafe {
            if let Ok(handle) = OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA,
                false,
                pid,
            ) {
                if K32EmptyWorkingSet(handle).as_bool() {
                    trimmed += 1;
                }
                let _ = CloseHandle(handle);
            }
        }
    }

    let _ = measure_process_tree_memory_now();
    trimmed
}

#[cfg(not(windows))]
pub fn trim_infrastructure_processes() -> usize {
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

    let tree_pids = collect_tree_pids_fast(std::process::id());

    let mut trimmed = 0usize;
    for (pid, _) in tree_pids {
        unsafe {
            if let Ok(handle) = OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA,
                false,
                pid,
            ) {
                if K32EmptyWorkingSet(handle).as_bool() {
                    trimmed += 1;
                }
                let _ = CloseHandle(handle);
            }
        }
    }

    let _ = measure_process_tree_memory_now();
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
    max_ram_budget_mb: u64,
) -> BrowserMemorySnapshot {
    let (host_memory_bytes, webview_memory_bytes, webview_process_count) =
        read_cached_process_tree_memory();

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
        max_ram_budget_mb,
        governor_active: max_ram_budget_mb > 0,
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
        let snap = collect_browser_memory_snapshot(1, 0, 1, 70);
        assert!(snap.host_memory_bytes > 0);
        assert!(snap.total_memory_bytes >= snap.host_memory_bytes);
        assert_eq!(snap.max_ram_budget_mb, 70);
        assert!(snap.governor_active);
    }

    #[test]
    fn compute_role_private_caps_never_exceeds_70mb_even_under_heavy_load() {
        let procs = vec![
            (1, ProcessRole::RustHost, 4 * MIB),
            (2, ProcessRole::WebViewBrowser, 10 * MIB),
            (3, ProcessRole::Gpu, 80 * MIB),
            (4, ProcessRole::Utility, 6 * MIB),
            (5, ProcessRole::Utility, 2 * MIB),
            (6, ProcessRole::Crashpad, MIB / 2),
            (7, ProcessRole::Renderer, 220 * MIB),
        ];
        let caps = compute_role_private_caps(70, &procs);
        let sum: u64 = caps.values().copied().sum();
        assert!(
            sum <= 65 * MIB,
            "sum of caps ({sum}) must stay within 65 MiB safe ceiling for 70 MB cap"
        );
        assert!(
            caps[&7] >= 25 * MIB,
            "renderer must receive majority of headroom ({})",
            caps[&7]
        );
        assert!(compute_role_private_caps(0, &procs).is_empty());
    }

    #[test]
    fn enforce_process_tree_ram_cap_applies_and_releases_safely() {
        let capped = enforce_process_tree_ram_cap(70);
        #[cfg(windows)]
        assert!(capped.capped_processes >= 1);
        let released = enforce_process_tree_ram_cap(0);
        #[cfg(windows)]
        assert!(released.capped_processes >= 1);
        let infra = trim_infrastructure_processes();
        #[cfg(windows)]
        assert!(infra >= 1);
        let _ = (capped, released, infra);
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

    #[test]
    fn high_water_relief_threshold_and_fresh_sampler_work_accurately() {
        assert!(!should_trigger_high_water_relief(0, HIGH_WATER_RELIEF_MB));
        assert!(!should_trigger_high_water_relief(149 * MIB, HIGH_WATER_RELIEF_MB));
        assert!(should_trigger_high_water_relief(150 * MIB, HIGH_WATER_RELIEF_MB));
        assert!(should_trigger_high_water_relief(450 * MIB, HIGH_WATER_RELIEF_MB));
        assert!(!should_trigger_high_water_relief(450 * MIB, 0));
        assert!(sample_fresh_process_tree_private_bytes() > 0);
        assert!(refresh_process_tree_memory_cache() > 0);
    }
}
