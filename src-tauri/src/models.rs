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
    pub username: Option<String>,
    #[serde(rename = "type")]
    pub activity_type: ActivityType,
    pub title: String,
    pub content: String,
    pub forum_name: Option<String>,
    pub tid: Option<String>,
    pub pid: Option<String>,
    pub timestamp: i64,
    pub raw_time: String,
}

impl UserActivity {
    pub fn new(
        uid: String,
        username: Option<String>,
        activity_type: ActivityType,
        title: String,
        content: String,
        forum_name: Option<String>,
        tid: Option<String>,
        pid: Option<String>,
        timestamp: i64,
        raw_time: String,
    ) -> Self {
        let id_prefix = match activity_type {
            ActivityType::NewPost => "topic",
            ActivityType::Reply => "reply",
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

    pub fn placeholder(uid: String) -> Self {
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
