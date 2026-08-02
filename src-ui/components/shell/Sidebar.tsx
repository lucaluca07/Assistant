type SidebarProps = {
  active: 'nga' | 'trading';
  onSelect: (module: 'nga' | 'trading') => void;
  onSettings: () => void;
};

export function Sidebar({ active, onSelect, onSettings }: SidebarProps) {
  return (
    <aside className="flex w-52 flex-col gap-2 border-r border-slate-200 bg-white p-3">
      <button
        type="button"
        className={active === 'nga' ? 'rounded-lg bg-slate-900 px-3 py-2 text-left text-sm text-white' : 'rounded-lg px-3 py-2 text-left text-sm text-slate-700 hover:bg-slate-100'}
        onClick={() => onSelect('nga')}
      >
        NGA 动态
      </button>
      <button
        type="button"
        className={active === 'trading' ? 'rounded-lg bg-slate-900 px-3 py-2 text-left text-sm text-white' : 'rounded-lg px-3 py-2 text-left text-sm text-slate-700 hover:bg-slate-100'}
        onClick={() => onSelect('trading')}
      >
        交易助手
      </button>
      <div className="mt-auto pt-3">
        <button
          type="button"
          className="w-full rounded-lg border border-slate-200 px-3 py-2 text-left text-sm text-slate-700 hover:bg-slate-100"
          onClick={onSettings}
        >
          设置
        </button>
      </div>
    </aside>
  );
}
