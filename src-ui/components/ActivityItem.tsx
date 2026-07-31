import { UserActivity } from '../lib/bindings';
import { useAppStore } from '../lib/store';
import { MessageSquare, FileText } from 'lucide-react';

interface ActivityItemProps {
  activity: UserActivity;
}

function relativeTime(timestamp: number): string {
  const now = Date.now() / 1000;
  const diff = now - timestamp;

  if (diff < 60) return '刚刚';
  if (diff < 3600) return `${Math.floor(diff / 60)} 分钟前`;
  if (diff < 86400) return `${Math.floor(diff / 3600)} 小时前`;
  return `${Math.floor(diff / 86400)} 天前`;
}

export function ActivityItem({ activity }: ActivityItemProps) {
  const openActivity = useAppStore(state => state.openActivity);

  const isNewPost = activity.type === 'NewPost';
  const icon = isNewPost ? <FileText className="w-4 h-4 text-blue-500" /> : <MessageSquare className="w-4 h-4 text-green-500" />;
  const tagText = isNewPost ? '主题' : '回复';
  const tagBg = isNewPost ? 'bg-blue-100 text-blue-800' : 'bg-green-100 text-green-800';

  return (
    <button
      onClick={() => openActivity(activity)}
      className="w-full text-left p-3 hover:bg-gray-50 transition-colors border-b border-gray-100 last:border-0"
    >
      <div className="flex items-start gap-2">
        {icon}
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2 mb-1">
            <span className={`text-xs px-2 py-0.5 rounded ${tagBg}`}>
              {tagText}
            </span>
            {activity.forumName && (
              <span className="text-xs text-gray-500">{activity.forumName}</span>
            )}
            <span className="text-xs text-gray-400 ml-auto">
              {relativeTime(activity.timestamp)}
            </span>
          </div>
          {activity.title && (
            <h4 className="font-medium text-gray-900 mb-1 line-clamp-2">
              {activity.title}
            </h4>
          )}
          <p className="text-sm text-gray-600 line-clamp-3">
            {activity.content}
          </p>
          <div className="flex items-center gap-2 mt-2 text-xs text-gray-400">
            <span>UID: {activity.uid}</span>
            {activity.username && <span>{activity.username}</span>}
          </div>
        </div>
      </div>
    </button>
  );
}
