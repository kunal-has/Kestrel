import { useEffect, useRef, useState } from 'react';
import { AnimatePresence, motion } from 'framer-motion';
import { ArrowLeft, ArrowRight, Maximize2, X } from 'lucide-react';
import { APP_TABS, SETUP_DOWNLOAD_URL } from '../data/content';

/**
 * Split screenshot viewer for Kestrel UI tabs with swipe and fullscreen preview.
 */
export function AppShowcase() {
  const [index, setIndex] = useState(0);
  const [fullscreen, setFullscreen] = useState(false);
  const touchStartX = useRef<number | null>(null);

  const count = APP_TABS.length;
  const active = APP_TABS[index];

  const prev = () => setIndex((i) => (i - 1 + count) % count);
  const next = () => setIndex((i) => (i + 1) % count);

  useEffect(() => {
    if (!fullscreen) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setFullscreen(false);
      if (e.key === 'ArrowRight') setIndex((i) => (i + 1) % count);
      if (e.key === 'ArrowLeft') setIndex((i) => (i - 1 + count) % count);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [fullscreen, count]);

  const onTouchStart = (e: React.TouchEvent) => {
    touchStartX.current = e.touches[0]?.clientX ?? null;
  };

  const onTouchEnd = (e: React.TouchEvent) => {
    if (touchStartX.current === null) return;
    const dx = (e.changedTouches[0]?.clientX ?? touchStartX.current) - touchStartX.current;
    touchStartX.current = null;
    if (Math.abs(dx) > 44) {
      if (dx < 0) next();
      else prev();
    }
  };

  return (
    <section
      id="experience"
      className="relative border-b border-[#EAE6DC]/12 bg-[#121211] py-16 sm:py-24"
    >
      <div className="mx-auto max-w-[1440px] px-4 sm:px-8 lg:px-12">
        {/* Clean Header Bar */}
        <div className="mb-8 flex items-end justify-between gap-4 border-b border-[#EAE6DC]/12 pb-5 sm:mb-10 sm:pb-6">
          <div>
            <span className="font-mono-tech text-[9.5px] uppercase tracking-[0.22em] text-[#847F76]">
              0{index + 1} / 0{count} · {active.label}
            </span>
            <h2 className="mt-2 font-display text-3xl uppercase leading-none text-[#EAE6DC] sm:text-5xl">
              Kestrel UI
            </h2>
          </div>

          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={prev}
              aria-label="Previous screen"
              className="flex h-10 w-10 items-center justify-center border border-[#EAE6DC]/18 text-[#EAE6DC]/80 transition-colors hover:border-[#EAE6DC] hover:bg-[#EAE6DC]/10 hover:text-white"
            >
              <ArrowLeft className="h-4 w-4 stroke-[1.4]" />
            </button>
            <button
              type="button"
              onClick={next}
              aria-label="Next screen"
              className="flex h-10 w-10 items-center justify-center border border-[#EAE6DC]/18 text-[#EAE6DC]/80 transition-colors hover:border-[#EAE6DC] hover:bg-[#EAE6DC]/10 hover:text-white"
            >
              <ArrowRight className="h-4 w-4 stroke-[1.4]" />
            </button>
          </div>
        </div>

        {/* Clean Split Grid: Screenshot FIRST on mobile/tablet, Right on desktop */}
        <div className="grid grid-cols-1 items-start gap-8 lg:grid-cols-[320px_1fr] lg:gap-12">
          {/* Narrative & Minimal Index (Bottom on mobile/tablet, Left on desktop) */}
          <div className="order-2 flex flex-col justify-between lg:order-1 lg:min-h-[460px]">
            <div>
              <AnimatePresence mode="wait">
                <motion.div
                  key={active.id}
                  initial={{ opacity: 0, y: 6 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={{ opacity: 0, y: -6 }}
                  transition={{ duration: 0.22 }}
                >
                  <h3 className="font-mono-tech text-[12.5px] font-medium uppercase leading-[1.6] tracking-[0.08em] text-[#EAE6DC]">
                    {active.title}
                  </h3>
                  <p className="mt-3.5 font-mono-tech text-[11px] leading-[1.75] text-[#847F76]">
                    {active.summary}
                  </p>
                </motion.div>
              </AnimatePresence>

              {/* Clean Hairline Screen Switcher */}
              <div
                role="tablist"
                aria-label="Kestrel app screens"
                className="mt-7 grid grid-cols-2 gap-px border border-[#EAE6DC]/12 bg-[#EAE6DC]/12 sm:grid-cols-3 lg:grid-cols-1"
              >
                {APP_TABS.map((t, i) => {
                  const isActive = i === index;
                  return (
                    <button
                      key={t.id}
                      type="button"
                      role="tab"
                      aria-selected={isActive}
                      onClick={() => setIndex(i)}
                      className={`flex min-h-[40px] items-center justify-between px-3.5 py-2.5 text-left font-mono-tech text-[10px] uppercase tracking-[0.16em] transition-colors ${
                        isActive
                          ? 'bg-[#E5DFD3] font-medium text-[#141413]'
                          : 'bg-[#141413] text-[#847F76] hover:bg-[#1A1A18] hover:text-[#EAE6DC]'
                      }`}
                    >
                      <span className="truncate">{t.label}</span>
                      <span className={isActive ? 'text-[#141413]/70' : 'text-[#56524C]'}>
                        0{i + 1}
                      </span>
                    </button>
                  );
                })}
              </div>
            </div>

            <div className="mt-7 pt-2">
              <a href={SETUP_DOWNLOAD_URL} className="btn-ivory w-full px-6 py-3.5 lg:w-auto">
                Download Kestrel
              </a>
            </div>
          </div>

          {/* Single Razor-Sharp Screenshot Frame (Top on mobile/tablet, Right on desktop) */}
          <div
            onTouchStart={onTouchStart}
            onTouchEnd={onTouchEnd}
            className="group relative order-1 overflow-hidden border border-[#EAE6DC]/15 bg-[#0C0C0B] lg:order-2"
          >
            <button
              type="button"
              onClick={() => setFullscreen(true)}
              className="block w-full cursor-zoom-in overflow-hidden bg-[#0A0A09]"
            >
              <img
                key={active.id}
                src={active.image}
                alt={`Kestrel ${active.label} screen`}
                width={1575}
                height={985}
                loading="eager"
                className="block h-auto w-full transition-transform duration-300 group-hover:scale-[1.01]"
              />
            </button>

            {/* Minimal corner inspect trigger */}
            <button
              type="button"
              onClick={() => setFullscreen(true)}
              aria-label={`Inspect ${active.label}`}
              className="absolute right-3 top-3 flex h-9 w-9 items-center justify-center border border-[#EAE6DC]/20 bg-[#121211]/85 text-[#EAE6DC]/80 transition-colors hover:border-[#EAE6DC] hover:text-white"
            >
              <Maximize2 className="h-3.5 w-3.5 stroke-[1.5]" />
            </button>
          </div>
        </div>
      </div>

      {/* Minimal Fullscreen Inspect Modal */}
      <AnimatePresence>
        {fullscreen && (
          <motion.div
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            onClick={() => setFullscreen(false)}
            className="fixed inset-0 z-50 flex items-center justify-center bg-[#0A0A09]/95 p-3 sm:p-8"
            role="dialog"
            aria-modal="true"
            aria-label={active.label}
          >
            <div
              onClick={(e) => e.stopPropagation()}
              className="w-full max-w-6xl border border-[#EAE6DC]/18 bg-[#121211]"
            >
              <div className="flex items-center justify-between border-b border-[#EAE6DC]/12 px-4 py-3">
                <span className="font-mono-tech text-[10px] uppercase tracking-[0.2em] text-[#EAE6DC]">
                  0{index + 1} / 0{count} · {active.label}
                </span>
                <div className="flex items-center gap-1.5">
                  <button
                    type="button"
                    onClick={prev}
                    aria-label="Previous"
                    className="flex h-9 w-9 items-center justify-center border border-[#EAE6DC]/20 text-[#EAE6DC] hover:bg-[#EAE6DC]/10"
                  >
                    <ArrowLeft className="h-3.5 w-3.5" />
                  </button>
                  <button
                    type="button"
                    onClick={next}
                    aria-label="Next"
                    className="flex h-9 w-9 items-center justify-center border border-[#EAE6DC]/20 text-[#EAE6DC] hover:bg-[#EAE6DC]/10"
                  >
                    <ArrowRight className="h-3.5 w-3.5" />
                  </button>
                  <button
                    type="button"
                    onClick={() => setFullscreen(false)}
                    aria-label="Close"
                    className="btn-ivory h-9 w-9 p-0"
                  >
                    <X className="h-3.5 w-3.5" />
                  </button>
                </div>
              </div>
              <div className="aspect-[1475/950] max-h-[82vh] w-full bg-[#0A0A09]">
                <img src={active.image} alt={active.title} className="h-full w-full object-contain" />
              </div>
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </section>
  );
}
