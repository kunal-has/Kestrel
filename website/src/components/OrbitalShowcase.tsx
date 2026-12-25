import { useEffect, useRef, useState } from 'react';
import {
  AnimatePresence,
  motion,
  useMotionValue,
  useSpring,
} from 'framer-motion';
import { ChevronLeft, ChevronRight, Plus, X } from 'lucide-react';
import { APP_TABS } from '../data/kestrelData';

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

  const progress = (index + 1) / count;
  const ringR = 268;
  const circumference = 2 * Math.PI * ringR;

  return (
    <section
      id="orbit"
      className="relative border-t border-white/[0.07] bg-transparent"
    >
      <div className="mx-auto grid max-w-[1440px] lg:grid-cols-[1fr_330px]">
        <div className="relative flex min-h-[76vh] flex-col justify-between overflow-hidden px-6 py-20 lg:px-12 lg:py-24">
          <svg
            viewBox="0 0 600 600"
            aria-hidden="true"
            className="pointer-events-none absolute left-1/2 top-1/2 h-[520px] w-[520px] -translate-x-1/2 -translate-y-1/2 sm:h-[680px] sm:w-[680px]"
          >
            <circle cx="300" cy="300" r={ringR} fill="none" stroke="rgba(255,255,255,0.06)" strokeWidth="1" />
            <motion.circle
              cx="300"
              cy="300"
              r={ringR}
              fill="none"
              stroke="rgba(255,255,255,0.72)"
              strokeWidth="1.25"
              strokeDasharray={circumference}
              animate={{ strokeDashoffset: circumference * (1 - progress) }}
              transition={{ duration: 0.6, ease: [0.22, 1, 0.36, 1] }}
              transform="rotate(-90 300 300)"
            />
            <motion.g
              animate={{ rotate: 360 }}
              transition={{ duration: 24, repeat: Infinity, ease: 'linear' }}
              style={{ transformOrigin: '300px 300px' }}
              className="will-change-transform"
            >
              <circle cx="300" cy={300 - ringR} r="3.2" fill="#FFFFFF" />
            </motion.g>
          </svg>

          <div className="relative z-10 flex items-center justify-between gap-4">
            <AnimatePresence mode="wait">
              <motion.h2
                key={active.id}
                initial={{ opacity: 0, y: 10, filter: 'blur(5px)' }}
                animate={{ opacity: 1, y: 0, filter: 'blur(0px)' }}
                exit={{ opacity: 0, y: -8, filter: 'blur(4px)' }}
                transition={{ duration: 0.28 }}
                className="font-display text-3xl uppercase text-white sm:text-5xl"
              >
                {active.label}
              </motion.h2>
            </AnimatePresence>

            <div className="flex items-center gap-2">
              <motion.button
                type="button"
                whileHover={{ scale: 1.08 }}
                whileTap={{ scale: 0.92 }}
                aria-label="Previous screen"
                onClick={() => setIndex((index - 1 + count) % count)}
                className="hud-glass-soft flex h-9 w-9 items-center justify-center rounded-full text-white/70 transition-colors hover:border-white hover:text-white"
              >
                <ChevronLeft className="h-4 w-4 stroke-[1.5]" />
              </motion.button>
              <motion.button
                type="button"
                whileHover={{ scale: 1.08 }}
                whileTap={{ scale: 0.92 }}
                aria-label="Next screen"
                onClick={() => setIndex((index + 1) % count)}
                className="hud-glass-soft flex h-9 w-9 items-center justify-center rounded-full text-white/70 transition-colors hover:border-white hover:text-white"
              >
                <ChevronRight className="h-4 w-4 stroke-[1.5]" />
              </motion.button>
            </div>
          </div>

          <div className="relative z-10 my-10 flex items-center justify-center" style={{ perspective: 1200 }}>
            <AnimatePresence mode="wait">
              <motion.button
                ref={cardRef}
                key={active.id}
                type="button"
                onPointerMove={onTilt}
                onPointerLeave={() => {
                  rx.set(0);
                  ry.set(0);
                }}
                onClick={() => setFullscreen(true)}
                style={{ rotateX: srx, rotateY: sry }}
                initial={{ opacity: 0, scale: 0.96, y: 10, filter: 'blur(4px)' }}
                animate={{ opacity: 1, scale: 1, y: 0, filter: 'blur(0px)' }}
                exit={{ opacity: 0, scale: 0.97, y: -8, filter: 'blur(3px)' }}
                transition={{ duration: 0.34, ease: [0.22, 1, 0.36, 1] }}
                className="hud-glass hud-ticks hud-notch relative w-full max-w-[780px] p-2 transition-colors hover:border-white/40 will-change-transform"
              >
                <div className="aspect-[1475/950] w-full overflow-hidden bg-[#050507]/90">
                  <img
                    src={active.image}
                    alt={`${active.label} screenshot`}
                    className="h-full w-full object-contain"
                  />
                </div>
              </motion.button>
            </AnimatePresence>
          </div>

          <div className="relative z-10 flex flex-wrap items-center justify-between gap-4">
            <div className="hud-glass-soft flex flex-wrap items-center gap-1 rounded-full p-1" role="tablist" aria-label="App tabs">
              {APP_TABS.map((t, i) => {
                const isActive = i === index;
                return (
                  <button
                    key={t.id}
                    type="button"
                    role="tab"
                    aria-selected={isActive}
                    onClick={() => setIndex(i)}
                    className={`relative rounded-full px-3.5 py-1.5 font-mono-tech text-[10px] uppercase tracking-[0.14em] transition-colors ${
                      isActive ? 'text-[#050507] font-medium' : 'text-white/50 hover:text-white'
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
            <span className="font-mono-tech text-[11px] tracking-[0.18em] text-white/55">
              0{index + 1} / 0{count}
            </span>
          </div>
        </div>

        <aside className="hud-glass flex flex-col justify-between border-x-0 border-b-0 p-8 lg:border-l lg:border-t-0 lg:p-10">
          <div>
            <div className="flex items-center justify-between border-b border-white/[0.1] pb-4 font-mono-tech text-[10px] uppercase tracking-[0.22em] text-white/45">
              <span>[ Info ]</span>
              <span>0{index + 1}</span>
            </div>
            <AnimatePresence mode="wait">
              <motion.div
                key={active.id}
                initial={{ opacity: 0, y: 10, filter: 'blur(4px)' }}
                animate={{ opacity: 1, y: 0, filter: 'blur(0px)' }}
                exit={{ opacity: 0, y: -6, filter: 'blur(3px)' }}
                transition={{ duration: 0.25 }}
                className="mt-8"
              >
                <h3 className="font-display text-lg uppercase leading-snug text-white">
                  {active.title}
                </h3>
                <ul className="mt-7 space-y-3 border-t border-white/[0.08] pt-6">
                  {active.highlights.map((h) => (
                    <li key={h} className="text-[12px] leading-relaxed text-white/65">
                      <span className="mr-2 text-white/30">+</span>
                      {h}
                    </li>
                  ))}
                </ul>
              </motion.div>
            </AnimatePresence>
          </div>

          <div className="mt-10 flex items-center justify-between border-t border-white/[0.08] pt-6">
            <span className="font-mono-tech text-[10px] uppercase tracking-[0.2em] text-white/45">
              Full Size
            </span>
            <motion.button
              type="button"
              whileHover={{ scale: 1.06, rotate: 90 }}
              whileTap={{ scale: 0.92 }}
              onClick={() => setFullscreen(true)}
              aria-label={`Expand ${active.label}`}
              className="optic-bloom flex h-12 w-12 items-center justify-center bg-white text-[#050507]"
            >
              <Plus className="h-5 w-5 stroke-[1.5]" />
            </motion.button>
          </div>
        </aside>
      </div>

      <AnimatePresence>
        {fullscreen && (
          <motion.div
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            onClick={() => setFullscreen(false)}
            className="fixed inset-0 z-50 flex items-center justify-center bg-[#030305]/86 p-4 backdrop-blur-2xl sm:p-10"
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
              className="hud-glass hud-ticks w-full max-w-6xl"
            >
              <div className="flex items-center justify-between border-b border-white/[0.1] px-5 py-3">
                <span className="font-display text-xs uppercase tracking-[0.22em] text-white/90">
                  0{index + 1} / {active.label}
                </span>
                <button
                  type="button"
                  onClick={() => setFullscreen(false)}
                  aria-label="Close"
                  className="flex h-8 w-8 items-center justify-center bg-white text-[#050507]"
                >
                  <X className="h-4 w-4" />
                </button>
              </div>
              <div className="aspect-[1475/950] max-h-[82vh] w-full bg-[#050507]/95">
                <img src={active.image} alt={active.title} className="h-full w-full object-contain" />
              </div>
            </motion.div>
          </motion.div>
        )}
      </AnimatePresence>
    </section>
  );
}
