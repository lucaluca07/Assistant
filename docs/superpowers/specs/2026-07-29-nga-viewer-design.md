
---
title: NGA 论坛查看器 macOS 应用设计文档
date: 2026-07-29
status: 设计完成
---

# NGA 论坛查看器设计文档

## 概述

一个 macOS 状态栏应用，用于快速查看 NGA 论坛的指定帖子和指定用户的发言。

## 目标

- 最小可行版本（MVP）
- 只读模式，不需要登录
- 状态栏快速查看回复
- SwiftUI 原生开发

## 技术栈

- **语言**: Swift
- **UI 框架**: SwiftUI
- **HTML 解析**: SwiftSoup (通过 SPM)
- **持久化**: UserDefaults
- **最低系统版本**: macOS 13.0+

## 架构

### 整体架构图

```
┌─────────────────────────────────────────────────────────┐
│                     状态栏 Item                         │
│                    (NSStatusItem)                       │
└────────────────────┬────────────────────────────────────┘
                     │ 点击
                     ▼
┌─────────────────────────────────────────────────────────┐
│                   Popover 弹窗                          │
│  ┌───────────────────────────────────────────────────┐ │
│  │  Tab 切换: [帖子] [用户]                           │ │
│  ├───────────────────────────────────────────────────┤ │
│  │              内容列表 (List)                       │ │
│  └───────────────────────────────────────────────────┘ │
│  ┌───────────────────────────────────────────────────┐ │
│  │  [设置] [刷新] [在浏览器打开]                      │ │
│  └───────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
         │
         ▼
┌─────────────────────────────────────────────────────────┐
│                   数据层 (Data Layer)                    │
│  ┌──────────────────┐  ┌──────────────────────────┐   │
│  │  NGAParser       │  │  NGAApiClient           │   │
│  │  (HTML 解析)     │  │  (网络请求)             │   │
│  └──────────────────┘  └──────────────────────────┘   │
│  ┌──────────────────────────────────────────────────┐ │
│  │  Storage (UserDefaults)                          │ │
│  └──────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
```

### 目录结构

```
NGAViewer/
├── NGAViewer/
│   ├── NGAViewerApp.swift
│   ├── AppDelegate.swift
│   ├── Models/
│   │   ├── Post.swift
│   │   └── UserPost.swift
│   ├── ViewModels/
│   │   └── ContentViewModel.swift
│   ├── Views/
│   │   ├── ContentView.swift
│   │   ├── PostListView.swift
│   │   ├── UserPostListView.swift
│   │   └── SettingsView.swift
│   ├── Services/
│   │   ├── NGAApiClient.swift
│   │   └── NGAParser.swift
│   └── Utils/
│       └── Storage.swift
└── NGAViewer.xcodeproj/
```

## 核心组件

### 1. AppDelegate

负责：
- 创建 NSStatusItem
- 管理 NSPopover
- 处理状态栏点击事件

### 2. ContentViewModel

负责：
- 数据获取状态管理
- 调用 NGAApiClient
- 定时刷新逻辑
- 错误处理

### 3. NGAApiClient

负责：
- 发起 HTTP 请求
- 获取帖子 HTML
- 获取用户发言 HTML

### 4. NGAParser

负责：
- 解析帖子页面 HTML
- 提取回复列表
- 解析用户页面 HTML
- 提取用户发言列表

### 5. Views

- `ContentView`: 主容器，Tab 切换
- `PostListView`: 帖子回复列表
- `UserPostListView`: 用户发言列表
- `SettingsView`: 设置界面

## 数据模型

### Post（帖子回复）

```swift
struct Post: Identifiable {
    let id: String
    let author: String
    let content: String
    let floor: Int
    let time: String
}
```

### UserPost（用户发言）

```swift
struct UserPost: Identifiable {
    let id: String
    let title: String
    let content: String
    let forumName: String
    let time: String
}
```

### AppConfig（应用配置）

```swift
struct AppConfig {
    var monitoredThreadIds: [String]
    var monitoredUserIds: [String]
    var refreshInterval: Int  // 秒，默认 60
}
```

## 数据流

1. 应用启动 → 从 UserDefaults 读取配置
2. 用户点击状态栏 → 弹出 Popover
3. 选择要查看的帖子/用户 → ViewModel 调用 ApiClient
4. ApiClient 获取 HTML → Parser 解析为模型
5. View 观察 ViewModel 变化 → 自动更新 UI
6. 定时刷新 → 重复步骤 3-5

## API 端点

NGA 论坛相关 URL：

- 帖子页面: `https://bbs.nga.cn/read.php?tid={tid}`
- 用户发言: `https://bbs.nga.cn/nuke.php?func=ucp&uid={uid}`

## UI 规格

### 状态栏

- 图标: 简单的 "NGA" 文字或系统图标
- 点击: 弹出 Popover

### Popover

- 尺寸: 400x500
- 样式: 无箭头，附着在状态栏下方

### 帖子列表

- 每个 Cell 显示:
  - 楼层号（如 "#123"）
  - 作者名
  - 内容预览（截断到 2-3 行）
  - 时间

### 设置界面

- 帖子 ID 列表（可添加/删除）
- 用户 ID 列表（可添加/删除）
- 刷新间隔设置

## 第三方依赖

- **SwiftSoup**: https://github.com/scinfu/SwiftSoup
  - 用途: HTML 解析
  - 集成方式: Swift Package Manager

## 后续迭代（MVP 之后）

- 剪贴板检测自动添加
- 新回复通知
- 本地收藏
- 回复搜索
- 账号登录
- 发回复功能

## 风险与考量

- NGA 页面结构变化可能导致解析失败
- 频繁请求可能被限流
- 需要处理网络错误和超时
