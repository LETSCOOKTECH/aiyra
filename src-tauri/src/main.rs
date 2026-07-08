// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_UniversalRuntime = "windows")]

fn main() {
    aiyra_core_lib::run()
}
