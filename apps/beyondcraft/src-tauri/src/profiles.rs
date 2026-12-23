// File: apps/beyondcraft/src-tauri/src/profiles.rs

use serde::{Deserialize, Serialize};
use stancraft_core::error::{CoreError, CoreResult};
use std::fs;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileInfo {
    pub slug: String,
    pub display_name: String,
    pub path: PathBuf,
    pub is_incognito: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SingleInstanceMessage {
    pub urls: Vec<String>,
    pub focus: bool,
}

#[derive(Debug, Clone)]
pub struct LaunchArgs {
    pub profile_slug: String,
    pub incognito: bool,
    pub initial_urls: Vec<String>,
}

pub fn validate_profile_slug(slug: &str) -> CoreResult<String> {
    let trimmed = slug.trim().to_ascii_lowercase();
    if trimmed.is_empty() || trimmed.len() > 32 {
        return Err(CoreError::InvalidInput(
            "Profile slug must be 1..=32 characters".to_string(),
        ));
    }
    let first = trimmed.chars().next().unwrap_or('-');
    if !first.is_ascii_alphanumeric()
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(CoreError::InvalidInput(format!(
            "Invalid profile slug (allowed: lowercase alphanumeric and hyphen): {slug}"
        )));
    }
    Ok(trimmed)
}

pub fn parse_launch_args<I: IntoIterator<Item = String>>(args: I) -> CoreResult<LaunchArgs> {
    let mut profile_slug = "default".to_string();
    let mut incognito = false;
    let mut initial_urls = Vec::new();

    let mut iter = args.into_iter().skip(1);
    while let Some(arg) = iter.next() {
        if arg == "--incognito" || arg == "-i" {
            incognito = true;
        } else if arg == "--profile" || arg == "-p" {
            if let Some(val) = iter.next() {
                profile_slug = validate_profile_slug(&val)?;
            }
        } else if let Some(val) = arg.strip_prefix("--profile=") {
            profile_slug = validate_profile_slug(val)?;
        } else if !arg.starts_with('-') {
            initial_urls.push(arg);
        }
    }

    Ok(LaunchArgs {
        profile_slug,
        incognito,
        initial_urls,
    })
}

pub fn pipe_name_for_profile(slug: &str) -> String {
    format!(r"\\.\pipe\beyondcraft-profile-{slug}")
}

