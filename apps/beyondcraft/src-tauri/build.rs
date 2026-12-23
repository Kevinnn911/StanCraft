// File: apps/beyondcraft/src-tauri/build.rs

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn find_x64_webview2_loader(roots: &[PathBuf]) -> Option<PathBuf> {
    for root in roots {
        if !root.exists() {
            continue;
        }
        let mut stack = vec![root.clone()];
        while let Some(dir) = stack.pop() {
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    stack.push(p);
                    continue;
                }
                let is_loader = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.eq_ignore_ascii_case("WebView2Loader.dll"))
                    .unwrap_or(false);
                if !is_loader {
                    continue;
                }
                let parent_is_x64 = p
                    .parent()
                    .and_then(|par| par.file_name())
                    .and_then(|n| n.to_str())
                    .map(|n| n.eq_ignore_ascii_case("x64") || n.eq_ignore_ascii_case("amd64"))
                    .unwrap_or(false);
                if parent_is_x64 {
                    return Some(p);
                }
            }
        }
    }
    None
}

fn find_profile_dir(out_dir: &Path) -> Option<PathBuf> {
    let mut cursor = Some(out_dir);
    while let Some(dir) = cursor {
        if dir
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.eq_ignore_ascii_case("build"))
            .unwrap_or(false)
        {
            return dir.parent().map(Path::to_path_buf);
        }
        cursor = dir.parent();
    }
    None
}

fn ensure_webview2_loader_dll() {
    let Ok(out_dir) = env::var("OUT_DIR").map(PathBuf::from) else {
        return;
    };
    let Some(profile_dir) = find_profile_dir(&out_dir) else {
        return;
    };

    let mut search_roots = vec![profile_dir.join("build")];
    if let Ok(cargo_home) = env::var("CARGO_HOME").map(PathBuf::from) {
        search_roots.push(cargo_home.join("registry").join("src"));
    } else if let Ok(profile) = env::var("USERPROFILE").map(PathBuf::from) {
        search_roots.push(profile.join(".cargo").join("registry").join("src"));
    }

    let is_windows_gnu = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu");

    match find_x64_webview2_loader(&search_roots) {
        Some(src) => {
            let dest = profile_dir.join("WebView2Loader.dll");
            let src_bytes = fs::read(&src).unwrap_or_else(|e| {
                panic!("Failed to read x64 WebView2Loader.dll from {}: {e}", src.display())
            });
            let needs_copy = fs::read(&dest).map(|b| b != src_bytes).unwrap_or(true);
            if needs_copy {
                let tmp = profile_dir.join(format!("WebView2Loader.{}.tmp", std::process::id()));
                fs::write(&tmp, &src_bytes).unwrap_or_else(|e| {
                    panic!("Failed to stage WebView2Loader.dll at {}: {e}", tmp.display())
                });
                if let Err(rename_err) = fs::rename(&tmp, &dest) {
                    let _ = fs::remove_file(&tmp);
                    let already_matches = fs::read(&dest).map(|b| b == src_bytes).unwrap_or(false);
                    if !already_matches {
                        fs::copy(&src, &dest).unwrap_or_else(|copy_err| {
                            panic!(
                                "Failed to deploy x64 WebView2Loader.dll to {} (rename: {rename_err}; copy: {copy_err})",
                                dest.display()
                            )
                        });
                    }
                }
            }
            println!("cargo:rerun-if-changed={}", src.display());
        }
        None if is_windows_gnu => {
            panic!(
                "x64 WebView2Loader.dll is required on x86_64-pc-windows-gnu but was not found in {:?}",
                search_roots
            );
        }
        None => {}
    }
}

fn main() {
    println!("cargo:rerun-if-changed=icons/icon.ico");
    println!("cargo:rerun-if-changed=icons/icon.png");
    println!("cargo:rerun-if-changed=icons/32x32.png");
    println!("cargo:rerun-if-changed=icons/128x128.png");
    println!("cargo:rerun-if-changed=icons/128x128@2x.png");
    tauri_build::build();
    ensure_webview2_loader_dll();
}
