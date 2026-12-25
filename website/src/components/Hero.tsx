import { useEffect, useRef, useState } from 'react';
import { AnimatePresence, motion, useScroll, useTransform } from 'framer-motion';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import { SETUP_DOWNLOAD_URL } from '../data/kestrelData';
import { SculpturalField } from './SculpturalField';

const HERO_SLIDES = [
  {
    word: 'KESTREL',
    sub: 'THE BEST LENOVO VANTAGE ALTERNATIVE YOU CAN FIND',
    meta: '10–15 MB IDLE RAM · ZERO TELEMETRY · ALL LENOVO LAPTOPS',
    cta: 'DOWNLOAD v0.1.1',
    href: SETUP_DOWNLOAD_URL,
  },
  {
    word: 'SILENT',
    sub: '10-STEP FIRMWARE FAN CURVES',
    meta: 'ZERO 127°C SPIKES · AUTOMATIC BIOS RECOVERY',
    cta: 'EXPLORE THERMALS',
    href: '#orbit',
  },
  {
    word: 'FLUID',
    sub: '60 HZ RGB · MUSIC FFT · AMBILIGHT',
    meta: '0.7 MS HID LATENCY · 0% IDLE CPU',
    cta: 'TRY LIGHTING LAB',
    href: '#lighting',
  },
];

export function Hero() {
  const [slideIdx, setSlideIdx] = useState(0);
  const sectionRef = useRef<HTMLElement>(null);

  const { scrollYProgress } = useScroll({
    target: sectionRef,
    offset: ['start start', 'end start'],
  });

  const titleY = useTransform(scrollYProgress, [0, 1], [0, -70]);
  const titleOpacity = useTransform(scrollYProgress, [0, 0.72], [1, 0]);
  const fieldScale = useTransform(scrollYProgress, [0, 1], [1, 1.12]);

  useEffect(() => {
    const id = window.setInterval(() => {
      setSlideIdx((i) => (i + 1) % HERO_SLIDES.length);
    }, 6200);
    return () => window.clearInterval(id);
  }, []);

  const current = HERO_SLIDES[slideIdx];
  const prev = () => setSlideIdx((i) => (i - 1 + HERO_SLIDES.length) % HERO_SLIDES.length);
  const next = () => setSlideIdx((i) => (i + 1) % HERO_SLIDES.length);

  return (
    <section
      id="top"
      ref={sectionRef}
      className="relative flex min-h-screen w-full items-center justify-center overflow-hidden bg-[#050507]"
    >
      {/* Interactive monochrome sculptural silk wave + drifting starfield */}
      <motion.div style={{ scale: fieldScale }} className="absolute inset-0">
        <SculpturalField />
      </motion.div>
      <div className="hero-vignette pointer-events-none absolute inset-0" aria-hidden="true" />

      {/* Left / Right circular hairline slide controls (from ABSTRACT ref) */}
      <button
        type="button"
        onClick={prev}
        aria-label="Previous highlight"
        className="absolute left-6 top-1/2 z-20 hidden h-10 w-10 -translate-y-1/2 items-center justify-center rounded-full border border-white/18 text-white/55 transition-all duration-300 hover:border-white/70 hover:text-white md:flex lg:left-12"
      >
        <ChevronLeft className="h-4 w-4 stroke-[1.5]" />
      </button>
      <button
        type="button"
        onClick={next}
        aria-label="Next highlight"
        className="absolute right-6 top-1/2 z-20 hidden h-10 w-10 -translate-y-1/2 items-center justify-center rounded-full border border-white/18 text-white/55 transition-all duration-300 hover:border-white/70 hover:text-white md:flex lg:right-12"
      >
        <ChevronRight className="h-4 w-4 stroke-[1.5]" />
      </button>

      {/* Center monumental wide-tracked typography */}
      <motion.div
        style={{ y: titleY, opacity: titleOpacity }}
        className="relative z-10 mx-auto flex max-w-5xl flex-col items-center px-6 text-center"
      >
        <AnimatePresence mode="wait">
          <motion.div
            key={current.word}
            initial={{ opacity: 0, y: 16 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -14 }}
            transition={{ duration: 0.65, ease: [0.22, 1, 0.36, 1] }}
            className="flex flex-col items-center"
          >
            <h1
              className="font-display text-[clamp(2.8rem,9vw,7.4rem)] font-medium uppercase leading-none text-white drop-shadow-[0_10px_40px_rgba(0,0,0,0.85)]"
              style={{ letterSpacing: '0.36em', paddingLeft: '0.36em' }}
            >
              {current.word}
            </h1>

            <div className="my-6 h-px w-16 bg-white/35" aria-hidden="true" />

            <p className="font-mono-tech text-[11px] uppercase tracking-[0.34em] text-white/80 sm:text-xs">
              {current.sub}
            </p>
            <p className="mt-2.5 font-mono-tech text-[10px] uppercase tracking-[0.22em] text-white/40">
              {current.meta}
            </p>

            <div className="mt-9 flex flex-wrap items-center justify-center gap-3">
              <a
                href={current.href}
                className="rounded-full border border-white/65 px-8 py-3 font-mono-tech text-[11px] uppercase tracking-[0.24em] text-white transition-all duration-300 hover:bg-white hover:text-[#050507]"
              >
                {current.cta}
              </a>
            </div>
          </motion.div>
        </AnimatePresence>
      </motion.div>

      {/* Bottom minimalist slide dots + subtle credit */}
      <div className="absolute bottom-9 left-0 right-0 z-20 flex flex-col items-center gap-5 px-6">
        <div className="flex items-center gap-2.5" role="tablist" aria-label="Hero highlights">
          {HERO_SLIDES.map((s, i) => (
            <button
              key={s.word}
              type="button"
              role="tab"
              aria-selected={i === slideIdx}
              aria-label={`Slide ${i + 1}: ${s.word}`}
              onClick={() => setSlideIdx(i)}
              className={`h-1.5 rounded-full transition-all duration-300 ${
                i === slideIdx ? 'w-6 bg-white' : 'w-1.5 bg-white/30 hover:bg-white/60'
              }`}
            />
          ))}
        </div>
        <div className="flex items-center gap-4 font-mono-tech text-[10px] uppercase tracking-[0.2em] text-white/35">
          <span>Scroll to explore</span>
          <span>·</span>
          <span>Pure Rust · DX12</span>
          <span>·</span>
          <span>By Kunal</span>
        </div>
      </div>
    </section>
  );
}
