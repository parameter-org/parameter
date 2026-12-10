// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

fn main() {
    tauri::Builder::default()
        .manage(commands::Open::default())
        .invoke_handler(tauri::generate_handler![
            commands::open_example,
            commands::course_snapshot,
            commands::current_step,
            commands::submit_attempt,
            commands::course_file,
            commands::course_bodies,
            commands::course_fingerprint,
            commands::build_read,
            commands::build_write,
        ])
        .run(tauri::generate_context!())
        .expect("error while running anneal");
}
