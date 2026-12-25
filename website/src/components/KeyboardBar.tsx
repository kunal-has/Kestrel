import { useEffect } from 'react';

const SHORTCUTS = [
  { key: 'H', label: 'HOME', target: 'top' },
  { key: 'O', label: 'ORBIT', target: 'orbit' },
  { key: 'M', label: 'RAM', target: 'metrics' },
  { key: 'G', label: 'SCREENS', target: 'gallery' },
  { key: 'L', label: 'RGB', target: 'lighting' },
  { key: 'D', label: 'DOWNLOAD', target: 'download' },
];

export function KeyboardBar() {
  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      const el = e.target as HTMLElement | null;
      if (el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || el.isContentEditable)) return;
      const hit = SHORTCUTS.find((s) => s.key.toLowerCase() === e.key.toLowerCase());
      if (hit) {
        e.preventDefault();
        document.getElementById(hit.target)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
      }
    }
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  return (
    <div
      className="fixed bottom-0 left-0 right-0 z-30 hidden border-t border-white/[0.06] bg-[#050507]/88 backdrop-blur-xl lg:block"
      aria-label="Keyboard shortcuts"
    >
      <div className="mx-auto flex h-9 max-w-[1380px] items-center justify-between px-12 font-mono-tech text-[9.5px] uppercase tracking-[0.2em] text-white/35">
        <span>Keyboard nav</span>
        <div className="flex items-center gap-5">
          {SHORTCUTS.map((s) => (
            <button
              key={s.key}
              type="button"
              onClick={() =>
                document.getElementById(s.target)?.scrollIntoView({ behavior: 'smooth', block: 'start' })
              }
              className="transition-colors hover:text-white"
            >
              <span className="mr-1.5 text-white/80">^{s.key}</span>
              {s.label}
            </button>
          ))}
        </div>
        <span>10–15 MB · v0.1.1</span>
      </div>
    </div>
  );
}
