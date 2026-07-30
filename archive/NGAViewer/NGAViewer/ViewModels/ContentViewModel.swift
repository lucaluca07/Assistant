import Foundation
import Combine
import AppKit

@MainActor
class ContentViewModel: ObservableObject {
    @Published var activities: [UserActivity] = []
    @Published var isLoading = false
    @Published var errorMessage: String?
    @Published var showLoginView = false

    private let apiClient = NGAApiClient.shared
    private let parser = NGAParser.shared
    private var refreshTimer: Timer?
    private var cancellables = Set<AnyCancellable>()

    var storage: Storage {
        Storage.shared
    }

    var isLoggedIn: Bool {
        storage.isLoggedIn
    }

    init() {
        // 如果有保存的认证信息，恢复它
        if let cookie = storage.authCookie {
            apiClient.setAuthCookie(cookie)
        }
        if let uid = storage.authUid, let token = storage.authToken {
            apiClient.setAuth(uid: uid, token: token)
        }

        // 监听存储变化
        storage.objectWillChange
            .sink { [weak self] in
                // 如果用户列表变化，重新加载
                Task {
                    await self?.loadAll()
                }
            }
            .store(in: &cancellables)
    }

    func loadUser(uid: String) async -> [UserActivity] {
        do {
            // 先尝试获取用户回复
            let html = try await apiClient.fetchUserPage(uid: uid, act: "reply")
            let activities = try parser.parseUserActivity(html: html, uid: uid)
            return activities
        } catch {
            print("加载用户 \(uid) 失败: \(error)")
            return []
        }
    }

    func loadAll() async {
        isLoading = true
        errorMessage = nil
        defer { isLoading = false }

        var allActivities: [UserActivity] = []

        // 并发加载所有用户
        await withTaskGroup(of: [UserActivity].self) { group in
            for uid in storage.monitoredUserIds {
                group.addTask {
                    await self.loadUser(uid: uid)
                }
            }

            for await activities in group {
                allActivities.append(contentsOf: activities)
            }
        }

        // 按时间排序
        allActivities.sort { $0.timestamp > $1.timestamp }

        self.activities = allActivities
    }

    func refresh() async {
        await loadAll()
    }

    func startAutoRefresh() {
        stopAutoRefresh()
        refreshTimer = Timer.scheduledTimer(withTimeInterval: TimeInterval(storage.refreshInterval), repeats: true) { [weak self] _ in
            Task {
                await self?.loadAll()
            }
        }
    }

    func stopAutoRefresh() {
        refreshTimer?.invalidate()
        refreshTimer = nil
    }

    func setAuthCookie(_ cookieString: String) {
        apiClient.setAuthCookie(cookieString)
        storage.authCookie = cookieString
    }

    func setAuth(uid: String, token: String) {
        apiClient.setAuth(uid: uid, token: token)
        storage.setAuth(uid: uid, token: token)
    }

    func logout() {
        apiClient.clearAuth()
        storage.clearAuth()
        activities.removeAll()
    }

    func openActivityInBrowser(_ activity: UserActivity) {
        var urlString = "https://bbs.nga.cn/"
        if let tid = activity.tid {
            urlString = "https://bbs.nga.cn/read.php?tid=\(tid)"
            if let pid = activity.pid {
                urlString += "&pid=\(pid)"
            }
        } else if !activity.uid.isEmpty {
            urlString = "https://bbs.nga.cn/nuke.php?func=ucp&uid=\(activity.uid)"
        }

        guard let url = URL(string: urlString) else { return }
        NSWorkspace.shared.open(url)
    }

    func openUserInBrowser(uid: String) {
        guard let url = URL(string: "https://bbs.nga.cn/nuke.php?func=ucp&uid=\(uid)") else { return }
        NSWorkspace.shared.open(url)
    }
}
