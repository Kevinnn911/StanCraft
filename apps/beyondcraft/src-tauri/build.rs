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

    if let Some(src) = find_x64_webview2_loader(&search_roots) {
        let dest = profile_dir.join("WebView2Loader.dll");
        if !dest.exists()
            || fs::metadata(&src).ok().map(|m| m.len())
                != fs::metadata(&dest).ok().map(|m| m.len())
        {
            let _ = fs::copy(&src, &dest);
        }
        println!("cargo:rerun-if-changed={}", src.display());
    }
}

fn main() {
    tauri_build::build();
    ensure_webview2_loader_dll();
}
