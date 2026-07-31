import { useEffect } from 'react';
import { useAppStore } from '../lib/store';
import { setAuthCookie, setAuth } from '../lib/bindings';
import { X } from 'lucide-react';

interface LoginWebViewProps {
  onClose: () => void;
}

export function LoginWebView({ onClose }: LoginWebViewProps) {
  const { loadLoginStatus, loadActivities } = useAppStore();

  // Note: Full webview integration requires the tauri-plugin-webview
  // For now, this is a placeholder that instructs the user
  // The complete implementation would use the webview plugin to embed NGA login page

  const handleManualCookieInput = async () => {
    const cookie = prompt('请输入 Cookie (从浏览器复制)：');
    if (cookie) {
      await setAuthCookie(cookie);
      await loadLoginStatus();
      await loadActivities();
      onClose();
    }
  };

  return (
    <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50">
      <div className="bg-white rounded-lg shadow-xl w-full max-w-2xl overflow-hidden">
        <div className="flex items-center justify-between px-4 py-3 border-b border-gray-200">
          <div>
            <h2 className="text-lg font-semibold text-gray-900">登录 NGA</h2>
            <p className="text-xs text-gray-500 mt-0.5">请按说明登录后，Cookie 将自动保存</p>
          </div>
          <button
            onClick={onClose}
            className="p-1 hover:bg-gray-100 rounded transition-colors"
          >
            <X className="w-5 h-5 text-gray-500" />
          </button>
        </div>

        <div className="p-6">
          <div className="bg-gray-50 p-4 rounded-lg mb-4">
            <h3 className="font-medium text-gray-900 mb-2">登录步骤：</h3>
            <ol className="text-sm text-gray-600 space-y-1 list-decimal list-inside">
              <li>在浏览器中打开 <a href="https://bbs.nga.cn/nuke.php?__lib=login&__act=account" target="_blank" className="text-blue-500 underline">https://bbs.nga.cn/nuke.php?__lib=login&__act=account</a></li>
              <li>使用 NGA App 扫码或账号密码登录</li>
              <li>登录成功后，复制浏览器中的 Cookie</li>
              <li>点击下方按钮粘贴 Cookie</li>
            </ol>
          </div>

          <div className="flex justify-end gap-2">
            <button
              onClick={onClose}
              className="px-4 py-2 text-gray-600 hover:text-gray-800 rounded-lg text-sm transition-colors"
            >
              取消
            </button>
            <button
              onClick={handleManualCookieInput}
              className="px-4 py-2 bg-blue-500 text-white rounded-lg text-sm hover:bg-blue-600 transition-colors"
            >
              粘贴 Cookie
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
