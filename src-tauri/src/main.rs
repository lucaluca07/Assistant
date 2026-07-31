// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod models;
mod api;
mod parser;
mod storage;
mod commands;

use commands::*;
use std::sync::Arc;
use tauri::Manager;

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|app| {
            let app_handle = app.handle().clone();

            let store_path = app_handle
                .path()
                .app_data_dir()
                .map(|mut p: std::path::PathBuf| {
                    p.push("config.json");
                    p
                })
                .unwrap_or_else(|_| {
                    let mut p = std::path::PathBuf::from(".");
                    p.push("config.json");
                    p
                });

            let storage = Arc::new(storage::Storage::new(store_path));
            let api = Arc::new(api::NGAApiClient::new());

            if let Some(cookie) = storage.get_auth_cookie() {
                api.set_auth_cookie(&cookie);
            }
            if let (Some(uid), Some(token)) = (storage.get_auth_uid(), storage.get_auth_token()) {
                api.set_auth(&uid, &token);
            }

            app.manage(AppState { api, storage });

            #[cfg(desktop)]
            {
                // Tray will be set up in a later task
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_user,
            load_all,
            set_auth_cookie,
            set_auth,
            logout,
            open_in_browser,
            get_monitored_users,
            add_monitored_user,
            remove_monitored_user,
            get_refresh_interval,
            set_refresh_interval,
            get_login_status
        ]);

    app.run(tauri::generate_context!())
        .expect("error while running tauri application");
}
