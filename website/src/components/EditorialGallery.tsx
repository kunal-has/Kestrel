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

/** Asymmetric editorial spread (NatGeo) + stark index with pointer preview (Yannick). */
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

  const colSlowY = useTransform(scrollYProgress, [0, 1], [32, -26]);
  const colMidY = useTransform(scrollYProgress, [0, 1], [-22, 34]);
  const colFastY = useTransform(scrollYProgress, [0, 1], [50, -44]);

  useEffect(() => {
    if (lightboxIdx === null) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setLightboxIdx(null);
      if (e.key === 'ArrowRight') setLightboxIdx((i) => (i === null ? null : (i + 1) % APP_TABS.length));
      if (e.key === 'ArrowLeft')
        setLightboxIdx((i) => (i === null ? null : (i - 1 + APP_TABS.length) % APP_TABS.length));
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [lightboxIdx]);

  const cols = [
    { tabs: [APP_TABS[0], APP_TABS[3]], y: colSlowY, indices: [0, 3] },
    { tabs: [APP_TABS[1], APP_TABS[4]], y: colMidY, indices: [1, 4], offsetClass: 'md:mt-20' },
    { tabs: [APP_TABS[2], APP_TABS[5]], y: colFastY, indices: [2, 5], offsetClass: 'lg:mt-8' },
  ];

  const activeTab = lightboxIdx !== null ? APP_TABS[lightboxIdx] : null;

  return (
    <section
      id="gallery"
      ref={sectionRef}
      className="relative overflow-x-clip border-t border-white/[0.06] bg-[#08090C] px-6 py-24 lg:px-12 lg:py-32"
    >
      <div className="mx-auto max-w-[1380px]">
        <div className="mb-16 flex flex-wrap items-end justify-between gap-6 border-b border-white/[0.08] pb-10">
          <div>
            <p className="font-mono-tech text-[10px] uppercase tracking-[0.28em] text-white/40">
              03 / Real Hardware Captures
            </p>
            <h2 className="mt-3 font-display text-4xl font-medium text-white sm:text-6xl">
              Every frame, unfiltered.
            </h2>
          </div>
          <p className="max-w-sm text-[13px] leading-relaxed text-white/45">
            Native 1475×950 captures from Kestrel v0.1.1 on a Lenovo LOQ 83DV — lossless micro-contrast only, zero AI redrawing.
          </p>
        </div>

        {/* Staggered 3-column parallax plates */}
        <div className="grid gap-8 md:grid-cols-2 lg:grid-cols-3">
          {cols.map((col, ci) => (
            <motion.div
              key={ci}
              style={{ y: col.y }}
              className={`flex flex-col gap-10 will-change-transform ${col.offsetClass ?? ''}`}
            >
              {col.tabs.map((tab, ti) => {
                const realIdx = col.indices[ti];
                return (
                  <motion.button
                    key={tab.id}
                    type="button"
                    onClick={() => setLightboxIdx(realIdx)}
                    initial={{ opacity: 0, clipPath: 'inset(12% 0% 0% 0%)' }}
                    whileInView={{ opacity: 1, clipPath: 'inset(0% 0% 0% 0%)' }}
                    viewport={{ once: true, amount: 0.2 }}
                    transition={{ duration: 0.75, ease: [0.22, 1, 0.36, 1] }}
                    className="group block w-full text-left"
                  >
                    <div className="overflow-hidden border border-white/[0.1] bg-[#050507] transition-colors duration-300 group-hover:border-white/35">
                      <div className="aspect-[1475/950] w-full overflow-hidden">
                        <img
                          src={tab.image}
                          alt={`${tab.label} capture`}
                          loading="lazy"
                          className="h-full w-full object-contain transition-transform duration-700 ease-out group-hover:scale-[1.03]"
                        />
                      </div>
                    </div>
                    <div className="mt-3 flex items-baseline justify-between gap-2">
                      <div className="flex items-baseline gap-3">
                        <span className="font-mono-tech text-[10px] text-white/35">
                          0{realIdx + 1}
                        </span>
                        <span className="font-display text-sm font-medium text-white">
                          {tab.label}
                        </span>
                      </div>
                      <ArrowUpRight className="h-3.5 w-3.5 text-white/35 transition-transform duration-300 group-hover:-translate-y-0.5 group-hover:translate-x-0.5 group-hover:text-white" />
                    </div>
                  </motion.button>
                );
              })}
            </motion.div>
          ))}
        </div>

        {/* Minimalist monochrome index with floating hover preview */}
        <div
          className="relative mt-24"
          onPointerMove={(e) => {
            const rect = e.currentTarget.getBoundingClientRect();
            rawX.set(e.clientX - rect.left + 28);
            rawY.set(e.clientY - rect.top - 92);
          }}
          onMouseLeave={() => setHoveredIdx(null)}
        >
          <p className="mb-4 font-mono-tech text-[10px] uppercase tracking-[0.26em] text-white/35">
            Index — Hover to preview · Click to expand
          </p>
          <div className="divide-y divide-white/[0.08] border-y border-white/[0.08]">
            {APP_TABS.map((tab, idx) => (
              <button
                key={tab.id}
                type="button"
                onMouseEnter={() => setHoveredIdx(idx)}
                onClick={() => setLightboxIdx(idx)}
                className="group flex w-full items-center justify-between gap-4 py-5 text-left transition-colors hover:bg-white/[0.025] sm:px-3"
              >
                <div className="flex items-baseline gap-5 sm:gap-10">
                  <span className="font-mono-tech text-[11px] text-white/30">
                    /{String(idx + 1).padStart(2, '0')}
                  </span>
                  <span className="font-display text-lg font-medium text-white transition-transform duration-300 group-hover:translate-x-2 sm:text-2xl">
                    {tab.label}
                  </span>
                  <span className="hidden text-xs text-white/35 md:inline">{tab.title}</span>
                </div>
                <span className="inline-flex items-center gap-1.5 font-mono-tech text-[10px] uppercase tracking-[0.2em] text-white/40 transition-colors group-hover:text-white">
                  Inspect
                  <ArrowUpRight className="h-3.5 w-3.5" />
                </span>
              </button>
            ))}
          </div>

          <AnimatePresence>
            {hoveredIdx !== null && (
              <motion.div
                initial={{ opacity: 0, scale: 0.9 }}
                animate={{ opacity: 1, scale: 1 }}
                exit={{ opacity: 0, scale: 0.92 }}
                transition={{ duration: 0.18 }}
                style={{ x: thumbX, y: thumbY }}
                className="pointer-events-none absolute left-0 top-0 z-20 hidden w-[300px] border border-white/25 bg-[#050507] p-1 shadow-[0_30px_80px_rgba(0,0,0,0.88)] lg:block"
              >
                <div className="aspect-[1475/950] w-full overflow-hidden">
                  <img src={APP_TABS[hoveredIdx].image} alt="" className="h-full w-full object-contain" />
                </div>
              </motion.div>
            )}
          </AnimatePresence>
        </div>
      </div>

      {/* Fullscreen Lightbox */}
      <AnimatePresence>
        {activeTab && lightboxIdx !== null && (
          <motion.div
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            onClick={() => setLightboxIdx(null)}
            className="fixed inset-0 z-50 flex items-center justify-center bg-[#030305]/95 p-4 backdrop-blur-xl sm:p-10"
            role="dialog"
            aria-modal="true"
            aria-label={`${activeTab.label} full screen`}
          >
            <motion.div
              initial={{ scale: 0.94, opacity: 0 }}
              animate={{ scale: 1, opacity: 1 }}
              exit={{ scale: 0.96, opacity: 0 }}
              transition={{ duration: 0.24 }}
              onClick={(e) => e.stopPropagation()}
              className="w-full max-w-6xl border border-white/20 bg-[#050507]"
            >
              <div className="flex items-center justify-between border-b border-white/[0.08] px-5 py-3">
                <span className="font-mono-tech text-[11px] uppercase tracking-[0.2em] text-white/80">
                  0{lightboxIdx + 1} / {activeTab.label}
                </span>
                <div className="flex items-center gap-2">
                  <button
                    type="button"
                    aria-label="Previous screenshot"
                    onClick={() =>
                      setLightboxIdx((lightboxIdx - 1 + APP_TABS.length) % APP_TABS.length)
                    }
                    className="flex h-8 w-8 items-center justify-center border border-white/20 text-white/70 hover:text-white"
                  >
                    <ChevronLeft className="h-4 w-4" />
                  </button>
                  <button
                    type="button"
                    aria-label="Next screenshot"
                    onClick={() => setLightboxIdx((lightboxIdx + 1) % APP_TABS.length)}
                    className="flex h-8 w-8 items-center justify-center border border-white/20 text-white/70 hover:text-white"
                  >
                    <ChevronRight className="h-4 w-4" />
                  </button>
                  <button
                    type="button"
                    aria-label="Close lightbox"
                    onClick={() => setLightboxIdx(null)}
                    className="flex h-8 w-8 items-center justify-center bg-white text-[#050507]"
                  >
                    <X className="h-4 w-4" />
                  </button>
                </div>
              </div>
              <div className="aspect-[1475/950] max-h-[82vh] w-full bg-[#050507]">
                <img src={activeTab.image} alt={activeTab.title} className="h-full w-full object-contain" />
              </div>
            </motion.div>
          </motion.div>
        )}
      </AnimatePresence>
    </section>
  );
}
