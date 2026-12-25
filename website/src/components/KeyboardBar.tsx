import { useEffect } from 'react';

const SHORTCUTS = [
  { key: 'H', label: 'HOME', target: 'top' },
  { key: 'T', label: 'TOUR', target: 'showcase' },
  { key: 'G', label: 'SCREENS', target: 'gallery' },
  { key: 'F', label: 'RAM', target: 'footprint' },
  { key: 'L', label: 'RGB', target: 'lighting' },
  { key: 'C', label: 'LAPTOPS', target: 'compatibility' },
  { key: 'S', label: 'SETUP', target: 'setup' },
];

/** Bottom-docked terminal keyboard strip inspired directly by Photo 3. */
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
        document.getElementById(hit.target)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
      }
    }
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  return (
    <div
      className="fixed bottom-0 left-0 right-0 z-30 hidden border-t border-[#1E232E] bg-[#060709]/92 backdrop-blur-xl lg:block"
      aria-label="Keyboard navigation shortcuts"
    >
      <div className="mx-auto flex h-10 max-w-[1380px] items-center justify-between border-x border-[#1E232E] px-6 font-mono-tech text-[10px] tracking-[0.14em]">
        <span className="text-[#5D6577]">^ NAVIGATE WITH KEYBOARD</span>
        <div className="flex items-center gap-1">
          {SHORTCUTS.map((s) => (
            <button
              key={s.key}
              type="button"
              onClick={() =>
                document.getElementById(s.target)?.scrollIntoView({ behavior: 'smooth', block: 'start' })
              }
              className="group inline-flex items-center gap-1.5 px-2.5 py-1 text-[#9CA4B5] transition-colors hover:bg-[#181C25] hover:text-[#F2F4F8]"
            >
              <span className="text-[#E2E5EC]">^{s.key}</span>
              <span>{s.label}</span>
            </button>
          ))}
        </div>
        <span className="text-[#34D374]">10–15 MB · v0.1.1</span>
      </div>
    </div>
  );
}
