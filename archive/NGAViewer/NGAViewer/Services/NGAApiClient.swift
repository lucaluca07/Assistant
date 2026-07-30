import Foundation

class NGAApiClient {
    static let shared = NGAApiClient()

    private let session = URLSession.shared
    private var cookies: [String: String] = [:]
    private var guestJs: String?

    private init() {}

    enum APIError: Error, LocalizedError {
        case networkError(Error)
        case invalidResponse
        case httpError(Int)
        case needsRetry
        case parseError
        case notLoggedIn

        var errorDescription: String? {
            switch self {
            case .networkError(let error):
                return "网络错误: \(error.localizedDescription)"
            case .invalidResponse:
                return "无效的响应"
            case .httpError(let code):
                return "HTTP 错误: \(code)"
            case .needsRetry:
                return "需要重试"
            case .parseError:
                return "解析错误"
            case .notLoggedIn:
                return "需要登录"
            }
        }
    }

    func setAuthCookie(_ cookieString: String) {
        // 解析 cookie 字符串，格式如: key1=value1; key2=value2
        let pairs = cookieString.split(separator: ";")
        for pair in pairs {
            let parts = pair.trimmingCharacters(in: .whitespaces).split(separator: "=", maxSplits: 1)
            if parts.count == 2 {
                cookies[String(parts[0])] = String(parts[1])
            }
        }
    }

    func setAuth(uid: String, token: String) {
        cookies["ngaPassportUid"] = uid
        cookies["ngaPassportCid"] = token
    }

    func clearAuth() {
        cookies.removeAll()
        guestJs = nil
    }

    private func cookieHeader() -> String {
        return cookies.map { "\($0.key)=\($0.value)" }.joined(separator: "; ")
    }

    private func setGuestJsIfNeeded(from html: String) -> Bool {
        guard let range = html.range(of: "guestJs=([^;]+);", options: .regularExpression) else {
            return false
        }
        let cookiePart = String(html[range])
        let valuePart = cookiePart.replacingOccurrences(of: "guestJs=", with: "").replacingOccurrences(of: ";", with: "")
        guestJs = valuePart
        cookies["guestJs"] = valuePart
        cookies["lastpath"] = "0"
        print("设置 guestJs: \(valuePart)")
        return true
    }

    private func makeRequest(url: URL, addRand: Bool = false) -> URLRequest {
        var components = URLComponents(url: url, resolvingAgainstBaseURL: false)
        if addRand {
            var queryItems = components?.queryItems ?? []
            queryItems.append(URLQueryItem(name: "rand", value: String(Int.random(in: 100000...999999))))
            components?.queryItems = queryItems
        }
        let finalUrl = components?.url ?? url

        var request = URLRequest(url: finalUrl)
        request.setValue("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36", forHTTPHeaderField: "User-Agent")
        request.timeoutInterval = 30

        let cookieHeaderValue = cookieHeader()
        if !cookieHeaderValue.isEmpty {
            request.setValue(cookieHeaderValue, forHTTPHeaderField: "Cookie")
        }

        return request
    }

    func fetchThread(tid: String) async throws -> String {
        guard let url = URL(string: "https://bbs.nga.cn/read.php?tid=\(tid)&__output=11") else {
            throw APIError.invalidResponse
        }

        for tryCount in 1...3 {
            let request = makeRequest(url: url, addRand: tryCount > 1)

            do {
                let (data, response) = try await session.data(for: request)
                guard let httpResponse = response as? HTTPURLResponse else {
                    throw APIError.invalidResponse
                }

                let html = String(data: data, encoding: String.Encoding.GBK) ?? String(data: data, encoding: .utf8) ?? ""

                if httpResponse.statusCode == 403 {
                    if setGuestJsIfNeeded(from: html), tryCount < 3 {
                        continue
                    }
                }

                guard (200...299).contains(httpResponse.statusCode) else {
                    throw APIError.httpError(httpResponse.statusCode)
                }

                return html

            } catch {
                if tryCount < 3 {
                    continue
                }
                throw APIError.networkError(error)
            }
        }

        throw APIError.invalidResponse
    }

    func fetchUserPage(uid: String, act: String = "") async throws -> String {
        var urlString = "https://bbs.nga.cn/nuke.php?func=ucp&uid=\(uid)"
        if !act.isEmpty {
            urlString += "&act=\(act)"
        }

        guard let url = URL(string: urlString) else {
            throw APIError.invalidResponse
        }

        for tryCount in 1...3 {
            let request = makeRequest(url: url, addRand: tryCount > 1)

            do {
                let (data, response) = try await session.data(for: request)
                guard let httpResponse = response as? HTTPURLResponse else {
                    throw APIError.invalidResponse
                }

                let html = String(data: data, encoding: String.Encoding.GBK) ?? String(data: data, encoding: .utf8) ?? ""

                if httpResponse.statusCode == 403 {
                    if setGuestJsIfNeeded(from: html), tryCount < 3 {
                        continue
                    }
                }

                guard (200...299).contains(httpResponse.statusCode) else {
                    throw APIError.httpError(httpResponse.statusCode)
                }

                return html

            } catch {
                if tryCount < 3 {
                    continue
                }
                throw APIError.networkError(error)
            }
        }

        throw APIError.invalidResponse
    }
}

extension String.Encoding {
    static let GBK = String.Encoding(rawValue: CFStringConvertEncodingToNSStringEncoding(CFStringEncoding(CFStringEncodings.GBK_95.rawValue)))
}
