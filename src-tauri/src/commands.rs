use crate::api::NGAApiClient;
use crate::models::UserActivity;
use crate::parser::parse_user_activity;
use crate::storage::Storage;
use std::sync::Arc;
use tauri::State;

pub struct AppState {
    pub api: Arc<NGAApiClient>,
    pub storage: Arc<Storage>,
}

#[tauri::command]
pub async fn load_user(uid: String, state: State<'_, AppState>) -> Result<Vec<UserActivity>, String> {
    match state.api.fetch_user_page(&uid, "reply").await {
        Ok(html) => Ok(parse_user_activity(&html, &uid)),
        Err(_) => Ok(vec![UserActivity::placeholder(uid)]),
    }
}

#[tauri::command]
pub async fn load_all(state: State<'_, AppState>) -> Result<Vec<UserActivity>, String> {
    let uids = state.storage.get_monitored_user_ids();
    let mut all_activities = Vec::new();

    for uid in uids {
        if let Ok(html) = state.api.fetch_user_page(&uid, "reply").await {
            let activities = parse_user_activity(&html, &uid);
            all_activities.extend(activities);
        }
    }

    all_activities.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    Ok(all_activities)
}

#[tauri::command]
pub fn set_auth_cookie(cookie: String, state: State<'_, AppState>) {
    state.api.set_auth_cookie(&cookie);
    state.storage.set_auth_cookie(cookie);
}

#[tauri::command]
pub fn set_auth(uid: String, token: String, state: State<'_, AppState>) {
    state.api.set_auth(&uid, &token);
    state.storage.set_auth(uid, token, None);
}

#[tauri::command]
pub fn logout(state: State<'_, AppState>) {
    state.api.clear_auth();
    state.storage.clear_auth();
}

#[tauri::command]
pub fn open_in_browser(url: String) {
    let _ = open::that(url);
}

#[tauri::command]
pub fn get_monitored_users(state: State<'_, AppState>) -> Vec<String> {
    state.storage.get_monitored_user_ids()
}

#[tauri::command]
pub fn add_monitored_user(uid: String, state: State<'_, AppState>) {
    state.storage.add_monitored_user(uid);
}

#[tauri::command]
pub fn remove_monitored_user(uid: String, state: State<'_, AppState>) {
    state.storage.remove_monitored_user(&uid);
}

#[tauri::command]
pub fn get_refresh_interval(state: State<'_, AppState>) -> u32 {
    state.storage.get_refresh_interval()
}

#[tauri::command]
pub fn set_refresh_interval(seconds: u32, state: State<'_, AppState>) {
    state.storage.set_refresh_interval(seconds);
}

#[tauri::command]
pub fn get_login_status(state: State<'_, AppState>) -> bool {
    state.api.is_logged_in() || state.storage.is_logged_in()
}
