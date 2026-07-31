use crate::models::{ActivityType, UserActivity};
use regex::Regex;
use serde_json::Value;

fn strip_bbcode(s: &str) -> String {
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
            result = re.replace_all(&result, *replacement).to_string();
        }
    }

    result = result.replace("<br/>", "\n");
    result = result.replace("<br>", "\n");
    result = result.replace("&nbsp;", " ");

    result
}

fn parse_timestamp(time_str: &str) -> i64 {
    if time_str.is_empty() {
        return chrono::Utc::now().timestamp();
    }

    if let Ok(ts) = time_str.parse::<i64>() {
        return ts;
    }

    if let Ok(dt) =
        chrono::NaiveDateTime::parse_from_str(time_str, "%Y-%m-%d %H:%M:%S")
    {
        return dt.and_utc().timestamp();
    }

    chrono::Utc::now().timestamp()
}

fn parse_reply_to_activity(
    reply: &Value,
    uid: &str,
    pid: &str,
) -> UserActivity {
    let author = reply["author"].as_str().unwrap_or("").to_string();
    let content = strip_bbcode(reply["content"].as_str().unwrap_or(""));
    let subject = reply["subject"].as_str().unwrap_or("").to_string();

    let tid = match reply["tid"].as_str() {
        Some(s) => Some(s.to_string()),
        None => reply["tid"].as_i64().map(|i| i.to_string()),
    };

    let postdate = reply["postdate"].as_str().unwrap_or("").to_string();
    let forum = reply["forum"].as_str().map(|s| s.to_string());

    let timestamp = parse_timestamp(&postdate);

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
    topic: &Value,
    uid: &str,
    tid: &str,
) -> UserActivity {
    let author = topic["author"].as_str().unwrap_or("").to_string();
    let content = strip_bbcode(topic["content"].as_str().unwrap_or(""));
    let subject = topic["subject"].as_str().unwrap_or("").to_string();
    let postdate = topic["postdate"].as_str().unwrap_or("").to_string();
    let forum = topic["forum"].as_str().map(|s| s.to_string());

    let timestamp = parse_timestamp(&postdate);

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

fn extract_js_var(html: &str, var_name: &str) -> Option<Value> {
    let patterns = [
        format!(r"var\s+{}\s*=\s*([^;]+);", var_name),
        format!(r"window\.{}\s*=\s*([^;]+);", var_name),
    ];

    for pattern in patterns.iter() {
        if let Ok(re) = Regex::new(pattern) {
            if let Some(captures) = re.captures(html) {
                if let Some(json_str) = captures.get(1) {
                    if let Ok(value) = serde_json::from_str::<Value>(json_str.as_str()) {
                        return Some(value);
                    }
                }
            }
        }
    }

    None
}

pub fn parse_user_activity(html: &str, uid: &str) -> Vec<UserActivity> {
    let mut activities = Vec::new();

    if let Ok(json) = serde_json::from_str::<Value>(html) {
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

    activities.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    activities
}
