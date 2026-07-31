import { useState } from 'react';
import { useAppStore } from '../lib/store';
import { X, CheckCircle, XCircle, Trash2, ExternalLink } from 'lucide-react';

interface SettingsProps {
  onClose: () => void;
}

export function Settings({ onClose }: SettingsProps) {
  const {
    monitoredUsers,
    refreshInterval,
    isLoggedIn,
    addMonitoredUser,
    removeMonitoredUser,
    setRefreshInterval,
    openUserProfile,
  } = useAppStore();

  const [newUserId, setNewUserId] = useState('');

  const handleAddUser = () => {
    const uid = newUserId.trim();
    if (uid) {
      addMonitoredUser(uid);
      setNewUserId('');
    }
  };

  return (
    <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50">
      <div className="bg-white rounded-lg shadow-xl w-full max-w-md overflow-hidden">
        <div className="flex items-center justify-between px-4 py-3 border-b border-gray-200">
          <h2 className="text-lg font-semibold text-gray-900">设置</h2>
          <button
            onClick={onClose}
            className="p-1 hover:bg-gray-100 rounded transition-colors"
          >
            <X className="w-5 h-5 text-gray-500" />
          </button>
        </div>

        <div className="p-4 space-y-6 max-h-[400px] overflow-auto">
          <div className="flex items-center gap-3 p-3 bg-gray-50 rounded-lg">
            {isLoggedIn ? (
              <CheckCircle className="w-5 h-5 text-green-500" />
            ) : (
              <XCircle className="w-5 h-5 text-gray-400" />
            )}
            <span className="text-sm text-gray-700">
              {isLoggedIn ? '已登录' : '未登录'}
            </span>
            {!isLoggedIn && (
              <span className="text-xs text-gray-500 ml-auto">
                需要登录才能查看用户动态
              </span>
            )}
          </div>

          <div>
            <h3 className="text-sm font-medium text-gray-900 mb-3">监控的用户 ID</h3>
            <div className="space-y-2 mb-3">
              {monitoredUsers.map(uid => (
                <div key={uid} className="flex items-center gap-2 p-2 bg-gray-50 rounded-lg">
                  <span className="text-sm text-gray-700 flex-1">{uid}</span>
                  <button
                    onClick={() => openUserProfile(uid)}
                    className="p-1 text-blue-500 hover:text-blue-600 hover:bg-blue-50 rounded"
                  >
                    <ExternalLink className="w-4 h-4" />
                  </button>
                  <button
                    onClick={() => removeMonitoredUser(uid)}
                    className="p-1 text-red-500 hover:text-red-600 hover:bg-red-50 rounded"
                  >
                    <Trash2 className="w-4 h-4" />
                  </button>
                </div>
              ))}
            </div>
            <div className="flex gap-2">
              <input
                type="text"
                value={newUserId}
                onChange={e => setNewUserId(e.target.value)}
                placeholder="输入用户 ID"
                onKeyDown={e => e.key === 'Enter' && handleAddUser()}
                className="flex-1 px-3 py-2 border border-gray-300 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
              />
              <button
                onClick={handleAddUser}
                disabled={!newUserId.trim()}
                className="px-4 py-2 bg-blue-500 text-white rounded-lg text-sm hover:bg-blue-600 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
              >
                添加
              </button>
            </div>
          </div>

          <div>
            <h3 className="text-sm font-medium text-gray-900 mb-3">刷新间隔</h3>
            <div className="flex items-center gap-3">
              <input
                type="range"
                min={30}
                max={600}
                step={10}
                value={refreshInterval}
                onChange={e => setRefreshInterval(Number(e.target.value))}
                className="flex-1"
              />
              <span className="text-sm text-gray-600 w-20 text-right">
                每 {refreshInterval} 秒
              </span>
            </div>
          </div>

          <div className="pt-4 border-t border-gray-200">
            <h3 className="text-sm font-medium text-gray-900 mb-1">说明</h3>
            <p className="text-sm text-gray-600 mb-1">如何获取用户 ID：</p>
            <p className="text-sm text-gray-500">
              1. 在 NGA 论坛点击用户头像进入用户主页<br />
              2. URL 中 uid= 后面的数字就是用户 ID
            </p>
          </div>
        </div>
      </div>
    </div>
  );
}
