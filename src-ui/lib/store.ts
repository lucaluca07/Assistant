import { create } from 'zustand';
import {
  UserActivity,
  loadAll,
  getMonitoredUsers,
  getRefreshInterval,
  getLoginStatus,
  logout as logoutApi,
  addMonitoredUser as addMonitoredUserApi,
  removeMonitoredUser as removeMonitoredUserApi,
  setRefreshInterval as setRefreshIntervalApi,
  openInBrowser,
} from './bindings';

interface AppState {
  activities: UserActivity[];
  monitoredUsers: string[];
  refreshInterval: number;
  isLoggedIn: boolean;
  isLoading: boolean;
  showSettings: boolean;
  showLogin: boolean;
  error: string | null;

  loadActivities: () => Promise<void>;
  loadMonitoredUsers: () => Promise<void>;
  loadSettings: () => Promise<void>;
  loadLoginStatus: () => Promise<void>;
  setShowSettings: (show: boolean) => void;
  setShowLogin: (show: boolean) => void;
  addMonitoredUser: (uid: string) => Promise<void>;
  removeMonitoredUser: (uid: string) => Promise<void>;
  setRefreshInterval: (seconds: number) => Promise<void>;
  logout: () => Promise<void>;
  openActivity: (activity: UserActivity) => Promise<void>;
  openUserProfile: (uid: string) => Promise<void>;
}

export const useAppStore = create<AppState>((set, get) => ({
  activities: [],
  monitoredUsers: [],
  refreshInterval: 60,
  isLoggedIn: false,
  isLoading: false,
  showSettings: false,
  showLogin: false,
  error: null,

  loadActivities: async () => {
    set({ isLoading: true, error: null });
    try {
      const activities = await loadAll();
      set({ activities, isLoading: false });
    } catch (error) {
      set({ error: String(error), isLoading: false });
    }
  },

  loadMonitoredUsers: async () => {
    try {
      const users = await getMonitoredUsers();
      set({ monitoredUsers: users });
    } catch (error) {
      console.error('Failed to load monitored users:', error);
    }
  },

  loadSettings: async () => {
    try {
      const interval = await getRefreshInterval();
      set({ refreshInterval: interval });
    } catch (error) {
      console.error('Failed to load settings:', error);
    }
  },

  loadLoginStatus: async () => {
    try {
      const loggedIn = await getLoginStatus();
      set({ isLoggedIn: loggedIn });
    } catch (error) {
      console.error('Failed to load login status:', error);
    }
  },

  setShowSettings: (show: boolean) => set({ showSettings: show }),
  setShowLogin: (show: boolean) => set({ showLogin: show }),

  addMonitoredUser: async (uid: string) => {
    await addMonitoredUserApi(uid);
    await get().loadMonitoredUsers();
    await get().loadActivities();
  },

  removeMonitoredUser: async (uid: string) => {
    await removeMonitoredUserApi(uid);
    await get().loadMonitoredUsers();
    await get().loadActivities();
  },

  setRefreshInterval: async (seconds: number) => {
    await setRefreshIntervalApi(seconds);
    set({ refreshInterval: seconds });
  },

  logout: async () => {
    await logoutApi();
    set({ isLoggedIn: false, activities: [] });
  },

  openActivity: async (activity: UserActivity) => {
    let url = 'https://bbs.nga.cn/';
    if (activity.tid) {
      url = `https://bbs.nga.cn/read.php?tid=${activity.tid}`;
      if (activity.pid) {
        url += `&pid=${activity.pid}`;
      }
    } else if (activity.uid) {
      url = `https://bbs.nga.cn/nuke.php?func=ucp&uid=${activity.uid}`;
    }
    await openInBrowser(url);
  },

  openUserProfile: async (uid: string) => {
    const url = `https://bbs.nga.cn/nuke.php?func=ucp&uid=${uid}`;
    await openInBrowser(url);
  },
}));
