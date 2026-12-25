import { useEffect, useState } from 'react';
import { AnimatePresence, motion } from 'framer-motion';
import { ChevronLeft, ChevronRight, Plus, X } from 'lucide-react';
import { APP_TABS } from '../data/kestrelData';

/**
 * Orbital App Stage inspired directly by the InSpace / Mars UI reference:
 * Pure monochrome void, thin sweeping orbital arc progress ring wrapping
 * the active Kestrel screenshot, flanking prev/next numbers, and crisp
 * matte Info sidebar with signature chalk-white square action button.
 */
export function OrbitalShowcase() {
  const [index, setIndex] = useState(0);
  const [fullscreen, setFullscreen] = useState(false);

  const count = APP_TABS.length;
  const active = APP_TABS[index];
  const prevIdx = (index - 1 + count) % count;
  const nextIdx = (index + 1) % count;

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

  const progress = (index + 1) / count;
  const ringR = 268;
  const circumference = 2 * Math.PI * ringR;

  return (
    <section
      id="orbit"
      className="relative border-t border-white/[0.06] bg-[#050507]"
    >
      <div className="mx-auto grid max-w-[1440px] lg:grid-cols-[1fr_340px]">
        {/* Main Orbital Stage */}
        <div className="relative flex min-h-[76vh] flex-col justify-between overflow-hidden px-6 py-20 lg:px-12 lg:py-24">
          {/* Thin ambient orbital arc wrapping the focal app plate */}
          <svg
            viewBox="0 0 600 600"
            aria-hidden="true"
            className="pointer-events-none absolute left-1/2 top-1/2 h-[540px] w-[540px] -translate-x-1/2 -translate-y-1/2 opacity-80 sm:h-[680px] sm:w-[680px]"
          >
            <circle
              cx="300"
              cy="300"
              r={ringR}
              fill="none"
              stroke="rgba(255,255,255,0.06)"
              strokeWidth="1"
            />
            <motion.circle
              cx="300"
              cy="300"
              r={ringR}
              fill="none"
              stroke="rgba(255,255,255,0.68)"
              strokeWidth="1.25"
              strokeDasharray={circumference}
              animate={{ strokeDashoffset: circumference * (1 - progress) }}
              transition={{ duration: 0.75, ease: [0.22, 1, 0.36, 1] }}
              transform="rotate(-90 300 300)"
            />
          </svg>

          {/* Header row */}
          <div className="relative z-10 flex items-baseline justify-between gap-4">
            <div>
              <p className="font-mono-tech text-[10px] uppercase tracking-[0.28em] text-white/40">
                01 / Module Orbit
              </p>
              <h2 className="mt-2 font-display text-3xl font-medium text-white sm:text-5xl">
                {active.label}
              </h2>
            </div>

            <div className="flex items-center gap-2">
              <button
                type="button"
                aria-label="Previous module"
                onClick={() => setIndex(prevIdx)}
                className="flex h-9 w-9 items-center justify-center rounded-full border border-white/15 text-white/60 transition-colors hover:border-white/70 hover:text-white"
              >
                <ChevronLeft className="h-4 w-4 stroke-[1.5]" />
              </button>
              <button
                type="button"
                aria-label="Next module"
                onClick={() => setIndex(nextIdx)}
                className="flex h-9 w-9 items-center justify-center rounded-full border border-white/15 text-white/60 transition-colors hover:border-white/70 hover:text-white"
              >
                <ChevronRight className="h-4 w-4 stroke-[1.5]" />
              </button>
            </div>
          </div>

          {/* Focal real screenshot plate */}
          <div className="relative z-10 my-10 flex items-center justify-center">
            <AnimatePresence mode="wait">
              <motion.button
                key={active.id}
                type="button"
                onClick={() => setFullscreen(true)}
                initial={{ opacity: 0, scale: 0.94, y: 14 }}
                animate={{ opacity: 1, scale: 1, y: 0 }}
                exit={{ opacity: 0, scale: 0.96, y: -12 }}
                transition={{ duration: 0.45, ease: [0.22, 1, 0.36, 1] }}
                className="group relative w-full max-w-[780px] overflow-hidden border border-white/15 bg-[#08090C] p-1.5 shadow-[0_40px_110px_rgba(0,0,0,0.9)] transition-colors hover:border-white/40"
              >
                <div className="aspect-[1475/950] w-full overflow-hidden bg-[#050507]">
                  <img
                    src={active.image}
                    alt={`${active.label} — ${active.title}`}
                    className="h-full w-full object-contain transition-transform duration-500 ease-out group-hover:scale-[1.018]"
                  />
                </div>
              </motion.button>
            </AnimatePresence>
          </div>

          {/* Minimal orbital selector strip */}
          <div className="relative z-10 flex flex-wrap items-center justify-between gap-4">
            <div className="flex flex-wrap items-center gap-5" role="tablist" aria-label="Kestrel modules">
              {APP_TABS.map((t, i) => (
                <button
                  key={t.id}
                  type="button"
                  role="tab"
                  aria-selected={i === index}
                  onClick={() => setIndex(i)}
                  className={`font-mono-tech text-[11px] uppercase tracking-[0.16em] transition-colors ${
                    i === index ? 'text-white' : 'text-white/30 hover:text-white/65'
                  }`}
                >
                  <span className="mr-1.5 text-[10px]">0{i + 1}</span>
                  {t.label}
                </button>
              ))}
            </div>
            <span className="font-mono-tech text-[11px] text-white/45">
              {String(index + 1).padStart(2, '0')} / {String(count).padStart(2, '0')}
            </span>
          </div>
        </div>

        {/* Right Stark Matte Charcoal Info Sidebar (signature InSpace detail) */}
        <aside className="relative flex flex-col justify-between border-t border-white/[0.07] bg-[#0D0E12] p-8 lg:border-l lg:border-t-0 lg:p-10">
          <div>
            <div className="flex items-center justify-between border-b border-white/[0.08] pb-5">
              <span className="font-display text-sm font-medium tracking-[0.06em] text-white">
                Info
              </span>
              <span className="font-mono-tech text-[10px] uppercase tracking-[0.18em] text-white/40">
                0{index + 1}
              </span>
            </div>

            <AnimatePresence mode="wait">
              <motion.div
                key={active.id}
                initial={{ opacity: 0, y: 12 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -10 }}
                transition={{ duration: 0.35 }}
                className="mt-8"
              >
                <h3 className="font-display text-xl font-medium leading-snug text-white">
                  {active.title}
                </h3>
                <p className="mt-4 text-[13px] leading-relaxed text-white/55">
                  {active.summary}
                </p>

                <ul className="mt-8 space-y-3 border-t border-white/[0.08] pt-6">
                  {active.highlights.map((h) => (
                    <li key={h} className="text-[12px] leading-relaxed text-white/75">
                      <span className="mr-2 font-mono-tech text-white/35">—</span>
                      {h}
                    </li>
                  ))}
                </ul>

                <p className="mt-8 border-l border-white/25 pl-3.5 text-[11px] leading-relaxed text-white/45">
                  {active.usageTip}
                </p>
              </motion.div>
            </AnimatePresence>
          </div>

          <div className="mt-10 flex items-center justify-between pt-6">
            <span className="font-mono-tech text-[10px] uppercase tracking-[0.18em] text-white/40">
              Expand Capture
            </span>
            <button
              type="button"
              onClick={() => setFullscreen(true)}
              aria-label={`Expand ${active.label} screenshot`}
              className="flex h-12 w-12 items-center justify-center bg-white text-[#050507] transition-transform duration-300 hover:scale-105"
            >
              <Plus className="h-5 w-5 stroke-[1.5]" />
            </button>
          </div>
        </aside>
      </div>

      {/* Fullscreen inspection overlay */}
      <AnimatePresence>
        {fullscreen && (
          <motion.div
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            onClick={() => setFullscreen(false)}
            className="fixed inset-0 z-50 flex items-center justify-center bg-[#030305]/95 p-4 backdrop-blur-xl sm:p-10"
            role="dialog"
            aria-modal="true"
            aria-label={`${active.label} full screen view`}
          >
            <motion.div
              initial={{ scale: 0.94, opacity: 0 }}
              animate={{ scale: 1, opacity: 1 }}
              exit={{ scale: 0.96, opacity: 0 }}
              transition={{ duration: 0.25 }}
              onClick={(e) => e.stopPropagation()}
              className="w-full max-w-6xl border border-white/20 bg-[#050507]"
            >
              <div className="flex items-center justify-between border-b border-white/[0.08] px-5 py-3">
                <span className="font-mono-tech text-[11px] uppercase tracking-[0.2em] text-white/80">
                  0{index + 1} / {active.label} — 1475×950
                </span>
                <button
                  type="button"
                  onClick={() => setFullscreen(false)}
                  aria-label="Close fullscreen view"
                  className="flex h-8 w-8 items-center justify-center bg-white text-[#050507]"
                >
                  <X className="h-4 w-4" />
                </button>
              </div>
              <div className="aspect-[1475/950] max-h-[82vh] w-full bg-[#050507]">
                <img src={active.image} alt={active.title} className="h-full w-full object-contain" />
              </div>
            </motion.div>
          </motion.div>
        )}
      </AnimatePresence>
    </section>
  );
}
