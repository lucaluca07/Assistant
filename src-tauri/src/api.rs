use encoding_rs::GBK;
use regex::Regex;
use reqwest::{
    header::{HeaderMap, HeaderValue, COOKIE},
    Client,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36";

#[derive(Debug, Clone)]
pub struct ApiError {
    pub message: String,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ApiError {}

pub struct NGAApiClient {
    client: Client,
    cookies: Arc<Mutex<HashMap<String, String>>>,
    guest_js: Arc<Mutex<Option<String>>>,
}

impl NGAApiClient {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .cookie_store(true)
                .build()
                .expect("Failed to create HTTP client"),
            cookies: Arc::new(Mutex::new(HashMap::new())),
            guest_js: Arc::new(Mutex::new(None)),
        }
    }

    pub fn set_auth_cookie(&self, cookie_str: &str) {
        let mut cookies = self.cookies.lock().unwrap();
        for pair in cookie_str.split(';') {
            let pair = pair.trim();
            if let Some((key, value)) = pair.split_once('=') {
                cookies.insert(key.to_string(), value.to_string());
            }
        }
    }

    pub fn set_auth(&self, uid: &str, token: &str) {
        let mut cookies = self.cookies.lock().unwrap();
        cookies.insert("ngaPassportUid".to_string(), uid.to_string());
        cookies.insert("ngaPassportCid".to_string(), token.to_string());
    }

    pub fn clear_auth(&self) {
        let mut cookies = self.cookies.lock().unwrap();
        cookies.clear();
        let mut guest_js = self.guest_js.lock().unwrap();
        *guest_js = None;
    }

    pub fn is_logged_in(&self) -> bool {
        let cookies = self.cookies.lock().unwrap();
        cookies.contains_key("ngaPassportUid") && cookies.contains_key("ngaPassportCid")
    }

    fn cookie_header(&self) -> String {
        let cookies = self.cookies.lock().unwrap();
        cookies
            .iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::<Vec<_>>()
            .join("; ")
    }

    fn set_guest_js_if_needed(&self, html: &str) -> bool {
        let re = match Regex::new(r"guestJs=([^;]+);") {
            Ok(r) => r,
            Err(_) => return false,
        };

        if let Some(captures) = re.captures(html) {
            if let Some(value) = captures.get(1) {
                let mut cookies = self.cookies.lock().unwrap();
                let mut guest_js = self.guest_js.lock().unwrap();
                *guest_js = Some(value.as_str().to_string());
                cookies.insert("guestJs".to_string(), value.as_str().to_string());
                cookies.insert("lastpath".to_string(), "0".to_string());
                return true;
            }
        }
        false
    }

    async fn make_request(&self, url: &str, add_rand: bool) -> Result<String, ApiError> {
        let mut url = url.to_string();
        if add_rand {
            let rand = rand::random::<u32>() % 900000 + 100000;
            if url.contains('?') {
                url.push_str(&format!("&rand={}", rand));
            } else {
                url.push_str(&format!("?rand={}", rand));
            }
        }

        let mut headers = HeaderMap::new();
        headers.insert(USER_AGENT, HeaderValue::from_static(USER_AGENT));

        let cookie_header = self.cookie_header();
        if !cookie_header.is_empty() {
            headers.insert(
                COOKIE,
                HeaderValue::from_str(&cookie_header).map_err(|_| ApiError {
                    message: "Invalid cookie header".to_string(),
                })?,
            );
        }

        let response = self
            .client
            .get(&url)
            .headers(headers)
            .send()
            .await
            .map_err(|e| ApiError {
                message: format!("Network error: {}", e),
            })?;

        let status = response.status();
        let bytes = response.bytes().await.map_err(|e| ApiError {
            message: format!("Failed to read response: {}", e),
        })?;

        let (text, _, _) = GBK.decode(&bytes);
        let html = text.to_string();

        if status.as_u16() == 403 {
            if self.set_guest_js_if_needed(&html) {
                // Will retry with guestJs in next attempt
            }
        }

        if !status.is_success() {
            return Err(ApiError {
                message: format!("HTTP error: {}", status),
            });
        }

        Ok(html)
    }

    pub async fn fetch_user_page(&self, uid: &str, act: &str) -> Result<String, ApiError> {
        let url = if act.is_empty() {
            format!("https://bbs.nga.cn/nuke.php?func=ucp&uid={}", uid)
        } else {
            format!(
                "https://bbs.nga.cn/nuke.php?func=ucp&uid={}&act={}",
                uid, act
            )
        };

        for attempt in 1..=3 {
            match self.make_request(&url, attempt > 1).await {
                Ok(html) => return Ok(html),
                Err(e) if attempt < 3 => continue,
                Err(e) => return Err(e),
            }
        }

        Err(ApiError {
            message: "Failed after 3 attempts".to_string(),
        })
    }

    pub async fn fetch_thread(&self, tid: &str) -> Result<String, ApiError> {
        let url = format!("https://bbs.nga.cn/read.php?tid={}&__output=11", tid);

        for attempt in 1..=3 {
            match self.make_request(&url, attempt > 1).await {
                Ok(html) => return Ok(html),
                Err(e) if attempt < 3 => continue,
                Err(e) => return Err(e),
            }
        }

        Err(ApiError {
            message: "Failed after 3 attempts".to_string(),
        })
    }
}

impl Default for NGAApiClient {
    fn default() -> Self {
        Self::new()
    }
}
