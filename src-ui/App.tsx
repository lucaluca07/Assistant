import { useEffect } from 'react';
import { useAppStore } from './lib/store';
import { Content } from './components/Content';
import { Settings } from './components/Settings';
import { LoginWebView } from './components/LoginWebView';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { listen } from '@tauri-apps/api/event';

function App() {
  const { showSettings, showLogin, setShowSettings, setShowLogin } = useAppStore();

  useEffect(() => {
    const window = getCurrentWindow();
    window.show().catch(console.error);

    const unlistenPromise = listen('show-settings', () => {
      setShowSettings(true);
    });

    return () => {
      unlistenPromise.then(unlisten => unlisten());
    };
  }, []);

  return (
    <div className="h-screen w-screen overflow-hidden">
      <Content />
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
