import SwiftUI
import WebKit

struct LoginView: View {
    @Environment(\.dismiss) private var dismiss
    @ObservedObject var viewModel: ContentViewModel
    @State private var cookieInput = ""

    var body: some View {
        NavigationStack {
            VStack(spacing: 0) {
                // WebView 占据大部分空间
                WebLoginView(viewModel: viewModel)

                Divider()

                // 底部信息
                VStack(spacing: 12) {
                    Text("在浏览器中登录 NGA 账号")
                        .font(.headline)
                    Text("登录完成后，Cookie 会自动保存")
                        .font(.caption)
                        .foregroundColor(.secondary)

                    HStack {
                        Button("取消") {
                            dismiss()
                        }
                        .keyboardShortcut(.cancelAction)

                        Spacer()

                        Button("完成") {
                            dismiss()
                        }
                        .keyboardShortcut(.defaultAction)
                        .buttonStyle(.borderedProminent)
                    }
                }
                .padding()
            }
            .frame(width: 580, height: 680)
        }
    }
}

struct WebLoginView: View {
    @ObservedObject var viewModel: ContentViewModel

    var body: some View {
        WebViewWrapper(viewModel: viewModel)
    }
}

struct WebViewWrapper: NSViewRepresentable {
    @ObservedObject var viewModel: ContentViewModel

    func makeNSView(context: Context) -> WKWebView {
        let config = WKWebViewConfiguration()
        config.websiteDataStore = .default()

        let webView = WKWebView(frame: .zero, configuration: config)
        webView.navigationDelegate = context.coordinator
        webView.translatesAutoresizingMaskIntoConstraints = false

        context.coordinator.webView = webView

        if let url = URL(string: "https://bbs.nga.cn/nuke.php?__lib=login&__act=account") {
            var request = URLRequest(url: url)
            request.setValue("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36", forHTTPHeaderField: "User-Agent")
            webView.load(request)
        }

        return webView
    }

    func updateNSView(_ nsView: WKWebView, context: Context) {}

    func makeCoordinator() -> Coordinator {
        Coordinator(self, viewModel: viewModel)
    }

    class Coordinator: NSObject, WKNavigationDelegate {
        var parent: WebViewWrapper
        var viewModel: ContentViewModel
        weak var webView: WKWebView?

        init(_ parent: WebViewWrapper, viewModel: ContentViewModel) {
            self.parent = parent
            self.viewModel = viewModel
        }

        func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
            print("页面加载完成: \(webView.url?.absoluteString ?? "unknown")")

            webView.configuration.websiteDataStore.httpCookieStore.getAllCookies { cookies in
                var cookieStrings: [String] = []
                for cookie in cookies {
                    cookieStrings.append("\(cookie.name)=\(cookie.value)")
                }
                let fullCookie = cookieStrings.joined(separator: "; ")

                if !fullCookie.isEmpty {
                    self.viewModel.setAuthCookie(fullCookie)
                }

                var foundUid: String?
                var foundCid: String?

                for cookie in cookies {
                    if cookie.name == "ngaPassportUid" && !cookie.value.isEmpty && !cookie.value.hasPrefix("guest") {
                        foundUid = cookie.value
                    }
                    if cookie.name == "ngaPassportCid" {
                        foundCid = cookie.value
                    }
                }

                if let uid = foundUid, let cid = foundCid {
                    print("找到登录信息: uid=\(uid)")
                    self.viewModel.setAuth(uid: uid, token: cid)
                }
            }
        }

        func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
            print("WebView 加载失败: \(error.localizedDescription)")
        }

        func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
            print("WebView 加载失败 (provisional): \(error.localizedDescription)")
        }

        func webView(_ webView: WKWebView, decidePolicyFor navigationAction: WKNavigationAction, decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
            print("正在导航到: \(navigationAction.request.url?.absoluteString ?? "unknown")")
            decisionHandler(.allow)
        }
    }
}

#Preview {
    LoginView(viewModel: ContentViewModel())
}
