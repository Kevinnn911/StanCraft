// File: apps/beyondcraft/src-tauri/src/webview_com.rs

use crate::extensions::{build_injected_userscript_js, parse_userscript_header, url_matches_userscript};
use crate::network::{build_proxy_browser_args, NetworkSettings};
use crate::state::{BrowserState, OverlayKind};
use crate::storage::DownloadRecord;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, Runtime, Webview, WebviewBuilder};
use uuid::Uuid;

pub const CLEAN_CHROMIUM_USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/134.0.0.0 Safari/537.36";

/// Default zero-lag profile: 100% full Chrome V8 JIT (Sparkplug + Maglev + TurboFan),
/// full V8 bytecode cache, full multi-threaded hardware GPU rasterization & smooth scrolling,
/// persistent GPU shader disk cache (zero shader-compile micro-stutters), bounded GPU tile pool
/// (96 MB) & V8 old-space ceiling (384 MB), 2-renderer isolation (keeps Svelte 5 Chrome UI locked
/// at 60-144 FPS even when heavy streaming/JS pages load), Private State Tokens preserved for
/// seamless Cloudflare/anti-bot compatibility, lean media/disk caches, and stripping Edge bloat.
pub const TURBO_LITE_ADDITIONAL_ARGS: &str = r#"--enable-gpu-rasterization --enable-smooth-scrolling --force-gpu-mem-available-mb=96 --process-per-site --renderer-process-limit=2 --js-flags="--max-old-space-size=384" --v8-cache-options=code --disk-cache-size=50331648 --media-cache-size=16777216 --disable-site-isolation-trials --enable-aggressive-domstorage-flushing --gpu-program-cache-size-kb=4096 --disable-crash-reporter --disable-breakpad --disable-background-networking --disable-component-update --disable-domain-reliability --disable-sync --no-pings --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,msEdgeSidebarV2,OptimizationHints,Translate,MediaRouter,CalculateNativeWinOcclusion,Prerender2,BackForwardCache,AutofillServerCommunication,HeavyAdPrivacyMitigations,InterestFeedContentSuggestions,LensStandalone,MetricsReporting,PasswordLeakDetection,PreloadMediaEngagementData,SparseProfileCache,SubresourceWebBundles"#;

pub const ULTRA_LITE_ADDITIONAL_ARGS: &str = r#"--enable-low-end-device-mode --force-gpu-mem-available-mb=16 --num-raster-threads=1 --process-per-site --renderer-process-limit=1 --js-flags="--lite-mode --max-old-space-size=64 --max-semi-space-size=2" --v8-cache-options=none --disk-cache-size=33554432 --media-cache-size=16777216 --disable-site-isolation-trials --enable-aggressive-domstorage-flushing --disable-gpu-shader-disk-cache --gpu-program-cache-size-kb=1024 --disable-crash-reporter --disable-breakpad --disable-background-networking --disable-component-update --disable-domain-reliability --disable-sync --no-pings --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,msEdgeSidebarV2,OptimizationHints,Translate,MediaRouter,CalculateNativeWinOcclusion,Prerender2,BackForwardCache,AutofillServerCommunication,HeavyAdPrivacyMitigations,InterestFeedContentSuggestions,LensStandalone,MetricsReporting,PasswordLeakDetection,PreloadMediaEngagementData,PrivacySandboxAdsAPIsOverride,SparseProfileCache,SubresourceWebBundles"#;

pub const ECO_CPU_ADDITIONAL_ARGS: &str = r#"--enable-low-end-device-mode --force-gpu-mem-available-mb=16 --num-raster-threads=1 --process-per-site --renderer-process-limit=1 --js-flags="--lite-mode --max-old-space-size=64 --max-semi-space-size=2" --v8-cache-options=none --disk-cache-size=33554432 --media-cache-size=16777216 --disable-site-isolation-trials --enable-aggressive-domstorage-flushing --disable-accelerated-2d-canvas --disable-gpu --disable-gpu-compositing --disable-gpu-shader-disk-cache --gpu-program-cache-size-kb=1024 --disable-crash-reporter --disable-breakpad --disable-background-networking --disable-component-update --disable-domain-reliability --disable-sync --no-pings --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,msEdgeSidebarV2,OptimizationHints,Translate,MediaRouter,CalculateNativeWinOcclusion,Prerender2,BackForwardCache,AutofillServerCommunication,HeavyAdPrivacyMitigations,InterestFeedContentSuggestions,LensStandalone,MetricsReporting,PasswordLeakDetection,PreloadMediaEngagementData,PrivacySandboxAdsAPIsOverride,SparseProfileCache,SubresourceWebBundles"#;

pub const BALANCED_ADDITIONAL_ARGS: &str = r#"--enable-low-end-device-mode --force-gpu-mem-available-mb=32 --num-raster-threads=1 --process-per-site --renderer-process-limit=2 --js-flags="--optimize-for-size --max-old-space-size=192" --disk-cache-size=104857600 --media-cache-size=67108864 --enable-aggressive-domstorage-flushing --disable-gpu-shader-disk-cache --gpu-program-cache-size-kb=1024 --disable-crash-reporter --disable-breakpad --disable-background-networking --disable-component-update --disable-domain-reliability --disable-sync --no-pings --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,msEdgeSidebarV2,OptimizationHints,Translate,MediaRouter,CalculateNativeWinOcclusion,Prerender2,BackForwardCache"#;

pub const PERFORMANCE_ADDITIONAL_ARGS: &str =
    "--process-per-site --v8-cache-options=code --disable-background-networking --disable-component-update --disable-domain-reliability --disable-sync --no-pings --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,msEdgeSidebarV2";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MemoryProfile {
    #[default]
    TurboLite,
    UltraLite,
    EcoCpu,
    Balanced,
    Performance,
}

