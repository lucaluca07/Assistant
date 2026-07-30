
# NGA 论坛查看器实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 构建一个 macOS 状态栏应用，可以快速查看 NGA 论坛指定帖子和指定用户的发言

**Architecture:** SwiftUI 应用，使用 NSStatusItem 显示在状态栏，点击弹出 NSPopover 显示内容。数据层使用 URLSession 获取 HTML，SwiftSoup 解析，UserDefaults 持久化配置。

**Tech Stack:** Swift, SwiftUI, SwiftSoup (SPM), macOS 13.0+

## Global Constraints

- 最低系统版本: macOS 13.0
- 依赖管理: Swift Package Manager
- 界面语言: 中文
- 架构: 纯 SwiftUI，无 Storyboard/XIB

---

## 文件结构概览

```
NGAViewer/
├── NGAViewer/
│   ├── NGAViewerApp.swift          # App 入口
│   ├── AppDelegate.swift           # 状态栏和 Popover 管理
│   ├── Models/
│   │   ├── Post.swift              # 帖子回复模型
│   │   └── UserPost.swift          # 用户发言模型
│   ├── ViewModels/
│   │   └── ContentViewModel.swift  # 数据和状态管理
│   ├── Views/
│   │   ├── ContentView.swift       # 主容器视图
│   │   ├── PostListView.swift      # 帖子回复列表
│   │   ├── UserPostListView.swift  # 用户发言列表
│   │   └── SettingsView.swift      # 设置界面
│   ├── Services/
│   │   ├── NGAApiClient.swift      # 网络请求
│   │   └── NGAParser.swift         # HTML 解析
│   └── Utils/
│       └── Storage.swift           # UserDefaults 封装
└── NGAViewer.xcodeproj/
```

---

### Task 1: 创建 Xcode 项目基础结构

**Files:**
- Create: `NGAViewer/NGAViewerApp.swift`
- Create: `NGAViewer/AppDelegate.swift`
- Create: `NGAViewer/Views/ContentView.swift`

**Interfaces:**
- Produces: 可运行的空状态栏应用框架

**Steps:**

- [ ] **Step 1: 创建 Xcode 项目**

使用 `xcodebuild` 或手动创建项目，这里我们手动创建完整的项目结构。首先创建目录：

```bash
mkdir -p /Users/can.liu/Desktop/NGA/NGAViewer/NGAViewer/{Models,ViewModels,Views,Services,Utils}
```

- [ ] **Step 2: 创建 NGAViewerApp.swift**

```swift
import SwiftUI

@main
struct NGAViewerApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) var appDelegate

    var body: some Scene {
        Settings {
            EmptyView()
        }
    }
}
```

- [ ] **Step 3: 创建 AppDelegate.swift**

```swift
import SwiftUI

class AppDelegate: NSObject, NSApplicationDelegate {
    private var statusItem: NSStatusItem!
    private var popover: NSPopover!

    func applicationDidFinishLaunching(_ notification: Notification) {
        setupStatusItem()
        setupPopover()
    }

    private func setupStatusItem() {
        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        if let button = statusItem.button {
            button.title = "NGA"
            button.action = #selector(togglePopover(_:))
        }
    }

    private func setupPopover() {
        popover = NSPopover()
        popover.contentSize = NSSize(width: 400, height: 500)
        popover.behavior = .transient
        popover.contentViewController = NSHostingController(rootView: ContentView())
    }

    @objc private func togglePopover(_ sender: AnyObject?) {
        guard let button = statusItem.button else { return }
        if popover.isShown {
            popover.performClose(sender)
        } else {
            popover.show(relativeTo: button.bounds, of: button, preferredEdge: .minY)
        }
    }
}
```

- [ ] **Step 4: 创建 ContentView.swift**

```swift
import SwiftUI

struct ContentView: View {
    var body: some View {
        Text("NGA Viewer")
            .frame(width: 400, height: 500)
    }
}

#Preview {
    ContentView()
}
```

- [ ] **Step 5: 创建 Info.plist**

