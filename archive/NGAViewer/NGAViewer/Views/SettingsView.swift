import SwiftUI

struct SettingsView: View {
    @ObservedObject var storage: Storage
    @Environment(\.dismiss) private var dismiss
    @State private var newUserId = ""

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    if storage.isLoggedIn {
                        HStack {
                            Image(systemName: "checkmark.circle.fill")
                                .foregroundColor(.green)
                            Text("已登录")
                            Spacer()
                            Button("退出登录") {
                                storage.clearAuth()
                            }
                        }
                    } else {
                        HStack {
                            Image(systemName: "xmark.circle.fill")
                                .foregroundColor(.secondary)
                            Text("未登录")
                            Spacer()
                            Text("需要登录才能查看用户动态")
                                .font(.caption)
                                .foregroundColor(.secondary)
                        }
                    }
                }

                Section("监控的用户 ID") {
                    ForEach(storage.monitoredUserIds, id: \.self) { uid in
                        HStack {
                            Text(uid)
                            Spacer()
                            Button("打开") {
                                if let url = URL(string: "https://bbs.nga.cn/nuke.php?func=ucp&uid=\(uid)") {
                                    NSWorkspace.shared.open(url)
                                }
                            }
                            .buttonStyle(.link)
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
                                let id = newUserId.trimmingCharacters(in: .whitespacesAndNewlines)
                                storage.addUserId(id)
                                newUserId = ""
                            }
                        }
                        .disabled(newUserId.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                    }
                }

                Section("刷新间隔") {
                    Stepper("每 \(storage.refreshInterval) 秒", value: $storage.refreshInterval, in: 30...600, step: 10)
                }

                Section("说明") {
                    Text("如何获取用户 ID：")
                        .font(.headline)
                    Text("1. 在 NGA 论坛点击用户头像进入用户主页\n2. URL 中 uid= 后面的数字就是用户 ID")
                        .font(.caption)
                        .foregroundColor(.secondary)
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
        .frame(width: 480, height: 500)
    }
}

#Preview {
    SettingsView(storage: Storage.shared)
}
