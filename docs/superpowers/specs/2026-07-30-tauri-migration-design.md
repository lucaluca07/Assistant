# NGAViewer Tauri 迁移设计文档

**日期:** 2026-07-30
**版本:** 1.0
**状态:** 待审核

## 概述

将现有的 Swift/SwiftUI macOS 状态栏应用迁移到 Tauri 技术栈，使用 Rust + React + TypeScript。

### 决策记录

| 问题 | 决策 | 原因 |
|------|------|------|
| 目标平台 | 仅 macOS | 用户需求保持与原版本一致 |
| 前端框架 | React + TypeScript | Tauri 生态最成熟，团队熟悉 |
| 迁移方案 | 完整重写（方案 A） | 代码统一，长期维护性好 |
| 状态栏功能 | 增强版（未读指示器 + 右键菜单） | 用户需求 |
| 旧项目处理 | 归档到 archive/ 目录 | 用户选择完全替换 |

## 技术栈

### 后端 (Rust)
- **框架:** Tauri 2.x
- **HTTP 客户端:** reqwest
- **编码处理:** encoding_rs (GBK)
- **HTML 解析:** scraper
- **JSON:** serde + serde_json
- **异步运行时:** tokio
- **持久化:** tauri-plugin-store 或直接 JSON 文件

### 前端 (React)
- **框架:** React 18 + TypeScript
- **构建工具:** Vite
- **样式:** Tailwind CSS
- **组件库:** shadcn/ui
- **状态管理:** Zustand (轻量)
- **WebView:** Tauri 内置 webview

## 项目结构

```
nga-viewer/
├── archive/                    # 原 Swift 项目备份
│   └── NGAViewer/
├── src/                        # Rust 后端
│   ├── main.rs                 # Tauri 入口
│   ├── api.rs                  # NGA API 客户端
│   ├── parser.rs               # HTML/JSON 解析器
│   ├── models.rs               # 数据模型
│   ├── storage.rs              # 持久化管理
│   └── tray.rs                 # 状态栏管理
├── src-ui/                     # React 前端
│   ├── components/
│   │   ├── App.tsx             # 主应用组件
│   │   ├── Timeline.tsx        # 时间线列表
│   │   ├── ActivityItem.tsx    # 单个动态项
│   │   ├── LoginWebView.tsx    # 登录 WebView
│   │   └── Settings.tsx        # 设置面板
│   ├── lib/
│   │   ├── bindings.ts         # Tauri 命令绑定
│   │   └── store.ts            # Zustand 状态管理
│   ├── main.tsx
│   └── index.css
├── icons/
│   └── icon.png                # 应用图标
├── tauri.conf.json             # Tauri 配置
├── package.json
├── tsconfig.json
├── vite.config.ts
├── Cargo.toml
└── README.md
```

## 数据模型

