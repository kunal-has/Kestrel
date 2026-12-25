import { useEffect, useRef, useState } from 'react';
import {
  AnimatePresence,
  motion,
  useMotionValue,
  useScroll,
  useSpring,
  useTransform,
} from 'framer-motion';
import { ArrowUpRight, ChevronLeft, ChevronRight, X } from 'lucide-react';
import { APP_TABS } from '../data/kestrelData';
import { ScrambleText } from './ScrambleText';

/**
 * Editorial asymmetric parallax screenshot spread (Photo 2) +
 * stark brutalist index with smooth pointer-following screenshot preview (Photo 3).
 */
export function EditorialGallery() {
  const sectionRef = useRef<HTMLElement>(null);
  const [lightboxIdx, setLightboxIdx] = useState<number | null>(null);
  const [hoveredIdx, setHoveredIdx] = useState<number | null>(null);

  const rawX = useMotionValue(0);
  const rawY = useMotionValue(0);
  const thumbX = useSpring(rawX, { stiffness: 260, damping: 28 });
  const thumbY = useSpring(rawY, { stiffness: 260, damping: 28 });

  const { scrollYProgress } = useScroll({
    target: sectionRef,
    offset: ['start end', 'end start'],
  });

  const colSlowY = useTransform(scrollYProgress, [0, 1], [36, -28]);
  const colMidY = useTransform(scrollYProgress, [0, 1], [-22, 34]);
  const colFastY = useTransform(scrollYProgress, [0, 1], [54, -46]);

  useEffect(() => {
    if (lightboxIdx === null) return;
    function onKey(e: KeyboardEvent) {
      if (e.key === 'Escape') setLightboxIdx(null);
      if (e.key === 'ArrowRight') {
        setLightboxIdx((i) => (i === null ? null : (i + 1) % APP_TABS.length));
      }
      if (e.key === 'ArrowLeft') {
        setLightboxIdx((i) => (i === null ? null : (i - 1 + APP_TABS.length) % APP_TABS.length));
      }
    }
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [lightboxIdx]);

  const cols = [
    { tabs: [APP_TABS[0], APP_TABS[3]], y: colSlowY, indices: [0, 3] },
    { tabs: [APP_TABS[1], APP_TABS[4]], y: colMidY, indices: [1, 4], offsetClass: 'md:mt-16' },
    { tabs: [APP_TABS[2], APP_TABS[5]], y: colFastY, indices: [2, 5], offsetClass: 'lg:mt-8' },
  ];

  const activeTab = lightboxIdx !== null ? APP_TABS[lightboxIdx] : null;

  return (
    <section
      id="gallery"
      ref={sectionRef}
      aria-label="Full window screenshot gallery"
      className="relative overflow-x-clip border-b border-[#1E232E]"
    >
      <div className="mx-auto max-w-[1380px] border-x border-[#1E232E] px-4 py-20 sm:px-8 sm:py-28">
        {/* Editorial magazine header */}
        <div className="mb-14 grid gap-6 border-b border-[#1E232E] pb-8 lg:grid-cols-[1.2fr_1fr] lg:items-end">
          <div>
            <p className="font-mono-tech text-[11px] uppercase tracking-[0.2em] text-[#5D6577]">
              {'[/>]'} <ScrambleText text="02 / CAPTURED ON REAL HARDWARE" />
            </p>
            <h2 className="mt-3 font-display text-4xl font-bold text-[#F2F4F8] sm:text-6xl">
              Every frame,{' '}
              <span className="font-pixel font-normal text-[#9CA4B5]">unfiltered</span>.
            </h2>
          </div>
          <p className="max-w-md border-l border-[#32394A] pl-5 text-xs leading-relaxed text-[#9CA4B5] sm:text-sm">
            Lossless 1475×950 captures straight from Kestrel v0.1.1 running on a Lenovo LOQ 83DV — enhanced with subtle micro-contrast only (zero AI redrawing). Click any plate to inspect full size.
          </p>
        </div>

        {/* Staggered 3-column scroll-parallax spread */}
        <div className="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
          {cols.map((col, ci) => (
            <motion.div
              key={ci}
              style={{ y: col.y }}
              className={`flex flex-col gap-6 will-change-transform ${col.offsetClass ?? ''}`}
            >
              {col.tabs.map((tab, ti) => {
                const realIdx = col.indices[ti];
                return (
                  <motion.button
                    key={tab.id}
                    type="button"
                    onClick={() => setLightboxIdx(realIdx)}
                    onPointerMove={(e) => {
                      const rect = e.currentTarget.getBoundingClientRect();
                      e.currentTarget.style.setProperty('--mx', `${e.clientX - rect.left}px`);
                      e.currentTarget.style.setProperty('--my', `${e.clientY - rect.top}px`);
                    }}
                    initial={{ opacity: 0, clipPath: 'inset(14% 0% 0% 0%)' }}
                    whileInView={{ opacity: 1, clipPath: 'inset(0% 0% 0% 0%)' }}
                    viewport={{ once: true, amount: 0.2 }}
                    transition={{ duration: 0.7, ease: [0.22, 1, 0.36, 1] }}
                    className="group spotlight-card block w-full text-left"
                  >
                    <div className="aspect-[1475/950] w-full overflow-hidden bg-[#060709]">
                      <img
                        src={tab.image}
                        alt={`${tab.label} screenshot`}
                        loading="lazy"
                        className="h-full w-full object-contain transition-transform duration-500 ease-out group-hover:scale-[1.03]"
                      />
                    </div>
                    <div className="flex items-center justify-between border-t border-[#1E232E] px-4 py-3.5">
                      <div>
                        <div className="flex items-center gap-2 font-mono-tech text-[10px] uppercase tracking-[0.16em] text-[#5D6577]">
                          <span>[0{realIdx + 1}]</span>
                          <span
                            className="h-1.5 w-1.5"
                            style={{ backgroundColor: tab.accent }}
                          />
                          <ScrambleText text={tab.label.toUpperCase()} />
                        </div>
                        <p className="mt-1 text-xs font-medium text-[#F2F4F8]">{tab.title}</p>
                      </div>
                      <ArrowUpRight className="h-4 w-4 shrink-0 text-[#5D6577] transition-transform duration-300 group-hover:-translate-y-0.5 group-hover:translate-x-0.5 group-hover:text-[#E2E5EC]" />
                    </div>
                  </motion.button>
                );
              })}
            </motion.div>
          ))}
        </div>

        {/* Halftone editorial divider */}
        <div className="halftone-band my-16 h-6 w-full border-y border-[#1E232E]" aria-hidden="true" />

        {/* Brutalist monochrome index with pointer-following thumbnail preview */}
        <div
          className="relative"
          onPointerMove={(e) => {
            const rect = e.currentTarget.getBoundingClientRect();
            rawX.set(e.clientX - rect.left + 24);
            rawY.set(e.clientY - rect.top - 90);
          }}
          onMouseLeave={() => setHoveredIdx(null)}
        >
          <div className="mb-4 font-mono-tech text-[10px] uppercase tracking-[0.2em] text-[#5D6577]">
            {'[/>]'} INDEX — HOVER TO PREVIEW · CLICK TO EXPAND
          </div>

          <div className="divide-y divide-[#1E232E] border-y border-[#1E232E]">
            {APP_TABS.map((tab, idx) => (
              <button
                key={tab.id}
                type="button"
                onMouseEnter={() => setHoveredIdx(idx)}
                onClick={() => setLightboxIdx(idx)}
                className="group relative flex w-full items-center justify-between gap-4 py-5 text-left transition-colors hover:bg-[#101218] sm:px-4"
              >
                <div className="flex items-center gap-4 sm:gap-8">
                  <span className="font-mono-tech text-xs text-[#5D6577]">
                    [/{String(idx + 1).padStart(2, '0')}]
                  </span>
                  <span className="font-pixel text-base text-[#F2F4F8] transition-transform duration-300 group-hover:translate-x-1.5 sm:text-2xl">
                    <ScrambleText text={tab.label.toUpperCase()} />
                  </span>
                  <span className="hidden text-xs text-[#5D6577] lg:inline">
                    — {tab.title}
                  </span>
                </div>
                <span className="inline-flex items-center gap-1.5 font-mono-tech text-[11px] uppercase tracking-[0.14em] text-[#5D6577] transition-colors group-hover:text-[#E2E5EC]">
                  Inspect
                  <ArrowUpRight className="h-3.5 w-3.5 transition-transform duration-300 group-hover:translate-x-0.5 group-hover:-translate-y-0.5" />
                </span>
              </button>
            ))}
          </div>

          {/* Pointer-following floating preview plate (desktop only) */}
          <AnimatePresence>
            {hoveredIdx !== null && (
              <motion.div
                initial={{ opacity: 0, scale: 0.9 }}
                animate={{ opacity: 1, scale: 1 }}
                exit={{ opacity: 0, scale: 0.92 }}
                transition={{ duration: 0.18 }}
                style={{ x: thumbX, y: thumbY }}
                className="pointer-events-none absolute left-0 top-0 z-20 hidden w-[320px] border border-[#32394A] bg-[#060709] p-1 shadow-[0_24px_64px_rgba(0,0,0,0.8)] lg:block"
              >
                <div className="aspect-[1475/950] w-full overflow-hidden">
                  <img
                    src={APP_TABS[hoveredIdx].image}
                    alt=""
                    className="h-full w-full object-contain"
                  />
                </div>
              </motion.div>
            )}
          </AnimatePresence>
        </div>
      </div>

      {/* Crisp Fullscreen Lightbox */}
      <AnimatePresence>
        {activeTab && lightboxIdx !== null && (
          <motion.div
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            onClick={() => setLightboxIdx(null)}
            className="fixed inset-0 z-50 flex items-center justify-center bg-[#040507]/94 p-4 backdrop-blur-md sm:p-8"
            role="dialog"
            aria-modal="true"
            aria-label={`${activeTab.label} full screen screenshot`}
          >
            <motion.div
              initial={{ scale: 0.95, opacity: 0, y: 12 }}
              animate={{ scale: 1, opacity: 1, y: 0 }}
              exit={{ scale: 0.96, opacity: 0, y: 10 }}
              transition={{ duration: 0.24, ease: [0.22, 1, 0.36, 1] }}
              onClick={(e) => e.stopPropagation()}
              className="relative w-full max-w-6xl overflow-hidden border border-[#32394A] bg-[#060709] shadow-[0_32px_100px_rgba(0,0,0,0.9)]"
            >
              <div className="flex items-center justify-between border-b border-[#1E232E] px-4 py-3 sm:px-6">
                <div className="flex items-center gap-3">
                  <span className="font-mono-tech text-xs text-[#5D6577]">
                    [{String(lightboxIdx + 1).padStart(2, '0')}/{String(APP_TABS.length).padStart(2, '0')}]
                  </span>
                  <span className="font-pixel text-sm text-[#F2F4F8]">
                    {activeTab.label.toUpperCase()}
                  </span>
                  <span className="hidden text-xs text-[#9CA4B5] sm:inline">
                    — {activeTab.title}
                  </span>
                </div>
                <div className="flex items-center gap-1.5">
                  <button
                    type="button"
                    aria-label="Previous screenshot"
                    onClick={() =>
                      setLightboxIdx((lightboxIdx - 1 + APP_TABS.length) % APP_TABS.length)
                    }
                    className="flex h-8 w-8 items-center justify-center border border-[#32394A] bg-[#12151C] text-[#9CA4B5] hover:text-[#F2F4F8]"
                  >
                    <ChevronLeft className="h-4 w-4" />
                  </button>
                  <button
                    type="button"
                    aria-label="Next screenshot"
                    onClick={() => setLightboxIdx((lightboxIdx + 1) % APP_TABS.length)}
                    className="flex h-8 w-8 items-center justify-center border border-[#32394A] bg-[#12151C] text-[#9CA4B5] hover:text-[#F2F4F8]"
                  >
                    <ChevronRight className="h-4 w-4" />
                  </button>
                  <button
                    type="button"
                    aria-label="Close lightbox"
                    onClick={() => setLightboxIdx(null)}
                    className="ml-1 flex h-8 w-8 items-center justify-center bg-[#E2E5EC] text-[#060709] hover:bg-[#F2F4F8]"
                  >
                    <X className="h-4 w-4" />
                  </button>
                </div>
              </div>
              <div className="aspect-[1475/950] max-h-[82vh] w-full bg-[#060709]">
                <img
                  src={activeTab.image}
                  alt={activeTab.title}
                  className="h-full w-full object-contain"
                />
              </div>
            </motion.div>
          </motion.div>
        )}
      </AnimatePresence>
    </section>
  );
}
