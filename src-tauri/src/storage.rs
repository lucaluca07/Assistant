use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub monitored_user_ids: Vec<String>,
    pub refresh_interval: u32,
    pub auth_cookie: Option<String>,
    pub auth_uid: Option<String>,
    pub auth_token: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            monitored_user_ids: Vec::new(),
            refresh_interval: 60,
            auth_cookie: None,
            auth_uid: None,
            auth_token: None,
        }
    }
}

pub struct Storage {
    config: Arc<Mutex<Config>>,
    store_path: std::path::PathBuf,
}

impl Storage {
    pub fn new(store_path: std::path::PathBuf) -> Self {
        let config = Self::load_from_file(&store_path).unwrap_or_default();
        Self {
            config: Arc::new(Mutex::new(config)),
            store_path,
        }
    }

    fn load_from_file(path: &std::path::Path) -> Option<Config> {
        if !path.exists() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            return None;
        }

        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => return None,
        };

        serde_json::from_str(&content).ok()
    }

    fn save_to_file(&self) {
        let config = self.config.lock().unwrap();
        if let Ok(json) = serde_json::to_string_pretty(&*config) {
            let _ = std::fs::write(&self.store_path, json);
        }
    }

    pub fn get_monitored_user_ids(&self) -> Vec<String> {
        self.config.lock().unwrap().monitored_user_ids.clone()
    }

    pub fn add_monitored_user(&self, uid: String) {
        let mut config = self.config.lock().unwrap();
        if !config.monitored_user_ids.contains(&uid) {
            config.monitored_user_ids.push(uid);
            drop(config);
            self.save_to_file();
        }
    }

    pub fn remove_monitored_user(&self, uid: &str) {
        let mut config = self.config.lock().unwrap();
        config.monitored_user_ids.retain(|id| id != uid);
        drop(config);
        self.save_to_file();
    }

    pub fn get_refresh_interval(&self) -> u32 {
        self.config.lock().unwrap().refresh_interval
    }

    pub fn set_refresh_interval(&self, interval: u32) {
        let mut config = self.config.lock().unwrap();
        config.refresh_interval = interval.clamp(30, 600);
        drop(config);
        self.save_to_file();
    }

    pub fn get_auth_cookie(&self) -> Option<String> {
        self.config.lock().unwrap().auth_cookie.clone()
    }

    pub fn set_auth_cookie(&self, cookie: String) {
        let mut config = self.config.lock().unwrap();
        config.auth_cookie = Some(cookie);
        drop(config);
        self.save_to_file();
    }

    pub fn get_auth_uid(&self) -> Option<String> {
        self.config.lock().unwrap().auth_uid.clone()
    }

    pub fn get_auth_token(&self) -> Option<String> {
        self.config.lock().unwrap().auth_token.clone()
    }

    pub fn set_auth(&self, uid: String, token: String, cookie: Option<String>) {
        let mut config = self.config.lock().unwrap();
        config.auth_uid = Some(uid);
        config.auth_token = Some(token);
        if let Some(c) = cookie {
            config.auth_cookie = Some(c);
        }
        drop(config);
        self.save_to_file();
    }

    pub fn clear_auth(&self) {
        let mut config = self.config.lock().unwrap();
        config.auth_cookie = None;
        config.auth_uid = None;
        config.auth_token = None;
        drop(config);
        self.save_to_file();
    }

    pub fn is_logged_in(&self) -> bool {
        let config = self.config.lock().unwrap();
        config.auth_uid.is_some() && config.auth_token.is_some()
            || config.auth_cookie.is_some()
    }
}