impl MemoryProfile {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TurboLite => "turbo_lite",
            Self::UltraLite => "ultra_lite",
            Self::EcoCpu => "eco_cpu",
            Self::Balanced => "balanced",
            Self::Performance => "performance",
        }
    }

    pub fn from_setting(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "turbo_lite" | "turbolite" | "turbo" => Some(Self::TurboLite),
            "ultra_lite" | "ultralite" | "eco" | "smooth_70" => Some(Self::UltraLite),
            "eco_cpu" | "ecocpu" | "cpu_only" => Some(Self::EcoCpu),
            "balanced" => Some(Self::Balanced),
            "performance" | "perf" => Some(Self::Performance),
            _ => None,
        }
    }

    pub fn default_hibernation_timeout_secs(self) -> u64 {
        match self {
            Self::TurboLite => 0,
            Self::UltraLite | Self::EcoCpu => 30,
            Self::Balanced => 60,
            Self::Performance => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewWindowPolicy {
    OpenInTab,
    AllowNativePopup,
    Block,
}

pub fn classify_new_window_uri(uri: &str) -> NewWindowPolicy {
    let trimmed = uri.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        NewWindowPolicy::OpenInTab
    } else if trimmed.is_empty() || lower == "about:blank" {
        NewWindowPolicy::AllowNativePopup
    } else {
        NewWindowPolicy::Block
    }
}

/// Decides whether a `NewWindowRequested` event should open a tab, preserve an OAuth popup,
/// or be blocked as an unsolicited script pop-under / Beyonder Shield ad popup.
pub fn decide_new_window_policy(
    uri: &str,
    is_user_initiated: bool,
    blocked_by_shield: bool,
) -> NewWindowPolicy {
    if !is_user_initiated || blocked_by_shield {
        return NewWindowPolicy::Block;
    }
    classify_new_window_uri(uri)
}

pub fn extract_url_host(raw: &str) -> Option<String> {
    url::Url::parse(raw)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebViewEnvSpec {
    pub data_directory: PathBuf,
    pub browser_extensions_enabled: bool,
    pub additional_browser_args: String,
    /// Optional explicit User-Agent override. `None` uses the authentic native WebView2
    /// Chromium User-Agent so `User-Agent`, `Sec-CH-UA` Client Hints, and TLS JA4 match 100%
    /// (preventing outdated-UA bot heuristics such as Google `/sorry/index` reCAPTCHA).
    pub user_agent: Option<String>,
    pub incognito: bool,
}

pub fn build_canonical_env_spec(profile_dir: &Path, incognito: bool) -> WebViewEnvSpec {
    build_canonical_env_spec_for_profile(profile_dir, incognito, MemoryProfile::TurboLite)
}

pub fn build_canonical_env_spec_with_eco(
    profile_dir: &Path,
    incognito: bool,
    eco_mode: bool,
) -> WebViewEnvSpec {
    let profile = if eco_mode {
        MemoryProfile::UltraLite
    } else {
        MemoryProfile::TurboLite
    };
    build_canonical_env_spec_for_profile(profile_dir, incognito, profile)
}

pub fn build_canonical_env_spec_for_profile(
    profile_dir: &Path,
    incognito: bool,
    profile: MemoryProfile,
) -> WebViewEnvSpec {
    build_canonical_env_spec_with_network(
        profile_dir,
        incognito,
        profile,
        &NetworkSettings::default(),
    )
}

pub fn build_canonical_env_spec_with_network(
    profile_dir: &Path,
    incognito: bool,
    profile: MemoryProfile,
    network: &NetworkSettings,
) -> WebViewEnvSpec {
    let base_args = match profile {
        MemoryProfile::TurboLite => TURBO_LITE_ADDITIONAL_ARGS,
        MemoryProfile::UltraLite => ULTRA_LITE_ADDITIONAL_ARGS,
        MemoryProfile::EcoCpu => ECO_CPU_ADDITIONAL_ARGS,
        MemoryProfile::Balanced => BALANCED_ADDITIONAL_ARGS,
        MemoryProfile::Performance => PERFORMANCE_ADDITIONAL_ARGS,
    };
    let proxy_args = build_proxy_browser_args(network);
    let additional_browser_args = if proxy_args.is_empty() {
        base_args.to_string()
    } else {
        format!("{base_args} {proxy_args}")
    };
    WebViewEnvSpec {
        data_directory: profile_dir.join("webview2"),
        browser_extensions_enabled: true,
        additional_browser_args,
        user_agent: None,
        incognito,
    }
}

/// Applies the canonical profile WebView2 environment options identically to every child webview
/// so Windows WebView2 never hits ERROR_INVALID_STATE (0x8007139F).
pub fn configure_webview_builder<R: Runtime>(
    builder: WebviewBuilder<R>,
    spec: &WebViewEnvSpec,
) -> WebviewBuilder<R> {
    let mut builder = builder
        .data_directory(spec.data_directory.clone())
        .incognito(spec.incognito);

    if let Some(ua) = spec.user_agent.as_deref() {
        builder = builder.user_agent(ua);
    }

    #[cfg(windows)]
    let builder = builder
        .browser_extensions_enabled(spec.browser_extensions_enabled)
        .additional_browser_args(&spec.additional_browser_args);

    builder
}

/// Maps Win32 virtual key + modifier state from `ICoreWebView2Controller::add_AcceleratorKeyPressed`
/// into a BeyondCraft shortcut action, completely eliminating injected JS key bridges on web pages.
pub fn map_accelerator_to_action(vk: u32, ctrl: bool, shift: bool, alt: bool) -> Option<String> {
    if ctrl && !alt {
        if !shift {
            match vk {
                0x54 => return Some("new_tab".to_string()),             // T
                0x57 => return Some("close_tab".to_string()),           // W
                0x4C => return Some("focus_omnibox".to_string()),       // L
                0x4B => return Some("open_command_palette".to_string()),// K
                0x4E => return Some("new_window".to_string()),          // N
                0x44 => return Some("bookmark_page".to_string()),       // D
                0x48 => return Some("open_history".to_string()),        // H
                0x4A => return Some("open_downloads".to_string()),      // J
                0x46 => return Some("open_find".to_string()),           // F
                0x52 => return Some("reload".to_string()),              // R
                0xBB | 0x6B => return Some("zoom_in".to_string()),      // = / Numpad +
                0xBD | 0x6D => return Some("zoom_out".to_string()),     // - / Numpad -
                0x30 | 0x60 => return Some("zoom_reset".to_string()),   // 0
                0x09 => return Some("next_tab".to_string()),            // Tab
                0x31..=0x39 => {
                    let digit = (vk - 0x30) as u8;
                    return Some(format!("switch_tab_{digit}"));
                }
                _ => {}
            }
        } else {
            match vk {
                0x54 => return Some("reopen_tab".to_string()),          // Ctrl+Shift+T
                0x4E => return Some("new_incognito".to_string()),       // Ctrl+Shift+N
                0x49 => return Some("devtools".to_string()),            // Ctrl+Shift+I
                0x09 => return Some("prev_tab".to_string()),            // Ctrl+Shift+Tab
                0xBB => return Some("zoom_in".to_string()),             // Ctrl+Shift+= (+)
                _ => {}
            }
        }
    }
    if alt && !ctrl && !shift {
        match vk {
            0x25 => return Some("go_back".to_string()),                 // Alt+Left
            0x27 => return Some("go_forward".to_string()),              // Alt+Right
            _ => {}
        }
    }
    if !ctrl && !alt && !shift {
        match vk {
            0x74 => return Some("reload".to_string()),                  // F5
            0x7B => return Some("devtools".to_string()),                // F12
            _ => {}
        }
    }
    None
}

/// Fast-path exemption for standard verification/authentication endpoints so Beyonder Shield
/// never accidentally blocks Cloudflare Turnstile, reCAPTCHA, hCaptcha, or Google login handshakes.
pub fn is_verification_or_auth_url(raw_url: &str) -> bool {
    let lower = raw_url.to_ascii_lowercase();
    if lower.contains("/cdn-cgi/challenge-platform/")
        || lower.contains("/cdn-cgi/turnstile/")
        || lower.contains("/recaptcha/")
    {
        return true;
    }
    let Some(host) = extract_url_host(raw_url) else {
        return false;
    };
    host == "challenges.cloudflare.com"
        || host == "recaptcha.net"
        || host.ends_with(".recaptcha.net")
        || host == "hcaptcha.com"
        || host.ends_with(".hcaptcha.com")
        || host == "accounts.google.com"
}

/// Removes WebView2's dead `window.chrome.webview` stub property on non-internal origins
/// (where `IsWebMessageEnabled(false)` is already active) so `window.chrome` matches
/// standard desktop Chromium (`["loadTimes", "csi", "app"]`) across documents and iframes.
const EXTERNAL_WEBVIEW_STUB_CLEANUP_JS: &str = r#"(function(){var h=location.hostname;if(h==="tauri.localhost"||h==="localhost")return;try{if(window.chrome&&"webview"in window.chrome){delete window.chrome.webview;}}catch(_){}})();"#;

fn is_internal_app_shell_url(url: &str) -> bool {
    url.starts_with("http://tauri.localhost")
        || url.starts_with("https://tauri.localhost")
        || url.starts_with("http://localhost:1421")
        || url.starts_with("beyondcraft://")
}

#[cfg(windows)]
fn resource_context_to_str(
    ctx: webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_WEB_RESOURCE_CONTEXT,
) -> &'static str {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    match ctx {
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT => "document",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET => "stylesheet",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => "image",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA => "media",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT => "font",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT => "script",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST => "xhr",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH => "fetch",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING => "ping",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET => "websocket",
        _ => "other",
    }
}

#[cfg(windows)]
pub fn set_webview_visible(webview: &Webview, visible: bool) {
    // Use Tauri/WRY's native show()/hide(), which atomically calls BOTH Win32
    // ShowWindow(child_hwnd, SW_SHOW / SW_HIDE) and ICoreWebView2Controller::SetIsVisible.
    // Using raw SetIsVisible(false) alone leaves inactive tab HWNDs WS_VISIBLE on top of
    // earlier tabs, stealing WM_MOUSEWHEEL and pointer hit-testing on tab switches.
    if visible {
        let _ = webview.show();
    } else {
        let _ = webview.hide();
    }
}

#[cfg(not(windows))]
pub fn set_webview_visible(_webview: &Webview, _visible: bool) {}

#[cfg(windows)]
pub fn focus_webview(webview: &Webview) {
    let _ = webview.set_focus();
}

#[cfg(not(windows))]
pub fn focus_webview(_webview: &Webview) {}

/// Ensures the WebView2 child HWND has `WS_CLIPSIBLINGS` so overlapping sibling child
/// WebView2 surfaces (such as the floating Omnibox dropdown) clip cleanly without artifacts,
/// and optionally raises the child HWND to `HWND_TOP` without activating/stealing focus.
#[cfg(windows)]
pub fn set_webview_clipsiblings(webview: &Webview, raise_to_top: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_STYLE, HWND_TOP, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOSIZE, WS_CLIPSIBLINGS,
    };

    let _ = webview.with_webview(move |platform_wv| unsafe {
        let mut hwnd = HWND::default();
        if platform_wv.controller().ParentWindow(&mut hwnd).is_ok() && !hwnd.is_invalid() {
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            let clip_flag = WS_CLIPSIBLINGS.0 as isize;
            if (style & clip_flag) == 0 {
                let _ = SetWindowLongPtrW(hwnd, GWL_STYLE, style | clip_flag);
            }
            if raise_to_top {
                let _ = SetWindowPos(
                    hwnd,
                    Some(HWND_TOP),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    });
}

#[cfg(not(windows))]
pub fn set_webview_clipsiblings(_webview: &Webview, _raise_to_top: bool) {}

/// Raises the overlay child HWND above sibling tab/top WebView2s without stealing input focus.
pub fn raise_overlay_webview(webview: &Webview) {
    set_webview_clipsiblings(webview, true);
}

/// Strips hidden WebView2 memory hogs (swipe-navigation history screenshot bitmaps, status bar,
/// and zoom/context bloat on chrome surfaces) via native COM `ICoreWebView2Settings`.
#[cfg(windows)]
pub fn apply_lean_webview_settings(webview: &Webview, is_chrome_ui: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Settings5, ICoreWebView2Settings6,
    };
    use windows::core::Interface;

    let _ = webview.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(settings) = core.Settings() {
                let _ = settings.SetIsStatusBarEnabled(false);
                if is_chrome_ui {
                    let _ = settings.SetAreDefaultContextMenusEnabled(false);
                    let _ = settings.SetIsZoomControlEnabled(false);
                    if let Ok(s5) = settings.cast::<ICoreWebView2Settings5>() {
                        let _ = s5.SetIsPinchZoomEnabled(false);
                    }
                }
                if let Ok(s6) = settings.cast::<ICoreWebView2Settings6>() {
                    // Prevents WebView2 from caching full-screen viewport bitmaps of every visited page in RAM
                    let _ = s6.SetIsSwipeNavigationEnabled(false);
                }
            }
        }
    });
}

