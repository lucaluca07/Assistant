import { useState } from 'react';
import { Sidebar } from './Sidebar';

type Module = 'nga' | 'trading';

type AppShellProps = {
  nga: React.ReactNode;
  trading: React.ReactNode;
};

export function AppShell({ nga, trading }: AppShellProps) {
  const [active, setActive] = useState<Module>('nga');

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-slate-50">
      <Sidebar
        active={active}
        onSelect={setActive}
        onSettings={() => window.dispatchEvent(new Event('open-settings'))}
      />
      <main className="min-w-0 flex-1 overflow-auto">{active === 'nga' ? nga : trading}</main>
    </div>
  );
}
