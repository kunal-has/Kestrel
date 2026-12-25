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
  const srx = useSpring(rx, { stiffness: 200, damping: 24 });
  const sry = useSpring(ry, { stiffness: 200, damping: 24 });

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
    ry.set(px * 7);
    rx.set(-py * 7);
    cardRef.current.style.setProperty('--mx', `${e.clientX - r.left}px`);
    cardRef.current.style.setProperty('--my', `${e.clientY - r.top}px`);
  }

  const progress = (index + 1) / count;
  const ringR = 268;
  const circumference = 2 * Math.PI * ringR;

  return (
    <section
      id="orbit"
      className="relative border-t border-white/[0.06] bg-[#050507]"
    >
      <div className="mx-auto grid max-w-[1440px] lg:grid-cols-[1fr_320px]">
        <div className="relative flex min-h-[76vh] flex-col justify-between overflow-hidden px-6 py-20 lg:px-12 lg:py-24">
          {/* Animated orbital ring with continuously rotating tracer arc */}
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
              stroke="rgba(255,255,255,0.65)"
              strokeWidth="1.25"
              strokeDasharray={circumference}
              animate={{ strokeDashoffset: circumference * (1 - progress) }}
              transition={{ duration: 0.7, ease: [0.22, 1, 0.36, 1] }}
              transform="rotate(-90 300 300)"
            />
            <motion.g
              animate={{ rotate: 360 }}
              transition={{ duration: 22, repeat: Infinity, ease: 'linear' }}
              style={{ transformOrigin: '300px 300px' }}
            >
              <circle cx="300" cy={300 - ringR} r="3.5" fill="#FFFFFF" />
            </motion.g>
          </svg>

          <div className="relative z-10 flex items-center justify-between gap-4">
            <AnimatePresence mode="wait">
              <motion.h2
                key={active.id}
                initial={{ opacity: 0, y: 12 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -10 }}
                transition={{ duration: 0.32 }}
                className="font-display text-3xl font-medium text-white sm:text-5xl"
              >
                {active.label}
              </motion.h2>
            </AnimatePresence>

            <div className="flex items-center gap-2">
              <motion.button
                type="button"
                whileHover={{ scale: 1.1 }}
                whileTap={{ scale: 0.9 }}
                aria-label="Previous screen"
                onClick={() => setIndex((index - 1 + count) % count)}
                className="flex h-9 w-9 items-center justify-center rounded-full border border-white/18 text-white/60 transition-colors hover:border-white hover:text-white"
              >
                <ChevronLeft className="h-4 w-4 stroke-[1.5]" />
              </motion.button>
              <motion.button
                type="button"
                whileHover={{ scale: 1.1 }}
                whileTap={{ scale: 0.9 }}
                aria-label="Next screen"
                onClick={() => setIndex((index + 1) % count)}
                className="flex h-9 w-9 items-center justify-center rounded-full border border-white/18 text-white/60 transition-colors hover:border-white hover:text-white"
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
                style={{ rotateX: srx, rotateY: sry, transformStyle: 'preserve-3d' }}
                initial={{ opacity: 0, scale: 0.93, filter: 'blur(6px)' }}
                animate={{ opacity: 1, scale: 1, filter: 'blur(0px)' }}
                exit={{ opacity: 0, scale: 0.96, filter: 'blur(6px)' }}
                transition={{ duration: 0.42, ease: [0.22, 1, 0.36, 1] }}
                className="spotlight-card relative w-full max-w-[780px] border border-white/18 bg-[#08090C] p-1.5 shadow-[0_40px_110px_rgba(0,0,0,0.92)]"
              >
                <div className="aspect-[1475/950] w-full overflow-hidden bg-[#050507]">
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
            <div className="flex flex-wrap items-center gap-2" role="tablist" aria-label="App tabs">
              {APP_TABS.map((t, i) => {
                const isActive = i === index;
                return (
                  <button
                    key={t.id}
                    type="button"
                    role="tab"
                    aria-selected={isActive}
                    onClick={() => setIndex(i)}
                    className={`relative rounded-full px-3.5 py-1.5 font-mono-tech text-[10px] uppercase tracking-[0.16em] transition-colors ${
                      isActive ? 'text-[#050507]' : 'text-white/40 hover:text-white'
                    }`}
                  >
                    {isActive && (
                      <motion.span
                        layoutId="orbit-active-tab"
                        transition={{ type: 'spring', stiffness: 420, damping: 32 }}
                        className="absolute inset-0 rounded-full bg-white"
                      />
                    )}
                    <span className="relative z-10">{t.label}</span>
                  </button>
                );
              })}
            </div>
            <span className="font-mono-tech text-[11px] text-white/45">
              0{index + 1} / 0{count}
            </span>
          </div>
        </div>

        {/* Minimal Matte Info Column */}
        <aside className="flex flex-col justify-between border-t border-white/[0.07] bg-[#0C0D11] p-8 lg:border-l lg:border-t-0 lg:p-10">
          <div>
            <div className="flex items-center justify-between border-b border-white/[0.08] pb-4 font-mono-tech text-[10px] uppercase tracking-[0.22em] text-white/40">
              <span>Info</span>
              <span>0{index + 1}</span>
            </div>
            <AnimatePresence mode="wait">
              <motion.div
                key={active.id}
                initial={{ opacity: 0, x: 12 }}
                animate={{ opacity: 1, x: 0 }}
                exit={{ opacity: 0, x: -8 }}
                transition={{ duration: 0.3 }}
                className="mt-8"
              >
                <h3 className="font-display text-xl font-medium leading-snug text-white">
                  {active.title}
                </h3>
                <ul className="mt-7 space-y-3 border-t border-white/[0.08] pt-6">
                  {active.highlights.map((h, i) => (
                    <motion.li
                      key={h}
                      initial={{ opacity: 0, y: 8 }}
                      animate={{ opacity: 1, y: 0 }}
                      transition={{ delay: 0.05 * i, duration: 0.3 }}
                      className="text-[12.5px] leading-relaxed text-white/65"
                    >
                      <span className="mr-2 text-white/30">—</span>
                      {h}
                    </motion.li>
                  ))}
                </ul>
              </motion.div>
            </AnimatePresence>
          </div>

          <div className="mt-10 flex items-center justify-between">
            <span className="font-mono-tech text-[10px] uppercase tracking-[0.2em] text-white/40">
              Full Size
            </span>
            <motion.button
              type="button"
              whileHover={{ scale: 1.08, rotate: 90 }}
              whileTap={{ scale: 0.9 }}
              onClick={() => setFullscreen(true)}
              aria-label={`Expand ${active.label}`}
              className="flex h-12 w-12 items-center justify-center bg-white text-[#050507]"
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
            className="fixed inset-0 z-50 flex items-center justify-center bg-[#030305]/95 p-4 backdrop-blur-xl sm:p-10"
            role="dialog"
            aria-modal="true"
            aria-label={active.label}
          >
            <motion.div
              initial={{ scale: 0.92, opacity: 0 }}
              animate={{ scale: 1, opacity: 1 }}
              exit={{ scale: 0.95, opacity: 0 }}
              transition={{ type: 'spring', stiffness: 280, damping: 28 }}
              onClick={(e) => e.stopPropagation()}
              className="w-full max-w-6xl border border-white/20 bg-[#050507]"
            >
              <div className="flex items-center justify-between border-b border-white/[0.08] px-5 py-3">
                <span className="font-mono-tech text-[11px] uppercase tracking-[0.2em] text-white/80">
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