#[cfg(not(windows))]
pub fn apply_lean_webview_settings(_webview: &Webview, _is_chrome_ui: bool) {}

#[cfg(windows)]
pub fn set_memory_usage_target_level(webview: &Webview, low: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    };
    use windows::core::Interface;

    let target = if low {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
    } else {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
    };
    let _ = webview.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(core19) = core.cast::<ICoreWebView2_19>() {
                let _ = core19.SetMemoryUsageTargetLevel(target);
            }
        }
    });
}

#[cfg(not(windows))]
pub fn set_memory_usage_target_level(_webview: &Webview, _low: bool) {}

#[cfg(windows)]
pub fn suspend_tab_webview(webview: &Webview) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, ICoreWebView2_3, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    };
    use webview2_com::TrySuspendCompletedHandler;
    use windows::core::Interface;

    let _ = webview.hide();
    let _ = webview.with_webview(|platform_wv| unsafe {
        let controller = platform_wv.controller();
        if let Ok(core) = controller.CoreWebView2() {
            if let Ok(core19) = core.cast::<ICoreWebView2_19>() {
                let _ = core19.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW);
            }
            if let Ok(core3) = core.cast::<ICoreWebView2_3>() {
                let handler = TrySuspendCompletedHandler::create(Box::new(|_res, _ok| Ok(())));
                let _ = core3.TrySuspend(&handler);
            }
        }
    });
}

#[cfg(not(windows))]
pub fn suspend_tab_webview(_webview: &Webview) {}

#[cfg(windows)]
pub fn resume_tab_webview(webview: &Webview, keep_low_memory: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, ICoreWebView2_3, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    };
    use windows::core::Interface;

    let level = if keep_low_memory {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
    } else {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
    };
    let _ = webview.with_webview(move |platform_wv| unsafe {
        let controller = platform_wv.controller();
        if let Ok(core) = controller.CoreWebView2() {
            if let Ok(core3) = core.cast::<ICoreWebView2_3>() {
                let _ = core3.Resume();
            }
            if let Ok(core19) = core.cast::<ICoreWebView2_19>() {
                let _ = core19.SetMemoryUsageTargetLevel(level);
            }
        }
    });
    let _ = webview.show();
}

#[cfg(not(windows))]
pub fn resume_tab_webview(_webview: &Webview, _keep_low_memory: bool) {}

#[cfg(windows)]
pub fn open_devtools_for_webview(webview: &Webview) {
    let _ = webview.with_webview(|platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            let _ = core.OpenDevToolsWindow();
        }
    });
}

#[cfg(not(windows))]
pub fn open_devtools_for_webview(_webview: &Webview) {}

#[cfg(windows)]
pub fn set_zoom_for_webview(webview: &Webview, zoom: f64) {
    let clamped = zoom.clamp(0.25, 4.0);
    let _ = webview.with_webview(move |platform_wv| unsafe {
        let _ = platform_wv.controller().SetZoomFactor(clamped);
    });
}

#[cfg(not(windows))]
pub fn set_zoom_for_webview(_webview: &Webview, _zoom: f64) {}

#[cfg(windows)]
pub fn set_muted_for_webview(webview: &Webview, muted: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
    use windows::core::Interface;
    let _ = webview.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(core8) = core.cast::<ICoreWebView2_8>() {
                let _ = core8.SetIsMuted(muted);
            }
        }
    });
}

#[cfg(not(windows))]
pub fn set_muted_for_webview(_webview: &Webview, _muted: bool) {}

#[cfg(windows)]
pub fn navigate_back_webview(webview: &Webview) {
    let _ = webview.with_webview(|platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            let _ = core.GoBack();
        }
    });
}

#[cfg(not(windows))]
pub fn navigate_back_webview(_webview: &Webview) {}

#[cfg(windows)]
pub fn navigate_forward_webview(webview: &Webview) {
    let _ = webview.with_webview(|platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            let _ = core.GoForward();
        }
    });
}

#[cfg(not(windows))]
pub fn navigate_forward_webview(_webview: &Webview) {}

#[cfg(windows)]
pub fn reload_webview(webview: &Webview) {
    let _ = webview.with_webview(|platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            let _ = core.Reload();
        }
    });
}

#[cfg(not(windows))]
pub fn reload_webview(_webview: &Webview) {}

#[cfg(windows)]
pub fn find_in_tab_webview(webview: &Webview, query: &str, backwards: bool) {
    let q_json = serde_json::to_string(query).unwrap_or_else(|_| "\"\"".to_string());
    let script = format!("window.find({q_json}, false, {backwards}, true, false, false, false);");
    let _ = webview.eval(&script);
}

#[cfg(not(windows))]
pub fn find_in_tab_webview(_webview: &Webview, _query: &str, _backwards: bool) {}

/// Non-blockingly captures `window.scrollY` before deep-discarding a background tab so
/// waking the tab later restores the exact reading position seamlessly.
#[cfg(windows)]
pub fn capture_tab_scroll_y(webview: &Webview, state: Arc<BrowserState>, tab_id: String) {
    use webview2_com::ExecuteScriptCompletedHandler;
    use windows::core::HSTRING;

    let _ = webview.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            let js = HSTRING::from("Math.round(window.scrollY || document.documentElement.scrollTop || 0)");
            let st = Arc::clone(&state);
            let tid = tab_id.clone();
            let cb = ExecuteScriptCompletedHandler::create(Box::new(move |_hr, res| {
                if let Ok(y) = res.trim().trim_matches('"').parse::<f64>() {
                    if y.is_finite() && y >= 0.0 {
                        if let Ok(mut tabs) = st.tabs.lock() {
                            if let Some(tab) = tabs.get_mut(&tid) {
                                tab.saved_scroll_y = y;
                            }
                        }
                    }
                }
                Ok(())
            }));
            let _ = core.ExecuteScript(&js, &cb);
        }
    });
}

#[cfg(not(windows))]
pub fn capture_tab_scroll_y(_webview: &Webview, _state: Arc<BrowserState>, _tab_id: String) {}

#[cfg(windows)]
pub fn add_profile_extension_to_webview(webview: &Webview, extension_folder: &Path) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2Profile7, ICoreWebView2_13};
    use webview2_com::ProfileAddBrowserExtensionCompletedHandler;
    use windows::core::{Interface, HSTRING};

    let folder_str = extension_folder.to_string_lossy().to_string();
    let _ = webview.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(core13) = core.cast::<ICoreWebView2_13>() {
                if let Ok(profile) = core13.Profile() {
                    if let Ok(profile7) = profile.cast::<ICoreWebView2Profile7>() {
                        let path_h = HSTRING::from(&folder_str);
                        let handler =
                            ProfileAddBrowserExtensionCompletedHandler::create(Box::new(|_, _| {
                                Ok(())
                            }));
                        let _ = profile7.AddBrowserExtension(&path_h, &handler);
                    }
                }
            }
        }
    });
}

#[cfg(not(windows))]
pub fn add_profile_extension_to_webview(_webview: &Webview, _extension_folder: &Path) {}

#[cfg(windows)]
pub fn set_profile_extension_enabled_on_webview(webview: &Webview, ext_name: &str, enabled: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2Profile7, ICoreWebView2_13};
    use webview2_com::{
        take_pwstr, BrowserExtensionEnableCompletedHandler,
        ProfileGetBrowserExtensionsCompletedHandler,
    };
    use windows::core::{Interface, PWSTR};

    let target = ext_name.to_string();
    let _ = webview.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(core13) = core.cast::<ICoreWebView2_13>() {
                if let Ok(profile) = core13.Profile() {
                    if let Ok(profile7) = profile.cast::<ICoreWebView2Profile7>() {
                        let handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(
                            move |_hr, list_opt| {
                                if let Some(list) = list_opt {
                                    let mut count = 0u32;
                                    if list.Count(&mut count).is_ok() {
                                        for i in 0..count {
                                            if let Ok(ext) = list.GetValueAtIndex(i) {
                                                let mut name_pw = PWSTR::null();
                                                let mut id_pw = PWSTR::null();
                                                let _ = ext.Name(&mut name_pw);
                                                let _ = ext.Id(&mut id_pw);
                                                let name = take_pwstr(name_pw);
                                                let id = take_pwstr(id_pw);
                                                if name == target || id == target {
                                                    let eh = BrowserExtensionEnableCompletedHandler::create(
                                                        Box::new(|_| Ok(())),
                                                    );
                                                    let _ = ext.Enable(enabled, &eh);
                                                }
                                            }
                                        }
                                    }
                                }
                                Ok(())
                            },
                        ));
                        let _ = profile7.GetBrowserExtensions(&handler);
                    }
                }
            }
        }
    });
}