### UserActivity

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type")]
pub enum ActivityType {
    NewPost,
    Reply,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserActivity {
    pub id: String,
    pub uid: String,
    pub username: Option<String>,
    #[serde(rename = "type")]
    pub activity_type: ActivityType,
    pub title: String,
    pub content: String,
    pub forum_name: Option<String>,
    pub tid: Option<String>,
    pub pid: Option<String>,
    pub timestamp: i64,  // Unix timestamp
    pub raw_time: String,
}
```

TypeScript 对应类型：
```typescript
type ActivityType = 'NewPost' | 'Reply';

interface UserActivity {
  id: string;
  uid: string;
  username?: string;
  type: ActivityType;
  title: string;
  content: string;
  forum_name?: string;
  tid?: string;
  pid?: string;
  timestamp: number;
  raw_time: string;
}
```

## Tauri Commands

| 命令 | 参数 | 返回 | 说明 |
|------|------|------|------|
| `load_user` | `uid: string` | `Vec<UserActivity>` | 加载单个用户动态 |
| `load_all` | - | `Vec<UserActivity>` | 加载所有监控用户 |
| `set_auth_cookie` | `cookie: string` | - | 设置完整 Cookie |
| `set_auth` | `uid: string, token: string` | - | 设置认证信息 |
| `logout` | - | - | 清除认证信息 |
| `open_in_browser` | `url: string` | - | 在浏览器打开链接 |
| `get_monitored_users` | - | `Vec<string>` | 获取监控用户列表 |
| `add_monitored_user` | `uid: string` | - | 添加监控用户 |
| `remove_monitored_user` | `uid: string` | - | 移除监控用户 |
| `get_refresh_interval` | - | `number` | 获取刷新间隔（秒） |
| `set_refresh_interval` | `seconds: number` | - | 设置刷新间隔 |
| `get_login_status` | - | `boolean` | 获取登录状态 |

## 前端 UI 设计

### 主窗口 (480x560)

```
┌─────────────────────────────────────┐
│  NGA 用户动态          ● 已登录    │ ← Header
├─────────────────────────────────────┤
│                                     │
│  [📄] 主题  游戏版块    5分钟前    │
│  这是帖子标题                        │ ← ActivityItem
│  这是帖子内容摘要...                 │
│  UID: 12345  用户名                 │
│                                     │
│  [↩️] 回复  动漫版块    10分钟前   │
│  回复的标题                          │
│  ...                                │
│                                     │
├─────────────────────────────────────┤
│ [退出]     [刷新]   [设置]          │ ← Footer
└─────────────────────────────────────┘
```

### 登录窗口 (580x680)

- WebView 加载 https://bbs.nga.cn/nuke.php?__lib=login&__act=account
- 自动检测并提取 Cookie (`ngaPassportUid`, `ngaPassportCid`, `guestJs`)
- 底部：取消 / 完成 按钮

### 设置窗口 (480x500)

- 登录状态显示
- 监控用户 ID 列表（添加/删除/打开）
- 刷新间隔设置 (30-600 秒，步长 10)
- 使用说明

### 状态栏 Tray

- **左键点击:** 切换主窗口显示/隐藏
- **右键菜单:**
  - 显示窗口
  - 立即刷新
  - 设置
  - 退出
- **未读指示器:** 有新动态时显示红点

## 持久化设计

使用 JSON 文件存储，位置: `{app_data_dir}/nga-viewer/config.json`

```json
{
  "monitoredUserIds": ["12345", "67890"],
  "refreshInterval": 60,
  "authCookie": "ngaPassportUid=xxx; ngaPassportCid=yyy; guestJs=zzz",
  "authUid": "xxx",
  "authToken": "yyy"
}
```

## API 客户端设计

### 端点

1. **用户页面:** `https://bbs.nga.cn/nuke.php?func=ucp&uid={uid}&act=reply`
   - 获取用户回复列表

2. **帖子详情:** `https://bbs.nga.cn/read.php?tid={tid}&__output=11`
   - 获取帖子 JSON 数据

### 请求特性

- User-Agent: 模拟浏览器
- Cookie 自动携带
- GBK 编码正确处理
- 403 错误时自动提取 guestJs 并重试
- 最多重试 3 次，每次添加随机 `rand` 参数

## 解析器设计

### 解析策略

1. **优先尝试 JSON:** 查找页面中的 `__T` (主题) 和 `__R` (回复) 变量
2. **回退 HTML 提取:** 使用 `scraper` 解析 HTML 提取数据
3. **占位符提示:** 未登录时显示提示信息

### BBCode 清理

移除或转换以下标签:
- `[b]`, `[i]`, `[u]` → 纯文本
- `[color=...]`, `[size=...]`, `[font=...]` → 纯文本
- `[url=...]...[/url]` → 只保留内容
- `[img=...]...[/img]` → `[图片]`
- `[quote]...[/quote]` → 只保留内容
- `[list]`, `[*]` → 转换为项目符号
- `<br/>`, `<br>` → `\n`
- `&nbsp;` → 空格

## 状态栏 Tray 设计

### 图标

- 使用简洁的 "NGA" 文字图标或论坛 logo
- 有未读时右上角显示红色圆点

### 事件处理

- `on_left_click`: 切换窗口可见性
- `on_right_click`: 显示右键菜单

### 右键菜单

```
显示窗口
─────────
立即刷新
设置
─────────
退出
```

## tauri.conf.json 配置要点

```json
{
  "build": {
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build",
    "devUrl": "http://localhost:5173",
    "frontendDist": "../dist"
  },
  "app": {
    "windows": [
      {
        "title": "NGA 用户动态",
        "width": 480,
        "height": 560,
        "resizable": false,
        "visible": false
      }
    ],
    "security": {
      "csp": null
    },
    "macOSPrivateApi": true
  },
  "bundle": {
    "targets": ["dmg"],
    "icon": ["icons/icon.png"]
  }
}
```

## 实现顺序

1. 初始化 Tauri 项目
2. 实现 Rust 数据模型
3. 实现 API 客户端和解析器
4. 实现持久化存储
5. 实现 Tauri commands
6. 实现状态栏 tray
7. React 基础 UI 组件
8. WebView 登录功能
9. 状态管理和事件绑定
10. 测试和优化

## 注意事项

- GBK 编码处理是关键（NGA 使用 GBK）
- Cookie 需要正确传递和持久化
- 并发加载多个用户时注意限流
- 保持与原 Swift 版本一致的用户体验