pub fn list_profiles(profiles_dir: &Path) -> Vec<ProfileInfo> {
    let mut profiles = Vec::new();
    let _ = fs::create_dir_all(profiles_dir);
    let default_dir = profiles_dir.join("default");
    let _ = fs::create_dir_all(&default_dir);

    if let Ok(entries) = fs::read_dir(profiles_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_dir() {
                continue;
            }
            let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if validate_profile_slug(name).is_err() {
                continue;
            }
            let display = name
                .split('-')
                .map(|part| {
                    let mut chars = part.chars();
                    match chars.next() {
                        Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                        None => String::new(),
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
            profiles.push(ProfileInfo {
                slug: name.to_string(),
                display_name: display,
                path: p,
                is_incognito: false,
            });
        }
    }

    profiles.sort_by(|a, b| {
        if a.slug == "default" {
            std::cmp::Ordering::Less
        } else if b.slug == "default" {
            std::cmp::Ordering::Greater
        } else {
            a.slug.cmp(&b.slug)
        }
    });
    profiles
}

pub fn create_profile(profiles_dir: &Path, slug: &str) -> CoreResult<ProfileInfo> {
    let valid = validate_profile_slug(slug)?;
    let dir = profiles_dir.join(&valid);
    fs::create_dir_all(dir.join("webview2"))?;
    fs::create_dir_all(dir.join("extensions"))?;
    let display = valid
        .split('-')
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    Ok(ProfileInfo {
        slug: valid,
        display_name: display,
        path: dir,
        is_incognito: false,
    })
}

#[cfg(windows)]
pub async fn send_single_instance_message(pipe_name: &str, msg: &SingleInstanceMessage) -> bool {
    use tokio::net::windows::named_pipe::ClientOptions;

    let Ok(payload) = serde_json::to_vec(msg) else {
        return false;
    };
    for _ in 0..20 {
        match ClientOptions::new().open(pipe_name) {
            Ok(mut client) => {
                if client.write_all(&payload).await.is_ok() {
                    let _ = client.flush().await;
                    return true;
                }
                return false;
            }
            Err(_) => {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
        }
    }
    false
}

#[cfg(not(windows))]
pub async fn send_single_instance_message(_pipe_name: &str, _msg: &SingleInstanceMessage) -> bool {
    false
}

#[cfg(windows)]
pub fn bind_primary_instance_pipe(
    pipe_name: &str,
) -> Option<tokio::net::windows::named_pipe::NamedPipeServer> {
    use tokio::net::windows::named_pipe::ServerOptions;
    ServerOptions::new()
        .first_pipe_instance(true)
        .create(pipe_name)
        .ok()
}

#[cfg(windows)]
pub fn serve_primary_instance_pipe<F>(
    first_server: tokio::net::windows::named_pipe::NamedPipeServer,
    pipe_name: String,
    on_message: F,
) where
    F: Fn(SingleInstanceMessage) + Send + Sync + 'static,
{
    use std::sync::Arc;
    use tokio::net::windows::named_pipe::ServerOptions;

    let callback = Arc::new(on_message);
    tauri::async_runtime::spawn(async move {
        let mut current = Some(first_server);
        loop {
            let server = match current.take() {
                Some(s) => s,
                None => match ServerOptions::new()
                    .first_pipe_instance(false)
                    .create(&pipe_name)
                {
                    Ok(s) => s,
                    Err(_) => {
                        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                        continue;
                    }
                },
            };

            if server.connect().await.is_err() {
                continue;
            }
            let cb = Arc::clone(&callback);
            tauri::async_runtime::spawn(async move {
                let mut stream = server;
                let mut buf = Vec::new();
                if stream.read_to_end(&mut buf).await.is_ok() {
                    if let Ok(msg) = serde_json::from_slice::<SingleInstanceMessage>(&buf) {
                        cb(msg);
                    }
                }
            });
        }
    });
}

#[cfg(windows)]
pub fn start_single_instance_server<F>(pipe_name: String, on_message: F)
where
    F: Fn(SingleInstanceMessage) + Send + Sync + 'static,
{
    if let Some(first) = bind_primary_instance_pipe(&pipe_name) {
        serve_primary_instance_pipe(first, pipe_name, on_message);
    }
}

#[cfg(not(windows))]
pub fn start_single_instance_server<F>(_pipe_name: String, _on_message: F)
where
    F: Fn(SingleInstanceMessage) + Send + Sync + 'static,
{
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_profile_slug_accepts_alphanumeric_hyphen_and_rejects_traversal() {
        assert_eq!(validate_profile_slug("default").expect("ok"), "default");
        assert_eq!(
            validate_profile_slug("work-dev-2").expect("ok"),
            "work-dev-2"
        );
        assert!(validate_profile_slug("../admin").is_err());
        assert!(validate_profile_slug("bad slug").is_err());
        assert!(validate_profile_slug("").is_err());
    }

    #[tokio::test]
    async fn single_instance_named_pipe_forwards_url_to_primary_instance() {
        let pipe = format!(
            r"\\.\pipe\beyondcraft-test-{}",
            uuid::Uuid::new_v4().simple()
        );
        let (tx, rx) = tokio::sync::oneshot::channel::<SingleInstanceMessage>();
        let tx_cell = std::sync::Arc::new(std::sync::Mutex::new(Some(tx)));
        start_single_instance_server(pipe.clone(), move |msg| {
            if let Some(sender) = tx_cell.lock().expect("lock").take() {
                let _ = sender.send(msg);
            }
        });

        tokio::time::sleep(std::time::Duration::from_millis(80)).await;
        let sent = send_single_instance_message(
            &pipe,
            &SingleInstanceMessage {
                urls: vec!["https://www.google.com".to_string()],
                focus: true,
            },
        )
        .await;
        assert!(sent);

        let received = tokio::time::timeout(std::time::Duration::from_secs(2), rx)
            .await
            .expect("timeout")
            .expect("msg");
        assert_eq!(received.urls, vec!["https://www.google.com".to_string()]);
        assert!(received.focus);
    }

    #[tokio::test]
    async fn bind_single_instance_pipe_fails_when_already_owned_by_primary() {
        let pipe = format!(
            r"\\.\pipe\beyondcraft-lock-{}",
            uuid::Uuid::new_v4().simple()
        );
        let first = bind_primary_instance_pipe(&pipe);
        assert!(first.is_some());
        let second = bind_primary_instance_pipe(&pipe);
        assert!(second.is_none());
    }
}
