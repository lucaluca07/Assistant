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

## 技术栈

- Tauri 2.x
- Rust (后端)
- React + TypeScript + Vite (前端)
- Tailwind CSS (样式)

## 开发

```bash
# 安装依赖
npm install

# 开发模式
npm run tauri dev

# 构建
npm run tauri build
```

## 使用方法

1. 运行应用后，菜单栏会出现 "NGA" 图标
2. 点击图标打开弹出窗口
3. 点击「登录」按钮，在打开的 WebView 中使用 NGA App 扫码登录
4. 登录成功后点击「设置」添加要监控的用户 ID
5. 用户的发帖和回复将按时间线显示
6. 点击任意动态可在浏览器中打开原帖子

## 获取用户 ID

- 在 NGA 论坛点击用户头像进入用户主页
- URL 中 `uid=` 后面的数字就是用户 ID

## 原项目

原 Swift 版本已归档至 `archive/NGAViewer/` 目录
