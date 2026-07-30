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

## 系统要求

- macOS 13.0 或更高版本
- Xcode 15.0 或更高版本（用于构建）

## 构建方法

1. 在 Xcode 中打开 `NGAViewer/NGAViewer.xcodeproj`

2. 在 Xcode 项目导航器中，确保以下文件已正确添加：
   - 删除旧文件（如果存在）：
     - `Models/Post.swift`
     - `Models/UserPost.swift`
     - `Models/UnifiedItem.swift`
     - `Views/PostListView.swift`
     - `Views/UserPostListView.swift`
     - `Views/UnifiedListView.swift`
   - 添加新文件：
     - `Models/UserActivity.swift`
     - `Views/LoginView.swift`

3. 选择目标设备（My Mac）

4. 点击 "Build and Run" 按钮或按 `Cmd+R`

## 使用方法

1. 运行应用后，状态栏会出现 "NGA" 图标
2. 点击图标打开弹出窗口
3. 点击「登录」按钮，在打开的 WebView 中使用 NGA App 扫码登录
4. 登录成功后点击「设置」添加要监控的用户 ID
5. 用户的发帖和回复将按时间线显示
6. 点击任意动态可在浏览器中打开原帖子

## 获取用户 ID

- 在 NGA 论坛点击用户头像进入用户主页
- URL 中 `uid=` 后面的数字就是用户 ID

## 项目结构

```
NGAViewer/
├── NGAViewer/
│   ├── NGAViewerApp.swift      # App 入口
│   ├── AppDelegate.swift       # 状态栏和 Popover 管理
│   ├── Models/
│   │   └── UserActivity.swift  # 用户动态模型
│   ├── ViewModels/
│   │   └── ContentViewModel.swift  # 数据和状态管理
│   ├── Views/
│   │   ├── ContentView.swift   # 主视图（用户时间线）
│   │   ├── LoginView.swift     # 登录 WebView
│   │   └── SettingsView.swift  # 设置界面
│   ├── Services/
│   │   ├── NGAApiClient.swift  # 网络请求
│   │   └── NGAParser.swift     # 数据解析
│   ├── Utils/
│   │   └── Storage.swift       # UserDefaults 封装
│   └── Info.plist
└── NGAViewer.xcodeproj/
```

## 注意事项

- 需要登录才能查看用户的发帖和回复
- 登录状态会保存到本地
- 请合理使用，避免频繁请求给 NGA 服务器造成压力

## 许可证

MIT
