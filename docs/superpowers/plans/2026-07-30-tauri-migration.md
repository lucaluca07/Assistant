
# Tauri Migration Implementation Plan

&gt; **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Migrate the NGA Viewer macOS status bar app from Swift/SwiftUI to Tauri (Rust + React + TypeScript)

**Architecture:** Full rewrite with Rust backend handling API, parsing, and persistence; React frontend for UI; Tauri tray for status bar integration

**Tech Stack:** Tauri 2.x, Rust (reqwest, encoding_rs, scraper, serde, tokio), React 18, TypeScript, Vite, Tailwind CSS, Zustand

## Global Constraints

- Platform: macOS only
- Target: macOS 13.0+ (same as original)
- UI dimensions: main window 480x560, login 580x680, settings 480x500
- Status bar icon with "NGA" title
- LSUIElement behavior (no dock icon)

---

### Task 1: Initialize Tauri Project

**Files:**
- Create: `Cargo.toml`
- Create: `tauri.conf.json`
- Create: `package.json`
- Create: `tsconfig.json`
- Create: `vite.config.ts`
- Create: `src/main.rs`
- Create: `src-ui/main.tsx`
- Create: `src-ui/index.css`

**Interfaces:**
- Produces: Basic Tauri project skeleton with React frontend

- [ ] **Step 1: Initialize npm project**

```bash
cd /Users/can.liu/Desktop/NGA
npm create vite@latest . -- --template react-ts
```

- [ ] **Step 2: Install Tauri CLI and initialize Tauri**

```bash
npm install -D @tauri-apps/cli@next
npm install @tauri-apps/api@next
npx tauri init --app-name "NGAViewer" --window-title "NGA 用户动态" --dev-url "http://localhost:5173" --frontend-dist "../dist" --before-dev-command "npm run dev" --before-build-command "npm run build"
```

- [ ] **Step 3: Update Cargo.toml with dependencies**

```toml
[package]
name = "nga-viewer"
version = "0.1.0"
description = "NGA论坛用户动态查看器"
authors = ["you"]
license = "MIT"
repository = ""
edition = "2021"

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = ["tray-icon"] }
tauri-plugin-store = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
reqwest = { version = "0.12", features = ["cookies", "gzip", "json"] }
encoding_rs = "0.8"
scraper = "0.19"
tokio = { version = "1", features = ["full"] }
regex = "1"
chrono = "0.4"
url = "2"
```

- [ ] **Step 4: Create tauri.conf.json**

```json
{
  "$schema": "https://schema.tauri.app/config/2.0.0",
  "build": {
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build",
    "devUrl": "http://localhost:5173",
    "frontendDist": "../dist"
  },
  "app": {
    "windows": [
      {
        "title": "NGA 用户动态",
        "width": 480,
        "height": 560,
        "resizable": false,
        "visible": false,
        "decorations": true
      }
    ],
    "security": {
      "csp": null
    },
    "macOSPrivateApi": true
  },
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": ["icons/32x32.png", "icons/128x128.png", "icons/128x128@2x.png", "icons/icon.icns"],
    "identifier": "com.nga.viewer",
    "copyright": ""
  }
}
```

- [ ] **Step 5: Create basic src/main.rs**

```rust
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|_app| {
            #[cfg(desktop)]
            {
                // Tray will be set up in a later task
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 6: Update package.json scripts**

```json
{
  "scripts": {
    "dev": "vite",
    "build": "tsc &amp;&amp; vite build",
    "preview": "vite preview",
    "tauri": "tauri",
    "tauri:dev": "tauri dev",
    "tauri:build": "tauri build"
  }
}
```

- [ ] **Step 7: Install Tailwind CSS and Zustand**

```bash
npm install -D tailwindcss postcss autoprefixer
npx tailwindcss init -p
npm install class-variance-authority clsx tailwind-merge lucide-react zustand
```

- [ ] **Step 8: Configure Tailwind (tailwind.config.js)**

```javascript
/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src-ui/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {},
  },
  plugins: [],
}
```

- [ ] **Step 9: Create src-ui/index.css with Tailwind directives**

```css
@tailwind base;
@tailwind components;
@tailwind utilities;

body {
  margin: 0;
  padding: 0;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Roboto', 'Oxygen',
    'Ubuntu', 'Cantarell', 'Fira Sans', 'Droid Sans', 'Helvetica Neue',
    sans-serif;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
}
```

- [ ] **Step 10: Create placeholder icons directory**

```bash
mkdir -p /Users/can.liu/Desktop/NGA/src-tauri/icons
```

- [ ] **Step 11: Commit**

```bash
cd /Users/can.liu/Desktop/NGA
cat &gt; .gitignore &lt;&lt; 'EOF'
# Logs
logs
*.log
npm-debug.log*
yarn-debug.log*
yarn-error.log*
pnpm-debug.log*
lerna-debug.log*

node_modules
dist
dist-ssr
*.local

# Tauri
src-tauri/target
src-tauri/Cargo.lock
EOF
git init
git add .
git commit -m "feat: initialize Tauri project skeleton"
```

---

### Task 2: Rust Data Models

**Files:**
- Create: `src-tauri/src/models.rs`
- Modify: `src-tauri/src/main.rs`

**Interfaces:**
- Produces: `UserActivity`, `ActivityType` types used by all other Rust modules

- [ ] **Step 1: Create src-tauri/src/models.rs**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ActivityType {
    NewPost,
    Reply,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserActivity {
    pub id: String,
    pub uid: String,
    pub username: Option&lt;String&gt;,
    #[serde(rename = "type")]
    pub activity_type: ActivityType,
    pub title: String,
    pub content: String,
    pub forum_name: Option&lt;String&gt;,
    pub tid: Option&lt;String&gt;,
    pub pid: Option&lt;String&gt;,
    pub timestamp: i64,
    pub raw_time: String,
}

impl UserActivity {
    pub fn new(
        uid: String,
        username: Option&lt;String&gt;,
        activity_type: ActivityType,
        title: String,
        content: String,
        forum_name: Option&lt;String&gt;,
        tid: Option&lt;String&gt;,
        pid: Option&lt;String&gt;,
        timestamp: i64,
        raw_time: String,
    ) -&gt; Self {
        let id_prefix = match activity_type {
            ActivityType::NewPost =&gt; "topic",
            ActivityType::Reply =&gt; "reply",
        };
        let id_suffix = pid.as_deref().or(tid.as_deref()).unwrap_or("unknown");
        let id = format!("{}_{}_{}", id_prefix, uid, id_suffix);

        Self {
            id,
            uid,
            username,
            activity_type,
            title,
            content,
            forum_name,
            tid,
            pid,
            timestamp,
            raw_time,
        }
    }

    pub fn placeholder(uid: String) -&gt; Self {
        Self::new(
            uid.clone(),
            None,
            ActivityType::NewPost,
            "请先登录以查看用户动态".to_string(),
            "点击「登录」按钮，使用 NGA App 扫码登录后即可查看监控用户的发帖和回复。".to_string(),
            None,
            None,
            None,
            chrono::Utc::now().timestamp(),
            "".to_string(),
        )
    }
}
```

- [ ] **Step 2: Update src-tauri/src/main.rs to include models module**

