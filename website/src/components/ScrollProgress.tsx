import { useEffect, useState } from 'react';
import { motion, useScroll, useSpring } from 'framer-motion';
import { REPO_URL, SETUP_DOWNLOAD_URL } from '../data/kestrelData';

const NAV_ITEMS = [
  { id: 'orbit', label: 'Screens' },
  { id: 'metrics', label: 'Footprint' },
  { id: 'lighting', label: 'Lighting' },
  { id: 'download', label: 'Download' },
];

export function ScrollProgress() {
  const { scrollYProgress } = useScroll();
  const scaleX = useSpring(scrollYProgress, { stiffness: 260, damping: 34, restDelta: 0.001 });
  const [scrolled, setScrolled] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 24);
    window.addEventListener('scroll', onScroll, { passive: true });
    onScroll();
    return () => window.removeEventListener('scroll', onScroll);
  }, []);

  return (
    <header className="fixed left-0 right-0 top-0 z-40 px-4 pt-4 sm:px-6">
      <div
        className={`glass-pill mx-auto flex h-14 max-w-[1160px] items-center justify-between rounded-full px-4 transition-all duration-500 sm:px-6 ${
          scrolled ? 'bg-[#101218]/65' : 'bg-white/[0.04]'
        }`}
      >
        <a
          href="#top"
          className="group flex items-center gap-2.5 text-white transition-opacity hover:opacity-85"
          aria-label="Kestrel home"
        >
          <span className="flex h-7 w-7 items-center justify-center rounded-full border border-white/30 bg-white/[0.08] transition-transform duration-500 group-hover:rotate-90">
            <svg width="9" height="9" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
              <path d="M12 2L14.5 9.5L22 12L14.5 14.5L12 22L9.5 14.5L2 12L9.5 9.5L12 2Z" />
            </svg>
          </span>
          <span className="font-display text-sm uppercase tracking-[0.18em] text-white">
            Kestrel
          </span>
        </a>

        <nav aria-label="Primary navigation" className="hidden items-center gap-7 md:flex">
          {NAV_ITEMS.map((item) => (
            <a
              key={item.id}
              href={`#${item.id}`}
              className="text-[11px] uppercase tracking-[0.14em] text-white/60 transition-colors duration-200 hover:text-white"
            >
              {item.label}
            </a>
          ))}
        </nav>

        <div className="flex items-center gap-4">
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="hidden text-[11px] uppercase tracking-[0.14em] text-white/60 transition-colors hover:text-white sm:inline"
          >
            GitHub
          </a>
          <a
            href={SETUP_DOWNLOAD_URL}
            className="optic-bloom rounded-full bg-white px-4 py-1.5 font-mono-tech text-[10px] font-medium uppercase tracking-[0.16em] text-[#070709] transition-transform duration-200 hover:scale-105 active:scale-95"
          >
            v0.1.1
          </a>
        </div>
      </div>

      {/* Subtle hairline progress runner tucked beneath the floating pill */}
      <div className="mx-auto mt-1.5 max-w-[1080px] overflow-hidden rounded-full px-6">
        <motion.div
          style={{ scaleX }}
          className="h-[1.5px] w-full origin-left rounded-full bg-white/60"
          aria-hidden="true"
        />
      </div>
    </header>
  );
}
