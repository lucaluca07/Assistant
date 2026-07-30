import Foundation

struct UserActivity: Identifiable, Equatable {
    let id: String
    let uid: String
    let username: String?
    let type: ActivityType  // 发帖或回复
    let title: String
    let content: String
    let forumName: String?
    let tid: String?
    let pid: String?
    let timestamp: Date
    let rawTime: String

    enum ActivityType {
        case newPost   // 新主题
        case reply     // 回复
    }

    static func == (lhs: UserActivity, rhs: UserActivity) -> Bool {
        lhs.id == rhs.id
    }

    var icon: String {
        switch type {
        case .newPost:
            return "doc.text.fill"
        case .reply:
            return "arrowshape.turn.up.left.fill"
        }
    }

    var displayType: String {
        switch type {
        case .newPost:
            return "主题"
        case .reply:
            return "回复"
        }
    }
}