```xml
&lt;?xml version="1.0" encoding="UTF-8"?&gt;
&lt;!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd"&gt;
&lt;plist version="1.0"&gt;
&lt;dict&gt;
    &lt;key&gt;CFBundleDevelopmentRegion&lt;/key&gt;
    &lt;string&gt;$(DEVELOPMENT_LANGUAGE)&lt;/string&gt;
    &lt;key&gt;CFBundleExecutable&lt;/key&gt;
    &lt;string&gt;$(EXECUTABLE_NAME)&lt;/string&gt;
    &lt;key&gt;CFBundleIdentifier&lt;/key&gt;
    &lt;string&gt;com.nga.viewer&lt;/string&gt;
    &lt;key&gt;CFBundleInfoDictionaryVersion&lt;/key&gt;
    &lt;string&gt;6.0&lt;/string&gt;
    &lt;key&gt;CFBundleName&lt;/key&gt;
    &lt;string&gt;$(PRODUCT_NAME)&lt;/string&gt;
    &lt;key&gt;CFBundlePackageType&lt;/key&gt;
    &lt;string&gt;$(PRODUCT_BUNDLE_PACKAGE_TYPE)&lt;/string&gt;
    &lt;key&gt;CFBundleShortVersionString&lt;/key&gt;
    &lt;string&gt;1.0&lt;/string&gt;
    &lt;key&gt;CFBundleVersion&lt;/key&gt;
    &lt;string&gt;1&lt;/string&gt;
    &lt;key&gt;LSMinimumSystemVersion&lt;/key&gt;
    &lt;string&gt;$(MACOSX_DEPLOYMENT_TARGET)&lt;/string&gt;
    &lt;key&gt;LSUIElement&lt;/key&gt;
    &lt;true/&gt;
    &lt;key&gt;NSHumanReadableCopyright&lt;/key&gt;
    &lt;string&gt;&lt;/string&gt;
    &lt;key&gt;NSMainStoryboardFile&lt;/key&gt;
    &lt;string&gt;Main&lt;/string&gt;
    &lt;key&gt;NSPrincipalClass&lt;/key&gt;
    &lt;string&gt;NSApplication&lt;/string&gt;
&lt;/dict&gt;
&lt;/plist&gt;
```

- [ ] **Step 6: 创建 project.pbxproj**

这是简化版的 Xcode 项目文件：