#[cfg(not(windows))]
pub fn set_profile_extension_enabled_on_webview(
    _webview: &Webview,
    _ext_name: &str,
    _enabled: bool,
) {
}

#[cfg(windows)]
pub fn remove_profile_extension_from_webview(webview: &Webview, ext_name: &str) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2Profile7, ICoreWebView2_13};
    use webview2_com::{
        take_pwstr, BrowserExtensionRemoveCompletedHandler,
        ProfileGetBrowserExtensionsCompletedHandler,
    };
    use windows::core::{Interface, PWSTR};

    let target = ext_name.to_string();
    let _ = webview.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(core13) = core.cast::<ICoreWebView2_13>() {
                if let Ok(profile) = core13.Profile() {
                    if let Ok(profile7) = profile.cast::<ICoreWebView2Profile7>() {
                        let handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(
                            move |_hr, list_opt| {
                                if let Some(list) = list_opt {
                                    let mut count = 0u32;
                                    if list.Count(&mut count).is_ok() {
                                        for i in 0..count {
                                            if let Ok(ext) = list.GetValueAtIndex(i) {
                                                let mut name_pw = PWSTR::null();
                                                let mut id_pw = PWSTR::null();
                                                let _ = ext.Name(&mut name_pw);
                                                let _ = ext.Id(&mut id_pw);
                                                let name = take_pwstr(name_pw);
                                                let id = take_pwstr(id_pw);
                                                if name == target || id == target {
                                                    let rh = BrowserExtensionRemoveCompletedHandler::create(
                                                        Box::new(|_| Ok(())),
                                                    );
                                                    let _ = ext.Remove(&rh);
                                                }
                                            }
                                        }
                                    }
                                }
                                Ok(())
                            },
                        ));
                        let _ = profile7.GetBrowserExtensions(&handler);
                    }
                }
            }
        }
    });
}

#[cfg(not(windows))]
pub fn remove_profile_extension_from_webview(_webview: &Webview, _ext_name: &str) {}

fn handle_webview_shortcut(
    state: &Arc<BrowserState>,
    app: &AppHandle,
    window_id: &str,
    tab_id: &str,
    action: &str,
) {
    match action {
        "new_tab" => {
            let _ = state.open_tab(app, window_id, "beyondcraft://newtab", None, true);
        }
        "close_tab" => {
            state.close_tab(app, window_id, tab_id);
        }
        "reopen_tab" => {
            let entry = state.closed_tabs.lock().expect("closed").pop();
            if let Some(c) = entry {
                let _ = state.open_tab(app, window_id, &c.url, Some(c.workspace_id), true);
            }
        }
        "focus_omnibox" => {
            if let Ok(mut wins) = state.windows.lock() {
                if let Some(w) = wins.get_mut(window_id) {
                    w.overlay = OverlayKind::None;
                }
            }
            state.sync_window_layout(app, window_id);
            if let Some(top_wv) = app.get_webview(&format!("{window_id}-top")) {
                let _ = top_wv.set_focus();
            }
            let _ = app.emit("beyondcraft://focus-omnibox", window_id);
        }
        "open_command_palette" => {
            if let Ok(mut wins) = state.windows.lock() {
                if let Some(w) = wins.get_mut(window_id) {
                    w.overlay = if w.overlay == OverlayKind::CommandPalette {
                        OverlayKind::None
                    } else {
                        OverlayKind::CommandPalette
                    };
                }
            }
            state.sync_window_layout(app, window_id);
            state.emit_window_state(app, window_id);
        }
        "open_find" => {
            if let Ok(mut wins) = state.windows.lock() {
                if let Some(w) = wins.get_mut(window_id) {
                    w.overlay = OverlayKind::Find;
                }
            }
            state.sync_window_layout(app, window_id);
            state.emit_window_state(app, window_id);
        }
        "open_history" => {
            let _ = state.open_tab(app, window_id, "beyondcraft://history", None, true);
        }
        "open_downloads" => {
            let _ = state.open_tab(app, window_id, "beyondcraft://downloads", None, true);
        }
        "new_window" => {
            let _ = state.create_browser_window(app, vec!["beyondcraft://newtab".to_string()]);
        }
        "new_incognito" => {
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe).arg("--incognito").spawn();
            }
        }
        "reload" => {
            if let Some(wv) = app.get_webview(tab_id) {
                reload_webview(&wv);
            }
        }
        "devtools" => {
            if let Some(wv) = app.get_webview(tab_id) {
                open_devtools_for_webview(&wv);
            }
        }
        "go_back" => {
            if let Some(wv) = app.get_webview(tab_id) {
                navigate_back_webview(&wv);
            }
        }
        "go_forward" => {
            if let Some(wv) = app.get_webview(tab_id) {
                navigate_forward_webview(&wv);
            }
        }
        "zoom_in" | "zoom_out" | "zoom_reset" => {
            let next_zoom = {
                let mut tabs = state.tabs.lock().expect("tabs");
                if let Some(t) = tabs.get_mut(tab_id) {
                    t.snapshot.zoom_factor = match action {
                        "zoom_in" => (t.snapshot.zoom_factor + 0.1).min(3.0),
                        "zoom_out" => (t.snapshot.zoom_factor - 0.1).max(0.5),
                        _ => 1.0,
                    };
                    Some(t.snapshot.zoom_factor)
                } else {
                    None
                }
            };
            if let (Some(z), Some(wv)) = (next_zoom, app.get_webview(tab_id)) {
                set_zoom_for_webview(&wv, z);
                state.emit_window_state(app, window_id);
            }
        }
        "bookmark_page" => {
            let info = state
                .tabs
                .lock()
                .expect("tabs")
                .get(tab_id)
                .map(|t| {
                    (
                        t.snapshot.title.clone(),
                        t.snapshot.url.clone(),
                        t.snapshot.favicon_url.clone(),
                    )
                });
            if let Some((title, url, favicon_url)) = info {
                if !BrowserState::is_internal_url(&url) {
                    let _ = state.db.add_bookmark(
                        None,
                        &title,
                        Some(&url),
                        favicon_url.as_deref(),
                        false,
                        true,
                    );
                    let _ = app.emit("beyondcraft://bookmarks-updated", ());
                    state.emit_window_state(app, window_id);
                }
            }
        }
        "next_tab" | "prev_tab" => {
            let target = {
                let wins = state.windows.lock().expect("wins");
                wins.get(window_id).and_then(|w| {
                    if w.tab_order.is_empty() {
                        return None;
                    }
                    let cur = w
                        .active_tab_id
                        .as_ref()
                        .and_then(|id| w.tab_order.iter().position(|x| x == id))
                        .unwrap_or(0);
                    let next = if action == "next_tab" {
                        (cur + 1) % w.tab_order.len()
                    } else {
                        (cur + w.tab_order.len() - 1) % w.tab_order.len()
                    };
                    Some(w.tab_order[next].clone())
                })
            };
            if let Some(tid) = target {
                state.activate_tab(app, window_id, &tid);
            }
        }
        other if other.starts_with("switch_tab_") => {
            if let Ok(num) = other.trim_start_matches("switch_tab_").parse::<usize>() {
                let target = {
                    let wins = state.windows.lock().expect("wins");
                    wins.get(window_id).and_then(|w| {
                        if w.tab_order.is_empty() {
                            return None;
                        }
                        let idx = if num == 9 {
                            w.tab_order.len() - 1
                        } else {
                            (num - 1).min(w.tab_order.len() - 1)
                        };
                        Some(w.tab_order[idx].clone())
                    })
                };
                if let Some(tid) = target {
                    state.activate_tab(app, window_id, &tid);
                }
            }
        }
        _ => {}
    }
}

/// Attaches native Win32/COM `AcceleratorKeyPressed` shortcuts directly on a WebView2 controller
/// (for ChromeTop / Sidebar surfaces) with zero injected JavaScript.
#[cfg(windows)]
pub fn attach_chrome_accelerator_hook(
    webview: &Webview,
    state: Arc<BrowserState>,
    app: AppHandle,
    window_id: String,
) {
    use webview2_com::AcceleratorKeyPressedEventHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN, COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT,
    };

    let _ = webview.with_webview(move |platform_wv| unsafe {
        let controller = platform_wv.controller();
        let mut token = 0i64;
        let handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args_opt| {
            let Some(args) = args_opt else {
                return Ok(());
            };
            let mut kind = COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN;
            if args.KeyEventKind(&mut kind).is_err()
                || (kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                    && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN)
            {
                return Ok(());
            }
            let mut vk = 0u32;
            if args.VirtualKey(&mut vk).is_err() {
                return Ok(());
            }
            let ctrl = (GetKeyState(i32::from(VK_CONTROL.0)) as u16 & 0x8000) != 0;
            let shift = (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0;
            let alt = (GetKeyState(i32::from(VK_MENU.0)) as u16 & 0x8000) != 0;
            if let Some(action) = map_accelerator_to_action(vk, ctrl, shift, alt) {
                let _ = args.SetHandled(true);
                let tid = state
                    .windows
                    .lock()
                    .ok()
                    .and_then(|w| w.get(&window_id).and_then(|win| win.active_tab_id.clone()))
                    .unwrap_or_default();
                let st_spawn = Arc::clone(&state);
                let app_spawn = app.clone();
                let wid_spawn = window_id.clone();
                tauri::async_runtime::spawn(async move {
                    handle_webview_shortcut(&st_spawn, &app_spawn, &wid_spawn, &tid, &action);
                });
            }
            Ok(())
        }));
        let _ = controller.add_AcceleratorKeyPressed(&handler, &mut token);
    });
}

