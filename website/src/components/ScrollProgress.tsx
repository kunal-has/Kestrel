import { useEffect, useState } from 'react';
import { motion, useScroll, useSpring } from 'framer-motion';
import { REPO_URL, SETUP_DOWNLOAD_URL } from '../data/kestrelData';

const NAV_ITEMS = [
  { id: 'orbit', label: 'Overview' },
  { id: 'metrics', label: 'Footprint' },
  { id: 'gallery', label: 'Screens' },
  { id: 'lighting', label: 'Lighting' },
  { id: 'compatibility', label: 'Laptops' },
];

export function ScrollProgress() {
  const { scrollYProgress } = useScroll();
  const scaleX = useSpring(scrollYProgress, { stiffness: 260, damping: 34, restDelta: 0.001 });
  const [scrolled, setScrolled] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 36);
    window.addEventListener('scroll', onScroll, { passive: true });
    onScroll();
    return () => window.removeEventListener('scroll', onScroll);
  }, []);

  return (
    <header
      className={`fixed left-0 right-0 top-0 z-40 transition-all duration-500 ${
        scrolled
          ? 'border-b border-white/[0.07] bg-[#050507]/82 backdrop-blur-xl'
          : 'bg-transparent'
      }`}
    >
      <div className="mx-auto flex h-16 max-w-[1380px] items-center justify-between px-6 lg:px-12">
        <a
          href="#top"
          className="group flex items-center gap-3 text-white transition-opacity hover:opacity-80"
          aria-label="Kestrel home"
        >
          <span className="flex h-8 w-8 items-center justify-center rounded-full border border-white/55 transition-transform duration-500 group-hover:rotate-90">
            <svg width="11" height="11" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
              <path d="M12 2L14.5 9.5L22 12L14.5 14.5L12 22L9.5 14.5L2 12L9.5 9.5L12 2Z" />
            </svg>
          </span>
          <span className="font-mono-tech text-[11px] uppercase tracking-[0.28em] text-white/90">
            Kestrel
          </span>
        </a>

        <nav aria-label="Primary navigation" className="hidden items-center gap-8 md:flex">
          {NAV_ITEMS.map((item) => (
            <a
              key={item.id}
              href={`#${item.id}`}
              className="text-[12px] font-light tracking-[0.06em] text-white/55 transition-colors duration-200 hover:text-white"
            >
              {item.label}
            </a>
          ))}
        </nav>

        <div className="flex items-center gap-5">
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="hidden text-[12px] font-light tracking-[0.06em] text-white/55 transition-colors hover:text-white sm:inline"
          >
            GitHub
          </a>
          <a
            href={SETUP_DOWNLOAD_URL}
            className="rounded-full border border-white/35 px-4 py-1.5 font-mono-tech text-[10px] uppercase tracking-[0.18em] text-white transition-all duration-300 hover:border-white hover:bg-white hover:text-[#050507]"
          >
            v0.1.1
          </a>
        </div>
      </div>

      <motion.div
        style={{ scaleX }}
        className="h-px w-full origin-left bg-white/55"
        aria-hidden="true"
      />
    </header>
  );
}