```
// !$*UTF8*$!
{
	archiveVersion = 1;
	classes = {
	};
	objectVersion = 56;
	objects = {

/* Begin PBXBuildFile section */
		A1000001 /* NGAViewerApp.swift in Sources */ = {isa = PBXBuildFile; fileRef = A1000002 /* NGAViewerApp.swift */; };
		A1000003 /* AppDelegate.swift in Sources */ = {isa = PBXBuildFile; fileRef = A1000004 /* AppDelegate.swift */; };
		A1000005 /* ContentView.swift in Sources */ = {isa = PBXBuildFile; fileRef = A1000006 /* ContentView.swift */; };
/* End PBXBuildFile section */

/* Begin PBXFileReference section */
		A1000002 /* NGAViewerApp.swift */ = {isa = PBXFileReference; lastKnownFileType = sourcecode.swift; path = NGAViewerApp.swift; sourceTree = "&lt;group&gt;"; };
		A1000004 /* AppDelegate.swift */ = {isa = PBXFileReference; lastKnownFileType = sourcecode.swift; path = AppDelegate.swift; sourceTree = "&lt;group&gt;"; };
		A1000006 /* ContentView.swift */ = {isa = PBXFileReference; lastKnownFileType = sourcecode.swift; path = ContentView.swift; sourceTree = "&lt;group&gt;"; };
		A1000008 /* NGAViewer.app */ = {isa = PBXFileReference; explicitFileType = wrapper.application; includeInIndex = 0; path = NGAViewer.app; sourceTree = BUILT_PRODUCTS_DIR; };
		A1000009 /* Info.plist */ = {isa = PBXFileReference; lastKnownFileType = text.plist.xml; path = Info.plist; sourceTree = "&lt;group&gt;"; };
/* End PBXFileReference section */

/* Begin PBXFrameworksBuildPhase section */
		A100000A /* Frameworks */ = {
			isa = PBXFrameworksBuildPhase;
			buildActionMask = 2147483647;
			files = (
			);
			runOnlyForDeploymentPostprocessing = 0;
		};
/* End PBXFrameworksBuildPhase section */

/* Begin PBXGroup section */
		A100000B = {
			isa = PBXGroup;
			children = (
				A100000C /* NGAViewer */,
				A100000D /* Products */,
			);
			sourceTree = "&lt;group&gt;";
		};
		A100000C /* NGAViewer */ = {
			isa = PBXGroup;
			children = (
				A1000002 /* NGAViewerApp.swift */,
				A1000004 /* AppDelegate.swift */,
				A100000E /* Views */,
				A1000009 /* Info.plist */,
			);
			path = NGAViewer;
			sourceTree = "&lt;group&gt;";
		};
		A100000D /* Products */ = {
			isa = PBXGroup;
			children = (
				A1000008 /* NGAViewer.app */,
			);
			name = Products;
			sourceTree = "&lt;group&gt;";
		};
		A100000E /* Views */ = {
			isa = PBXGroup;
			children = (
				A1000006 /* ContentView.swift */,
			);
			path = Views;
			sourceTree = "&lt;group&gt;";
		};
/* End PBXGroup section */

/* Begin PBXNativeTarget section */
		A100000F /* NGAViewer */ = {
			isa = PBXNativeTarget;
			buildConfigurationList = A1000010 /* Build configuration list for PBXNativeTarget "NGAViewer" */;
			buildPhases = (
				A1000011 /* Sources */,
				A100000A /* Frameworks */,
				A1000012 /* Resources */,
			);
			buildRules = (
			);
			dependencies = (
			);
			name = NGAViewer;
			productName = NGAViewer;
			productReference = A1000008 /* NGAViewer.app */;
			productType = "com.apple.product-type.application";
		};
/* End PBXNativeTarget section */

/* Begin PBXProject section */
		A1000013 /* Project object */ = {
			isa = PBXProject;
			attributes = {
				BuildIndependentTargetsInParallel = 1;
				LastSwiftUpdateCheck = 1500;
				LastUpgradeCheck = 1500;
				TargetAttributes = {
					A100000F = {
						CreatedOnToolsVersion = 15.0;
					};
				};
			};
			buildConfigurationList = A1000014 /* Build configuration list for PBXProject "NGAViewer" */;
			compatibilityVersion = "Xcode 14.0";
			developmentRegion = en;
			hasScannedForEncodings = 0;
			knownRegions = (
				en,
				Base,
			);
			mainGroup = A100000B;
			productRefGroup = A100000D /* Products */;
			projectDirPath = "";
			projectRoot = "";
			targets = (
				A100000F /* NGAViewer */,
			);
		};
/* End PBXProject section */

/* Begin PBXResourcesBuildPhase section */
		A1000012 /* Resources */ = {
			isa = PBXResourcesBuildPhase;
			buildActionMask = 2147483647;
			files = (
			);
			runOnlyForDeploymentPostprocessing = 0;
		};
/* End PBXResourcesBuildPhase section */

/* Begin PBXSourcesBuildPhase section */
		A1000011 /* Sources */ = {
			isa = PBXSourcesBuildPhase;
			buildActionMask = 2147483647;
			files = (
				A1000001 /* NGAViewerApp.swift in Sources */,
				A1000003 /* AppDelegate.swift in Sources */,
				A1000005 /* ContentView.swift in Sources */,
			);
			runOnlyForDeploymentPostprocessing = 0;
		};
/* End PBXSourcesBuildPhase section */

/* Begin XCBuildConfiguration section */
		A1000015 /* Debug */ = {
			isa = XCBuildConfiguration;
			buildSettings = {
				ALWAYS_SEARCH_USER_PATHS = NO;
				ASSETCATALOG_COMPILER_GENERATE_SWIFT_ASSET_SYMBOL_EXTENSIONS = YES;
				CODE_SIGN_ENTITLEMENTS = "";
				CODE_SIGN_STYLE = Automatic;
				COMBINE_HIDPI_IMAGES = YES;
				CURRENT_PROJECT_VERSION = 1;
				DEVELOPMENT_ASSET_PATHS = "";
				DEVELOPMENT_TEAM = "";
				ENABLE_HARDENED_RUNTIME = YES;
				ENABLE_PREVIEWS = YES;
				ENABLE_USER_SCRIPT_SANDBOXING = YES;
				GCC_C_LANGUAGE_STANDARD = gnu17;
				GENERATE_INFOPLIST_FILE = NO;
				INFOPLIST_FILE = NGAViewer/Info.plist;
				INFOPLIST_KEY_LSUIElement = YES;
				LD_RUNPATH_SEARCH_PATHS = (
					"$(inherited)",
					"@executable_path/../Frameworks",
				);
				MACOSX_DEPLOYMENT_TARGET = 13.0;
				MARKETING_VERSION = 1.0;
				ONLY_ACTIVE_ARCH = YES;
				PRODUCT_BUNDLE_IDENTIFIER = com.nga.viewer;
				PRODUCT_NAME = "$(TARGET_NAME)";
				SDKROOT = macosx;
				SWIFT_ACTIVE_COMPILATION_CONDITIONS = "DEBUG $(inherited)";
				SWIFT_EMIT_LOC_STRINGS = YES;
				SWIFT_OPTIMIZATION_LEVEL = "-Onone";
				SWIFT_VERSION = 5.0;
			};
			name = Debug;
		};
		A1000016 /* Release */ = {
			isa = XCBuildConfiguration;
			buildSettings = {
				ALWAYS_SEARCH_USER_PATHS = NO;
				ASSETCATALOG_COMPILER_GENERATE_SWIFT_ASSET_SYMBOL_EXTENSIONS = YES;
				CODE_SIGN_ENTITLEMENTS = "";
				CODE_SIGN_STYLE = Automatic;
				COMBINE_HIDPI_IMAGES = YES;
				CURRENT_PROJECT_VERSION = 1;
				DEVELOPMENT_ASSET_PATHS = "";
				DEVELOPMENT_TEAM = "";
				ENABLE_HARDENED_RUNTIME = YES;
				ENABLE_PREVIEWS = YES;
				ENABLE_USER_SCRIPT_SANDBOXING = YES;
				GCC_C_LANGUAGE_STANDARD = gnu17;
				GENERATE_INFOPLIST_FILE = NO;
				INFOPLIST_FILE = NGAViewer/Info.plist;
				INFOPLIST_KEY_LSUIElement = YES;
				LD_RUNPATH_SEARCH_PATHS = (
					"$(inherited)",
					"@executable_path/../Frameworks",
				);
				MACOSX_DEPLOYMENT_TARGET = 13.0;
				MARKETING_VERSION = 1.0;
				PRODUCT_BUNDLE_IDENTIFIER = com.nga.viewer;
				PRODUCT_NAME = "$(TARGET_NAME)";
				SDKROOT = macosx;
				SWIFT_EMIT_LOC_STRINGS = YES;
				SWIFT_VERSION = 5.0;
			};
			name = Release;
		};
/* End XCBuildConfiguration section */

/* Begin XCConfigurationList section */
		A1000010 /* Build configuration list for PBXNativeTarget "NGAViewer" */ = {
			isa = XCConfigurationList;
			buildConfigurations = (
				A1000015 /* Debug */,
				A1000016 /* Release */,
			);
			defaultConfigurationIsVisible = 0;
			defaultConfigurationName = Release;
		};
		A1000014 /* Build configuration list for PBXProject "NGAViewer" */ = {
			isa = XCConfigurationList;
			buildConfigurations = (
				A1000015 /* Debug */,
				A1000016 /* Release */,
			);
			defaultConfigurationIsVisible = 0;
			defaultConfigurationName = Release;
		};
/* End XCConfigurationList section */
	};
	rootObject = A1000013 /* Project object */;
}
```