#[cfg(not(windows))]
pub fn attach_chrome_accelerator_hook(
    _webview: &Webview,
    _state: Arc<BrowserState>,
    _app: AppHandle,
    _window_id: String,
) {
}

#[cfg(windows)]
pub fn attach_tab_com_hooks(
    webview: &Webview,
    state: Arc<BrowserState>,
    app: AppHandle,
    window_id: String,
    tab_id: String,
    deferred_external_url: Option<String>,
) {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_15, ICoreWebView2_2, ICoreWebView2_4, ICoreWebView2_8,
        COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED, COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED,
        COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN, COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
    };
    use webview2_com::{
        take_pwstr, AcceleratorKeyPressedEventHandler,
        AddScriptToExecuteOnDocumentCreatedCompletedHandler, BytesReceivedChangedEventHandler,
        DocumentTitleChangedEventHandler, DownloadStartingEventHandler,
        ExecuteScriptCompletedHandler, FaviconChangedEventHandler, HistoryChangedEventHandler,
        IsDocumentPlayingAudioChangedEventHandler, IsMutedChangedEventHandler,
        NavigationCompletedEventHandler, NavigationStartingEventHandler,
        NewWindowRequestedEventHandler, SourceChangedEventHandler, StateChangedEventHandler,
        WebResourceRequestedEventHandler,
    };
    use windows::core::{Interface, BOOL, HSTRING, PCWSTR, PWSTR};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT,
    };

    let _ = webview.with_webview(move |platform_wv| unsafe {
        let controller = platform_wv.controller();
        let Ok(core) = controller.CoreWebView2() else {
            return;
        };

        let initial_url = deferred_external_url.clone().unwrap_or_else(|| {
            state
                .tabs
                .lock()
                .ok()
                .and_then(|m| m.get(&tab_id).map(|t| t.snapshot.url.clone()))
                .unwrap_or_default()
        });
        let initial_internal = is_internal_app_shell_url(&initial_url);

        // 0. Strip swipe-screenshot bitmaps & status bar; disable embedded WebMessage/HostObjects
        //    on external web pages so `window.chrome.webview` is disabled and cleaned up cleanly.
        if let Ok(settings) = core.Settings() {
            let _ = settings.SetIsStatusBarEnabled(false);
            let _ = settings.SetAreHostObjectsAllowed(false);
            let _ = settings.SetIsWebMessageEnabled(initial_internal);
            if let Ok(s6) = settings
                .cast::<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings6>()
            {
                let _ = s6.SetIsSwipeNavigationEnabled(false);
            }
        }

        // 1. Native COM AcceleratorKeyPressed -> zero injected JS on web documents & iframes!
        {
            let st = Arc::clone(&state);
            let app_c = app.clone();
            let wid = window_id.clone();
            let tid = tab_id.clone();
            let mut token = 0i64;
            let handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args_opt| {
                let Some(args) = args_opt else {
                    return Ok(());
                };
                let mut kind = COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN;
                if args.KeyEventKind(&mut kind).is_err()
                    || (kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                        && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN)
                {
                    return Ok(());
                }
                let mut vk = 0u32;
                if args.VirtualKey(&mut vk).is_err() {
                    return Ok(());
                }
                let ctrl = (GetKeyState(i32::from(VK_CONTROL.0)) as u16 & 0x8000) != 0;
                let shift = (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0;
                let alt = (GetKeyState(i32::from(VK_MENU.0)) as u16 & 0x8000) != 0;
                if let Some(action) = map_accelerator_to_action(vk, ctrl, shift, alt) {
                    let _ = args.SetHandled(true);
                    let st_spawn = Arc::clone(&st);
                    let app_spawn = app_c.clone();
                    let wid_spawn = wid.clone();
                    let tid_spawn = tid.clone();
                    tauri::async_runtime::spawn(async move {
                        handle_webview_shortcut(
                            &st_spawn,
                            &app_spawn,
                            &wid_spawn,
                            &tid_spawn,
                            &action,
                        );
                    });
                }
                Ok(())
            }));
            let _ = controller.add_AcceleratorKeyPressed(&handler, &mut token);
        }

        // Lock-free per-tab URL mirror so high-frequency WebResourceRequested callbacks
        // never contend on the global `state.tabs` mutex during heavy page loads.
        let tab_source_url: Arc<std::sync::RwLock<String>> =
            Arc::new(std::sync::RwLock::new(initial_url));

        // 2. WebResourceRequested -> Beyonder Shield Network Blocker (HTTP/HTTPS only to skip data:/blob:/about: COM IPC)
        let http_h = HSTRING::from("http://*");
        let https_h = HSTRING::from("https://*");
        let _ = core.AddWebResourceRequestedFilter(&http_h, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);
        let _ = core.AddWebResourceRequestedFilter(&https_h, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);
        let env_opt = core
            .cast::<ICoreWebView2_2>()
            .ok()
            .and_then(|c2| c2.Environment().ok());
        {
            let st = Arc::clone(&state);
            let tid = tab_id.clone();
            let src_url_mirror = Arc::clone(&tab_source_url);
            let env_clone = env_opt.clone();
            let mut token = 0i64;
            let handler = WebResourceRequestedEventHandler::create(Box::new(move |_wv, args_opt| {
                let Some(args) = args_opt else {
                    return Ok(());
                };
                if !st.shield_enabled.load(Ordering::Relaxed) {
                    return Ok(());
                }
                let Ok(req) = args.Request() else {
                    return Ok(());
                };
                let mut uri_pw = PWSTR::null();
                if req.Uri(&mut uri_pw).is_err() {
                    return Ok(());
                }
                let req_url = take_pwstr(uri_pw);
                if is_internal_app_shell_url(&req_url) || is_verification_or_auth_url(&req_url) {
                    return Ok(());
                }
                let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
                let _ = args.ResourceContext(&mut ctx);
                let res_type = resource_context_to_str(ctx);

                let source_url = src_url_mirror
                    .read()
                    .map(|g| g.clone())
                    .unwrap_or_default();

                let blocked = {
                    let allowlist = st.shield_allowlist.read().expect("allowlist");
                    let shield = st.shield.read().expect("shield");
                    shield.should_block(&req_url, &source_url, res_type, &allowlist)
                };

                if blocked {
                    if let Some(env) = &env_clone {
                        let reason = HSTRING::from("Blocked by Beyonder Shield");
                        let headers = HSTRING::from("Content-Type: text/plain");
                        if let Ok(resp) = env.CreateWebResourceResponse(None, 403, &reason, &headers)
                        {
                            let _ = args.SetResponse(&resp);
                        }
                    }
                    st.total_blocked.fetch_add(1, Ordering::Relaxed);
                    if let Ok(mut tabs) = st.tabs.lock() {
                        if let Some(t) = tabs.get_mut(&tid) {
                            t.snapshot.blocked_count += 1;
                        }
                    }
                }
                Ok(())
            }));
            let _ = core.add_WebResourceRequested(&handler, &mut token);
        }

        // 3. NavigationStarting -> toggle IsWebMessageEnabled cleanly + loading indicator + blocked_count reset
        {
            let st = Arc::clone(&state);
            let app_c = app.clone();
            let wid = window_id.clone();
            let tid = tab_id.clone();
            let src_url_mirror = Arc::clone(&tab_source_url);
            let mut token = 0i64;
            let handler = NavigationStartingEventHandler::create(Box::new(move |wv_opt, args_opt| {
                if let Some(args) = args_opt {
                    let mut uri_pw = PWSTR::null();
                    if args.Uri(&mut uri_pw).is_ok() {
                        let uri = take_pwstr(uri_pw);
                        let is_internal = is_internal_app_shell_url(&uri);
                        if let Some(wv) = &wv_opt {
                            if let Ok(settings) = wv.Settings() {
                                let _ = settings.SetIsWebMessageEnabled(is_internal);
                                let _ = settings.SetAreHostObjectsAllowed(false);
                            }
                        }
                        if !is_internal {
                            if let Ok(mut guard) = src_url_mirror.write() {
                                *guard = uri.clone();
                            }
                            if let Ok(mut tabs) = st.tabs.lock() {
                                if let Some(t) = tabs.get_mut(&tid) {
                                    let prev_host = extract_url_host(&t.snapshot.url);
                                    let next_host = extract_url_host(&uri);
                                    if prev_host != next_host {
                                        t.snapshot.blocked_count = 0;
                                    }
                                    t.snapshot.url = uri;
                                    t.snapshot.is_loading = true;
                                }
                            }
                            st.emit_window_state_debounced(&app_c, &wid);
                            if st.max_ram_budget_mb.load(Ordering::Relaxed) > 0 {
                                st.schedule_ram_governor_pass(app_c.clone(), wid.clone(), 300);
                            }
                        }
                    }
                }
                Ok(())
            }));
            let _ = core.add_NavigationStarting(&handler, &mut token);
        }

        // 4. NavigationCompleted -> async history/session + Cosmetic CSS hiding + cached Userscripts
        {
            let st = Arc::clone(&state);
            let app_c = app.clone();
            let wid = window_id.clone();
            let tid = tab_id.clone();
            let mut token = 0i64;
            let handler = NavigationCompletedEventHandler::create(Box::new(move |wv_opt, _args| {
                let mut current_url = String::new();
                let mut current_title = String::new();
                if let Some(wv) = &wv_opt {
                    let mut uri_pw = PWSTR::null();
                    if wv.Source(&mut uri_pw).is_ok() {
                        current_url = take_pwstr(uri_pw);
                    }
                    let mut title_pw = PWSTR::null();
                    if wv.DocumentTitle(&mut title_pw).is_ok() {
                        current_title = take_pwstr(title_pw);
                    }
                }

                let is_app_shell = current_url.contains("tauri.localhost")
                    || current_url.starts_with("http://localhost:1421");

                let visit_to_record = if !is_app_shell
                    && !st.is_incognito
                    && (current_url.starts_with("http://") || current_url.starts_with("https://"))
                {
                    Some((current_url.clone(), current_title.clone()))
                } else {
                    None
                };

                if !is_app_shell && !current_url.is_empty() {
                    // Inject Beyonder Shield Cosmetic CSS
                    if st.shield_enabled.load(Ordering::Relaxed) {
                        let css_opt = {
                            let allowlist = st.shield_allowlist.read().expect("allowlist");
                            let shield = st.shield.read().expect("shield");
                            shield.cosmetic_css_for_url(&current_url, &allowlist)
                        };
                        if let (Some(css), Some(wv)) = (css_opt, &wv_opt) {
                            let css_json = serde_json::to_string(&css).unwrap_or_else(|_| "\"\"".to_string());
                            let inject_js = format!(
                                "(function(){{let s=document.getElementById('__beyondcraft_shield_css');if(!s){{s=document.createElement('style');s.id='__beyondcraft_shield_css';(document.head||document.documentElement).appendChild(s);}}s.textContent={css_json};}})();"
                            );
                            let h = HSTRING::from(&inject_js);
                            let cb = ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())));
                            let _ = wv.ExecuteScript(&h, &cb);
                        }
                    }

                    // Inject matching enabled Userscripts from in-memory cache (zero SQLite when empty)
                    if let Some(wv) = &wv_opt {
                        let scripts = st.enabled_userscripts.read().expect("userscripts").clone();
                        for script in scripts {
                            let parsed = parse_userscript_header(&script.source_code);
                            if url_matches_userscript(&parsed, &current_url) {
                                let kv = st.db.get_userscript_kv(&script.id).unwrap_or_default();
                                let wrapped =
                                    build_injected_userscript_js(&script.id, &parsed, &kv);
                                let h = HSTRING::from(&wrapped);
                                let cb = ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())));
                                let _ = wv.ExecuteScript(&h, &cb);
                            }
                        }
                    }
                }

                let restore_scroll_y = if let Ok(mut tabs) = st.tabs.lock() {
                    if let Some(t) = tabs.get_mut(&tid) {
                        t.snapshot.is_loading = false;
                        if !is_app_shell && !current_url.is_empty() {
                            t.snapshot.url = current_url;
                            if !current_title.is_empty() {
                                t.snapshot.title = current_title;
                            }
                        }
                        let y = t.saved_scroll_y;
                        t.saved_scroll_y = 0.0;
                        y
                    } else {
                        0.0
                    }
                } else {
                    0.0
                };

                if !is_app_shell && restore_scroll_y > 1.0 {
                    if let Some(wv) = &wv_opt {
                        let y_int = restore_scroll_y.round() as i64;
                        let scroll_js = format!(
                            "window.requestAnimationFrame(function(){{window.scrollTo(0,{y_int});}});"
                        );
                        let h = HSTRING::from(&scroll_js);
                        let cb = ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())));
                        let _ = wv.ExecuteScript(&h, &cb);
                    }
                }

                let st_bg = Arc::clone(&st);
                tauri::async_runtime::spawn(async move {
                    if let Some((u, t)) = visit_to_record {
                        let _ = st_bg.db.record_visit(&u, &t);
                    }
                    st_bg.persist_session();
                });

                st.emit_window_state_debounced(&app_c, &wid);
                st.schedule_post_load_release(app_c.clone(), wid.clone(), 2500);
                Ok(())
            }));
            let _ = core.add_NavigationCompleted(&handler, &mut token);
        }

        // 5. SourceChanged & HistoryChanged -> back/forward state
        {
            let st = Arc::clone(&state);
            let app_c = app.clone();
            let wid = window_id.clone();
            let tid = tab_id.clone();
            let mut token = 0i64;
            let handler = HistoryChangedEventHandler::create(Box::new(move |wv_opt, _| {
                if let Some(wv) = wv_opt {
                    let mut back = BOOL(0);
                    let mut fwd = BOOL(0);
                    let _ = wv.CanGoBack(&mut back);
                    let _ = wv.CanGoForward(&mut fwd);
                    if let Ok(mut tabs) = st.tabs.lock() {
                        if let Some(t) = tabs.get_mut(&tid) {
                            t.snapshot.can_go_back = back.as_bool();
                            t.snapshot.can_go_forward = fwd.as_bool();
                        }
                    }
                    st.emit_window_state_debounced(&app_c, &wid);
                }
                Ok(())
            }));
            let _ = core.add_HistoryChanged(&handler, &mut token);
        }

        {
            let st = Arc::clone(&state);
            let app_c = app.clone();
            let wid = window_id.clone();
            let tid = tab_id.clone();
            let src_url_mirror = Arc::clone(&tab_source_url);
            let mut token = 0i64;
            let handler = SourceChangedEventHandler::create(Box::new(move |wv_opt, _| {
                if let Some(wv) = wv_opt {
                    let mut uri_pw = PWSTR::null();
                    if wv.Source(&mut uri_pw).is_ok() {
                        let uri = take_pwstr(uri_pw);
                        if !uri.contains("tauri.localhost") && !uri.starts_with("http://localhost:1421") {
                            if let Ok(mut guard) = src_url_mirror.write() {
                                *guard = uri.clone();
                            }
                            if let Ok(mut tabs) = st.tabs.lock() {
                                if let Some(t) = tabs.get_mut(&tid) {
                                    t.snapshot.url = uri;
                                }
                            }
                            st.emit_window_state_debounced(&app_c, &wid);
                        }
                    }
                }
                Ok(())
            }));
            let _ = core.add_SourceChanged(&handler, &mut token);
        }

        // 6. DocumentTitleChanged
        {
            let st = Arc::clone(&state);
            let app_c = app.clone();
            let wid = window_id.clone();
            let tid = tab_id.clone();
            let mut token = 0i64;
            let handler = DocumentTitleChangedEventHandler::create(Box::new(move |wv_opt, _| {
                if let Some(wv) = wv_opt {
                    let mut title_pw = PWSTR::null();
                    if wv.DocumentTitle(&mut title_pw).is_ok() {
                        let title = take_pwstr(title_pw);
                        if !title.is_empty() && title != "BeyondCraft" {
                            if let Ok(mut tabs) = st.tabs.lock() {
                                if let Some(t) = tabs.get_mut(&tid) {
                                    t.snapshot.title = title;
                                }
                            }
                            st.emit_window_state_debounced(&app_c, &wid);
                        }
                    }
                }
                Ok(())
            }));
            let _ = core.add_DocumentTitleChanged(&handler, &mut token);
        }

        // 7. NewWindowRequested -> block pop-unders & Shield-matched ad popups, open safe HTTP(S) in tab, preserve user-clicked OAuth popups
        {
            let st = Arc::clone(&state);
            let app_c = app.clone();
            let wid = window_id.clone();
            let tid = tab_id.clone();
            let mut token = 0i64;
            let handler = NewWindowRequestedEventHandler::create(Box::new(move |_, args_opt| {
                if let Some(args) = args_opt {
                    let mut uri_pw = PWSTR::null();
                    if args.Uri(&mut uri_pw).is_ok() {
                        let uri = take_pwstr(uri_pw);
                        let mut user_init = BOOL(1);
                        let _ = args.IsUserInitiated(&mut user_init);
                        let is_user_initiated = user_init.as_bool();

                        let blocked_by_shield = if st.shield_enabled.load(Ordering::Relaxed)
                            && (uri.starts_with("http://") || uri.starts_with("https://"))
                        {
                            let source_url = st
                                .tabs
                                .lock()
                                .ok()
                                .and_then(|m| m.get(&tid).map(|t| t.snapshot.url.clone()))
                                .unwrap_or_default();
                            let allowlist = st.shield_allowlist.read().expect("allowlist");
                            let shield = st.shield.read().expect("shield");
                            shield.should_block(&uri, &source_url, "popup", &allowlist)
                                || shield.should_block(&uri, &source_url, "document", &allowlist)
                        } else {
                            false
                        };

                        match decide_new_window_policy(&uri, is_user_initiated, blocked_by_shield) {
                            NewWindowPolicy::OpenInTab => {
                                let _ = args.SetHandled(true);
                                let st_spawn = Arc::clone(&st);
                                let app_spawn = app_c.clone();
                                let wid_spawn = wid.clone();
                                tauri::async_runtime::spawn(async move {
                                    let _ = st_spawn.open_tab(&app_spawn, &wid_spawn, &uri, None, true);
                                });
                            }
                            NewWindowPolicy::AllowNativePopup => {
                                // Leave unhandled so user-initiated OAuth window.open("") / about:blank popups keep window.opener
                            }
                            NewWindowPolicy::Block => {
                                let _ = args.SetHandled(true);
                                if !is_user_initiated || blocked_by_shield {
                                    st.total_blocked.fetch_add(1, Ordering::Relaxed);
                                    if let Ok(mut tabs) = st.tabs.lock() {
                                        if let Some(t) = tabs.get_mut(&tid) {
                                            t.snapshot.blocked_count += 1;
                                        }
                                    }
                                    st.emit_window_state_debounced(&app_c, &wid);
                                }
                            }
                        }
                    }
                }
                Ok(())
            }));
            let _ = core.add_NewWindowRequested(&handler, &mut token);
        }

        // 8. FaviconChanged (ICoreWebView2_15)
        if let Ok(core15) = core.cast::<ICoreWebView2_15>() {
            let st = Arc::clone(&state);
            let app_c = app.clone();
            let wid = window_id.clone();
            let tid = tab_id.clone();
            let mut token = 0i64;
            let handler = FaviconChangedEventHandler::create(Box::new(move |wv_opt, _| {
                if let Some(wv) = wv_opt {
                    if let Ok(w15) = wv.cast::<ICoreWebView2_15>() {
                        let mut fav_pw = PWSTR::null();
                        if w15.FaviconUri(&mut fav_pw).is_ok() {
                            let fav = take_pwstr(fav_pw);
                            if let Ok(mut tabs) = st.tabs.lock() {
                                if let Some(t) = tabs.get_mut(&tid) {
                                    t.snapshot.favicon_url = (!fav.is_empty()).then_some(fav);
                                }
                            }
                            st.emit_window_state_debounced(&app_c, &wid);
                        }
                    }
                }
                Ok(())
            }));
            let _ = core15.add_FaviconChanged(&handler, &mut token);
        }

        // 9. Audio & Muted state (ICoreWebView2_8)
        if let Ok(core8) = core.cast::<ICoreWebView2_8>() {
            {
                let st = Arc::clone(&state);
                let app_c = app.clone();
                let wid = window_id.clone();
                let tid = tab_id.clone();
                let mut token = 0i64;
                let handler =
                    IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |wv_opt, _| {
                        if let Some(wv) = wv_opt {
                            if let Ok(w8) = wv.cast::<ICoreWebView2_8>() {
                                let mut playing = BOOL(0);
                                if w8.IsDocumentPlayingAudio(&mut playing).is_ok() {
                                    if let Ok(mut tabs) = st.tabs.lock() {
                                        if let Some(t) = tabs.get_mut(&tid) {
                                            t.snapshot.is_audible = playing.as_bool();
                                        }
                                    }
                                    st.emit_window_state_debounced(&app_c, &wid);
                                }
                            }
                        }
                        Ok(())
                    }));
                let _ = core8.add_IsDocumentPlayingAudioChanged(&handler, &mut token);
            }
            {
                let st = Arc::clone(&state);
                let app_c = app.clone();
                let wid = window_id.clone();
                let tid = tab_id.clone();
                let mut token = 0i64;
                let handler = IsMutedChangedEventHandler::create(Box::new(move |wv_opt, _| {
                    if let Some(wv) = wv_opt {
                        if let Ok(w8) = wv.cast::<ICoreWebView2_8>() {
                            let mut muted = BOOL(0);
                            if w8.IsMuted(&mut muted).is_ok() {
                                if let Ok(mut tabs) = st.tabs.lock() {
                                    if let Some(t) = tabs.get_mut(&tid) {
                                        t.snapshot.is_muted = muted.as_bool();
                                    }
                                }
                                st.emit_window_state_debounced(&app_c, &wid);
                            }
                        }
                    }
                    Ok(())
                }));
                let _ = core8.add_IsMutedChanged(&handler, &mut token);
            }
        }

        // 10. DownloadStarting (ICoreWebView2_4) with 500ms throttled async SQLite + live event emission
        if let Ok(core4) = core.cast::<ICoreWebView2_4>() {
            let st = Arc::clone(&state);
            let app_c = app.clone();
            let wid = window_id.clone();
            let mut token = 0i64;
            let handler = DownloadStartingEventHandler::create(Box::new(move |_, args_opt| {
                if let Some(args) = args_opt {
                    let _ = args.SetHandled(true);
                    if let Ok(op) = args.DownloadOperation() {
                        let mut uri_pw = PWSTR::null();
                        let _ = op.Uri(&mut uri_pw);
                        let url = take_pwstr(uri_pw);

                        let mut path_pw = PWSTR::null();
                        let _ = args.ResultFilePath(&mut path_pw);
                        let save_path = take_pwstr(path_pw);
                        let filename = Path::new(&save_path)
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("download")
                            .to_string();

                        let mut total = 0i64;
                        let _ = op.TotalBytesToReceive(&mut total);

                        let dl_id = Uuid::new_v4().to_string();
                        let created = Utc::now().to_rfc3339();
                        let record = DownloadRecord {
                            id: dl_id.clone(),
                            filename: filename.clone(),
                            url: url.clone(),
                            save_path: save_path.clone(),
                            total_bytes: total,
                            received_bytes: 0,
                            state: "in_progress".to_string(),
                            created_at: created.clone(),
                        };
                        let st_init = Arc::clone(&st);
                        let rec_init = record.clone();
                        let app_init = app_c.clone();
                        tauri::async_runtime::spawn(async move {
                            let _ = st_init.db.upsert_download(&rec_init);
                            let _ = app_init.emit("beyondcraft://downloads-updated", &rec_init);
                        });
                        st.emit_window_state_debounced(&app_c, &wid);

                        let st_b = Arc::clone(&st);
                        let app_b = app_c.clone();
                        let rec_b = record.clone();
                        let last_progress_emit = Arc::new(Mutex::new(
                            Instant::now()
                                .checked_sub(Duration::from_secs(1))
                                .unwrap_or_else(Instant::now),
                        ));
                        let mut b_tok = 0i64;
                        let b_handler =
                            BytesReceivedChangedEventHandler::create(Box::new(move |op_opt, _| {
                                if let Some(d_op) = op_opt {
                                    let should_flush = {
                                        let mut last =
                                            last_progress_emit.lock().expect("dl throttle");
                                        if last.elapsed() >= Duration::from_millis(500) {
                                            *last = Instant::now();
                                            true
                                        } else {
                                            false
                                        }
                                    };
                                    if should_flush {
                                        let mut rec = rec_b.clone();
                                        let mut got = 0i64;
                                        let _ = d_op.BytesReceived(&mut got);
                                        rec.received_bytes = got;
                                        let st_bg = Arc::clone(&st_b);
                                        let app_bg = app_b.clone();
                                        tauri::async_runtime::spawn(async move {
                                            let _ = st_bg.db.upsert_download(&rec);
                                            let _ = app_bg
                                                .emit("beyondcraft://downloads-updated", &rec);
                                        });
                                    }
                                }
                                Ok(())
                            }));
                        let _ = op.add_BytesReceivedChanged(&b_handler, &mut b_tok);

                        let st_s = Arc::clone(&st);
                        let app_s = app_c.clone();
                        let wid_s = wid.clone();
                        let mut s_tok = 0i64;
                        let s_handler = StateChangedEventHandler::create(Box::new(move |op_opt, _| {
                            if let Some(d_op) = op_opt {
                                let mut state_val = COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED;
                                if d_op.State(&mut state_val).is_ok() {
                                    let mut rec = record.clone();
                                    let mut got = 0i64;
                                    let _ = d_op.BytesReceived(&mut got);
                                    rec.received_bytes = got;
                                    rec.state = if state_val == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
                                        "completed".to_string()
                                    } else if state_val == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED {
                                        "interrupted".to_string()
                                    } else {
                                        "in_progress".to_string()
                                    };
                                    let st_bg = Arc::clone(&st_s);
                                    let app_bg = app_s.clone();
                                    let wid_bg = wid_s.clone();
                                    tauri::async_runtime::spawn(async move {
                                        let _ = st_bg.db.upsert_download(&rec);
                                        let _ = app_bg
                                            .emit("beyondcraft://downloads-updated", &rec);
                                        st_bg.emit_window_state_debounced(&app_bg, &wid_bg);
                                    });
                                }
                            }
                            Ok(())
                        }));
                        let _ = op.add_StateChanged(&s_handler, &mut s_tok);
                    }
                }
                Ok(())
            }));
            let _ = core4.add_DownloadStarting(&handler, &mut token);
        }

        // 11. Register 1-line stub cleanup on external origins (deletes disabled `window.chrome.webview`
        //     stub before page/iframe scripts run) and trigger deferred first external navigation cleanly
        //     ONLY after all COM hooks (Beyonder Shield + accelerators + stub cleanup) are armed!
        let cleanup_h = HSTRING::from(EXTERNAL_WEBVIEW_STUB_CLEANUP_JS);
        let core_nav = core.clone();
        let nav_after = deferred_external_url;
        let cleanup_cb =
            AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |_, _| {
                if let Some(target_url) = &nav_after {
                    let target_h = HSTRING::from(target_url);
                    let _ = core_nav.Navigate(&target_h);
                }
                Ok(())
            }));
        let _ = core.AddScriptToExecuteOnDocumentCreated(&cleanup_h, &cleanup_cb);

        let _ = PCWSTR::null();
    });
}

