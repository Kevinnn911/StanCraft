// File: apps/beyondcraft/src-tauri/src/omnibox.rs

use serde::{Deserialize, Serialize};
use stancraft_core::error::{CoreError, CoreResult};
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OmniboxAction {
    Navigate { url: String },
    Search { engine: String, query: String, url: String },
    InternalPage { page: String, url: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OmniboxSuggestion {
    pub kind: String,
    pub label: String,
    pub url: String,
    pub detail: String,
}

fn encode_query(q: &str) -> String {
    url::form_urlencoded::byte_serialize(q.as_bytes()).collect()
}

pub fn search_engine_display_name(engine: &str) -> &'static str {
    match engine.trim().to_ascii_lowercase().as_str() {
        "duckduckgo" | "ddg" => "DuckDuckGo",
        "bing" => "Bing",
        "brave" => "Brave Search",
        "youtube" | "yt" => "YouTube",
        "github" | "gh" => "GitHub",
        "wikipedia" | "w" => "Wikipedia",
        _ => "Google",
    }
}

pub fn internal_page_title(page: &str) -> String {
    match page.trim().trim_matches('/').to_ascii_lowercase().as_str() {
        "" | "newtab" => "New Tab".to_string(),
        "settings" => "Settings".to_string(),
        "extensions" => "Extensions".to_string(),
        "history" => "History".to_string(),
        "bookmarks" => "Bookmarks".to_string(),
        "downloads" => "Downloads".to_string(),
        "performance" => "Task Manager".to_string(),
        other => format!("BeyondCraft · {other}"),
    }
}

pub fn build_suggest_endpoint(engine: &str, query: &str) -> String {
    let encoded = encode_query(query);
    match engine.trim().to_ascii_lowercase().as_str() {
        "duckduckgo" | "ddg" => format!("https://duckduckgo.com/ac/?q={encoded}&type=list"),
        "bing" => format!("https://api.bing.com/osjson.aspx?query={encoded}"),
        "brave" => format!("https://search.brave.com/api/suggest?q={encoded}"),
        _ => format!("https://suggestqueries.google.com/complete/search?client=chrome&q={encoded}"),
    }
}

pub fn build_search_url(engine: &str, query: &str) -> (String, String) {
    let encoded = encode_query(query);
    match engine.to_ascii_lowercase().as_str() {
        "youtube" | "yt" => (
            "youtube".to_string(),
            format!("https://www.youtube.com/results?search_query={encoded}"),
        ),
        "github" | "gh" => (
            "github".to_string(),
            format!("https://github.com/search?q={encoded}"),
        ),
        "wikipedia" | "w" => (
            "wikipedia".to_string(),
            format!("https://en.wikipedia.org/w/index.php?search={encoded}"),
        ),
        "duckduckgo" | "ddg" => (
            "duckduckgo".to_string(),
            format!("https://duckduckgo.com/?q={encoded}"),
        ),
        "bing" => (
            "bing".to_string(),
            format!("https://www.bing.com/search?q={encoded}"),
        ),
        "brave" => (
            "brave".to_string(),
            format!("https://search.brave.com/search?q={encoded}"),
        ),
        _ => (
            "google".to_string(),
            format!("https://www.google.com/search?q={encoded}"),
        ),
    }
}

fn extract_bare_host(input: &str) -> &str {
    let host_part = input.split('/').next().unwrap_or(input);
    if host_part.starts_with('[') {
        host_part
            .split(']')
            .next()
            .map(|s| s.trim_start_matches('['))
            .unwrap_or(host_part)
    } else {
        host_part.split(':').next().unwrap_or(host_part)
    }
}

fn looks_like_host_or_url(input: &str) -> bool {
    if input.contains(char::is_whitespace) {
        return false;
    }
    let host_only = extract_bare_host(input);
    if host_only.eq_ignore_ascii_case("localhost") || host_only == "::1" {
        return true;
    }
    if host_only.parse::<std::net::Ipv4Addr>().is_ok() {
        return true;
    }
    if host_only.contains('.') {
        let parts: Vec<&str> = host_only.split('.').collect();
        if parts.len() >= 2
            && parts.iter().all(|p| {
                !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            })
        {
            let tld = parts.last().copied().unwrap_or("");
            return tld.len() >= 2 && tld.chars().any(|c| c.is_ascii_alphabetic());
        }
    }
    false
}

pub const ALLOWED_INTERNAL_PAGES: &[&str] = &[
    "newtab",
    "settings",
    "extensions",
    "history",
    "bookmarks",
    "downloads",
    "performance",
];

pub fn validate_internal_page(raw_page: &str) -> CoreResult<String> {
    let clean = raw_page.trim().trim_matches('/').to_ascii_lowercase();
    let page = if clean.is_empty() {
        "newtab".to_string()
    } else {
        clean
    };
    if ALLOWED_INTERNAL_PAGES.contains(&page.as_str()) {
        Ok(page)
    } else {
        Err(CoreError::InvalidInput(format!(
            "Unsupported or unsafe beyondcraft:// route: {raw_page}"
        )))
    }
}

pub fn classify_input(raw_input: &str, default_engine: &str) -> CoreResult<OmniboxAction> {
    let trimmed = raw_input.trim();
    if trimmed.is_empty() {
        return Ok(OmniboxAction::InternalPage {
            page: "newtab".to_string(),
            url: "beyondcraft://newtab".to_string(),
        });
    }

    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("javascript:")
        || lower.starts_with("vbscript:")
        || lower.starts_with("data:text/html")
        || lower.starts_with("data:image/svg+xml")
        || lower.starts_with("data:application/xhtml+xml")
    {
        return Err(CoreError::SecurityViolation(
            "Navigation to executable script schemes from the omnibox is blocked.".to_string(),
        ));
    }

    if let Some(rest) = lower.strip_prefix("beyondcraft://") {
        let page = validate_internal_page(rest)?;
        return Ok(OmniboxAction::InternalPage {
            url: format!("beyondcraft://{page}"),
            page,
        });
    }

    // Search bangs (!g, !yt, !gh, !w, !ddg)
    if let Some(rest) = trimmed.strip_prefix('!') {
        let mut split = rest.splitn(2, char::is_whitespace);
        let bang = split.next().unwrap_or("").to_ascii_lowercase();
        let query = split.next().unwrap_or("").trim();
        if !query.is_empty() && matches!(bang.as_str(), "g" | "yt" | "gh" | "w" | "ddg") {
            let (engine, url) = build_search_url(&bang, query);
            return Ok(OmniboxAction::Search {
                engine,
                query: query.to_string(),
                url,
            });
        }
    }

    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("file://")
    {
        let parsed = Url::parse(trimmed)
            .map_err(|e| CoreError::InvalidInput(format!("Invalid URL: {e}")))?;
        return Ok(OmniboxAction::Navigate {
            url: parsed.to_string(),
        });
    }

    if looks_like_host_or_url(trimmed) {
        let bare_host = extract_bare_host(&lower);
        let is_local_or_ip = bare_host == "localhost"
            || bare_host == "::1"
            || bare_host.parse::<std::net::Ipv4Addr>().is_ok();
        let scheme = if is_local_or_ip { "http" } else { "https" };
        let candidate = format!("{scheme}://{trimmed}");
        if Url::parse(&candidate).is_ok() {
            return Ok(OmniboxAction::Navigate { url: candidate });
        }
    }

    let (engine, url) = build_search_url(default_engine, trimmed);
    Ok(OmniboxAction::Search {
        engine,
        query: trimmed.to_string(),
        url,
    })
}

pub async fn fetch_search_suggestions(engine: &str, query: &str) -> Vec<String> {
    let trimmed = query.trim();
    if trimmed.chars().count() < 2 || trimmed.len() > 200 {
        return Vec::new();
    }
    let url = build_suggest_endpoint(engine, trimmed);
    let Ok(client) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(1200))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/159.0.0.0 Safari/537.36")
        .build()
    else {
        return Vec::new();
    };
    let Ok(resp) = client
        .get(&url)
        .header("Accept", "application/json, text/plain, */*")
        .send()
        .await
    else {
        return Vec::new();
    };
    let Ok(json) = resp.json::<serde_json::Value>().await else {
        return Vec::new();
    };
    json.get(1)
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.as_str().map(ToOwned::to_owned))
                .take(6)
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use stancraft_core::error::CoreError;

    #[test]
    fn omnibox_classifies_urls_localhost_ipv6_internal_pages_bangs_and_blocks_unsafe_schemes() {
        assert_eq!(
            classify_input("localhost:3000/api", "google").expect("localhost"),
            OmniboxAction::Navigate {
                url: "http://localhost:3000/api".to_string()
            }
        );
        assert_eq!(
            classify_input("[::1]:8080", "google").expect("ipv6"),
            OmniboxAction::Navigate {
                url: "http://[::1]:8080".to_string()
            }
        );
        assert_eq!(
            classify_input("github.com/rust-lang", "google").expect("domain"),
            OmniboxAction::Navigate {
                url: "https://github.com/rust-lang".to_string()
            }
        );
        assert_eq!(
            classify_input("beyondcraft://settings", "google").expect("internal"),
            OmniboxAction::InternalPage {
                page: "settings".to_string(),
                url: "beyondcraft://settings".to_string()
            }
        );

        let yt = classify_input("!yt rust tauri", "google").expect("yt bang");
        assert!(matches!(yt, OmniboxAction::Search { ref engine, .. } if engine == "youtube"));

        let gh = classify_input("!gh storytold/craft-anything", "google").expect("gh bang");
        assert!(matches!(gh, OmniboxAction::Search { ref engine, .. } if engine == "github"));

        let q = classify_input("fast rust web browser", "google").expect("query");
        assert!(
            matches!(q, OmniboxAction::Search { ref engine, ref url, .. } if engine == "google" && url.starts_with("https://www.google.com/search?q="))
        );

        let js_err =
            classify_input("javascript:alert(1)", "google").expect_err("must block js scheme");
        assert!(matches!(js_err, CoreError::SecurityViolation(_)));
    }

    #[test]
    fn omnibox_rejects_unallowlisted_or_injected_beyondcraft_routes() {
        assert!(classify_input("beyondcraft://settings';alert(1);//", "google").is_err());
        assert!(classify_input("beyondcraft://unknown-route", "google").is_err());
        assert!(classify_input("beyondcraft://extensions", "google").is_ok());
    }

    #[test]
    fn omnibox_handles_private_ipv4_localhost_subdomains_and_blocks_svg_data_urls() {
        assert_eq!(
            classify_input("192.168.1.1", "google").expect("lan ipv4"),
            OmniboxAction::Navigate {
                url: "http://192.168.1.1".to_string()
            }
        );
        assert_eq!(
            classify_input("10.0.0.1:8080/status", "google").expect("lan ipv4 port"),
            OmniboxAction::Navigate {
                url: "http://10.0.0.1:8080/status".to_string()
            }
        );
        assert_eq!(
            classify_input("localhost.company.com", "google").expect("public domain"),
            OmniboxAction::Navigate {
                url: "https://localhost.company.com".to_string()
            }
        );
        assert!(classify_input("data:image/svg+xml,<svg onload=alert(1)>", "google").is_err());
        assert!(classify_input("data:application/xhtml+xml,<html/>", "google").is_err());
    }

    #[test]
    fn search_engine_urls_labels_and_suggest_endpoints_respect_selected_engine() {
        let ddg = classify_input("rust browser", "duckduckgo").expect("ddg");
        assert_eq!(
            ddg,
            OmniboxAction::Search {
                engine: "duckduckgo".to_string(),
                query: "rust browser".to_string(),
                url: "https://duckduckgo.com/?q=rust+browser".to_string(),
            }
        );
        assert_eq!(search_engine_display_name("duckduckgo"), "DuckDuckGo");
        assert_eq!(search_engine_display_name("brave"), "Brave Search");
        assert_eq!(search_engine_display_name("bing"), "Bing");
        assert!(build_suggest_endpoint("duckduckgo", "rust").starts_with("https://duckduckgo.com/ac/?q=rust"));
        assert!(build_suggest_endpoint("bing", "rust").starts_with("https://api.bing.com/osjson.aspx?query=rust"));
        assert!(build_suggest_endpoint("brave", "rust").starts_with("https://search.brave.com/api/suggest?q=rust"));
        assert_eq!(internal_page_title("performance"), "Task Manager");
        assert_eq!(internal_page_title("settings"), "Settings");
    }
}
