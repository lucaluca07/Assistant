// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod models;
mod api;
mod parser;
mod storage;
mod commands;
mod tray;
mod trading;
mod trading_commands;

use commands::*;
use std::{path::PathBuf, sync::Arc};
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
            let trading_path = app_handle
                .path()
                .app_data_dir()
                .map(|mut p: PathBuf| {
                    p.push("trading.sqlite3");
                    p
                })
                .unwrap_or_else(|_| {
                    let mut p = PathBuf::from(".");
                    p.push("trading.sqlite3");
                    p
                });

            if let Some(cookie) = storage.get_auth_cookie() {
                api.set_auth_cookie(&cookie);
            }
            if let (Some(uid), Some(token)) = (storage.get_auth_uid(), storage.get_auth_token()) {
                api.set_auth(&uid, &token);
            }

            app.manage(AppState { api, storage });
            let trading_repository = Arc::new(trading::TradingRepository::open(trading_path)?);
            app.manage(trading::TradingState { repository: trading_repository });

            #[cfg(desktop)]
            {
                tray::setup_tray(app)?;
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
            get_login_status,
            trading_commands::trading_get_status,
            trading_commands::trading_create_account,
            trading_commands::trading_get_positions,
            trading_commands::trading_preflight_trade,
            trading_commands::trading_save_trade,
            trading_commands::trading_get_sell_proposal,
            trading_commands::trading_save_sell_trade
        ]);

    app.run(tauri::generate_context!())
        .expect("error while running tauri application");
}
