import { useEffect, useRef, useState } from 'react';
import { AnimatePresence, motion } from 'framer-motion';
import { Menu, X } from 'lucide-react';
import { REPO_URL, SETUP_DOWNLOAD_URL, VERSION } from '../data/content';

const NAV_ITEMS = [
  { id: 'architecture', label: 'Architecture' },
  { id: 'experience', label: 'Kestrel UI' },
  { id: 'lighting', label: 'Lighting' },
  { id: 'capabilities', label: 'Features' },
  { id: 'support', label: 'Support' },
  { id: 'download', label: 'Download' },
];

export function Navbar() {
  const barRef = useRef<HTMLDivElement>(null);
  const [activeId, setActiveId] = useState<string>('');
  const [scrolled, setScrolled] = useState(false);
  const [menuOpen, setMenuOpen] = useState(false);

  useEffect(() => {
    let rafId = 0;
    let ticking = false;

    function update() {
      ticking = false;
      const y = window.scrollY;
      const max = document.documentElement.scrollHeight - window.innerHeight;
      const p = max > 0 ? Math.min(1, Math.max(0, y / max)) : 0;
      if (barRef.current) {
        barRef.current.style.transform = `scaleX(${p.toFixed(4)})`;
      }
      setScrolled(y > 32);
      if (y < 240) setActiveId('');
    }

    function onScroll() {
      if (!ticking) {
        ticking = true;
        rafId = requestAnimationFrame(update);
      }
    }

    update();
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener('scroll', onScroll);
    };
  }, []);

  useEffect(() => {
    const sections = NAV_ITEMS.map((item) => document.getElementById(item.id)).filter(
      (el): el is HTMLElement => Boolean(el)
    );
    if (sections.length === 0) return;

    const obs = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting) {
            setActiveId(entry.target.id);
          }
        }
      },
      { rootMargin: '-38% 0px -48% 0px', threshold: 0.01 }
    );
    for (const s of sections) obs.observe(s);
    return () => obs.disconnect();
  }, []);

  return (
    <>
    <header
      style={{ paddingTop: 'env(safe-area-inset-top)' }}
      className={`fixed left-0 right-0 top-0 z-40 transition-colors duration-300 ${
        scrolled
          ? 'border-b border-[#EAE6DC]/12 bg-[#121211]/94'
          : 'border-b border-transparent bg-gradient-to-b from-[#121211]/88 to-transparent'
      }`}
    >
      <div className="mx-auto flex h-14 max-w-[1440px] items-center justify-between px-4 sm:px-8 lg:px-12">
        {/* Left: Emblem + Kestrel */}
        <a
          href="#top"
          onClick={() => setMenuOpen(false)}
          className="group flex items-center gap-2.5 text-[#EAE6DC] transition-opacity hover:opacity-80"
          aria-label="Kestrel home"
        >
          <img
            src="./kestrel-icon.png"
            alt=""
            width={22}
            height={22}
            className="h-[22px] w-[22px] object-contain opacity-90 transition-transform duration-300 group-hover:scale-105"
          />
          <span className="font-display-alt text-[17px] tracking-[0.06em] text-[#EAE6DC]">
            Kestrel
          </span>
        </a>

        {/* Center: Micro-uppercase Swiss navigation */}
        <nav aria-label="Primary navigation" className="hidden items-center gap-7 lg:flex">
          {NAV_ITEMS.map((item) => {
            const active = activeId === item.id;
            return (
              <a
                key={item.id}
                href={`#${item.id}`}
                className={`relative py-1 font-mono-tech text-[10px] uppercase tracking-[0.2em] transition-colors duration-200 ${
                  active ? 'text-[#EAE6DC]' : 'text-[#847F76] hover:text-[#EAE6DC]'
                }`}
              >
                {item.label}
                {active && (
                  <motion.span
                    layoutId="nav-underline"
                    transition={{ type: 'spring', stiffness: 420, damping: 36 }}
                    className="absolute bottom-0 left-0 right-0 h-px bg-[#EAE6DC]"
                  />
                )}
              </a>
            );
          })}
        </nav>

        {/* Right: Version + sharp parchment ivory Download CTA */}
        <div className="flex items-center gap-4">
          <a
            href={REPO_URL}
            target="_blank"
            rel="noopener noreferrer"
            className="hidden font-mono-tech text-[10px] uppercase tracking-[0.2em] text-[#847F76] transition-colors hover:text-[#EAE6DC] sm:inline"
          >
            GitHub
          </a>
          <span className="hidden font-mono-tech text-[10px] uppercase tracking-[0.18em] text-[#56524C] md:inline">
            v{VERSION}
          </span>
          <a href={SETUP_DOWNLOAD_URL} className="btn-ivory px-4 py-2">
            Download
          </a>
          <button
            type="button"
            onClick={() => setMenuOpen((o) => !o)}
            aria-label={menuOpen ? 'Close menu' : 'Open menu'}
            aria-expanded={menuOpen}
            className="flex h-10 w-10 items-center justify-center border border-[#EAE6DC]/20 text-[#EAE6DC] transition-colors hover:border-[#EAE6DC] lg:hidden"
          >
            {menuOpen ? <X className="h-4 w-4" /> : <Menu className="h-4 w-4" />}
          </button>
        </div>
      </div>

      {/* Razor-thin GPU scroll progress hairline */}
      <div className="h-px w-full bg-transparent">
        <div
          ref={barRef}
          style={{ transform: 'scaleX(0)' }}
          className="h-full w-full origin-left bg-[#EAE6DC]/55 will-change-transform"
          aria-hidden="true"
        />
      </div>

      {/* Mobile full-width architectural drawer */}
      <AnimatePresence>
        {menuOpen && (
          <motion.nav
            initial={{ opacity: 0, y: -6 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -6 }}
            transition={{ duration: 0.18 }}
            aria-label="Mobile navigation"
            className="border-b border-[#EAE6DC]/15 bg-[#121211] px-4 py-5 lg:hidden"
          >
            <div className="flex flex-col divide-y divide-[#EAE6DC]/10">
              {NAV_ITEMS.map((item, i) => (
                <a
                  key={item.id}
                  href={`#${item.id}`}
                  onClick={() => setMenuOpen(false)}
                  className="flex items-center justify-between py-3 font-mono-tech text-[11px] uppercase tracking-[0.2em] text-[#EAE6DC]/85 hover:text-white"
                >
                  <span>{item.label}</span>
                  <span className="text-[10px] text-[#847F76]">0{i + 1}</span>
                </a>
              ))}
            </div>
            <div className="mt-4 flex items-center justify-between border-t border-[#EAE6DC]/10 pt-4 font-mono-tech text-[10px] uppercase tracking-[0.18em] text-[#847F76]">
              <a
                href={REPO_URL}
                target="_blank"
                rel="noopener noreferrer"
                className="text-[#EAE6DC] hover:underline"
              >
                GitHub Repo ↗
              </a>
              <span>v{VERSION} · Win x64</span>
            </div>
          </motion.nav>
        )}
      </AnimatePresence>
    </header>

    {/* Native Android / Tablet Bottom Navigation Dock (< lg) with safe-area padding */}
    <nav
      aria-label="Mobile quick navigation"
      style={{ paddingBottom: 'env(safe-area-inset-bottom)' }}
      className="fixed bottom-0 left-0 right-0 z-40 border-t border-[#EAE6DC]/15 bg-[#121211]/95 lg:hidden"
    >
      <div className="mx-auto grid max-w-xl grid-cols-5">
        {NAV_ITEMS.filter((item) => item.id !== 'architecture').map((item) => {
          const active = activeId === item.id;
          const shortLabel =
            item.id === 'experience'
              ? 'UI'
              : item.id === 'capabilities'
                ? 'Features'
                : item.label;
          return (
            <a
              key={item.id}
              href={`#${item.id}`}
              onClick={() => setMenuOpen(false)}
              className={`relative flex min-h-[48px] flex-col items-center justify-center px-1 font-mono-tech text-[9.5px] uppercase tracking-[0.14em] transition-colors ${
                active ? 'text-[#EAE6DC]' : 'text-[#847F76] active:text-[#EAE6DC]'
              }`}
            >
              {active && (
                <span className="absolute left-3 right-3 top-0 h-[1.5px] bg-[#E5DFD3]" />
              )}
              <span>{shortLabel}</span>
            </a>
          );
        })}
      </div>
    </nav>
    </>
  );
}
