import { useEffect, useRef, useState } from 'react';
import { AnimatePresence, motion, useScroll, useTransform } from 'framer-motion';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import { SETUP_DOWNLOAD_URL } from '../data/kestrelData';
import { SculpturalField } from './SculpturalField';
import { MagneticButton } from './MagneticButton';

const HERO_SLIDES = [
  {
    word: 'KESTREL',
    sub: 'THE BEST LENOVO VANTAGE ALTERNATIVE',
    cta: 'DOWNLOAD v0.1.1',
    href: SETUP_DOWNLOAD_URL,
  },
  {
    word: 'SILENT',
    sub: '10–15 MB IDLE RAM · 0% TELEMETRY',
    cta: 'SEE FOOTPRINT',
    href: '#metrics',
  },
  {
    word: 'FLUID',
    sub: '60 HZ RGB · MUSIC FFT · SCREEN SYNC',
    cta: 'LIGHTING LAB',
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

  // Pure GPU-composited transforms only (zero letter-spacing reflow, zero blur!)
  const titleY = useTransform(scrollYProgress, [0, 1], [0, -72]);
  const titleScale = useTransform(scrollYProgress, [0, 0.8], [1, 1.08]);
  const titleOpacity = useTransform(scrollYProgress, [0, 0.72], [1, 0]);
  const fieldScale = useTransform(scrollYProgress, [0, 1], [1, 1.12]);

  useEffect(() => {
    const id = window.setInterval(() => {
      setSlideIdx((i) => (i + 1) % HERO_SLIDES.length);
    }, 6000);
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
      <motion.div style={{ scale: fieldScale }} className="absolute inset-0 will-change-transform">
        <SculpturalField variant="field" />
      </motion.div>
      <div className="hero-vignette pointer-events-none absolute inset-0" aria-hidden="true" />

      <motion.button
        type="button"
        onClick={prev}
        whileHover={{ scale: 1.1 }}
        whileTap={{ scale: 0.92 }}
        aria-label="Previous slide"
        className="absolute left-6 top-1/2 z-20 hidden h-10 w-10 -translate-y-1/2 items-center justify-center rounded-full border border-white/18 text-white/55 transition-colors hover:border-white hover:text-white md:flex lg:left-12"
      >
        <ChevronLeft className="h-4 w-4 stroke-[1.5]" />
      </motion.button>

      <motion.button
        type="button"
        onClick={next}
        whileHover={{ scale: 1.1 }}
        whileTap={{ scale: 0.92 }}
        aria-label="Next slide"
        className="absolute right-6 top-1/2 z-20 hidden h-10 w-10 -translate-y-1/2 items-center justify-center rounded-full border border-white/18 text-white/55 transition-colors hover:border-white hover:text-white md:flex lg:right-12"
      >
        <ChevronRight className="h-4 w-4 stroke-[1.5]" />
      </motion.button>

      <motion.div
        style={{ y: titleY, scale: titleScale, opacity: titleOpacity }}
        className="relative z-10 mx-auto flex max-w-5xl flex-col items-center px-6 text-center will-change-transform"
      >
        <AnimatePresence mode="wait">
          <motion.div
            key={current.word}
            initial={{ opacity: 0, y: 14, scale: 0.97 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={{ opacity: 0, y: -12, scale: 1.02 }}
            transition={{ duration: 0.45, ease: [0.22, 1, 0.36, 1] }}
            className="flex flex-col items-center"
          >
            <h1
              className="flex font-display text-[clamp(2.8rem,9.2vw,7.4rem)] font-medium uppercase leading-none text-white"
              style={{ letterSpacing: '0.34em', paddingLeft: '0.34em' }}
            >
              {current.word.split('').map((ch, idx) => (
                <motion.span
                  key={`${current.word}-${idx}`}
                  initial={{ opacity: 0, y: 20 }}
                  animate={{ opacity: 1, y: 0 }}
                  transition={{
                    duration: 0.42,
                    delay: idx * 0.04,
                    ease: [0.22, 1, 0.36, 1],
                  }}
                  className="inline-block"
                >
                  {ch}
                </motion.span>
              ))}
            </h1>

            <motion.div
              initial={{ scaleX: 0 }}
              animate={{ scaleX: 1 }}
              transition={{ duration: 0.55, delay: 0.2, ease: [0.22, 1, 0.36, 1] }}
              className="my-6 h-px w-20 origin-center bg-white/40"
              aria-hidden="true"
            />

            <p className="font-mono-tech text-[11px] uppercase tracking-[0.34em] text-white/75 sm:text-xs">
              {current.sub}
            </p>

            <div className="mt-9">
              <MagneticButton href={current.href}>{current.cta}</MagneticButton>
            </div>
          </motion.div>
        </AnimatePresence>
      </motion.div>

      <div className="absolute bottom-9 left-0 right-0 z-20 flex flex-col items-center gap-4 px-6">
        <div className="flex items-center gap-2.5" role="tablist" aria-label="Hero slides">
          {HERO_SLIDES.map((s, i) => (
            <button
              key={s.word}
              type="button"
              role="tab"
              aria-selected={i === slideIdx}
              aria-label={s.word}
              onClick={() => setSlideIdx(i)}
              className="relative h-1.5 w-6 overflow-hidden rounded-full bg-white/20"
            >
              {i === slideIdx && (
                <motion.span
                  key={slideIdx}
                  initial={{ scaleX: 0 }}
                  animate={{ scaleX: 1 }}
                  transition={{ duration: 6, ease: 'linear' }}
                  className="absolute inset-0 origin-left rounded-full bg-white"
                />
              )}
            </button>
          ))}
        </div>
        <span className="font-mono-tech text-[10px] uppercase tracking-[0.24em] text-white/35">
          Click · Scroll
        </span>
      </div>
    </section>
  );
}
