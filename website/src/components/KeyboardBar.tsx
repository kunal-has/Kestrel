import { useEffect } from 'react';

const SHORTCUTS = [
  { key: 'H', label: 'Home', target: 'top' },
  { key: 'T', label: 'Tour', target: 'showcase' },
  { key: 'F', label: 'Footprint', target: 'footprint' },
  { key: 'L', label: 'Lighting', target: 'lighting' },
  { key: 'C', label: 'Laptops', target: 'compatibility' },
  { key: 'S', label: 'Setup', target: 'setup' },
];

export function KeyboardBar() {
  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      const el = e.target as HTMLElement | null;
      if (el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || el.isContentEditable)) {
        return;
      }

      const hit = SHORTCUTS.find((s) => s.key.toLowerCase() === e.key.toLowerCase());
      if (hit) {
        e.preventDefault();
        const node = document.getElementById(hit.target);
        node?.scrollIntoView({ behavior: 'smooth', block: 'start' });
      }
    }

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  function jumpTo(id: string) {
    document.getElementById(id)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }

  return (
    <div
      className="pointer-events-none fixed bottom-4 left-0 right-0 z-30 hidden justify-center px-4 lg:flex"
      aria-label="Keyboard navigation shortcuts"
    >
      <div className="pointer-events-auto flex items-center gap-1 rounded-full border border-[#232834] bg-[#0D0F13]/82 px-2 py-1.5 shadow-[0_12px_32px_rgba(0,0,0,0.45)] backdrop-blur-xl">
        <span className="px-2 font-mono-tech text-[10px] uppercase tracking-[0.14em] text-[#646C7E]">
          [KEYS]
        </span>
        {SHORTCUTS.map((s) => (
          <button
            key={s.key}
            type="button"
            onClick={() => jumpTo(s.target)}
            className="group inline-flex items-center gap-1.5 rounded-full px-2 py-1 font-mono-tech text-[10px] uppercase tracking-[0.08em] text-[#9CA4B5] transition-colors hover:bg-[#1F242F] hover:text-[#F2F4F8]"
          >
            <kbd className="rounded border border-[#2E3444] bg-[#191D26] px-1.5 py-0.5 text-[9px] text-[#E2E5EC] transition-colors group-hover:border-[#E2E5EC]/60">
              {s.key}
            </kbd>
            <span>{s.label}</span>
          </button>
        ))}
      </div>
    </div>
  );
}
