import { useEffect, useState } from 'react';
import { AnimatePresence, motion } from 'framer-motion';
import { ChevronLeft, ChevronRight, Plus, X } from 'lucide-react';
import { APP_TABS } from '../data/kestrelData';
import { GlassPanel } from './GlassPanel';

export function OrbitalShowcase() {
  const [index, setIndex] = useState(0);
  const [fullscreen, setFullscreen] = useState(false);

  const count = APP_TABS.length;
  const active = APP_TABS[index];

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

  return (
    <section
      id="orbit"
      className="relative bg-transparent px-4 py-20 sm:px-6 lg:py-28"
    >
      <div className="mx-auto max-w-[1260px]">
        <div className="mb-8 flex flex-wrap items-center justify-between gap-4">
          <AnimatePresence mode="wait">
            <motion.h2
              key={active.id}
              initial={{ opacity: 0, y: 8 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -8 }}
              transition={{ duration: 0.24 }}
              className="font-display text-3xl uppercase text-white sm:text-5xl"
            >
              {active.label}
            </motion.h2>
          </AnimatePresence>

          <div className="flex items-center gap-2.5">
            <motion.button
              type="button"
              whileHover={{ scale: 1.07 }}
              whileTap={{ scale: 0.92 }}
              aria-label="Previous screen"
              onClick={() => setIndex((index - 1 + count) % count)}
              className="glass-pill flex h-10 w-10 items-center justify-center rounded-full text-white/75 transition-colors hover:bg-white/15 hover:text-white"
            >
              <ChevronLeft className="h-4 w-4 stroke-[1.5]" />
            </motion.button>
            <motion.button
              type="button"
              whileHover={{ scale: 1.07 }}
              whileTap={{ scale: 0.92 }}
              aria-label="Next screen"
              onClick={() => setIndex((index + 1) % count)}
              className="glass-pill flex h-10 w-10 items-center justify-center rounded-full text-white/75 transition-colors hover:bg-white/15 hover:text-white"
            >
              <ChevronRight className="h-4 w-4 stroke-[1.5]" />
            </motion.button>
          </div>
        </div>

        <div className="grid gap-5 lg:grid-cols-[1fr_320px]">
          <div className="flex items-center justify-center">
            <AnimatePresence mode="wait">
              <motion.button
                key={active.id}
                type="button"
                onClick={() => setFullscreen(true)}
                initial={{ opacity: 0, scale: 0.975, y: 12 }}
                animate={{ opacity: 1, scale: 1, y: 0 }}
                exit={{ opacity: 0, scale: 0.985, y: -10 }}
                transition={{ duration: 0.34, ease: [0.22, 1, 0.36, 1] }}
                whileHover={{ y: -4, scale: 1.008 }}
                whileTap={{ scale: 0.992 }}
                className="glass-slab w-full rounded-[32px] p-3 transition-colors hover:border-white/25 sm:p-4"
              >
                <div className="aspect-[1475/950] w-full overflow-hidden rounded-[22px] bg-[#070709]">
                  <img
                    src={active.image}
                    alt={`${active.label} screenshot`}
                    className="h-full w-full object-contain transition-transform duration-500 hover:scale-[1.015]"
                  />
                </div>
              </motion.button>
            </AnimatePresence>
          </div>

          <GlassPanel
            maxTilt={5.5}
            lift={1.018}
            className="glass-slab flex h-full flex-col justify-between rounded-[32px] p-8"
          >
            <div>
              <div className="flex items-center justify-between font-mono-tech text-[10px] uppercase tracking-[0.2em] text-white/50">
                <span>Overview</span>
                <span>0{index + 1} / 0{count}</span>
              </div>
              <AnimatePresence mode="wait">
                <motion.div
                  key={active.id}
                  initial={{ opacity: 0, y: 6 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={{ opacity: 0, y: -6 }}
                  transition={{ duration: 0.22 }}
                  className="mt-7"
                >
                  <h3 className="font-display text-xl uppercase leading-snug text-white">
                    {active.title}
                  </h3>
                  <ul className="mt-6 space-y-3 border-t border-white/10 pt-6">
                    {active.highlights.map((h) => (
                      <li key={h} className="text-[12px] leading-relaxed text-white/70">
                        {h}
                      </li>
                    ))}
                  </ul>
                </motion.div>
              </AnimatePresence>
            </div>

            <div className="mt-8 flex items-center justify-between border-t border-white/10 pt-6">
              <span className="font-mono-tech text-[10px] uppercase tracking-[0.2em] text-white/50">
                Expand
              </span>
              <motion.button
                type="button"
                whileHover={{ scale: 1.07, rotate: 90 }}
                whileTap={{ scale: 0.92 }}
                onClick={() => setFullscreen(true)}
                aria-label={`Expand ${active.label}`}
                className="optic-bloom flex h-11 w-11 items-center justify-center rounded-full bg-white text-[#070709]"
              >
                <Plus className="h-5 w-5 stroke-[1.6]" />
              </motion.button>
            </div>
          </GlassPanel>
        </div>

        <div className="mt-7 flex justify-center">
          <div className="glass-pill flex flex-wrap items-center justify-center gap-1 rounded-full p-1.5" role="tablist" aria-label="App tabs">
            {APP_TABS.map((t, i) => {
              const isActive = i === index;
              return (
                <button
                  key={t.id}
                  type="button"
                  role="tab"
                  aria-selected={isActive}
                  onClick={() => setIndex(i)}
                  className={`relative rounded-full px-4 py-1.5 font-mono-tech text-[10px] uppercase tracking-[0.14em] transition-colors ${
                    isActive ? 'font-medium text-[#070709]' : 'text-white/60 hover:text-white'
                  }`}
                >
                  {isActive && (
                    <motion.span
                      layoutId="orbit-active-tab"
                      transition={{ type: 'spring', stiffness: 420, damping: 34 }}
                      className="optic-bloom absolute inset-0 rounded-full bg-white"
                    />
                  )}
                  <span className="relative z-10">{t.label}</span>
                </button>
              );
            })}
          </div>
        </div>
      </div>

      <AnimatePresence>
        {fullscreen && (
          <motion.div
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            onClick={() => setFullscreen(false)}
            className="fixed inset-0 z-50 flex items-center justify-center bg-[#050507]/75 p-4 backdrop-blur-2xl sm:p-10"
            role="dialog"
            aria-modal="true"
            aria-label={active.label}
          >
            <motion.div
              initial={{ scale: 0.96, opacity: 0 }}
              animate={{ scale: 1, opacity: 1 }}
              exit={{ scale: 0.97, opacity: 0 }}
              transition={{ duration: 0.2 }}
              onClick={(e) => e.stopPropagation()}
              className="glass-slab w-full max-w-6xl rounded-[32px] p-3 sm:p-4"
            >
              <div className="mb-3 flex items-center justify-between px-3 pt-1">
                <span className="font-display text-sm uppercase tracking-[0.18em] text-white">
                  {active.label}
                </span>
                <button
                  type="button"
                  onClick={() => setFullscreen(false)}
                  aria-label="Close"
                  className="flex h-9 w-9 items-center justify-center rounded-full bg-white text-[#070709]"
                >
                  <X className="h-4 w-4" />
                </button>
              </div>
              <div className="aspect-[1475/950] max-h-[80vh] w-full overflow-hidden rounded-[22px] bg-[#070709]">
                <img src={active.image} alt={active.title} className="h-full w-full object-contain" />
              </div>
            </motion.div>
          </motion.div>
        )}
      </AnimatePresence>
    </section>
  );
}
