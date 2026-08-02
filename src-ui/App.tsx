import { useEffect } from 'react';
import { useAppStore } from './lib/store';
import { Content } from './components/Content';
import { Settings } from './components/Settings';
import { LoginWebView } from './components/LoginWebView';
import { AppShell } from './components/shell/AppShell';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { listen } from '@tauri-apps/api/event';

function App() {
  const { showSettings, showLogin, setShowSettings, setShowLogin } = useAppStore();

  useEffect(() => {
    const appWindow = getCurrentWindow();
    appWindow.show().catch(console.error);

    const unlistenPromise = listen('show-settings', () => {
      setShowSettings(true);
    });
    const openSettingsHandler = () => setShowSettings(true);
    window.addEventListener('open-settings', openSettingsHandler);

    return () => {
      unlistenPromise.then(unlisten => unlisten());
      window.removeEventListener('open-settings', openSettingsHandler);
    };
  }, [setShowSettings]);

  return (
    <div className="h-screen w-screen overflow-hidden">
      <AppShell nga={<Content />} trading={<div className="p-6 text-slate-500">交易助手即将开放</div>} />
      {showSettings && (
        <Settings onClose={() => setShowSettings(false)} />
      )}
      {showLogin && (
        <LoginWebView onClose={() => setShowLogin(false)} />
      )}
    </div>
  );
}

export default App;
