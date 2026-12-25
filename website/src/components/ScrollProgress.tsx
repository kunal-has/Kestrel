import { useEffect, useState } from 'react';
import { motion, useScroll, useSpring } from 'framer-motion';
import { ArrowDownToLine, Github } from 'lucide-react';
import { REPO_URL, SETUP_DOWNLOAD_URL } from '../data/kestrelData';

const NAV_ITEMS = [
  { id: 'showcase', label: 'Tour' },
  { id: 'footprint', label: 'Footprint' },
  { id: 'lighting', label: 'Lighting' },
  { id: 'compatibility', label: 'Laptops' },
  { id: 'setup', label: 'Setup' },
];

export function ScrollProgress() {
  const { scrollYProgress } = useScroll();
  const scaleX = useSpring(scrollYProgress, { stiffness: 280, damping: 32, restDelta: 0.001 });
  const [active, setActive] = useState('showcase');
  const [scrolled, setScrolled] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 40);
    window.addEventListener('scroll', onScroll, { passive: true });
    onScroll();

    const observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting) setActive(entry.target.id);
        }
      },
      { rootMargin: '-35% 0px -55% 0px' }
    );

    for (const item of NAV_ITEMS) {
      const el = document.getElementById(item.id);
      if (el) observer.observe(el);
    }

    return () => {
      window.removeEventListener('scroll', onScroll);
      observer.disconnect();
    };
  }, []);

  return (
    <>
      <motion.div
        style={{ scaleX }}
        className="fixed left-0 right-0 top-0 z-50 h-[2px] origin-left bg-[#E2E5EC]"
        aria-hidden="true"
      />

      <header className="fixed left-0 right-0 top-4 z-40 flex justify-center px-4">
        <nav
          aria-label="Primary navigation"
          className={`flex items-center gap-1 rounded-full border p-1.5 transition-all duration-300 ${
            scrolled
              ? 'border-[#2E3444] bg-[#12151C]/88 shadow-[0_12px_36px_rgba(0,0,0,0.45)] backdrop-blur-xl'
              : 'border-[#232834] bg-[#12151C]/65 backdrop-blur-md'
          }`}
        >
          <a
            href="#top"
            data-cursor="TOP"
            className="flex items-center gap-2 rounded-full pl-3 pr-3 py-1.5 text-sm font-semibold text-[#F2F4F8] transition-colors hover:text-white"
          >
            <svg width="16" height="16" viewBox="0 0 24 24" aria-hidden="true" className="text-[#E2E5EC]">
              <path
                fill="currentColor"
                d="M12 2L14.4 9.6L22 12L14.4 14.4L12 22L9.6 14.4L2 12L9.6 9.6L12 2Z"
              />
            </svg>
            <span className="font-display tracking-tight">Kestrel</span>
          </a>

          <div className="hidden items-center gap-0.5 md:flex">
            {NAV_ITEMS.map((item) => {
              const isActive = active === item.id;
              return (
                <a
                  key={item.id}
                  href={`#${item.id}`}
                  className={`relative rounded-full px-3.5 py-1.5 text-xs font-medium transition-colors ${
                    isActive ? 'text-[#101218]' : 'text-[#9CA4B5] hover:text-[#F2F4F8]'
                  }`}
                >
                  {isActive && (
                    <motion.span
                      layoutId="nav-active-orb"
                      transition={{ type: 'spring', stiffness: 420, damping: 32 }}
                      className="absolute inset-0 rounded-full bg-[#E2E5EC]"
                    />
                  )}
                  <span className="relative z-10">{item.label}</span>
                </a>
              );
            })}
          </div>

          <div className="ml-1 flex items-center gap-1.5">
            <a
              href={REPO_URL}
              target="_blank"
              rel="noreferrer"
              aria-label="Kestrel GitHub repository"
              data-cursor="CODE"
              className="flex h-8 w-8 items-center justify-center rounded-full border border-[#2E3444] bg-[#191D26] text-[#9CA4B5] transition-colors hover:border-[#475066] hover:text-[#F2F4F8]"
            >
              <Github className="h-3.5 w-3.5" />
            </a>
            <a
              href={SETUP_DOWNLOAD_URL}
              data-cursor="GET"
              className="flex items-center gap-1.5 rounded-full bg-[#E2E5EC] px-3.5 py-1.5 text-xs font-semibold text-[#101218] transition-colors hover:bg-[#EEF0F6]"
            >
              <ArrowDownToLine className="h-3.5 w-3.5" />
              <span className="hidden sm:inline">v0.1.1</span>
            </a>
          </div>
        </nav>
      </header>
    </>
  );
}
