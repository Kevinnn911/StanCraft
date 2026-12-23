// File: apps/stancraft/src-tauri/src/main.rs

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    stancraft_lib::run();
}
