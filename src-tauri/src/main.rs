// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod protocol;

fn main() {
    tauri::Builder::default()
        .manage(commands::Open::default())
        .manage(commands::AppModules::default())
        .register_uri_scheme_protocol("course", |context, request| {
            protocol::respond(context.app_handle(), &request)
        })
        .invoke_handler(tauri::generate_handler![
            commands::open_example,
            commands::course_snapshot,
            commands::current_step,
            commands::submit_attempt,
            commands::course_mdx,
            commands::course_build,
            commands::register_app_modules,
            commands::smoke_enabled,
            commands::smoke_report,
        ])
        .run(tauri::generate_context!())
        .expect("error while running anneal");
}
