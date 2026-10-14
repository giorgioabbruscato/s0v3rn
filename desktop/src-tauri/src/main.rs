//! SovereignChat desktop GUI entry (FEAT-069).
//!
//! Headless CI continues to use `sovereign-desktop-smoke` without WebKit.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    sovereign_desktop_tauri_lib::run();
}
