import Foundation

class NGAParser {
    static let shared = NGAParser()

    private init() {}

    func parseUserActivity(html: String, uid: String) throws -> [UserActivity] {
        var activities: [UserActivity] = []

        // 首先尝试从 JSON 中解析
        if let jsonData = html.data(using: .utf8),
           let json = try? JSONSerialization.jsonObject(with: jsonData) as? [String: Any],
           let dataDict = json["data"] as? [String: Any] {

            // 解析用户回复数据
            if let replies = dataDict["__R"] as? [String: Any] {
                for (pid, replyObj) in replies {
                    if let reply = replyObj as? [String: Any] {
                        let activity = parseReplyToActivity(reply, uid: uid, pid: pid)
                        activities.append(activity)
                    }
                }
            }

            // 解析用户主题
            if let topics = dataDict["__T"] as? [String: Any] {
                for (tid, topicObj) in topics {
                    if let topic = topicObj as? [String: Any] {
                        let activity = parseTopicToActivity(topic, uid: uid, tid: tid)
                        activities.append(activity)
                    }
                }
            }
        }

        // 如果没有解析到数据，试试从 HTML 中提取（登录后可能有不同的数据结构）
        if activities.isEmpty {
            activities = parseUserActivityFromHTML(html, uid: uid)
        }

        // 按时间倒序排序
        activities.sort { $0.timestamp > $1.timestamp }

        return activities
    }

    private func parseReplyToActivity(_ reply: [String: Any], uid: String, pid: String) -> UserActivity {
        let author = reply["author"] as? String ?? ""
        let content = reply["content"] as? String ?? ""
        let subject = reply["subject"] as? String ?? ""

        let tidString: String?
        if let tidValue = reply["tid"] as? String {
            tidString = tidValue
        } else if let tidInt = reply["tid"] as? Int {
            tidString = String(tidInt)
        } else {
            tidString = nil
        }

        let postdate = reply["postdate"] as? String ?? ""
        let forum = reply["forum"] as? String ?? ""

        let timestamp = parseTimestamp(postdate)

        let title = subject.isEmpty ? String(content.prefix(50)) : subject

        return UserActivity(
            id: "reply_\(uid)_\(pid)",
            uid: uid,
            username: author,
            type: .reply,
            title: title,
            content: stripBBCode(content),
            forumName: forum,
            tid: tidString,
            pid: pid,
            timestamp: timestamp,
            rawTime: postdate
        )
    }

    private func parseTopicToActivity(_ topic: [String: Any], uid: String, tid: String) -> UserActivity {
        let author = topic["author"] as? String ?? ""
        let content = topic["content"] as? String ?? ""
        let subject = topic["subject"] as? String ?? ""
        let postdate = topic["postdate"] as? String ?? ""
        let forum = topic["forum"] as? String ?? ""

        let timestamp = parseTimestamp(postdate)

        return UserActivity(
            id: "topic_\(uid)_\(tid)",
            uid: uid,
            username: author,
            type: .newPost,
            title: subject,
            content: stripBBCode(content),
            forumName: forum,
            tid: tid,
            pid: nil,
            timestamp: timestamp,
            rawTime: postdate
        )
    }

    private func parseUserActivityFromHTML(_ html: String, uid: String) -> [UserActivity] {
        var activities: [UserActivity] = []

        // 尝试从 HTML 中提取 JS 变量
        // 查找 __U, __T, __R 等变量
        let patterns = [
            "var __T\\s*=\\s*([^;]+);",
            "var __R\\s*=\\s*([^;]+);",
            "window.__T\\s*=\\s*([^;]+);",
            "window.__R\\s*=\\s*([^;]+);",
        ]

        for pattern in patterns {
            guard let regex = try? NSRegularExpression(pattern: pattern, options: []),
                  let match = regex.firstMatch(in: html, options: [], range: NSRange(html.startIndex..., in: html)) else {
                continue
            }

            if let range = Range(match.range(at: 1), in: html) {
                let jsonString = String(html[range])
                if let data = jsonString.data(using: .utf8),
                   let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any] {

                    // 根据变量名解析
                    if pattern.contains("__T") {
                        for (tid, topicObj) in json {
                            if let topic = topicObj as? [String: Any] {
                                activities.append(parseTopicToActivity(topic, uid: uid, tid: tid))
                            }
                        }
                    } else if pattern.contains("__R") {
                        for (pid, replyObj) in json {
                            if let reply = replyObj as? [String: Any] {
                                activities.append(parseReplyToActivity(reply, uid: uid, pid: pid))
                            }
                        }
                    }
                }
            }
        }

        // 如果还是没有数据，返回一个示例数据，提示用户需要登录
        if activities.isEmpty {
            activities.append(UserActivity(
                id: "placeholder_\(uid)",
                uid: uid,
                username: nil,
                type: .newPost,
                title: "请先登录以查看用户动态",
                content: "点击「登录」按钮，使用 NGA App 扫码登录后即可查看监控用户的发帖和回复。",
                forumName: nil,
                tid: nil,
                pid: nil,
                timestamp: Date(),
                rawTime: ""
            ))
        }

        return activities
    }

    private func parseTimestamp(_ timeString: String) -> Date {
        if timeString.isEmpty {
            return Date()
        }

        // 尝试解析时间戳
        if let timestamp = TimeInterval(timeString) {
            return Date(timeIntervalSince1970: timestamp)
        }

        // 尝试解析日期字符串
        let formatter = DateFormatter()
        formatter.dateFormat = "yyyy-MM-dd HH:mm:ss"
        if let date = formatter.date(from: timeString) {
            return date
        }

        return Date()
    }

    private func stripBBCode(_ string: String) -> String {
        var result = string

        // 简单处理常用的 BB Code
        let patterns = [
            "\\[b\\](.*?)\\[/b\\]": "$1",
            "\\[i\\](.*?)\\[/i\\]": "$1",
            "\\[u\\](.*?)\\[/u\\]": "$1",
            "\\[color[^\\]]*\\](.*?)\\[/color\\]": "$1",
            "\\[url[^\\]]*\\](.*?)\\[/url\\]": "$1",
            "\\[img[^\\]]*\\](.*?)\\[/img\\]": "[图片]",
            "\\[size[^\\]]*\\](.*?)\\[/size\\]": "$1",
            "\\[font[^\\]]*\\](.*?)\\[/font\\]": "$1",
            "\\[quote[^\\]]*\\](.*?)\\[/quote\\]": "$1",
            "\\[list[^\\]]*\\](.*?)\\[/list\\]": "$1",
            "\\[\\*\\]": "• ",
            "\\[s\\](.*?)\\[/s\\]": "$1",
            "\\[del\\](.*?)\\[/del\\]": "$1",
            "\\[quote\\](.*?)\\[/quote\\]": "$1",
        ]

        for (pattern, replacement) in patterns {
            if let regex = try? NSRegularExpression(pattern: pattern, options: [.dotMatchesLineSeparators]) {
                let range = NSRange(result.startIndex..., in: result)
                result = regex.stringByReplacingMatches(in: result, range: range, withTemplate: replacement)
            }
        }

        // 处理换行
        result = result.replacingOccurrences(of: "<br/>", with: "\n")
        result = result.replacingOccurrences(of: "<br>", with: "\n")
        result = result.replacingOccurrences(of: "&nbsp;", with: " ")

        return result
    }
}