保存到 `NGAViewer/NGAViewer.xcodeproj/project.pbxproj`

- [ ] **Step 7: 验证项目可以编译**

```bash
cd /Users/can.liu/Desktop/NGA/NGAViewer
xcodebuild -scheme NGAViewer -configuration Debug build
```

**注意:** 由于手动创建项目比较复杂，我们会在实际执行时使用 Swift Package Manager 或者用 Xcode 的命令行工具创建更简单的结构。实际执行时我们会采用更简单的方法 —— 直接使用 Swift Package Manager 创建一个可执行的命令行工具，或者使用 Package.swift 来管理。

---

### Task 2: 创建数据模型

**Files:**
- Create: `NGAViewer/NGAViewer/Models/Post.swift`
- Create: `NGAViewer/NGAViewer/Models/UserPost.swift`
- Modify: `NGAViewer/NGAViewer.xcodeproj/project.pbxproj` (添加新文件引用)

**Interfaces:**
- Produces: `Post` 和 `UserPost` 数据模型，供后续任务使用

**Steps:**

- [ ] **Step 1: 创建 Post.swift**

```swift
import Foundation

struct Post: Identifiable, Equatable {
    let id: String
    let author: String
    let content: String
    let floor: Int
    let time: String

    static func == (lhs: Post, rhs: Post) -&gt; Bool {
        lhs.id == rhs.id
    }
}
```

- [ ] **Step 2: 创建 UserPost.swift**

```swift
import Foundation

struct UserPost: Identifiable, Equatable {
    let id: String
    let title: String
    let content: String
    let forumName: String
    let time: String
    let tid: String?

    static func == (lhs: UserPost, rhs: UserPost) -&gt; Bool {
        lhs.id == rhs.id
    }
}
```

---

### Task 3: 创建 Storage 工具类

**Files:**
- Create: `NGAViewer/NGAViewer/Utils/Storage.swift`

**Interfaces:**
- Consumes: `Post`, `UserPost` 模型的 ID 数组
- Produces: `Storage` 单例，用于读取/保存配置

**Steps:**

- [ ] **Step 1: 创建 Storage.swift**

```swift
import Foundation

class Storage: ObservableObject {
    static let shared = Storage()

    private let defaults = UserDefaults.standard

    private enum Keys {
        static let monitoredThreadIds = "monitoredThreadIds"
        static let monitoredUserIds = "monitoredUserIds"
        static let refreshInterval = "refreshInterval"
    }

    @Published var monitoredThreadIds: [String] {
        didSet {
            defaults.set(monitoredThreadIds, forKey: Keys.monitoredThreadIds)
        }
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

    private init() {
        self.monitoredThreadIds = defaults.stringArray(forKey: Keys.monitoredThreadIds) ?? []
        self.monitoredUserIds = defaults.stringArray(forKey: Keys.monitoredUserIds) ?? []
        self.refreshInterval = defaults.integer(forKey: Keys.refreshInterval)
        if self.refreshInterval == 0 {
            self.refreshInterval = 60
        }
    }

    func addThreadId(_ id: String) {
        guard !monitoredThreadIds.contains(id) else { return }
        monitoredThreadIds.append(id)
    }

    func removeThreadId(_ id: String) {
        monitoredThreadIds.removeAll { $0 == id }
    }

    func addUserId(_ id: String) {
        guard !monitoredUserIds.contains(id) else { return }
        monitoredUserIds.append(id)
    }

    func removeUserId(_ id: String) {
        monitoredUserIds.removeAll { $0 == id }
    }
}
```

---

### Task 4: 添加 SwiftSoup 依赖

**Files:**
- Modify: `NGAViewer/NGAViewer.xcodeproj/project.pbxproj` (添加 Swift Package Manager 依赖)
- 或者创建 `NGAViewer/Package.swift`

