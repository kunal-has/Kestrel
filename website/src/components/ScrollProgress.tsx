import { useEffect, useState } from 'react';
import { motion, useScroll, useSpring } from 'framer-motion';
import { ArrowDownToLine, Github } from 'lucide-react';
import { REPO_URL, SETUP_DOWNLOAD_URL } from '../data/kestrelData';

const NAV_ITEMS = [
  { id: 'showcase', code: '01', label: 'Tour' },
  { id: 'gallery', code: '02', label: 'Screens' },
  { id: 'footprint', code: '03', label: 'Footprint' },
  { id: 'lighting', code: '04', label: 'Lighting' },
  { id: 'compatibility', code: '06', label: 'Laptops' },
];

export function ScrollProgress() {
  const { scrollYProgress } = useScroll();
  const scaleX = useSpring(scrollYProgress, { stiffness: 280, damping: 34, restDelta: 0.001 });
  const [active, setActive] = useState('showcase');

  useEffect(() => {
    const observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting) setActive(entry.target.id);
        }
      },
      { rootMargin: '-30% 0px -60% 0px' }
    );

    for (const item of NAV_ITEMS) {
      const el = document.getElementById(item.id);
      if (el) observer.observe(el);
    }
    return () => observer.disconnect();
  }, []);

  return (
    <header className="fixed left-0 right-0 top-0 z-40 border-b border-[#1E232E] bg-[#060709]/85 backdrop-blur-xl">
      <div className="mx-auto flex h-14 max-w-[1380px] items-center justify-between px-4 sm:px-6 lg:px-8">
        <a
          href="#top"
          className="flex items-center gap-2.5 text-sm font-semibold text-[#F2F4F8] transition-opacity hover:opacity-85"
        >
          {/* Surgical rectangular mark inspired by Photo 2 */}
          <span className="h-4 w-2.5 border-[1.5px] border-[#E2E5EC]" aria-hidden="true" />
          <span className="font-pixel text-sm tracking-[0.06em]">KESTREL</span>
          <span className="hidden font-mono-tech text-[10px] text-[#5D6577] sm:inline">
            / v0.1.1
          </span>
        </a>

        <nav aria-label="Primary navigation" className="hidden items-center gap-1 md:flex">
          {NAV_ITEMS.map((item) => {
            const isActive = active === item.id;
            return (
              <a
                key={item.id}
                href={`#${item.id}`}
                className={`relative px-3 py-1.5 font-mono-tech text-[11px] uppercase tracking-[0.12em] transition-colors ${
                  isActive ? 'text-[#F2F4F8]' : 'text-[#5D6577] hover:text-[#9CA4B5]'
                }`}
              >
                <span className="mr-1.5 text-[10px] opacity-60">{item.code}</span>
                {item.label}
                {isActive && (
                  <motion.span
                    layoutId="editorial-nav-line"
                    transition={{ type: 'spring', stiffness: 420, damping: 34 }}
                    className="absolute bottom-[-13px] left-2 right-2 h-[1.5px] bg-[#E2E5EC]"
                  />
                )}
              </a>
            );
          })}
        </nav>

        <div className="flex items-center gap-2">
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            aria-label="Kestrel GitHub repository"
            className="flex h-8 w-8 items-center justify-center border border-[#1E232E] text-[#9CA4B5] transition-colors hover:border-[#32394A] hover:text-[#F2F4F8]"
          >
            <Github className="h-3.5 w-3.5" />
          </a>
          <a
            href={SETUP_DOWNLOAD_URL}
            className="inline-flex h-8 items-center gap-1.5 bg-[#E2E5EC] px-3.5 font-mono-tech text-[11px] font-semibold uppercase tracking-[0.08em] text-[#060709] transition-colors hover:bg-[#F2F4F8]"
          >
            <ArrowDownToLine className="h-3.5 w-3.5" />
            <span>Get .exe</span>
          </a>
        </div>
      </div>

      {/* Hairline scroll progress along the bottom edge of the header */}
      <motion.div
        style={{ scaleX }}
        className="h-[1.5px] w-full origin-left bg-[#E2E5EC]"
        aria-hidden="true"
      />
    </header>
  );
}
