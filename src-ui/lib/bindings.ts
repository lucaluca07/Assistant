import { invoke } from '@tauri-apps/api/core';

export type ActivityType = 'NewPost' | 'Reply';

export interface UserActivity {
  id: string;
  uid: string;
  username?: string;
  type: ActivityType;
  title: string;
  content: string;
  forumName?: string;
  tid?: string;
  pid?: string;
  timestamp: number;
  rawTime: string;
}

export async function loadUser(uid: string): Promise<UserActivity[]> {
  return invoke<UserActivity[]>('load_user', { uid });
}

export async function loadAll(): Promise<UserActivity[]> {
  return invoke<UserActivity[]>('load_all');
}

export async function setAuthCookie(cookie: string): Promise<void> {
  return invoke('set_auth_cookie', { cookie });
}

export async function setAuth(uid: string, token: string): Promise<void> {
  return invoke('set_auth', { uid, token });
}

export async function logout(): Promise<void> {
  return invoke('logout');
}

export async function openInBrowser(url: string): Promise<void> {
  return invoke('open_in_browser', { url });
}

export async function getMonitoredUsers(): Promise<string[]> {
  return invoke<string[]>('get_monitored_users');
}

export async function addMonitoredUser(uid: string): Promise<void> {
  return invoke('add_monitored_user', { uid });
}

export async function removeMonitoredUser(uid: string): Promise<void> {
  return invoke('remove_monitored_user', { uid });
}

export async function getRefreshInterval(): Promise<number> {
  return invoke<number>('get_refresh_interval');
}

export async function setRefreshInterval(seconds: number): Promise<void> {
  return invoke('set_refresh_interval', { seconds });
}

export async function getLoginStatus(): Promise<boolean> {
  return invoke<boolean>('get_login_status');
}