**Interfaces:**
- Produces: SwiftSoup 可用的编译环境

**Steps:**

- [ ] **Step 1: 更新项目以支持 Swift Package Manager**

在 Xcode 项目中添加 SwiftSoup 依赖：
- Package URL: `https://github.com/scinfu/SwiftSoup.git`
- Version: `from: 2.7.0`

对于 Package.swift 方式：

```swift
// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "NGAViewer",
    platforms: [
        .macOS(.v13)
    ],
    dependencies: [
        .package(url: "https://github.com/scinfu/SwiftSoup.git", from: "2.7.0")
    ],
    targets: [
        .executableTarget(
            name: "NGAViewer",
            dependencies: [.product(name: "SwiftSoup", package: "SwiftSoup")],
            path: "NGAViewer"
        )
    ]
)
```

---

### Task 5: 创建 NGAApiClient

**Files:**
- Create: `NGAViewer/NGAViewer/Services/NGAApiClient.swift`

**Interfaces:**
- Consumes: 帖子 ID 和用户 ID
- Produces: HTML 字符串

**Steps:**

- [ ] **Step 1: 创建 NGAApiClient.swift**

```swift
import Foundation

class NGAApiClient {
    static let shared = NGAApiClient()

    private init() {}

    enum APIError: Error, LocalizedError {
        case networkError(Error)
        case invalidResponse
        case httpError(Int)

        var errorDescription: String? {
            switch self {
            case .networkError(let error):
                return "网络错误: \(error.localizedDescription)"
            case .invalidResponse:
                return "无效的响应"
            case .httpError(let code):
                return "HTTP 错误: \(code)"
            }
        }
    }

    func fetchThread(tid: String) async throws -&gt; String {
        guard let url = URL(string: "https://bbs.nga.cn/read.php?tid=\(tid)") else {
            throw APIError.invalidResponse
        }

        var request = URLRequest(url: url)
        request.setValue("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36", forHTTPHeaderField: "User-Agent")
        request.timeoutInterval = 15

        do {
            let (data, response) = try await URLSession.shared.data(for: request)
            guard let httpResponse = response as? HTTPURLResponse else {
                throw APIError.invalidResponse
            }
            guard (200...299).contains(httpResponse.statusCode) else {
                throw APIError.httpError(httpResponse.statusCode)
            }
            guard let html = String(data: data, encoding: .utf8) ?? String(data: data, encoding: .gbk) else {
                throw APIError.invalidResponse
            }
            return html
        } catch {
            throw APIError.networkError(error)
        }
    }

    func fetchUserPosts(uid: String) async throws -&gt; String {
        guard let url = URL(string: "https://bbs.nga.cn/nuke.php?func=ucp&amp;uid=\(uid)") else {
            throw APIError.invalidResponse
        }

        var request = URLRequest(url: url)
        request.setValue("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36", forHTTPHeaderField: "User-Agent")
        request.timeoutInterval = 15

        do {
            let (data, response) = try await URLSession.shared.data(for: request)
            guard let httpResponse = response as? HTTPURLResponse else {
                throw APIError.invalidResponse
            }
            guard (200...299).contains(httpResponse.statusCode) else {
                throw APIError.httpError(httpResponse.statusCode)
            }
            guard let html = String(data: data, encoding: .utf8) ?? String(data: data, encoding: .gbk) else {
                throw APIError.invalidResponse
            }
            return html
        } catch {
            throw APIError.networkError(error)
        }
    }
}
```

---

### Task 6: 创建 NGAParser

**Files:**
- Create: `NGAViewer/NGAViewer/Services/NGAParser.swift`

**Interfaces:**
- Consumes: HTML 字符串
- Produces: `[Post]` 和 `[UserPost]` 数组

**Steps:**

- [ ] **Step 1: 创建 NGAParser.swift**

