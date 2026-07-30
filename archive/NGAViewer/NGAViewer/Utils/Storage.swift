import Foundation

class Storage: ObservableObject {
    static let shared = Storage()

    private let defaults = UserDefaults.standard

    private enum Keys {
        static let monitoredUserIds = "monitoredUserIds"
        static let refreshInterval = "refreshInterval"
        static let authCookie = "authCookie"
        static let authUid = "authUid"
        static let authToken = "authToken"
    }

    @Published var monitoredUserIds: [String] {
        didSet {
            defaults.set(monitoredUserIds, forKey: Keys.monitoredUserIds)
        }
    }

    @Published var refreshInterval: Int {
        didSet {
            defaults.set(refreshInterval, forKey: Keys.refreshInterval)
        }
    }

    @Published var authCookie: String? {
        didSet {
            defaults.set(authCookie, forKey: Keys.authCookie)
        }
    }

    @Published var authUid: String? {
        didSet {
            defaults.set(authUid, forKey: Keys.authUid)
        }
    }

    @Published var authToken: String? {
        didSet {
            defaults.set(authToken, forKey: Keys.authToken)
        }
    }

    var isLoggedIn: Bool {
        authCookie != nil || (authUid != nil && authToken != nil)
    }

    private init() {
        self.monitoredUserIds = defaults.stringArray(forKey: Keys.monitoredUserIds) ?? []
        self.refreshInterval = defaults.integer(forKey: Keys.refreshInterval)
        if self.refreshInterval == 0 {
            self.refreshInterval = 60
        }
        self.authCookie = defaults.string(forKey: Keys.authCookie)
        self.authUid = defaults.string(forKey: Keys.authUid)
        self.authToken = defaults.string(forKey: Keys.authToken)
    }

    func addUserId(_ id: String) {
        guard !monitoredUserIds.contains(id) else { return }
        monitoredUserIds.append(id)
    }

    func removeUserId(_ id: String) {
        monitoredUserIds.removeAll { $0 == id }
    }

    func setAuth(uid: String, token: String, cookie: String? = nil) {
        authUid = uid
        authToken = token
        authCookie = cookie
    }

    func clearAuth() {
        authUid = nil
        authToken = nil
        authCookie = nil
    }
}
