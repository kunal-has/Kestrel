import { useEffect, useRef, useState } from 'react';
import {
  AnimatePresence,
  motion,
  useMotionValue,
  useSpring,
} from 'framer-motion';
import { ChevronLeft, ChevronRight, Plus, X } from 'lucide-react';
import { APP_TABS } from '../data/kestrelData';
import { GlassPanel } from './GlassPanel';

export function OrbitalShowcase() {
  const [index, setIndex] = useState(0);
  const [fullscreen, setFullscreen] = useState(false);
  const cardRef = useRef<HTMLButtonElement>(null);

  const rx = useMotionValue(0);
  const ry = useMotionValue(0);
  const srx = useSpring(rx, { stiffness: 200, damping: 26 });
  const sry = useSpring(ry, { stiffness: 200, damping: 26 });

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

  function onTilt(e: React.PointerEvent<HTMLButtonElement>) {
    if (e.pointerType !== 'mouse' || !cardRef.current) return;
    const r = cardRef.current.getBoundingClientRect();
    const px = (e.clientX - r.left) / r.width - 0.5;
    const py = (e.clientY - r.top) / r.height - 0.5;
    ry.set(px * 6);
    rx.set(-py * 6);
  }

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
              initial={{ opacity: 0, y: 8, filter: 'blur(5px)' }}
              animate={{ opacity: 1, y: 0, filter: 'blur(0px)' }}
              exit={{ opacity: 0, y: -8, filter: 'blur(4px)' }}
              transition={{ duration: 0.28 }}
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
          <div className="flex items-center justify-center" style={{ perspective: 1200 }}>
            <AnimatePresence mode="wait">
              <motion.button
                ref={cardRef}
                key={active.id}
                type="button"
                onPointerMove={(e) => {
                  onTilt(e);
                  if (e.pointerType === 'mouse' && cardRef.current) {
                    const r = cardRef.current.getBoundingClientRect();
                    cardRef.current.style.setProperty('--gx', `${(((e.clientX - r.left) / r.width) * 100).toFixed(1)}%`);
                    cardRef.current.style.setProperty('--gy', `${(((e.clientY - r.top) / r.height) * 100).toFixed(1)}%`);
                  }
                }}
                onPointerLeave={() => {
                  rx.set(0);
                  ry.set(0);
                }}
                onClick={() => setFullscreen(true)}
                style={{ rotateX: srx, rotateY: sry }}
                initial={{ opacity: 0, scale: 0.97, y: 10, filter: 'blur(5px)' }}
                animate={{ opacity: 1, scale: 1, y: 0, filter: 'blur(0px)' }}
                exit={{ opacity: 0, scale: 0.98, y: -8, filter: 'blur(4px)' }}
                transition={{ duration: 0.34, ease: [0.22, 1, 0.36, 1] }}
                className="glass-slab glass-sheen w-full rounded-[32px] p-3 will-change-transform sm:p-4"
              >
                <div className="glass-sheen-layer" aria-hidden="true" />
                <div className="aspect-[1475/950] w-full overflow-hidden rounded-[22px] bg-[#070709]">
                  <img
                    src={active.image}
                    alt={`${active.label} screenshot`}
                    className="h-full w-full object-contain"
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
                  initial={{ opacity: 0, y: 8, filter: 'blur(4px)' }}
                  animate={{ opacity: 1, y: 0, filter: 'blur(0px)' }}
                  exit={{ opacity: 0, y: -6, filter: 'blur(3px)' }}
                  transition={{ duration: 0.24 }}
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
              initial={{ scale: 0.94, opacity: 0, filter: 'blur(6px)' }}
              animate={{ scale: 1, opacity: 1, filter: 'blur(0px)' }}
              exit={{ scale: 0.96, opacity: 0, filter: 'blur(4px)' }}
              transition={{ duration: 0.24 }}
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