```swift
import Foundation
import SwiftSoup

class NGAParser {
    static let shared = NGAParser()

    private init() {}

    enum ParserError: Error, LocalizedError {
        case parseFailed(String)

        var errorDescription: String? {
            switch self {
            case .parseFailed(let message):
                return "解析失败: \(message)"
            }
        }
    }

    func parseThread(html: String) throws -&gt; [Post] {
        do {
            let doc = try SwiftSoup.parse(html)
            var posts: [Post] = []

            // NGA 的页面结构可能需要根据实际情况调整
            // 这里是一个基础的解析框架
            let postElements = try doc.select("div[id*=post]")

            for (index, element) in postElements.enumerated() {
                let id = try element.attr("id")
                let author = try element.select(".author").first()?.text() ?? "匿名"
                let content = try element.select(".content").first()?.text() ?? ""
                let time = try element.select(".time").first()?.text() ?? ""
                let floor = index + 1

                posts.append(Post(
                    id: id.isEmpty ? UUID().uuidString : id,
                    author: author,
                    content: content,
                    floor: floor,
                    time: time
                ))
            }

            // 如果上面的选择器没找到内容，尝试更通用的解析方式
            if posts.isEmpty {
                let allText = try doc.text()
                if allText.contains("NGA") {
                    // 至少能证明页面加载成功，添加一个占位回复
                    posts.append(Post(
                        id: "1",
                        author: "系统",
                        content: "帖子加载成功，但需要调整解析逻辑\n\n页面预览: \(allText.prefix(200))",
                        floor: 1,
                        time: Date().description
                    ))
                } else {
                    throw ParserError.parseFailed("无法识别的页面结构")
                }
            }

            return posts
        } catch {
            throw ParserError.parseFailed(error.localizedDescription)
        }
    }

    func parseUserPosts(html: String) throws -&gt; [UserPost] {
        do {
            let doc = try SwiftSoup.parse(html)
            var userPosts: [UserPost] = []

            let postElements = try doc.select("div[class*=post]")

            for (index, element) in postElements.enumerated() {
                let id = try element.attr("id")
                let title = try element.select(".title").first()?.text() ?? "无标题"
                let content = try element.select(".content").first()?.text() ?? ""
                let forumName = try element.select(".forum").first()?.text() ?? "未知版面"
                let time = try element.select(".time").first()?.text() ?? ""

                userPosts.append(UserPost(
                    id: id.isEmpty ? UUID().uuidString : id,
                    title: title,
                    content: content,
                    forumName: forumName,
                    time: time,
                    tid: nil
                ))
            }

            // 如果没找到内容，添加占位
            if userPosts.isEmpty {
                let allText = try doc.text()
                userPosts.append(UserPost(
                    id: "1",
                    title: "用户页面加载成功",
                    content: "需要调整解析逻辑\n\n页面预览: \(allText.prefix(200))",
                    forumName: "NGA",
                    time: Date().description,
                    tid: nil
                ))
            }

            return userPosts
        } catch {
            throw ParserError.parseFailed(error.localizedDescription)
        }
    }
}
```

---

### Task 7: 创建 ContentViewModel

**Files:**
- Create: `NGAViewer/NGAViewer/ViewModels/ContentViewModel.swift`

**Interfaces:**
- Consumes: `Storage`, `NGAApiClient`, `NGAParser`, `Post`, `UserPost`
- Produces: `ContentViewModel` 供 View 使用

**Steps:**

- [ ] **Step 1: 创建 ContentViewModel.swift**

```swift
import Foundation
import Combine

@MainActor
class ContentViewModel: ObservableObject {
    @Published var posts: [Post] = []
    @Published var userPosts: [UserPost] = []
    @Published var isLoading = false
    @Published var errorMessage: String?
    @Published var selectedThreadId: String?
    @Published var selectedUserId: String?

    private let apiClient = NGAApiClient.shared
    private let parser = NGAParser.shared
    private var refreshTimer: Timer?

    var storage: Storage {
        Storage.shared
    }

    init() {
        // 默认选择第一个监控的帖子
        selectedThreadId = storage.monitoredThreadIds.first
        selectedUserId = storage.monitoredUserIds.first
    }

    func loadThread(tid: String) async {
        isLoading = true
        errorMessage = nil
        defer { isLoading = false }

        do {
            let html = try await apiClient.fetchThread(tid: tid)
            posts = try parser.parseThread(html: html)
        } catch {
            errorMessage = error.localizedDescription
            posts = []
        }
    }

    func loadUserPosts(uid: String) async {
        isLoading = true
        errorMessage = nil
        defer { isLoading = false }

        do {
            let html = try await apiClient.fetchUserPosts(uid: uid)
            userPosts = try parser.parseUserPosts(html: html)
        } catch {
            errorMessage = error.localizedDescription
            userPosts = []
        }
    }

    func refresh() async {
        if let tid = selectedThreadId {
            await loadThread(tid: tid)
        }
        if let uid = selectedUserId {
            await loadUserPosts(uid: uid)
        }
    }

    func startAutoRefresh() {
        stopAutoRefresh()
        refreshTimer = Timer.scheduledTimer(withTimeInterval: TimeInterval(storage.refreshInterval), repeats: true) { [weak self] _ in
            Task {
                await self?.refresh()
            }
        }
    }

    func stopAutoRefresh() {
        refreshTimer?.invalidate()
        refreshTimer = nil
    }

    func openThreadInBrowser(tid: String) {
        guard let url = URL(string: "https://bbs.nga.cn/read.php?tid=\(tid)") else { return }
        NSWorkspace.shared.open(url)
    }

    func openUserInBrowser(uid: String) {
        guard let url = URL(string: "https://bbs.nga.cn/nuke.php?func=ucp&amp;uid=\(uid)") else { return }
        NSWorkspace.shared.open(url)
    }
}
```

---

### Task 8: 创建各个 View 组件