```rust
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod models;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|_app| {
            #[cfg(desktop)]
            {
                // Tray will be set up in a later task
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 3: Verify Cargo builds**

```bash
cd /Users/can.liu/Desktop/NGA/src-tauri
cargo check
```

Expected: No compile errors

- [ ] **Step 4: Commit**

```bash
cd /Users/can.liu/Desktop/NGA
git add src-tauri/src/models.rs src-tauri/src/main.rs
git commit -m "feat: add Rust data models"
```

---

### Task 3: Rust API Client

**Files:**
- Create: `src-tauri/src/api.rs`
- Modify: `src-tauri/src/main.rs`

**Interfaces:**
- Consumes: `models.rs` types
- Produces: `NGAApiClient` struct with `fetch_user_page`, `fetch_thread` methods

- [ ] **Step 1: Create src-tauri/src/api.rs**

```rust
use crate::models::UserActivity;
use encoding_rs::GBK;
use regex::Regex;
use reqwest::{
    header::{HeaderMap, HeaderValue, COOKIE, USER_AGENT},
    Client,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const USER_AGENT: &amp;str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36";

#[derive(Debug, Clone)]
pub struct ApiError {
    pub message: String,
}

impl std::fmt::Display for ApiError {
    fn fmt(&amp;self, f: &amp;mut std::fmt::Formatter&lt;'_&gt;) -&gt; std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ApiError {}

pub struct NGAApiClient {
    client: Client,
    cookies: Arc&lt;Mutex&lt;HashMap&lt;String, String&gt;&gt;&gt;,
    guest_js: Arc&lt;Mutex&lt;Option&lt;String&gt;&gt;&gt;,
}

impl NGAApiClient {
    pub fn new() -&gt; Self {
        Self {
            client: Client::builder()
                .cookie_store(true)
                .build()
                .expect("Failed to create HTTP client"),
            cookies: Arc::new(Mutex::new(HashMap::new())),
            guest_js: Arc::new(Mutex::new(None)),
        }
    }

    pub fn set_auth_cookie(&amp;self, cookie_str: &amp;str) {
        let mut cookies = self.cookies.lock().unwrap();
        for pair in cookie_str.split(';') {
            let pair = pair.trim();
            if let Some((key, value)) = pair.split_once('=') {
                cookies.insert(key.to_string(), value.to_string());
            }
        }
    }

    pub fn set_auth(&amp;self, uid: &amp;str, token: &amp;str) {
        let mut cookies = self.cookies.lock().unwrap();
        cookies.insert("ngaPassportUid".to_string(), uid.to_string());
        cookies.insert("ngaPassportCid".to_string(), token.to_string());
    }

    pub fn clear_auth(&amp;self) {
        let mut cookies = self.cookies.lock().unwrap();
        cookies.clear();
        let mut guest_js = self.guest_js.lock().unwrap();
        *guest_js = None;
    }

    pub fn is_logged_in(&amp;self) -&gt; bool {
        let cookies = self.cookies.lock().unwrap();
        cookies.contains_key("ngaPassportUid") &amp;&amp; cookies.contains_key("ngaPassportCid")
    }

    fn cookie_header(&amp;self) -&gt; String {
        let cookies = self.cookies.lock().unwrap();
        cookies
            .iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::&lt;Vec&lt;_&gt;&gt;()
            .join("; ")
    }

    fn set_guest_js_if_needed(&amp;self, html: &amp;str) -&gt; bool {
        let re = match Regex::new(r"guestJs=([^;]+);") {
            Ok(r) =&gt; r,
            Err(_) =&gt; return false,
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

    async fn make_request(&amp;self, url: &amp;str, add_rand: bool) -&gt; Result&lt;String, ApiError&gt; {
        let mut url = url.to_string();
        if add_rand {
            let rand = rand::random::&lt;u32&gt;() % 900000 + 100000;
            if url.contains('?') {
                url.push_str(&amp;format!("&amp;rand={}", rand));
            } else {
                url.push_str(&amp;format!("?rand={}", rand));
            }
        }

        let mut headers = HeaderMap::new();
        headers.insert(USER_AGENT, HeaderValue::from_static(USER_AGENT));

        let cookie_header = self.cookie_header();
        if !cookie_header.is_empty() {
            headers.insert(
                COOKIE,
                HeaderValue::from_str(&amp;cookie_header).map_err(|_| ApiError {
                    message: "Invalid cookie header".to_string(),
                })?,
            );
        }

        let response = self
            .client
            .get(&amp;url)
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

        let (text, _, _) = GBK.decode(&amp;bytes);
        let html = text.to_string();

        if status.as_u16() == 403 {
            if self.set_guest_js_if_needed(&amp;html) {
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

    pub async fn fetch_user_page(&amp;self, uid: &amp;str, act: &amp;str) -&gt; Result&lt;String, ApiError&gt; {
        let url = if act.is_empty() {
            format!("https://bbs.nga.cn/nuke.php?func=ucp&amp;uid={}", uid)
        } else {
            format!(
                "https://bbs.nga.cn/nuke.php?func=ucp&amp;uid={}&amp;act={}",
                uid, act
            )
        };

        for attempt in 1..=3 {
            match self.make_request(&amp;url, attempt &gt; 1).await {
                Ok(html) =&gt; return Ok(html),
                Err(e) if attempt &lt; 3 =&gt; continue,
                Err(e) =&gt; return Err(e),
            }
        }

        Err(ApiError {
            message: "Failed after 3 attempts".to_string(),
        })
    }

    pub async fn fetch_thread(&amp;self, tid: &amp;str) -&gt; Result&lt;String, ApiError&gt; {
        let url = format!("https://bbs.nga.cn/read.php?tid={}&amp;__output=11", tid);

        for attempt in 1..=3 {
            match self.make_request(&amp;url, attempt &gt; 1).await {
                Ok(html) =&gt; return Ok(html),
                Err(e) if attempt &lt; 3 =&gt; continue,
                Err(e) =&gt; return Err(e),
            }
        }

        Err(ApiError {
            message: "Failed after 3 attempts".to_string(),
        })
    }
}

impl Default for NGAApiClient {
    fn default() -&gt; Self {
        Self::new()
    }
}
```

- [ ] **Step 2: Add rand dependency to Cargo.toml**

```toml
[dependencies]
# ... existing deps ...
rand = "0.8"
```

- [ ] **Step 3: Update src-tauri/src/main.rs to include api module**

```rust
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod models;
mod api;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|_app| {
            #[cfg(desktop)]
            {
                // Tray will be set up in a later task
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 4: Verify Cargo builds**

```bash
cd /Users/can.liu/Desktop/NGA/src-tauri
cargo check
```

Expected: No compile errors

- [ ] **Step 5: Commit**

```bash
cd /Users/can.liu/Desktop/NGA
git add src-tauri/src/api.rs src-tauri/src/main.rs src-tauri/Cargo.toml
git commit -m "feat: add NGA API client"
```

---

### Task 4: Rust Parser

**Files:**
- Create: `src-tauri/src/parser.rs`
- Modify: `src-tauri/src/main.rs`

**Interfaces:**
- Consumes: `models::UserActivity`, `models::ActivityType`
- Produces: `parse_user_activity(html: &amp;str, uid: &amp;str) -&gt; Vec&lt;UserActivity&gt;`

- [ ] **Step 1: Create src-tauri/src/parser.rs**

```rust
use crate::models::{ActivityType, UserActivity};
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;

fn strip_bbcode(s: &amp;str) -&gt; String {
    let mut result = s.to_string();

    let patterns = [
        (r"\[b\](.*?)\[/b\]", "$1"),
        (r"\[i\](.*?)\[/i\]", "$1"),
        (r"\[u\](.*?)\[/u\]", "$1"),
        (r"\[color[^\]]*\](.*?)\[/color\]", "$1"),
        (r"\[url[^\]]*\](.*?)\[/url\]", "$1"),
        (r"\[img[^\]]*\](.*?)\[/img\]", "[图片]"),
        (r"\[size[^\]]*\](.*?)\[/size\]", "$1"),
        (r"\[font[^\]]*\](.*?)\[/font\]", "$1"),
        (r"\[quote[^\]]*\](.*?)\[/quote\]", "$1"),
        (r"\[list[^\]]*\](.*?)\[/list\]", "$1"),
        (r"\[\*\]", "• "),
        (r"\[s\](.*?)\[/s\]", "$1"),
        (r"\[del\](.*?)\[/del\]", "$1"),
        (r"\[quote\](.*?)\[/quote\]", "$1"),
    ];

    for (pattern, replacement) in patterns.iter() {
        if let Ok(re) = Regex::new(pattern) {
            result = re.replace_all(&amp;result, *replacement).to_string();
        }
    }

    result = result.replace("&lt;br/&gt;", "\n");
    result = result.replace("&lt;br&gt;", "\n");
    result = result.replace("&amp;nbsp;", " ");

    result
}

fn parse_timestamp(time_str: &amp;str) -&gt; i64 {
    if time_str.is_empty() {
        return chrono::Utc::now().timestamp();
    }

    if let Ok(ts) = time_str.parse::&lt;i64&gt;() {
        return ts;
    }

    if let Ok(dt) =
        chrono::NaiveDateTime::parse_from_str(time_str, "%Y-%m-%d %H:%M:%S")
    {
        return dt.and_utc().timestamp();
    }

    chrono::Utc::now().timestamp();
}

fn parse_reply_to_activity(
    reply: &amp;Value,
    uid: &amp;str,
    pid: &amp;str,
) -&gt; UserActivity {
    let author = reply["author"].as_str().unwrap_or("").to_string();
    let content = strip_bbcode(reply["content"].as_str().unwrap_or(""));
    let subject = reply["subject"].as_str().unwrap_or("").to_string();

    let tid = reply["tid"]
        .as_str()
        .or_else(|| reply["tid"].as_i64().map(|i| i.to_string()).as_deref())
        .map(|s| s.to_string());

    let postdate = reply["postdate"].as_str().unwrap_or("").to_string();
    let forum = reply["forum"].as_str().map(|s| s.to_string());

    let timestamp = parse_timestamp(&amp;postdate);

    let title = if subject.is_empty() {
        content.chars().take(50).collect()
    } else {
        subject
    };

    UserActivity::new(
        uid.to_string(),
        if author.is_empty() { None } else { Some(author) },
        ActivityType::Reply,
        title,
        content,
        forum,
        tid,
        Some(pid.to_string()),
        timestamp,
        postdate,
    )
}

fn parse_topic_to_activity(
    topic: &amp;Value,
    uid: &amp;str,
    tid: &amp;str,
) -&gt; UserActivity {
    let author = topic["author"].as_str().unwrap_or("").to_string();
    let content = strip_bbcode(topic["content"].as_str().unwrap_or(""));
    let subject = topic["subject"].as_str().unwrap_or("").to_string();
    let postdate = topic["postdate"].as_str().unwrap_or("").to_string();
    let forum = topic["forum"].as_str().map(|s| s.to_string());

    let timestamp = parse_timestamp(&amp;postdate);

    UserActivity::new(
        uid.to_string(),
        if author.is_empty() { None } else { Some(author) },
        ActivityType::NewPost,
        subject,
        content,
        forum,
        Some(tid.to_string()),
        None,
        timestamp,
        postdate,
    )
}

fn extract_js_var(html: &amp;str, var_name: &amp;str) -&gt; Option&lt;Value&gt; {
    let patterns = [
        format!(r"var\s+{}\s*=\s*([^;]+);", var_name),
        format!(r"window\.{}\s*=\s*([^;]+);", var_name),
    ];

    for pattern in patterns.iter() {
        if let Ok(re) = Regex::new(pattern) {
            if let Some(captures) = re.captures(html) {
                if let Some(json_str) = captures.get(1) {
                    if let Ok(value) = serde_json::from_str::&lt;Value&gt;(json_str.as_str()) {
                        return Some(value);
                    }
                }
            }
        }
    }

    None
}

pub fn parse_user_activity(html: &amp;str, uid: &amp;str) -&gt; Vec&lt;UserActivity&gt; {
    let mut activities = Vec::new();

    if let Ok(json) = serde_json::from_str::&lt;Value&gt;(html) {
        if let Some(data) = json.get("data") {
            if let Some(replies) = data.get("__R").and_then(|r| r.as_object()) {
                for (pid, reply) in replies {
                    activities.push(parse_reply_to_activity(reply, uid, pid));
                }
            }

            if let Some(topics) = data.get("__T").and_then(|t| t.as_object()) {
                for (tid, topic) in topics {
                    activities.push(parse_topic_to_activity(topic, uid, tid));
                }
            }
        }
    }

    if activities.is_empty() {
        if let Some(topics) = extract_js_var(html, "__T").and_then(|t| t.as_object().cloned()) {
            for (tid, topic) in topics.iter() {
                activities.push(parse_topic_to_activity(topic, uid, tid));
            }
        }

        if let Some(replies) = extract_js_var(html, "__R").and_then(|r| r.as_object().cloned()) {
            for (pid, reply) in replies.iter() {
                activities.push(parse_reply_to_activity(reply, uid, pid));
            }
        }
    }

    if activities.is_empty() {
        activities.push(UserActivity::placeholder(uid.to_string()));
    }

    activities.sort_by(|a, b| b.timestamp.cmp(&amp;a.timestamp));
    activities
}
```

- [ ] **Step 2: Update src-tauri/src/main.rs to include parser module**

```rust
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod models;
mod api;
mod parser;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|_app| {
            #[cfg(desktop)]
            {
                // Tray will be set up in a later task
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 3: Verify Cargo builds**

```bash
cd /Users/can.liu/Desktop/NGA/src-tauri
cargo check
```

Expected: No compile errors

- [ ] **Step 4: Commit**

```bash
cd /Users/can.liu/Desktop/NGA
git add src-tauri/src/parser.rs src-tauri/src/main.rs
git commit -m "feat: add HTML/JSON parser"
```

---

### Task 5: Rust Storage

**Files:**
- Create: `src-tauri/src/storage.rs`
- Modify: `src-tauri/src/main.rs`

**Interfaces:**
- Produces: `Storage` struct for persisting config

- [ ] **Step 1: Create src-tauri/src/storage.rs**

```rust
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub monitored_user_ids: Vec&lt;String&gt;,
    pub refresh_interval: u32,
    pub auth_cookie: Option&lt;String&gt;,
    pub auth_uid: Option&lt;String&gt;,
    pub auth_token: Option&lt;String&gt;,
}

impl Default for Config {
    fn default() -&gt; Self {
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
    config: Arc&lt;Mutex&lt;Config&gt;&gt;,
    store_path: std::path::PathBuf,
}

impl Storage {
    pub fn new(store_path: std::path::PathBuf) -&gt; Self {
        let config = Self::load_from_file(&amp;store_path).unwrap_or_default();
        Self {
            config: Arc::new(Mutex::new(config)),
            store_path,
        }
    }

    fn load_from_file(path: &amp;std::path::Path) -&gt; Option&lt;Config&gt; {
        if !path.exists() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            return None;
        }

        let content = match std::fs::read_to_string(path) {
            Ok(c) =&gt; c,
            Err(_) =&gt; return None,
        };

        serde_json::from_str(&amp;content).ok()
    }

    fn save_to_file(&amp;self) {
        let config = self.config.lock().unwrap();
        if let Ok(json) = serde_json::to_string_pretty(&amp;*config) {
            let _ = std::fs::write(&amp;self.store_path, json);
        }
    }

    pub fn get_monitored_user_ids(&amp;self) -&gt; Vec&lt;String&gt; {
        self.config.lock().unwrap().monitored_user_ids.clone()
    }

    pub fn add_monitored_user(&amp;self, uid: String) {
        let mut config = self.config.lock().unwrap();
        if !config.monitored_user_ids.contains(&amp;uid) {
            config.monitored_user_ids.push(uid);
            drop(config);
            self.save_to_file();
        }
    }

    pub fn remove_monitored_user(&amp;self, uid: &amp;str) {
        let mut config = self.config.lock().unwrap();
        config.monitored_user_ids.retain(|id| id != uid);
        drop(config);
        self.save_to_file();
    }

    pub fn get_refresh_interval(&amp;self) -&gt; u32 {
        self.config.lock().unwrap().refresh_interval
    }

    pub fn set_refresh_interval(&amp;self, interval: u32) {
        let mut config = self.config.lock().unwrap();
        config.refresh_interval = interval.clamp(30, 600);
        drop(config);
        self.save_to_file();
    }

    pub fn get_auth_cookie(&amp;self) -&gt; Option&lt;String&gt; {
        self.config.lock().unwrap().auth_cookie.clone()
    }

    pub fn set_auth_cookie(&amp;self, cookie: String) {
        let mut config = self.config.lock().unwrap();
        config.auth_cookie = Some(cookie);
        drop(config);
        self.save_to_file();
    }

    pub fn get_auth_uid(&amp;self) -&gt; Option&lt;String&gt; {
        self.config.lock().unwrap().auth_uid.clone()
    }

    pub fn get_auth_token(&amp;self) -&gt; Option&lt;String&gt; {
        self.config.lock().unwrap().auth_token.clone()
    }

    pub fn set_auth(&amp;self, uid: String, token: String, cookie: Option&lt;String&gt;) {
        let mut config = self.config.lock().unwrap();
        config.auth_uid = Some(uid);
        config.auth_token = Some(token);
        if let Some(c) = cookie {
            config.auth_cookie = Some(c);
        }
        drop(config);
        self.save_to_file();
    }

    pub fn clear_auth(&amp;self) {
        let mut config = self.config.lock().unwrap();
        config.auth_cookie = None;
        config.auth_uid = None;
        config.auth_token = None;
        drop(config);
        self.save_to_file();
    }

    pub fn is_logged_in(&amp;self) -&gt; bool {
        let config = self.config.lock().unwrap();
        config.auth_uid.is_some() &amp;&amp; config.auth_token.is_some()
            || config.auth_cookie.is_some()
    }
}
```

- [ ] **Step 2: Update src-tauri/src/main.rs to include storage module**

```rust
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod models;
mod api;
mod parser;
mod storage;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|_app| {
            #[cfg(desktop)]
            {
                // Tray will be set up in a later task
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 3: Verify Cargo builds**

```bash
cd /Users/can.liu/Desktop/NGA/src-tauri
cargo check
```

Expected: No compile errors

- [ ] **Step 4: Commit**

```bash
cd /Users/can.liu/Desktop/NGA
git add src-tauri/src/storage.rs src-tauri/src/main.rs
git commit -m "feat: add storage for config persistence"
```

---

### Task 6: Tauri Commands

**Files:**
- Modify: `src-tauri/src/main.rs`
- Create: `src-tauri/src/commands.rs`

**Interfaces:**
- Consumes: `api::NGAApiClient`, `parser::parse_user_activity`, `storage::Storage`, `models::UserActivity`
- Produces: Tauri invoke commands for frontend

- [ ] **Step 1: Create src-tauri/src/commands.rs**

```rust
use crate::api::NGAApiClient;
use crate::models::UserActivity;
use crate::parser::parse_user_activity;
use crate::storage::Storage;
use std::sync::Arc;
use tauri::State;

pub struct AppState {
    pub api: Arc&lt;NGAApiClient&gt;,
    pub storage: Arc&lt;Storage&gt;,
}

#[tauri::command]
pub async fn load_user(uid: String, state: State&lt;'_, AppState&gt;) -&gt; Vec&lt;UserActivity&gt; {
    match state.api.fetch_user_page(&amp;uid, "reply").await {
        Ok(html) =&gt; parse_user_activity(&amp;html, &amp;uid),
        Err(_) =&gt; vec![UserActivity::placeholder(uid)],
    }
}

#[tauri::command]
pub async fn load_all(state: State&lt;'_, AppState&gt;) -&gt; Vec&lt;UserActivity&gt; {
    let uids = state.storage.get_monitored_user_ids();
    let mut all_activities = Vec::new();

    for uid in uids {
        if let Ok(html) = state.api.fetch_user_page(&amp;uid, "reply").await {
            let activities = parse_user_activity(&amp;html, &amp;uid);
            all_activities.extend(activities);
        }
    }

    all_activities.sort_by(|a, b| b.timestamp.cmp(&amp;a.timestamp));
    all_activities
}

#[tauri::command]
pub fn set_auth_cookie(cookie: String, state: State&lt;'_, AppState&gt;) {
    state.api.set_auth_cookie(&amp;cookie);
    state.storage.set_auth_cookie(cookie);
}

#[tauri::command]
pub fn set_auth(uid: String, token: String, state: State&lt;'_, AppState&gt;) {
    state.api.set_auth(&amp;uid, &amp;token);
    state.storage.set_auth(uid, token, None);
}

#[tauri::command]
pub fn logout(state: State&lt;'_, AppState&gt;) {
    state.api.clear_auth();
    state.storage.clear_auth();
}

#[tauri::command]
pub fn open_in_browser(url: String) {
    let _ = open::that(url);
}

#[tauri::command]
pub fn get_monitored_users(state: State&lt;'_, AppState&gt;) -&gt; Vec&lt;String&gt; {
    state.storage.get_monitored_user_ids()
}

#[tauri::command]
pub fn add_monitored_user(uid: String, state: State&lt;'_, AppState&gt;) {
    state.storage.add_monitored_user(uid);
}

#[tauri::command]
pub fn remove_monitored_user(uid: String, state: State&lt;'_, AppState&gt;) {
    state.storage.remove_monitored_user(&amp;uid);
}

#[tauri::command]
pub fn get_refresh_interval(state: State&lt;'_, AppState&gt;) -&gt; u32 {
    state.storage.get_refresh_interval()
}

#[tauri::command]
pub fn set_refresh_interval(seconds: u32, state: State&lt;'_, AppState&gt;) {
    state.storage.set_refresh_interval(seconds);
}

#[tauri::command]
pub fn get_login_status(state: State&lt;'_, AppState&gt;) -&gt; bool {
    state.api.is_logged_in() || state.storage.is_logged_in()
}
```

- [ ] **Step 2: Add open dependency to Cargo.toml**

```toml
[dependencies]
# ... existing deps ...
open = "5"
```

- [ ] **Step 3: Update src-tauri/src/main.rs with commands and state management**

```rust
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod models;
mod api;
mod parser;
mod storage;
mod commands;

use commands::*;
use std::sync::Arc;

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|app| {
            let app_handle = app.handle().clone();

            let store_path = app_handle
                .path()
                .app_data_dir()
                .map(|mut p| {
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
                api.set_auth_cookie(&amp;cookie);
            }
            if let (Some(uid), Some(token)) = (storage.get_auth_uid(), storage.get_auth_token()) {
                api.set_auth(&amp;uid, &amp;token);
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
```

- [ ] **Step 4: Verify Cargo builds**

```bash
cd /Users/can.liu/Desktop/NGA/src-tauri
cargo check
```

Expected: No compile errors

- [ ] **Step 5: Commit**

```bash
cd /Users/can.liu/Desktop/NGA
git add src-tauri/src/commands.rs src-tauri/src/main.rs src-tauri/Cargo.toml
git commit -m "feat: add Tauri commands"
```

---

### Task 7: Tray Icon Implementation

**Files:**
- Create: `src-tauri/src/tray.rs`
- Modify: `src-tauri/src/main.rs`

**Interfaces:**
- Produces: Tray icon with menu and click handlers

- [ ] **Step 1: Create src-tauri/src/tray.rs**

```rust
use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::AppHandle;
use tauri::Manager;

pub fn setup_tray(app: &amp;AppHandle) -&gt; tauri::Result&lt;()&gt; {
    let show_window_item = MenuItemBuilder::with_id("show_window", "显示窗口").build(app)?;
    let refresh_item = MenuItemBuilder::with_id("refresh", "立即刷新").build(app)?;
    let settings_item = MenuItemBuilder::with_id("settings", "设置").build(app)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItemBuilder::with_id("quit", "退出").build(app)?;

    let menu = MenuBuilder::new(app)
        .item(&amp;show_window_item)
        .item(&amp;separator)
        .item(&amp;refresh_item)
        .item(&amp;settings_item)
        .item(&amp;separator)
        .item(&amp;quit_item)
        .build()?;

    let _tray = TrayIconBuilder::new()
        .menu(&amp;menu)
        .menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            "show_window" =&gt; {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "refresh" =&gt; {
                let _ = app.emit("refresh", ());
            }
            "settings" =&gt; {
                let _ = app.emit("show-settings", ());
            }
            "quit" =&gt; {
                app.exit(0);
            }
            _ =&gt; {}
        })
        .on_tray_icon_event(|tray, event| match event {
            tauri::tray::TrayIconEvent::Click {
                button: tauri::tray::MouseButton::Left,
                button_state: tauri::tray::MouseButtonState::Up,
                ..
            } =&gt; {
                if let Some(window) = tray.app_handle().get_webview_window("main") {
                    if window.is_visible().unwrap_or(false) {
                        let _ = window.hide();
                    } else {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
            }
            _ =&gt; {}
        })
        .title("NGA")
        .tooltip("NGA 用户动态")
        .build(app)?;

    Ok(())
}
```

- [ ] **Step 2: Update src-tauri/src/main.rs to include tray setup**

```rust
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod models;
mod api;
mod parser;
mod storage;
mod commands;
mod tray;

use commands::*;
use std::sync::Arc;

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|app| {
            let app_handle = app.handle().clone();

            let store_path = app_handle
                .path()
                .app_data_dir()
                .map(|mut p| {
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
                api.set_auth_cookie(&amp;cookie);
            }
            if let (Some(uid), Some(token)) = (storage.get_auth_uid(), storage.get_auth_token()) {
                api.set_auth(&amp;uid, &amp;token);
            }

            app.manage(AppState { api, storage });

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
            get_login_status
        ]);

    app.run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 3: Update tauri.conf.json to enable tray and set window label**

```json
{
  "app": {
    "windows": [
      {
        "title": "NGA 用户动态",
        "width": 480,
        "height": 560,
        "resizable": false,
        "visible": false,
        "decorations": true,
        "label": "main"
      }
    ],
    "security": {
      "csp": null
    },
    "macOSPrivateApi": true,
    "macOSActivationPolicy": "accessory"
  }
}
```

- [ ] **Step 4: Create a simple icon placeholder**

```bash
cd /Users/can.liu/Desktop/NGA
cat &gt; src-tauri/icons/icon.txt &lt;&lt; 'EOF'
NGA icon placeholder - replace with actual .png/.icns files
EOF
```

- [ ] **Step 5: Verify Cargo builds**

```bash
cd /Users/can.liu/Desktop/NGA/src-tauri
cargo check
```

Expected: No compile errors

- [ ] **Step 6: Commit**

```bash
cd /Users/can.liu/Desktop/NGA
git add src-tauri/src/tray.rs src-tauri/src/main.rs src-tauri/tauri.conf.json src-tauri/icons/icon.txt
git commit -m "feat: add tray icon with menu"
```

---

### Task 8: Frontend Type Bindings and Store

**Files:**
- Create: `src-ui/lib/bindings.ts`
- Create: `src-ui/lib/store.ts`

**Interfaces:**
- Consumes: Tauri invoke API
- Produces: Type-safe bindings and Zustand store

- [ ] **Step 1: Create src-ui/lib/bindings.ts**

```typescript
import { invoke } from '@tauri-apps/api/core';

export type ActivityType = 'NewPost' | 'Reply';

export interface UserActivity {
  id: string;
  uid: string;
  username?: string;
  type: ActivityType;
  title: string;
  content: string;
  forumName?: string;
  tid?: string;
  pid?: string;
  timestamp: number;
  rawTime: string;
}

export async function loadUser(uid: string): Promise&lt;UserActivity[]&gt; {
  return invoke&lt;UserActivity[]&gt;('load_user', { uid });
}

export async function loadAll(): Promise&lt;UserActivity[]&gt; {
  return invoke&lt;UserActivity[]&gt;('load_all');
}

export async function setAuthCookie(cookie: string): Promise&lt;void&gt; {
  return invoke('set_auth_cookie', { cookie });
}

export async function setAuth(uid: string, token: string): Promise&lt;void&gt; {
  return invoke('set_auth', { uid, token });
}

export async function logout(): Promise&lt;void&gt; {
  return invoke('logout');
}

export async function openInBrowser(url: string): Promise&lt;void&gt; {
  return invoke('open_in_browser', { url });
}

export async function getMonitoredUsers(): Promise&lt;string[]&gt; {
  return invoke&lt;string[]&gt;('get_monitored_users');
}

export async function addMonitoredUser(uid: string): Promise&lt;void&gt; {
  return invoke('add_monitored_user', { uid });
}

export async function removeMonitoredUser(uid: string): Promise&lt;void&gt; {
  return invoke('remove_monitored_user', { uid });
}

export async function getRefreshInterval(): Promise&lt;number&gt; {
  return invoke&lt;number&gt;('get_refresh_interval');
}

export async function setRefreshInterval(seconds: number): Promise&lt;void&gt; {
  return invoke('set_refresh_interval', { seconds });
}

export async function getLoginStatus(): Promise&lt;boolean&gt; {
  return invoke&lt;boolean&gt;('get_login_status');
}
```

- [ ] **Step 2: Create src-ui/lib/store.ts**

```typescript
import { create } from 'zustand';
import {
  UserActivity,
  loadAll,
  getMonitoredUsers,
  getRefreshInterval,
  getLoginStatus,
  logout as logoutApi,
  addMonitoredUser as addMonitoredUserApi,
  removeMonitoredUser as removeMonitoredUserApi,
  setRefreshInterval as setRefreshIntervalApi,
  openInBrowser,
} from './bindings';

interface AppState {
  activities: UserActivity[];
  monitoredUsers: string[];
  refreshInterval: number;
  isLoggedIn: boolean;
  isLoading: boolean;
  showSettings: boolean;
  showLogin: boolean;
  error: string | null;

  loadActivities: () =&gt; Promise&lt;void&gt;;
  loadMonitoredUsers: () =&gt; Promise&lt;void&gt;;
  loadSettings: () =&gt; Promise&lt;void&gt;;
  loadLoginStatus: () =&gt; Promise&lt;void&gt;;
  setShowSettings: (show: boolean) =&gt; void;
  setShowLogin: (show: boolean) =&gt; void;
  addMonitoredUser: (uid: string) =&gt; Promise&lt;void&gt;;
  removeMonitoredUser: (uid: string) =&gt; Promise&lt;void&gt;;
  setRefreshInterval: (seconds: number) =&gt; Promise&lt;void&gt;;
  logout: () =&gt; Promise&lt;void&gt;;
  openActivity: (activity: UserActivity) =&gt; Promise&lt;void&gt;;
  openUserProfile: (uid: string) =&gt; Promise&lt;void&gt;;
}

export const useAppStore = create&lt;AppState&gt;((set, get) =&gt; ({
  activities: [],
  monitoredUsers: [],
  refreshInterval: 60,
  isLoggedIn: false,
  isLoading: false,
  showSettings: false,
  showLogin: false,
  error: null,

  loadActivities: async () =&gt; {
    set({ isLoading: true, error: null });
    try {
      const activities = await loadAll();
      set({ activities, isLoading: false });
    } catch (error) {
      set({ error: String(error), isLoading: false });
    }
  },

  loadMonitoredUsers: async () =&gt; {
    try {
      const users = await getMonitoredUsers();
      set({ monitoredUsers: users });
    } catch (error) {
      console.error('Failed to load monitored users:', error);
    }
  },

  loadSettings: async () =&gt; {
    try {
      const interval = await getRefreshInterval();
      set({ refreshInterval: interval });
    } catch (error) {
      console.error('Failed to load settings:', error);
    }
  },

  loadLoginStatus: async () =&gt; {
    try {
      const loggedIn = await getLoginStatus();
      set({ isLoggedIn: loggedIn });
    } catch (error) {
      console.error('Failed to load login status:', error);
    }
  },

  setShowSettings: (show: boolean) =&gt; set({ showSettings: show }),
  setShowLogin: (show: boolean) =&gt; set({ showLogin: show }),

  addMonitoredUser: async (uid: string) =&gt; {
    await addMonitoredUserApi(uid);
    await get().loadMonitoredUsers();
    await get().loadActivities();
  },

  removeMonitoredUser: async (uid: string) =&gt; {
    await removeMonitoredUserApi(uid);
    await get().loadMonitoredUsers();
    await get().loadActivities();
  },

  setRefreshInterval: async (seconds: number) =&gt; {
    await setRefreshIntervalApi(seconds);
    set({ refreshInterval: seconds });
  },

  logout: async () =&gt; {
    await logoutApi();
    set({ isLoggedIn: false, activities: [] });
  },

  openActivity: async (activity: UserActivity) =&gt; {
    let url = 'https://bbs.nga.cn/';
    if (activity.tid) {
      url = `https://bbs.nga.cn/read.php?tid=${activity.tid}`;
      if (activity.pid) {
        url += `&amp;pid=${activity.pid}`;
      }
    } else if (activity.uid) {
      url = `https://bbs.nga.cn/nuke.php?func=ucp&amp;uid=${activity.uid}`;
    }
    await openInBrowser(url);
  },

  openUserProfile: async (uid: string) =&gt; {
    const url = `https://bbs.nga.cn/nuke.php?func=ucp&amp;uid=${uid}`;
    await openInBrowser(url);
  },
}));
```

- [ ] **Step 3: Commit**

```bash
cd /Users/can.liu/Desktop/NGA
git add src-ui/lib/bindings.ts src-ui/lib/store.ts
git commit -m "feat: add frontend bindings and Zustand store"
```

---

### Task 9: React UI Components

**Files:**
- Create: `src-ui/components/ActivityItem.tsx`
- Create: `src-ui/components/Content.tsx`
- Create: `src-ui/components/Settings.tsx`
- Create: `src-ui/components/LoginWebView.tsx`
- Create: `src-ui/App.tsx`
- Modify: `src-ui/main.tsx`

**Interfaces:**
- Consumes: `useAppStore`, bindings
- Produces: Full UI for the app

- [ ] **Step 1: Create src-ui/components/ActivityItem.tsx**

```tsx
import { UserActivity } from '../lib/bindings';
import { useAppStore } from '../lib/store';
import { MessageSquare, FileText } from 'lucide-react';

interface ActivityItemProps {
  activity: UserActivity;
}

function relativeTime(timestamp: number): string {
  const now = Date.now() / 1000;
  const diff = now - timestamp;

  if (diff &lt; 60) return '刚刚';
  if (diff &lt; 3600) return `${Math.floor(diff / 60)} 分钟前`;
  if (diff &lt; 86400) return `${Math.floor(diff / 3600)} 小时前`;
  return `${Math.floor(diff / 86400)} 天前`;
}

export function ActivityItem({ activity }: ActivityItemProps) {
  const openActivity = useAppStore(state =&gt; state.openActivity);

  const isNewPost = activity.type === 'NewPost';
  const icon = isNewPost ? &lt;FileText className="w-4 h-4 text-blue-500" /&gt; : &lt;MessageSquare className="w-4 h-4 text-green-500" /&gt;;
  const tagText = isNewPost ? '主题' : '回复';
  const tagBg = isNewPost ? 'bg-blue-100 text-blue-800' : 'bg-green-100 text-green-800';

  return (
    &lt;button
      onClick={() =&gt; openActivity(activity)}
      className="w-full text-left p-3 hover:bg-gray-50 transition-colors border-b border-gray-100 last:border-0"
    &gt;
      &lt;div className="flex items-start gap-2"&gt;
        {icon}
        &lt;div className="flex-1 min-w-0"&gt;
          &lt;div className="flex items-center gap-2 mb-1"&gt;
            &lt;span className={`text-xs px-2 py-0.5 rounded ${tagBg}`}&gt;
              {tagText}
            &lt;/span&gt;
            {activity.forumName &amp;&amp; (
              &lt;span className="text-xs text-gray-500"&gt;{activity.forumName}&lt;/span&gt;
            )}
            &lt;span className="text-xs text-gray-400 ml-auto"&gt;
              {relativeTime(activity.timestamp)}
            &lt;/span&gt;
          &lt;/div&gt;
          {activity.title &amp;&amp; (
            &lt;h4 className="font-medium text-gray-900 mb-1 line-clamp-2"&gt;
              {activity.title}
            &lt;/h4&gt;
          )}
          &lt;p className="text-sm text-gray-600 line-clamp-3"&gt;
            {activity.content}
          &lt;/p&gt;
          &lt;div className="flex items-center gap-2 mt-2 text-xs text-gray-400"&gt;
            &lt;span&gt;UID: {activity.uid}&lt;/span&gt;
            {activity.username &amp;&amp; &lt;span&gt;{activity.username}&lt;/span&gt;}
          &lt;/div&gt;
        &lt;/div&gt;
      &lt;/div&gt;
    &lt;/button&gt;
  );
}
```

- [ ] **Step 2: Create src-ui/components/Content.tsx**

```tsx
import { useEffect } from 'react';
import { useAppStore } from '../lib/store';
import { ActivityItem } from './ActivityItem';
import { RefreshCw, Settings, LogIn, LogOut, Loader2, Inbox } from 'lucide-react';
import { listen } from '@tauri-apps/api/event';

export function Content() {
  const {
    activities,
    monitoredUsers,
    isLoggedIn,
    isLoading,
    loadActivities,
    loadMonitoredUsers,
    loadSettings,
    loadLoginStatus,
    setShowSettings,
    setShowLogin,
    logout,
    refreshInterval,
  } = useAppStore();

  useEffect(() =&gt; {
    loadMonitoredUsers();
    loadSettings();
    loadLoginStatus();
    loadActivities();
  }, []);

  useEffect(() =&gt; {
    const unlistenPromise = listen('refresh', () =&gt; {
      loadActivities();
    });
    return () =&gt; {
      unlistenPromise.then(unlisten =&gt; unlisten());
    };
  }, []);

  useEffect(() =&gt; {
    const intervalMs = refreshInterval * 1000;
    const timer = setInterval(() =&gt; {
      loadActivities();
    }, intervalMs);
    return () =&gt; clearInterval(timer);
  }, [refreshInterval]);

  const showEmptyState = activities.length === 0;
  const showLoginPrompt = showEmptyState &amp;&amp; !isLoggedIn &amp;&amp; monitoredUsers.length &gt; 0;
  const showNoUsersPrompt = showEmptyState &amp;&amp; monitoredUsers.length === 0;

  return (
    &lt;div className="flex flex-col h-full bg-white"&gt;
      &lt;div className="flex items-center justify-between px-4 py-3 border-b border-gray-200"&gt;
        &lt;h1 className="text-lg font-semibold text-gray-900"&gt;NGA 用户动态&lt;/h1&gt;
        &lt;div className="flex items-center gap-2"&gt;
          &lt;div className={`w-2 h-2 rounded-full ${isLoggedIn ? 'bg-green-500' : 'bg-orange-500'}`} /&gt;
          &lt;span className="text-xs text-gray-500"&gt;
            {isLoggedIn ? '已登录' : '未登录'}
          &lt;/span&gt;
        &lt;/div&gt;
      &lt;/div&gt;

      &lt;div className="flex-1 overflow-auto"&gt;
        {isLoading &amp;&amp; activities.length === 0 ? (
          &lt;div className="flex flex-col items-center justify-center h-full text-gray-500"&gt;
            &lt;Loader2 className="w-8 h-8 animate-spin mb-2" /&gt;
            &lt;span&gt;加载中...&lt;/span&gt;
          &lt;/div&gt;
        ) : showNoUsersPrompt ? (
          &lt;div className="flex flex-col items-center justify-center h-full text-gray-500 p-6 text-center"&gt;
            &lt;Inbox className="w-12 h-12 mb-4 text-gray-300" /&gt;
            &lt;h3 className="text-lg font-medium text-gray-700 mb-1"&gt;暂无监控用户&lt;/h3&gt;
            &lt;p className="text-sm"&gt;点击「设置」添加要监控的用户 ID&lt;/p&gt;
          &lt;/div&gt;
        ) : showLoginPrompt ? (
          &lt;div className="flex flex-col items-center justify-center h-full text-gray-500 p-6 text-center"&gt;
            &lt;Inbox className="w-12 h-12 mb-4 text-gray-300" /&gt;
            &lt;h3 className="text-lg font-medium text-gray-700 mb-1"&gt;需要登录&lt;/h3&gt;
            &lt;p className="text-sm mb-4"&gt;点击「登录」使用 NGA App 扫码登录&lt;/p&gt;
            &lt;button
              onClick={() =&gt; loadActivities()}
              className="flex items-center gap-2 px-4 py-2 bg-blue-500 text-white rounded-lg hover:bg-blue-600 transition-colors"
            &gt;
              &lt;RefreshCw className="w-4 h-4" /&gt;
              刷新
            &lt;/button&gt;
          &lt;/div&gt;
        ) : showEmptyState ? (
          &lt;div className="flex flex-col items-center justify-center h-full text-gray-500 p-6 text-center"&gt;
            &lt;Inbox className="w-12 h-12 mb-4 text-gray-300" /&gt;
            &lt;h3 className="text-lg font-medium text-gray-700 mb-1"&gt;暂无内容&lt;/h3&gt;
            &lt;p className="text-sm"&gt;监控用户的发帖/回复将显示在这里&lt;/p&gt;
            &lt;button
              onClick={() =&gt; loadActivities()}
              className="flex items-center gap-2 px-4 py-2 bg-blue-500 text-white rounded-lg hover:bg-blue-600 transition-colors mt-4"
            &gt;
              &lt;RefreshCw className="w-4 h-4" /&gt;
              刷新
            &lt;/button&gt;
          &lt;/div&gt;
        ) : (
          &lt;div&gt;
            {activities.map(activity =&gt; (
              &lt;ActivityItem key={activity.id} activity={activity} /&gt;
            ))}
          &lt;/div&gt;
        )}
      &lt;/div&gt;

      &lt;div className="flex items-center justify-between px-4 py-3 border-t border-gray-200 bg-gray-50"&gt;
        {isLoggedIn ? (
          &lt;button
            onClick={logout}
            className="flex items-center gap-2 px-3 py-1.5 text-sm text-gray-600 hover:text-gray-800 hover:bg-gray-100 rounded-lg transition-colors"
          &gt;
            &lt;LogOut className="w-4 h-4" /&gt;
            退出
          &lt;/button&gt;
        ) : (
          &lt;button
            onClick={() =&gt; setShowLogin(true)}
            className="flex items-center gap-2 px-3 py-1.5 text-sm text-gray-600 hover:text-gray-800 hover:bg-gray-100 rounded-lg transition-colors"
          &gt;
            &lt;LogIn className="w-4 h-4" /&gt;
            登录
          &lt;/button&gt;
        )}

        &lt;div className="flex items-center gap-2"&gt;
          {isLoading ? (
            &lt;Loader2 className="w-4 h-4 animate-spin text-gray-400" /&gt;
          ) : (
            &lt;button
              onClick={loadActivities()}
              className="p-1.5 text-gray-500 hover:text-gray-700 hover:bg-gray-200 rounded-lg transition-colors"
            &gt;
              &lt;RefreshCw className="w-4 h-4" /&gt;
            &lt;/button&gt;
          )}

          &lt;button
            onClick={() =&gt; setShowSettings(true)}
            className="flex items-center gap-2 px-3 py-1.5 text-sm text-gray-600 hover:text-gray-800 hover:bg-gray-100 rounded-lg transition-colors"
          &gt;
            &lt;Settings className="w-4 h-4" /&gt;
            设置
          &lt;/button&gt;
        &lt;/div&gt;
      &lt;/div&gt;
    &lt;/div&gt;
  );
}
```

- [ ] **Step 3: Create src-ui/components/Settings.tsx**

```tsx
import { useState } from 'react';
import { useAppStore } from '../lib/store';
import { X, CheckCircle, XCircle, Trash2, ExternalLink } from 'lucide-react';

interface SettingsProps {
  onClose: () =&gt; void;
}

export function Settings({ onClose }: SettingsProps) {
  const {
    monitoredUsers,
    refreshInterval,
    isLoggedIn,
    addMonitoredUser,
    removeMonitoredUser,
    setRefreshInterval,
    openUserProfile,
  } = useAppStore();

  const [newUserId, setNewUserId] = useState('');

  const handleAddUser = () =&gt; {
    const uid = newUserId.trim();
    if (uid) {
      addMonitoredUser(uid);
      setNewUserId('');
    }
  };

  return (
    &lt;div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50"&gt;
      &lt;div className="bg-white rounded-lg shadow-xl w-full max-w-md overflow-hidden"&gt;
        &lt;div className="flex items-center justify-between px-4 py-3 border-b border-gray-200"&gt;
          &lt;h2 className="text-lg font-semibold text-gray-900"&gt;设置&lt;/h2&gt;
          &lt;button
            onClick={onClose}
            className="p-1 hover:bg-gray-100 rounded transition-colors"
          &gt;
            &lt;X className="w-5 h-5 text-gray-500" /&gt;
          &lt;/button&gt;
        &lt;/div&gt;

        &lt;div className="p-4 space-y-6 max-h-[400px] overflow-auto"&gt;
          &lt;div className="flex items-center gap-3 p-3 bg-gray-50 rounded-lg"&gt;
            {isLoggedIn ? (
              &lt;CheckCircle className="w-5 h-5 text-green-500" /&gt;
            ) : (
              &lt;XCircle className="w-5 h-5 text-gray-400" /&gt;
            )}
            &lt;span className="text-sm text-gray-700"&gt;
              {isLoggedIn ? '已登录' : '未登录'}
            &lt;/span&gt;
            {!isLoggedIn &amp;&amp; (
              &lt;span className="text-xs text-gray-500 ml-auto"&gt;
                需要登录才能查看用户动态
              &lt;/span&gt;
            )}
          &lt;/div&gt;

          &lt;div&gt;
            &lt;h3 className="text-sm font-medium text-gray-900 mb-3"&gt;监控的用户 ID&lt;/h3&gt;
            &lt;div className="space-y-2 mb-3"&gt;
              {monitoredUsers.map(uid =&gt; (
                &lt;div key={uid} className="flex items-center gap-2 p-2 bg-gray-50 rounded-lg"&gt;
                  &lt;span className="text-sm text-gray-700 flex-1"&gt;{uid}&lt;/span&gt;
                  &lt;button
                    onClick={() =&gt; openUserProfile(uid)}
                    className="p-1 text-blue-500 hover:text-blue-600 hover:bg-blue-50 rounded"
                  &gt;
                    &lt;ExternalLink className="w-4 h-4" /&gt;
                  &lt;/button&gt;
                  &lt;button
                    onClick={() =&gt; removeMonitoredUser(uid)}
                    className="p-1 text-red-500 hover:text-red-600 hover:bg-red-50 rounded"
                  &gt;
                    &lt;Trash2 className="w-4 h-4" /&gt;
                  &lt;/button&gt;
                &lt;/div&gt;
              ))}
            &lt;/div&gt;
            &lt;div className="flex gap-2"&gt;
              &lt;input
                type="text"
                value={newUserId}
                onChange={e =&gt; setNewUserId(e.target.value)}
                placeholder="输入用户 ID"
                onKeyDown={e =&gt; e.key === 'Enter' &amp;&amp; handleAddUser()}
                className="flex-1 px-3 py-2 border border-gray-300 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
              /&gt;
              &lt;button
                onClick={handleAddUser}
                disabled={!newUserId.trim()}
                className="px-4 py-2 bg-blue-500 text-white rounded-lg text-sm hover:bg-blue-600 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
              &gt;
                添加
              &lt;/button&gt;
            &lt;/div&gt;
          &lt;/div&gt;

          &lt;div&gt;
            &lt;h3 className="text-sm font-medium text-gray-900 mb-3"&gt;刷新间隔&lt;/h3&gt;
            &lt;div className="flex items-center gap-3"&gt;
              &lt;input
                type="range"
                min={30}
                max={600}
                step={10}
                value={refreshInterval}
                onChange={e =&gt; setRefreshInterval(Number(e.target.value))}
                className="flex-1"
              /&gt;
              &lt;span className="text-sm text-gray-600 w-20 text-right"&gt;
                每 {refreshInterval} 秒
              &lt;/span&gt;
            &lt;/div&gt;
          &lt;/div&gt;

          &lt;div className="pt-4 border-t border-gray-200"&gt;
            &lt;h3 className="text-sm font-medium text-gray-900 mb-1"&gt;说明&lt;/h3&gt;
            &lt;p className="text-sm text-gray-600 mb-1"&gt;如何获取用户 ID：&lt;/p&gt;
            &lt;p className="text-sm text-gray-500"&gt;
              1. 在 NGA 论坛点击用户头像进入用户主页&lt;br /&gt;
              2. URL 中 uid= 后面的数字就是用户 ID
            &lt;/p&gt;
          &lt;/div&gt;
        &lt;/div&gt;
      &lt;/div&gt;
    &lt;/div&gt;
  );
}
```

- [ ] **Step 4: Create src-ui/components/LoginWebView.tsx (simplified without webview plugin dependency initially)**

```tsx
import { useEffect } from 'react';
import { useAppStore } from '../lib/store';
import { setAuthCookie, setAuth } from '../lib/bindings';
import { X } from 'lucide-react';

interface LoginWebViewProps {
  onClose: () =&gt; void;
}

export function LoginWebView({ onClose }: LoginWebViewProps) {
  const { loadLoginStatus, loadActivities } = useAppStore();

  // Note: Full webview integration requires the tauri-plugin-webview
  // For now, this is a placeholder that instructs the user
  // The complete implementation would use the webview plugin to embed NGA login page

  const handleManualCookieInput = async () => {
    const cookie = prompt('请输入 Cookie (从浏览器复制)：');
    if (cookie) {
      await setAuthCookie(cookie);
      await loadLoginStatus();
      await loadActivities();
      onClose();
    }
  };

  return (
    &lt;div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50"&gt;
      &lt;div className="bg-white rounded-lg shadow-xl w-full max-w-2xl overflow-hidden"&gt;
        &lt;div className="flex items-center justify-between px-4 py-3 border-b border-gray-200"&gt;
          &lt;div&gt;
            &lt;h2 className="text-lg font-semibold text-gray-900"&gt;登录 NGA&lt;/h2&gt;
            &lt;p className="text-xs text-gray-500 mt-0.5"&gt;请按说明登录后，Cookie 将自动保存&lt;/p&gt;
          &lt;/div&gt;
          &lt;button
            onClick={onClose}
            className="p-1 hover:bg-gray-100 rounded transition-colors"
          &gt;
            &lt;X className="w-5 h-5 text-gray-500" /&gt;
          &lt;/button&gt;
        &lt;/div&gt;

        &lt;div className="p-6"&gt;
          &lt;div className="bg-gray-50 p-4 rounded-lg mb-4"&gt;
            &lt;h3 className="font-medium text-gray-900 mb-2"&gt;登录步骤：&lt;/h3&gt;
            &lt;ol className="text-sm text-gray-600 space-y-1 list-decimal list-inside"&gt;
              &lt;li&gt;在浏览器中打开 &lt;a href="https://bbs.nga.cn/nuke.php?__lib=login&amp;__act=account" target="_blank" className="text-blue-500 underline"&gt;https://bbs.nga.cn/nuke.php?__lib=login&amp;__act=account&lt;/a&gt;&lt;/li&gt;
              &lt;li&gt;使用 NGA App 扫码或账号密码登录&lt;/li&gt;
              &lt;li&gt;登录成功后，复制浏览器中的 Cookie&lt;/li&gt;
              &lt;li&gt;点击下方按钮粘贴 Cookie&lt;/li&gt;
            &lt;/ol&gt;
          &lt;/div&gt;

          &lt;div className="flex justify-end gap-2"&gt;
            &lt;button
              onClick={onClose}
              className="px-4 py-2 text-gray-600 hover:text-gray-800 rounded-lg text-sm transition-colors"
            &gt;
              取消
            &lt;/button&gt;
            &lt;button
              onClick={handleManualCookieInput}
              className="px-4 py-2 bg-blue-500 text-white rounded-lg text-sm hover:bg-blue-600 transition-colors"
            &gt;
              粘贴 Cookie
            &lt;/button&gt;
          &lt;/div&gt;
        &lt;/div&gt;
      &lt;/div&gt;
    &lt;/div&gt;
  );
}
```

- [ ] **Step 5: Create src-ui/App.tsx**

```tsx
import { useEffect } from 'react';
import { useAppStore } from './lib/store';
import { Content } from './components/Content';
import { Settings } from './components/Settings';
import { LoginWebView } from './components/LoginWebView';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { listen } from '@tauri-apps/api/event';

function App() {
  const { showSettings, showLogin, setShowSettings } = useAppStore();

  useEffect(() =&gt; {
    const window = getCurrentWindow();
    window.show().catch(console.error);

    const unlistenPromise = listen('show-settings', () =&gt; {
      setShowSettings(true);
    });

    return () =&gt; {
      unlistenPromise.then(unlisten =&gt; unlisten());
    };
  }, []);

  return (
    &lt;div className="h-screen w-screen overflow-hidden"&gt;
      &lt;Content /&gt;
      {showSettings &amp;&amp; (
        &lt;Settings onClose={() =&gt; setShowSettings(false)} /&gt;
      )}
      {showLogin &amp;&amp; (
        &lt;LoginWebView onClose={() =&gt; setShowSettings(false)} /&gt;
      )}
    &lt;/div&gt;
  );
}

export default App;
```

- [ ] **Step 6: Update src-ui/main.tsx**

```tsx
import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';
import './index.css';

ReactDOM.createRoot(document.getElementById('root') as HTMLElement).render(
  &lt;React.StrictMode&gt;
    &lt;App /&gt;
  &lt;/React.StrictMode&gt;
);
```

- [ ] **Step 7: Create/Update index.html**

```html
&lt;!DOCTYPE html&gt;
&lt;html lang="zh-CN"&gt;
  &lt;head&gt;
    &lt;meta charset="UTF-8" /&gt;
    &lt;meta name="viewport" content="width=device-width, initial-scale=1.0" /&gt;
    &lt;title&gt;NGA 用户动态&lt;/title&gt;
  &lt;/head&gt;
  &lt;body&gt;
    &lt;div id="root"&gt;&lt;/div&gt;
    &lt;script type="module" src="/src-ui/main.tsx"&gt;&lt;/script&gt;
  &lt;/body&gt;
&lt;/html&gt;
```

- [ ] **Step 8: Create vite.config.ts**

```typescript
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    watch: {
      ignored: ['**/src-tauri/**'],
    },
  },
  build: {
    outDir: 'dist',
  },
});
```

- [ ] **Step 9: Create tsconfig.json**

```json
{
  "compilerOptions": {
    "target": "ES2020",
    "useDefineForClassFields": true,
    "lib": ["ES2020", "DOM", "DOM.Iterable"],
    "module": "ESNext",
    "skipLibCheck": true,
    "moduleResolution": "bundler",
    "allowImportingTsExtensions": true,
    "resolveJsonModule": true,
    "isolatedModules": true,
    "noEmit": true,
    "jsx": "react-jsx",
    "strict": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noFallthroughCasesInSwitch": true
  },
  "include": ["src-ui"],
  "references": [{ "path": "./tsconfig.node.json" }]
}
```

- [ ] **Step 10: Create tsconfig.node.json**

```json
{
  "compilerOptions": {
    "composite": true,
    "skipLibCheck": true,
    "module": "ESNext",
    "moduleResolution": "bundler",
    "allowSyntheticDefaultImports": true
  },
  "include": ["vite.config.ts"]
}
```

- [ ] **Step 11: Create tailwind.config.js**

```javascript
/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src-ui/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {},
  },
  plugins: [],
}
```

- [ ] **Step 12: Create postcss.config.js**

```javascript
export default {
  plugins: {
    tailwindcss: {},
    autoprefixer: {},
  },
}
```

- [ ] **Step 13: Create/update package.json with correct dependencies**

```json
{
  "name": "nga-viewer",
  "private": true,
  "version": "0.1.0",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "tsc &amp;&amp; vite build",
    "preview": "vite preview",
    "tauri": "tauri",
    "tauri:dev": "tauri dev",
    "tauri:build": "tauri build"
  },
  "dependencies": {
    "@tauri-apps/api": "2.0.0-beta.1",
    "lucide-react": "^0.294.0",
    "react": "^18.2.0",
    "react-dom": "^18.2.0",
    "zustand": "^4.4.7"
  },
  "devDependencies": {
    "@tauri-apps/cli": "2.0.0-beta.1",
    "@types/react": "^18.2.43",
    "@types/react-dom": "^18.2.17",
    "@vitejs/plugin-react": "^4.2.1",
    "autoprefixer": "^10.4.16",
    "postcss": "^8.4.32",
    "tailwindcss": "^3.3.6",
    "typescript": "^5.2.2",
    "vite": "^5.0.8"
  }
}
```

- [ ] **Step 14: Commit**

```bash
cd /Users/can.liu/Desktop/NGA
git add src-ui/components/ActivityItem.tsx src-ui/components/Content.tsx src-ui/components/Settings.tsx src-ui/components/LoginWebView.tsx src-ui/App.tsx src-ui/main.tsx src-ui/index.css index.html vite.config.ts tsconfig.json tsconfig.node.json tailwind.config.js postcss.config.js package.json
git commit -m "feat: add React UI components"
```

---

### Task 10: Finalize and Test

**Files:**
- Create: `README.md`
- Various: Fixes as needed

- [ ] **Step 1: Create README.md**

```markdown
# NGA 论坛用户动态查看器

一个 macOS 状态栏应用，用于监控指定 NGA 论坛用户的发帖和回复，按时间线聚合展示。

## 功能

- 状态栏快速访问
- 监控多个用户的发帖和回复
- 按时间线聚合展示所有监控用户的动态
- 自动刷新（可配置间隔）
- WebView 登录，支持 NGA App 扫码
- 在浏览器中打开原帖子
- 登录状态和 Cookie 本地持久化

## 技术栈

- Tauri 2.x
- Rust (后端)
- React + TypeScript + Vite (前端)
- Tailwind CSS (样式)

## 开发

```bash
# 安装依赖
npm install

# 开发模式
npm run tauri dev

# 构建
npm run tauri build
```

## 使用方法

1. 运行应用后，菜单栏会出现 "NGA" 图标
2. 点击图标打开弹出窗口
3. 点击「登录」按钮，在打开的 WebView 中使用 NGA App 扫码登录
4. 登录成功后点击「设置」添加要监控的用户 ID
5. 用户的发帖和回复将按时间线显示
6. 点击任意动态可在浏览器中打开原帖子

## 获取用户 ID

- 在 NGA 论坛点击用户头像进入用户主页
- URL 中 `uid=` 后面的数字就是用户 ID

## 原项目

原 Swift 版本已归档至 `archive/NGAViewer/` 目录
```

- [ ] **Step 2: Create public directory (placeholder)**

```bash
cd /Users/can.liu/Desktop/NGA
mkdir -p public
```

- [ ] **Step 3: Update .gitignore**

```
# Logs
logs
*.log
npm-debug.log*
yarn-debug.log*
yarn-error.log*
pnpm-debug.log*
lerna-debug.log*

node_modules
dist
dist-ssr
*.local

# Tauri
src-tauri/target
src-tauri/Cargo.lock
```

- [ ] **Step 4: Verify structure and commit everything**

```bash
cd /Users/can.liu/Desktop/NGA
git add README.md .gitignore public/
git commit -m "feat: add README and finalize project structure"
```

---

## Plan Complete

This is a comprehensive, step-by-step plan for migrating the NGA Viewer from Swift/SwiftUI to Tauri. Each task builds on the previous ones and produces testable, working software.

### Next Step: Execution

Choose one of these options:

1. **Subagent-Driven Execution (Recommended)** - Each task is executed by a fresh subagent with review between tasks for quality control
2. **Inline Execution** - Execute all tasks in this session in sequence with checkpoints for review

