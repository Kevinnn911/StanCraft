// File: apps/beyondcraft/src-tauri/src/network.rs

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use stancraft_core::error::{CoreError, CoreResult};
use std::fs;
use std::path::{Path, PathBuf};
use url::Url;

pub const DOH_CLOUDFLARE_TEMPLATE: &str = "https://cloudflare-dns.com/dns-query";
pub const DOH_QUAD9_TEMPLATE: &str = "https://dns.quad9.net/dns-query";
pub const DOH_GOOGLE_TEMPLATE: &str = "https://dns.google/dns-query";
pub const DEFAULT_PROXY_BYPASS_LIST: &str = "localhost;127.0.0.1;::1;*.local;tauri.localhost";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SecureDnsMode {
    #[default]
    Secure,
    Automatic,
    Off,
}

impl SecureDnsMode {
    pub fn as_chromium_mode(self) -> &'static str {
        match self {
            Self::Secure => "secure",
            Self::Automatic => "automatic",
            Self::Off => "off",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ProxyMode {
    #[default]
    System,
    Manual,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkSettings {
    pub doh_mode: SecureDnsMode,
    /// Preset identifier: "cloudflare", "quad9", "google", or "custom".
    pub doh_provider: String,
    pub doh_custom_url: String,
    pub proxy_mode: ProxyMode,
    pub proxy_server: String,
    pub proxy_bypass_list: String,
}

impl Default for NetworkSettings {
    fn default() -> Self {
        Self {
            doh_mode: SecureDnsMode::Secure,
            doh_provider: "cloudflare".to_string(),
            doh_custom_url: String::new(),
            proxy_mode: ProxyMode::System,
            proxy_server: String::new(),
            proxy_bypass_list: DEFAULT_PROXY_BYPASS_LIST.to_string(),
        }
    }
}

impl NetworkSettings {
    pub fn resolved_doh_template(&self) -> Option<String> {
        if self.doh_mode != SecureDnsMode::Secure {
            return None;
        }
        match self.doh_provider.trim().to_ascii_lowercase().as_str() {
            "cloudflare" => Some(DOH_CLOUDFLARE_TEMPLATE.to_string()),
            "quad9" => Some(DOH_QUAD9_TEMPLATE.to_string()),
            "google" => Some(DOH_GOOGLE_TEMPLATE.to_string()),
            "custom" => {
                let trimmed = self.doh_custom_url.trim();
                if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed.to_string())
                }
            }
            _ => Some(DOH_CLOUDFLARE_TEMPLATE.to_string()),
        }
    }
}

fn contains_forbidden_arg_chars(raw: &str) -> bool {
    raw.chars().any(|c| {
        c.is_control() || c.is_whitespace() || matches!(c, '"' | '\'' | '`' | '|' | '&' | '<' | '>')
    })
}

/// Validates a custom DNS-over-HTTPS URI template (HTTPS only, valid host, zero control/shell chars).
pub fn validate_doh_template(raw: &str) -> CoreResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 256 {
        return Err(CoreError::InvalidInput(
            "Secure DNS URL must be 1..=256 characters".to_string(),
        ));
    }
    if contains_forbidden_arg_chars(trimmed) {
        return Err(CoreError::InvalidInput(
            "Secure DNS URL contains disallowed whitespace or control characters".to_string(),
        ));
    }
    // Strip optional RFC 6570 `{?dns}` suffix solely for URL structural validation
    let probe = trimmed.replace("{?dns}", "");
    let parsed = Url::parse(&probe)
        .map_err(|e| CoreError::InvalidInput(format!("Invalid Secure DNS URL: {e}")))?;
    if parsed.scheme() != "https" {
        return Err(CoreError::InvalidInput(
            "Secure DNS provider URL must use https://".to_string(),
        ));
    }
    if parsed.host_str().unwrap_or("").is_empty() {
        return Err(CoreError::InvalidInput(
            "Secure DNS provider URL must include a valid hostname".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

/// Validates a Chromium `--proxy-server` URI (`socks5://`, `socks5h://`, `http://`, `https://`),
/// strictly rejecting whitespace, quotes, semicolons, and leading `--` flag smuggling.
pub fn validate_proxy_server(raw: &str) -> CoreResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 256 {
        return Err(CoreError::InvalidInput(
            "Proxy server address is required in Manual Proxy mode".to_string(),
        ));
    }
    if trimmed.starts_with('-') || trimmed.contains(';') || contains_forbidden_arg_chars(trimmed) {
        return Err(CoreError::InvalidInput(
            "Proxy server contains disallowed characters (use socks5://host:port or https://host:port)"
                .to_string(),
        ));
    }
    let parsed = Url::parse(trimmed).map_err(|e| {
        CoreError::InvalidInput(format!(
            "Invalid proxy server URI (expected socks5://host:port, https://host:port, or http://host:port): {e}"
        ))
    })?;
    let scheme = parsed.scheme().to_ascii_lowercase();
    if !matches!(scheme.as_str(), "socks5" | "socks5h" | "http" | "https") {
        return Err(CoreError::InvalidInput(format!(
            "Unsupported proxy scheme '{scheme}': allowed schemes are socks5, socks5h, http, https"
        )));
    }
    if parsed.host_str().unwrap_or("").is_empty() {
        return Err(CoreError::InvalidInput(
            "Proxy server must specify a valid hostname or IP address".to_string(),
        ));
    }
    if parsed.port().is_none() {
        return Err(CoreError::InvalidInput(
            "Proxy server must include an explicit port (for example socks5://127.0.0.1:1080)"
                .to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

/// Sanitizes Chromium `--proxy-bypass-list` entries (semicolon-separated host/CIDR tokens)
/// while always ensuring `localhost;127.0.0.1;::1;tauri.localhost` remain bypassed.
pub fn validate_bypass_list(raw: &str) -> CoreResult<String> {
    let trimmed = raw.trim();
    if trimmed.len() > 512 {
        return Err(CoreError::InvalidInput(
            "Proxy bypass list is too long (max 512 characters)".to_string(),
        ));
    }
    let mut entries: Vec<String> = Vec::new();
    for part in trimmed.split([';', ',']) {
        let token = part.trim();
        if token.is_empty() {
            continue;
        }
        if token.starts_with('-')
            || !token.chars().all(|c| {
                c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '*' | '/' | '[' | ']')
            })
        {
            return Err(CoreError::InvalidInput(format!(
                "Invalid proxy bypass entry: '{token}'"
            )));
        }
        if !entries.iter().any(|e| e.eq_ignore_ascii_case(token)) {
            entries.push(token.to_string());
        }
    }
    for required in ["localhost", "127.0.0.1", "::1", "tauri.localhost"] {
        if !entries.iter().any(|e| e.eq_ignore_ascii_case(required)) {
            entries.push(required.to_string());
        }
    }
    Ok(entries.join(";"))
}

/// Validates and normalizes `NetworkSettings` before persisting to SQLite or passing to WebView2.
pub fn validate_network_settings(raw: &NetworkSettings) -> CoreResult<NetworkSettings> {
    let provider = match raw.doh_provider.trim().to_ascii_lowercase().as_str() {
        "cloudflare" => "cloudflare".to_string(),
        "quad9" => "quad9".to_string(),
        "google" => "google".to_string(),
        "custom" => "custom".to_string(),
        other => {
            return Err(CoreError::InvalidInput(format!(
                "Unsupported Secure DNS provider: '{other}'"
            )));
        }
    };

    let doh_custom_url = if (raw.doh_mode == SecureDnsMode::Secure && provider == "custom")
        || !raw.doh_custom_url.trim().is_empty()
    {
        validate_doh_template(&raw.doh_custom_url)?
    } else {
        String::new()
    };

    let proxy_server = match raw.proxy_mode {
        ProxyMode::Manual => validate_proxy_server(&raw.proxy_server)?,
        ProxyMode::System => {
            let trimmed = raw.proxy_server.trim();
            if trimmed.is_empty() {
                String::new()
            } else {
                validate_proxy_server(trimmed)?
            }
        }
    };

    let bypass_source = if raw.proxy_bypass_list.trim().is_empty() {
        DEFAULT_PROXY_BYPASS_LIST
    } else {
        raw.proxy_bypass_list.as_str()
    };
    let proxy_bypass_list = validate_bypass_list(bypass_source)?;

    Ok(NetworkSettings {
        doh_mode: raw.doh_mode,
        doh_provider: provider,
        doh_custom_url,
        proxy_mode: raw.proxy_mode,
        proxy_server,
        proxy_bypass_list,
    })
}

/// Builds validated Chromium command-line proxy switches for `additional_browser_args`.
/// Returns an empty string when `ProxyMode::System` is active.
pub fn build_proxy_browser_args(cfg: &NetworkSettings) -> String {
    if cfg.proxy_mode != ProxyMode::Manual {
        return String::new();
    }
    let Ok(server) = validate_proxy_server(&cfg.proxy_server) else {
        return String::new();
    };
    let bypass = validate_bypass_list(&cfg.proxy_bypass_list)
        .unwrap_or_else(|_| DEFAULT_PROXY_BYPASS_LIST.to_string());
    format!(r#"--proxy-server="{server}" --proxy-bypass-list="{bypass}""#)
}

pub fn local_state_path_for_webview2(webview2_dir: &Path) -> PathBuf {
    webview2_dir.join("EBWebView").join("Local State")
}

/// Synchronizes Chromium's standard `dns_over_https` dictionary inside `webview2\EBWebView\Local State`
/// atomically (`tmp` + `rename`) while preserving all existing Chromium keys untouched.
pub fn sync_webview2_local_state_doh(webview2_dir: &Path, cfg: &NetworkSettings) -> CoreResult<()> {
    let local_state = local_state_path_for_webview2(webview2_dir);
    if let Some(parent) = local_state.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut root_obj: Map<String, Value> = if local_state.exists() {
        fs::read_to_string(&local_state)
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .and_then(|val| val.as_object().cloned())
            .unwrap_or_default()
    } else {
        Map::new()
    };

    let mut doh_obj = Map::new();
    let templates = cfg.resolved_doh_template().unwrap_or_default();
    let mode_str = if cfg.doh_mode == SecureDnsMode::Secure && templates.is_empty() {
        SecureDnsMode::Automatic.as_chromium_mode()
    } else {
        cfg.doh_mode.as_chromium_mode()
    };
    doh_obj.insert("mode".to_string(), Value::String(mode_str.to_string()));
    doh_obj.insert("templates".to_string(), Value::String(templates));
    root_obj.insert("dns_over_https".to_string(), Value::Object(doh_obj));

    let serialized = serde_json::to_string(&Value::Object(root_obj))
        .map_err(|e| CoreError::InvalidInput(format!("Failed to serialize Local State: {e}")))?;

    let tmp = local_state.with_extension("tmp");
    fs::write(&tmp, serialized)?;
    if local_state.exists() {
        let _ = fs::remove_file(&local_state);
    }
    fs::rename(&tmp, &local_state)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn default_network_settings_uses_cloudflare_secure_dns_and_system_proxy() {
        let cfg = NetworkSettings::default();
        assert_eq!(cfg.doh_mode, SecureDnsMode::Secure);
        assert_eq!(cfg.doh_provider, "cloudflare");
        assert_eq!(
            cfg.resolved_doh_template().as_deref(),
            Some(DOH_CLOUDFLARE_TEMPLATE)
        );
        assert_eq!(cfg.proxy_mode, ProxyMode::System);
        assert!(build_proxy_browser_args(&cfg).is_empty());
    }

    #[test]
    fn proxy_validation_accepts_valid_socks5_https_and_blocks_flag_injection() {
        assert_eq!(
            validate_proxy_server("socks5://127.0.0.1:1080").expect("socks5"),
            "socks5://127.0.0.1:1080"
        );
        assert_eq!(
            validate_proxy_server("https://sg-proxy.example.com:8443").expect("https"),
            "https://sg-proxy.example.com:8443"
        );
        assert!(validate_proxy_server("socks5://127.0.0.1:1080 --disable-web-security").is_err());
        assert!(validate_proxy_server("--disable-sandbox").is_err());
        assert!(validate_proxy_server("ftp://127.0.0.1:21").is_err());
        assert!(validate_proxy_server("socks5://127.0.0.1").is_err());

        let cfg = NetworkSettings {
            proxy_mode: ProxyMode::Manual,
            proxy_server: "socks5://10.0.0.5:1080".to_string(),
            proxy_bypass_list: "intranet.local".to_string(),
            ..Default::default()
        };
        let validated = validate_network_settings(&cfg).expect("valid");
        assert!(validated.proxy_bypass_list.contains("tauri.localhost"));
        let args = build_proxy_browser_args(&validated);
        assert!(args.contains(r#"--proxy-server="socks5://10.0.0.5:1080""#));
        assert!(args.contains("tauri.localhost"));
    }

    #[test]
    fn doh_template_validation_requires_https_and_rejects_control_chars() {
        assert!(validate_doh_template("https://dns.quad9.net/dns-query").is_ok());
        assert!(validate_doh_template("https://dns.example.com/dns-query{?dns}").is_ok());
        assert!(validate_doh_template("http://insecure.example/dns-query").is_err());
        assert!(validate_doh_template("https://bad host/dns-query").is_err());
    }

    #[test]
    fn sync_local_state_preserves_existing_keys_and_writes_dns_over_https() {
        let tmp = TempDir::new().expect("tmp");
        let wv_dir = tmp.path().join("webview2");
        let ls_path = local_state_path_for_webview2(&wv_dir);
        fs::create_dir_all(ls_path.parent().expect("parent")).expect("mkdir");
        fs::write(&ls_path, r#"{"browser":{"enabled_labs_experiments":["test"]}}"#).expect("seed");

        let cfg = NetworkSettings::default();
        sync_webview2_local_state_doh(&wv_dir, &cfg).expect("sync");

        let parsed: Value =
            serde_json::from_str(&fs::read_to_string(&ls_path).expect("read")).expect("json");
        assert_eq!(parsed["dns_over_https"]["mode"], "secure");
        assert_eq!(
            parsed["dns_over_https"]["templates"],
            DOH_CLOUDFLARE_TEMPLATE
        );
        assert_eq!(
            parsed["browser"]["enabled_labs_experiments"][0],
            "test"
        );
    }
}