#[cfg(not(windows))]
pub fn attach_tab_com_hooks(
    _webview: &Webview,
    _state: Arc<BrowserState>,
    _app: AppHandle,
    _window_id: String,
    _tab_id: String,
    _deferred_external_url: Option<String>,
) {
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn env_spec_produces_identical_args_and_data_dir_across_all_window_webviews() {
        let profile_dir = PathBuf::from("C:\\CraftbyAlbert\\.stancraft\\profiles\\default");
        let top_spec = build_canonical_env_spec(&profile_dir, false);
        let tab_spec = build_canonical_env_spec(&profile_dir, false);
        let win2_spec = build_canonical_env_spec(&profile_dir, false);

        assert_eq!(top_spec, tab_spec);
        assert_eq!(tab_spec, win2_spec);
        assert!(top_spec.browser_extensions_enabled);
        assert_eq!(top_spec.data_directory, profile_dir.join("webview2"));
        // Native WebView2 User-Agent matches Sec-CH-UA and TLS JA4 (avoids Google /sorry bot mismatch)
        assert!(top_spec.user_agent.is_none());
        // Default TurboLite profile: 100% Chrome V8 JIT + GPU rasterization & shader cache,
        // 2-renderer UI isolation, bounded GPU/V8 bloat, zero throttling
        assert!(top_spec.additional_browser_args.contains("--enable-gpu-rasterization"));
        assert!(top_spec.additional_browser_args.contains("--enable-smooth-scrolling"));
        assert!(top_spec.additional_browser_args.contains("--force-gpu-mem-available-mb=96"));
        assert!(top_spec.additional_browser_args.contains("--process-per-site"));
        assert!(top_spec.additional_browser_args.contains("--renderer-process-limit=2"));
        assert!(top_spec
            .additional_browser_args
            .contains(r#"--js-flags="--max-old-space-size=384""#));
        assert!(top_spec.additional_browser_args.contains("--v8-cache-options=code"));
        assert!(top_spec.additional_browser_args.contains("--media-cache-size=16777216"));
        assert!(top_spec.additional_browser_args.contains("BackForwardCache"));
        assert!(!top_spec.additional_browser_args.contains("PrivacySandboxAdsAPIsOverride"));
        assert!(!top_spec.additional_browser_args.contains("--disable-gpu-shader-disk-cache"));
        assert!(!top_spec.additional_browser_args.contains("--lite-mode"));
        assert!(!top_spec.additional_browser_args.contains("--disable-gpu "));
        assert!(!top_spec.additional_browser_args.contains("--enable-low-end-device-mode"));
        assert!(!top_spec.additional_browser_args.contains("--num-raster-threads=1"));
        assert!(!top_spec.additional_browser_args.contains("--enable-zero-copy"));

        let manual_proxy = NetworkSettings {
            proxy_mode: crate::network::ProxyMode::Manual,
            proxy_server: "socks5://127.0.0.1:1080".to_string(),
            ..Default::default()
        };
        let proxied = build_canonical_env_spec_with_network(
            &profile_dir,
            false,
            MemoryProfile::TurboLite,
            &manual_proxy,
        );
        assert!(proxied
            .additional_browser_args
            .contains(r#"--proxy-server="socks5://127.0.0.1:1080""#));

        let ultra = build_canonical_env_spec_for_profile(&profile_dir, false, MemoryProfile::UltraLite);
        assert!(ultra.additional_browser_args.contains("--force-gpu-mem-available-mb=16"));
        assert!(ultra
            .additional_browser_args
            .contains(r#"--js-flags="--lite-mode --max-old-space-size=64 --max-semi-space-size=2""#));

        let eco_cpu = build_canonical_env_spec_for_profile(&profile_dir, false, MemoryProfile::EcoCpu);
        assert!(eco_cpu.additional_browser_args.contains("--disable-gpu"));

        let balanced = build_canonical_env_spec_for_profile(&profile_dir, false, MemoryProfile::Balanced);
        assert!(balanced
            .additional_browser_args
            .contains(r#"--js-flags="--optimize-for-size --max-old-space-size=192""#));
        assert!(balanced.additional_browser_args.contains("--force-gpu-mem-available-mb=32"));

        let perf = build_canonical_env_spec_for_profile(&profile_dir, false, MemoryProfile::Performance);
        assert!(perf.additional_browser_args.contains("--v8-cache-options=code"));
        assert!(!perf.additional_browser_args.contains("--enable-low-end-device-mode"));
    }

    #[test]
    fn new_window_policy_preserves_oauth_blank_popups_and_routes_http_to_tabs() {
        assert_eq!(
            classify_new_window_uri("https://github.com/login"),
            NewWindowPolicy::OpenInTab
        );
        assert_eq!(
            classify_new_window_uri("http://localhost:3000"),
            NewWindowPolicy::OpenInTab
        );
        assert_eq!(classify_new_window_uri(""), NewWindowPolicy::AllowNativePopup);
        assert_eq!(
            classify_new_window_uri("about:blank"),
            NewWindowPolicy::AllowNativePopup
        );
        assert_eq!(
            classify_new_window_uri("javascript:alert(1)"),
            NewWindowPolicy::Block
        );
        assert_eq!(
            extract_url_host("https://GitHub.com/foo/bar"),
            Some("github.com".to_string())
        );

        // Unsolicited scripted pop-unders are always blocked (even HTTPS or about:blank)
        assert_eq!(
            decide_new_window_policy("https://spam-popunder.example/", false, false),
            NewWindowPolicy::Block
        );
        assert_eq!(
            decide_new_window_policy("about:blank", false, false),
            NewWindowPolicy::Block
        );
        // Click-hijacked pop-unders flagged by Beyonder Shield are blocked even when user-initiated
        assert_eq!(
            decide_new_window_policy("https://popads.net/redirect", true, true),
            NewWindowPolicy::Block
        );
        // Legitimate user-clicked links and OAuth popups remain intact
        assert_eq!(
            decide_new_window_policy("https://github.com/login", true, false),
            NewWindowPolicy::OpenInTab
        );
        assert_eq!(
            decide_new_window_policy("about:blank", true, false),
            NewWindowPolicy::AllowNativePopup
        );
    }

    #[test]
    fn native_accelerators_and_verification_url_exemptions_work_accurately() {
        assert_eq!(map_accelerator_to_action(0x54, true, false, false).as_deref(), Some("new_tab"));
        assert_eq!(map_accelerator_to_action(0x54, true, true, false).as_deref(), Some("reopen_tab"));
        assert_eq!(map_accelerator_to_action(0x4C, true, false, false).as_deref(), Some("focus_omnibox"));
        assert_eq!(map_accelerator_to_action(0x4B, true, false, false).as_deref(), Some("open_command_palette"));
        assert_eq!(map_accelerator_to_action(0x33, true, false, false).as_deref(), Some("switch_tab_3"));
        assert_eq!(map_accelerator_to_action(0x74, false, false, false).as_deref(), Some("reload"));
        assert_eq!(map_accelerator_to_action(0x7B, false, false, false).as_deref(), Some("devtools"));
        assert_eq!(map_accelerator_to_action(0x25, false, false, true).as_deref(), Some("go_back"));
        assert_eq!(map_accelerator_to_action(0x43, true, false, false), None); // Ctrl+C stays native copy

        assert!(is_verification_or_auth_url("https://challenges.cloudflare.com/turnstile/v0/api.js"));
        assert!(is_verification_or_auth_url("https://example.com/cdn-cgi/challenge-platform/h/b/orchestrate/chl_page/v1"));
        assert!(is_verification_or_auth_url("https://www.google.com/recaptcha/api2/anchor"));
        assert!(is_verification_or_auth_url("https://www.recaptcha.net/recaptcha/api.js"));
        assert!(is_verification_or_auth_url("https://accounts.google.com/ServiceLogin"));
        assert!(!is_verification_or_auth_url("https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js"));
        assert!(!is_verification_or_auth_url("https://popads.net/pop.js"));
    }
}
