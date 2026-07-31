import { useEffect } from 'react';
import { useAppStore } from '../lib/store';
import { ActivityItem } from './ActivityItem';
import { RefreshCw, Settings, LogIn, LogOut, Loader2, Inbox } from 'lucide-react';
import { listen } from '@tauri-apps/api/event';

export function Content() {
  const {
    activities,
    monitoredUsers,
    isLoggedIn,
    isLoading,
    loadActivities,
    loadMonitoredUsers,
    loadSettings,
    loadLoginStatus,
    setShowSettings,
    setShowLogin,
    logout,
    refreshInterval,
  } = useAppStore();

  useEffect(() => {
    loadMonitoredUsers();
    loadSettings();
    loadLoginStatus();
    loadActivities();
  }, []);

  useEffect(() => {
    const unlistenPromise = listen('refresh', () => {
      loadActivities();
    });
    return () => {
      unlistenPromise.then(unlisten => unlisten());
    };
  }, []);

  useEffect(() => {
    const intervalMs = refreshInterval * 1000;
    const timer = setInterval(() => {
      loadActivities();
    }, intervalMs);
    return () => clearInterval(timer);
  }, [refreshInterval]);

  const showEmptyState = activities.length === 0;
  const showLoginPrompt = showEmptyState && !isLoggedIn && monitoredUsers.length > 0;
  const showNoUsersPrompt = showEmptyState && monitoredUsers.length === 0;

  return (
    <div className="flex flex-col h-full bg-white">
      <div className="flex items-center justify-between px-4 py-3 border-b border-gray-200">
        <h1 className="text-lg font-semibold text-gray-900">NGA 用户动态</h1>
        <div className="flex items-center gap-2">
          <div className={`w-2 h-2 rounded-full ${isLoggedIn ? 'bg-green-500' : 'bg-orange-500'}`} />
          <span className="text-xs text-gray-500">
            {isLoggedIn ? '已登录' : '未登录'}
          </span>
        </div>
      </div>

      <div className="flex-1 overflow-auto">
        {isLoading && activities.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-full text-gray-500">
            <Loader2 className="w-8 h-8 animate-spin mb-2" />
            <span>加载中...</span>
          </div>
        ) : showNoUsersPrompt ? (
          <div className="flex flex-col items-center justify-center h-full text-gray-500 p-6 text-center">
            <Inbox className="w-12 h-12 mb-4 text-gray-300" />
            <h3 className="text-lg font-medium text-gray-700 mb-1">暂无监控用户</h3>
            <p className="text-sm">点击「设置」添加要监控的用户 ID</p>
          </div>
        ) : showLoginPrompt ? (
          <div className="flex flex-col items-center justify-center h-full text-gray-500 p-6 text-center">
            <Inbox className="w-12 h-12 mb-4 text-gray-300" />
            <h3 className="text-lg font-medium text-gray-700 mb-1">需要登录</h3>
            <p className="text-sm mb-4">点击「登录」使用 NGA App 扫码登录</p>
            <button
              onClick={() => loadActivities()}
              className="flex items-center gap-2 px-4 py-2 bg-blue-500 text-white rounded-lg hover:bg-blue-600 transition-colors"
            >
              <RefreshCw className="w-4 h-4" />
              刷新
            </button>
          </div>
        ) : showEmptyState ? (
          <div className="flex flex-col items-center justify-center h-full text-gray-500 p-6 text-center">
            <Inbox className="w-12 h-12 mb-4 text-gray-300" />
            <h3 className="text-lg font-medium text-gray-700 mb-1">暂无内容</h3>
            <p className="text-sm">监控用户的发帖/回复将显示在这里</p>
            <button
              onClick={() => loadActivities()}
              className="flex items-center gap-2 px-4 py-2 bg-blue-500 text-white rounded-lg hover:bg-blue-600 transition-colors mt-4"
            >
              <RefreshCw className="w-4 h-4" />
              刷新
            </button>
          </div>
        ) : (
          <div>
            {activities.map(activity => (
              <ActivityItem key={activity.id} activity={activity} />
            ))}
          </div>
        )}
      </div>

      <div className="flex items-center justify-between px-4 py-3 border-t border-gray-200 bg-gray-50">
        {isLoggedIn ? (
          <button
            onClick={logout}
            className="flex items-center gap-2 px-3 py-1.5 text-sm text-gray-600 hover:text-gray-800 hover:bg-gray-100 rounded-lg transition-colors"
          >
            <LogOut className="w-4 h-4" />
            退出
          </button>
        ) : (
          <button
            onClick={() => setShowLogin(true)}
            className="flex items-center gap-2 px-3 py-1.5 text-sm text-gray-600 hover:text-gray-800 hover:bg-gray-100 rounded-lg transition-colors"
          >
            <LogIn className="w-4 h-4" />
            登录
          </button>
        )}

        <div className="flex items-center gap-2">
          {isLoading ? (
            <Loader2 className="w-4 h-4 animate-spin text-gray-400" />
          ) : (
            <button
              onClick={() => loadActivities()}
              className="p-1.5 text-gray-500 hover:text-gray-700 hover:bg-gray-200 rounded-lg transition-colors"
            >
              <RefreshCw className="w-4 h-4" />
            </button>
          )}

          <button
            onClick={() => setShowSettings(true)}
            className="flex items-center gap-2 px-3 py-1.5 text-sm text-gray-600 hover:text-gray-800 hover:bg-gray-100 rounded-lg transition-colors"
          >
            <Settings className="w-4 h-4" />
            设置
          </button>
        </div>
      </div>
    </div>
  );
}