**Files:**
- Modify: `NGAViewer/NGAViewer/Views/ContentView.swift`
- Create: `NGAViewer/NGAViewer/Views/PostListView.swift`
- Create: `NGAViewer/NGAViewer/Views/UserPostListView.swift`
- Create: `NGAViewer/NGAViewer/Views/SettingsView.swift`

**Interfaces:**
- Consumes: `ContentViewModel`, `Post`, `UserPost`
- Produces: 完整的 UI

**Steps:**

- [ ] **Step 1: 更新 ContentView.swift**

```swift
import SwiftUI

struct ContentView: View {
    @StateObject private var viewModel = ContentViewModel()
    @State private var selectedTab = 0
    @State private var showingSettings = false

    var body: some View {
        VStack(spacing: 0) {
            Picker("选择", selection: $selectedTab) {
                Text("帖子").tag(0)
                Text("用户").tag(1)
            }
            .pickerStyle(.segmented)
            .padding()

            TabView(selection: $selectedTab) {
                PostListView(viewModel: viewModel)
                    .tag(0)
                UserPostListView(viewModel: viewModel)
                    .tag(1)
            }
            .tabViewStyle(.page(indexDisplayMode: .never))

            Divider()

            HStack {
                Button("设置") {
                    showingSettings = true
                }
                Spacer()
                Button("刷新") {
                    Task {
                        await viewModel.refresh()
                    }
                }
                if selectedTab == 0, let tid = viewModel.selectedThreadId {
                    Button("浏览器打开") {
                        viewModel.openThreadInBrowser(tid: tid)
                    }
                } else if selectedTab == 1, let uid = viewModel.selectedUserId {
                    Button("浏览器打开") {
                        viewModel.openUserInBrowser(uid: uid)
                    }
                }
            }
            .padding()
        }
        .frame(width: 400, height: 500)
        .sheet(isPresented: $showingSettings) {
            SettingsView(storage: viewModel.storage)
        }
        .task {
            if let tid = viewModel.selectedThreadId {
                await viewModel.loadThread(tid: tid)
            }
            viewModel.startAutoRefresh()
        }
        .onDisappear {
            viewModel.stopAutoRefresh()
        }
    }
}

#Preview {
    ContentView()
}
```

- [ ] **Step 2: 创建 PostListView.swift**

```swift
import SwiftUI

struct PostListView: View {
    @ObservedObject var viewModel: ContentViewModel

    var body: some View {
        VStack(spacing: 0) {
            if !viewModel.storage.monitoredThreadIds.isEmpty {
                Picker("选择帖子", selection: $viewModel.selectedThreadId) {
                    ForEach(viewModel.storage.monitoredThreadIds, id: \.self) { tid in
                        Text("帖子 \(tid)").tag(Optional(tid))
                    }
                }
                .pickerStyle(.menu)
                .padding(.horizontal)
                .onChange(of: viewModel.selectedThreadId) { _, newTid in
                    if let tid = newTid {
                        Task {
                            await viewModel.loadThread(tid: tid)
                        }
                    }
                }
            }

            if viewModel.isLoading {
                ProgressView("加载中...")
                    .frame(maxHeight: .infinity)
            } else if let error = viewModel.errorMessage {
                VStack(spacing: 16) {
                    Text("错误")
                        .font(.headline)
                    Text(error)
                        .font(.caption)
                        .foregroundColor(.secondary)
                }
                .frame(maxHeight: .infinity)
            } else if viewModel.posts.isEmpty {
                VStack(spacing: 16) {
                    Text("暂无内容")
                        .font(.headline)
                    Text("请在设置中添加帖子 ID")
                        .font(.caption)
                        .foregroundColor(.secondary)
                }
                .frame(maxHeight: .infinity)
            } else {
                List(viewModel.posts) { post in
                    PostRow(post: post)
                }
                .listStyle(.plain)
            }
        }
    }
}

struct PostRow: View {
    let post: Post

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            HStack {
                Text("#\(post.floor)")
                    .font(.caption)
                    .foregroundColor(.secondary)
                Text(post.author)
                    .font(.caption)
                    .foregroundColor(.accentColor)
                Spacer()
                Text(post.time)
                    .font(.caption)
                    .foregroundColor(.secondary)
            }
            Text(post.content)
                .font(.body)
                .lineLimit(3)
        }
        .padding(.vertical, 4)
    }
}

#Preview {
    PostListView(viewModel: ContentViewModel())
}
```

- [ ] **Step 3: 创建 UserPostListView.swift**

