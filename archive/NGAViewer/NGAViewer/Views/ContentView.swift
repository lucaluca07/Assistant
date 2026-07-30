import SwiftUI

struct ContentView: View {
    @StateObject private var viewModel = ContentViewModel()
    @State private var showingSettings = false
    @State private var showingLogin = false

    var body: some View {
        VStack(spacing: 0) {
            // 顶部标题栏
            HStack {
                Text("NGA 用户动态")
                    .font(.headline)
                Spacer()
                if viewModel.isLoggedIn {
                    Circle()
                        .fill(.green)
                        .frame(width: 8, height: 8)
                    Text("已登录")
                        .font(.caption)
                        .foregroundColor(.secondary)
                } else {
                    Circle()
                        .fill(.orange)
                        .frame(width: 8, height: 8)
                    Text("未登录")
                        .font(.caption)
                        .foregroundColor(.secondary)
                }
            }
            .padding(.horizontal)
            .padding(.top, 12)

            Divider()
                .padding(.top, 8)

            // 内容区域
            Group {
                if viewModel.isLoading && viewModel.activities.isEmpty {
                    VStack(spacing: 12) {
                        ProgressView()
                        Text("加载中...")
                            .foregroundColor(.secondary)
                    }
                    .frame(maxHeight: .infinity)
                } else if viewModel.activities.isEmpty {
                    VStack(spacing: 16) {
                        Image(systemName: "tray")
                            .font(.system(size: 48))
                            .foregroundColor(.secondary)

                        if viewModel.storage.monitoredUserIds.isEmpty {
                            VStack(spacing: 8) {
                                Text("暂无监控用户")
                                    .font(.headline)
                                Text("点击「设置」添加要监控的用户 ID")
                                    .font(.caption)
                                    .foregroundColor(.secondary)
                            }
                        } else if !viewModel.isLoggedIn {
                            VStack(spacing: 8) {
                                Text("需要登录")
                                    .font(.headline)
                                Text("点击「登录」使用 NGA App 扫码登录")
                                    .font(.caption)
                                    .foregroundColor(.secondary)
                            }
                        } else {
                            VStack(spacing: 8) {
                                Text("暂无内容")
                                    .font(.headline)
                                Text("监控用户的发帖/回复将显示在这里")
                                    .font(.caption)
                                    .foregroundColor(.secondary)
                            }
                        }

                        if !viewModel.storage.monitoredUserIds.isEmpty && viewModel.isLoggedIn {
                            Button("刷新") {
                                Task {
                                    await viewModel.refresh()
                                }
                            }
                        }
                    }
                    .frame(maxHeight: .infinity)
                    .padding()
                } else {
                    List(viewModel.activities) { activity in
                        ActivityRow(activity: activity, viewModel: viewModel)
                    }
                    .listStyle(.plain)
                }
            }

            Divider()

            // 底部工具栏
            HStack {
                if !viewModel.isLoggedIn {
                    Button {
                        showingLogin = true
                    } label: {
                        Label("登录", systemImage: "person.crop.circle.badge.plus")
                    }
                } else {
                    Button {
                        viewModel.logout()
                    } label: {
                        Label("退出", systemImage: "person.crop.circle.badge.xmark")
                    }
                }

                Spacer()

                if viewModel.isLoading {
                    ProgressView()
                        .scaleEffect(0.6)
                } else {
                    Button {
                        Task {
                            await viewModel.refresh()
                        }
                    } label: {
                        Label("刷新", systemImage: "arrow.clockwise")
                    }
                }

                Button {
                    showingSettings = true
                } label: {
                    Label("设置", systemImage: "gearshape")
                }
            }
            .padding(.horizontal)
            .padding(.vertical, 10)
        }
        .frame(width: 480, height: 560)
        .sheet(isPresented: $showingSettings) {
            SettingsView(storage: viewModel.storage)
        }
        .sheet(isPresented: $showingLogin) {
            LoginView(viewModel: viewModel)
        }
        .task {
            await viewModel.loadAll()
            viewModel.startAutoRefresh()
        }
        .onDisappear {
            viewModel.stopAutoRefresh()
        }
    }
}

struct ActivityRow: View {
    let activity: UserActivity
    @ObservedObject var viewModel: ContentViewModel

    var body: some View {
        Button {
            viewModel.openActivityInBrowser(activity)
        } label: {
            VStack(alignment: .leading, spacing: 8) {
                HStack(alignment: .top, spacing: 8) {
                    Image(systemName: activity.icon)
                        .foregroundColor(activity.type == .newPost ? .blue : .green)

                    VStack(alignment: .leading, spacing: 4) {
                        HStack {
                            Text(activity.displayType)
                                .font(.caption)
                                .padding(.horizontal, 6)
                                .padding(.vertical, 2)
                                .background(
                                    activity.type == .newPost
                                        ? Color.blue.opacity(0.15)
                                        : Color.green.opacity(0.15)
                                )
                                .cornerRadius(4)

                            if let forumName = activity.forumName, !forumName.isEmpty {
                                Text(forumName)
                                    .font(.caption)
                                    .foregroundColor(.secondary)
                            }

                            Spacer()

                            Text(timeDisplay)
                                .font(.caption)
                                .foregroundColor(.secondary)
                        }

                        if !activity.title.isEmpty {
                            Text(activity.title)
                                .font(.subheadline)
                                .fontWeight(.medium)
                                .lineLimit(2)
                        }

                        Text(activity.content)
                            .font(.body)
                            .lineLimit(3)
                            .foregroundColor(.secondary)

                        HStack {
                            Text("UID: \(activity.uid)")
                                .font(.caption)
                                .foregroundColor(.secondary.opacity(0.6))
                            if let username = activity.username, !username.isEmpty {
                                Text(username)
                                    .font(.caption)
                                    .foregroundColor(.secondary.opacity(0.6))
                            }
                            Spacer()
                        }
                    }
                }
            }
            .padding(.vertical, 6)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }

    private var timeDisplay: String {
        let formatter = RelativeDateTimeFormatter()
        formatter.unitsStyle = .abbreviated
        formatter.locale = Locale(identifier: "zh_CN")

        if activity.timestamp.timeIntervalSinceNow < -60 {
            return formatter.localizedString(for: activity.timestamp, relativeTo: Date())
        } else {
            return "刚刚"
        }
    }
}

#Preview {
    ContentView()
}