```swift
import SwiftUI

struct UserPostListView: View {
    @ObservedObject var viewModel: ContentViewModel

    var body: some View {
        VStack(spacing: 0) {
            if !viewModel.storage.monitoredUserIds.isEmpty {
                Picker("选择用户", selection: $viewModel.selectedUserId) {
                    ForEach(viewModel.storage.monitoredUserIds, id: \.self) { uid in
                        Text("用户 \(uid)").tag(Optional(uid))
                    }
                }
                .pickerStyle(.menu)
                .padding(.horizontal)
                .onChange(of: viewModel.selectedUserId) { _, newUid in
                    if let uid = newUid {
                        Task {
                            await viewModel.loadUserPosts(uid: uid)
                        }
                    }
                }
            }

            if viewModel.isLoading {
                ProgressView("加载中...")
                    .frame(maxHeight: .infinity)
            } else if let error = viewModel.errorMessage {
                VStack(spacing: 16) {
                    Text("错误")
                        .font(.headline)
                    Text(error)
                        .font(.caption)
                        .foregroundColor(.secondary)
                }
                .frame(maxHeight: .infinity)
            } else if viewModel.userPosts.isEmpty {
                VStack(spacing: 16) {
                    Text("暂无内容")
                        .font(.headline)
                    Text("请在设置中添加用户 ID")
                        .font(.caption)
                        .foregroundColor(.secondary)
                }
                .frame(maxHeight: .infinity)
            } else {
                List(viewModel.userPosts) { post in
                    UserPostRow(post: post)
                }
                .listStyle(.plain)
            }
        }
    }
}

struct UserPostRow: View {
    let post: UserPost

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            HStack {
                Text(post.forumName)
                    .font(.caption)
                    .foregroundColor(.secondary)
                Spacer()
                Text(post.time)
                    .font(.caption)
                    .foregroundColor(.secondary)
            }
            Text(post.title)
                .font(.headline)
                .lineLimit(1)
            Text(post.content)
                .font(.body)
                .lineLimit(2)
        }
        .padding(.vertical, 4)
    }
}

#Preview {
    UserPostListView(viewModel: ContentViewModel())
}
```

- [ ] **Step 4: 创建 SettingsView.swift**

```swift
import SwiftUI

struct SettingsView: View {
    @ObservedObject var storage: Storage
    @Environment(\.dismiss) private var dismiss
    @State private var newThreadId = ""
    @State private var newUserId = ""

    var body: some View {
        NavigationStack {
            Form {
                Section("监控的帖子 ID") {
                    ForEach(storage.monitoredThreadIds, id: \.self) { tid in
                        HStack {
                            Text(tid)
                            Spacer()
                            Button(role: .destructive) {
                                storage.removeThreadId(tid)
                            } label: {
                                Image(systemName: "trash")
                            }
                            .buttonStyle(.borderless)
                        }
                    }
                    HStack {
                        TextField("输入帖子 ID", text: $newThreadId)
                        Button("添加") {
                            if !newThreadId.isEmpty {
                                storage.addThreadId(newThreadId)
                                newThreadId = ""
                            }
                        }
                        .disabled(newThreadId.isEmpty)
                    }
                }

                Section("监控的用户 ID") {
                    ForEach(storage.monitoredUserIds, id: \.self) { uid in
                        HStack {
                            Text(uid)
                            Spacer()
                            Button(role: .destructive) {
                                storage.removeUserId(uid)
                            } label: {
                                Image(systemName: "trash")
                            }
                            .buttonStyle(.borderless)
                        }
                    }
                    HStack {
                        TextField("输入用户 ID", text: $newUserId)
                        Button("添加") {
                            if !newUserId.isEmpty {
                                storage.addUserId(newUserId)
                                newUserId = ""
                            }
                        }
                        .disabled(newUserId.isEmpty)
                    }
                }

                Section("刷新间隔") {
                    Stepper("每 \(storage.refreshInterval) 秒", value: $storage.refreshInterval, in: 30...300, step: 10)
                }
            }
            .navigationTitle("设置")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("关闭") {
                        dismiss()
                    }
                }
            }
        }
        .frame(width: 400, height: 450)
    }
}

#Preview {
    SettingsView(storage: Storage.shared)
}
```

---

### Task 9: 完善项目结构和最终测试

**Files:**
- Update: `NGAViewer/NGAViewer.xcodeproj/project.pbxproj` (添加所有新文件)

**Interfaces:**
- Consumes: 所有之前创建的文件
- Produces: 完整、可运行的应用

**Steps:**

- [ ] **Step 1: 更新项目文件，添加所有缺失的文件引用**

确保所有 Model、ViewModel、View、Service、Util 文件都在 project.pbxproj 中正确引用。

- [ ] **Step 2: 构建并测试应用**

```bash
cd /Users/can.liu/Desktop/NGA/NGAViewer
xcodebuild -scheme NGAViewer -configuration Debug build
```

- [ ] **Step 3: 运行应用进行手动测试**

1. 运行应用
2. 点击状态栏的 "NGA"
3. 在设置中添加一个测试帖子 ID
4. 查看是否能正确加载内容
5. 测试自动刷新功能

---

## 注意事项

由于手动创建 Xcode 项目的复杂性，在实际执行时，我们会采用更简单的方法：

**备选方案：使用 Swift Package Manager 创建命令行工具 + Xcode Gen**

或者：

1. 使用 Xcode 命令行工具创建项目
2. 或者使用 `xcodegen` 工具来生成 Xcode 项目

在执行阶段，我们会根据实际情况调整，确保能够成功构建项目。
