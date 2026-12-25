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

  const titleY = useTransform(scrollYProgress, [0, 1], [0, -85]);
  const titleOpacity = useTransform(scrollYProgress, [0, 0.7], [1, 0]);
  const letterGap = useTransform(scrollYProgress, [0, 0.8], ['0.34em', '0.58em']);
  const fieldScale = useTransform(scrollYProgress, [0, 1], [1, 1.18]);

  useEffect(() => {
    const id = window.setInterval(() => {
      setSlideIdx((i) => (i + 1) % HERO_SLIDES.length);
    }, 5800);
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
      <motion.div style={{ scale: fieldScale }} className="absolute inset-0">
        <SculpturalField />
      </motion.div>
      <div className="hero-vignette pointer-events-none absolute inset-0" aria-hidden="true" />

      <motion.button
        type="button"
        onClick={prev}
        whileHover={{ scale: 1.12, x: -3 }}
        whileTap={{ scale: 0.92 }}
        aria-label="Previous slide"
        className="absolute left-6 top-1/2 z-20 hidden h-10 w-10 -translate-y-1/2 items-center justify-center rounded-full border border-white/18 text-white/55 transition-colors hover:border-white hover:text-white md:flex lg:left-12"
      >
        <ChevronLeft className="h-4 w-4 stroke-[1.5]" />
      </motion.button>

      <motion.button
        type="button"
        onClick={next}
        whileHover={{ scale: 1.12, x: 3 }}
        whileTap={{ scale: 0.92 }}
        aria-label="Next slide"
        className="absolute right-6 top-1/2 z-20 hidden h-10 w-10 -translate-y-1/2 items-center justify-center rounded-full border border-white/18 text-white/55 transition-colors hover:border-white hover:text-white md:flex lg:right-12"
      >
        <ChevronRight className="h-4 w-4 stroke-[1.5]" />
      </motion.button>

      <motion.div
        style={{ y: titleY, opacity: titleOpacity }}
        className="relative z-10 mx-auto flex max-w-5xl flex-col items-center px-6 text-center"
      >
        <AnimatePresence mode="wait">
          <motion.div
            key={current.word}
            initial={{ opacity: 0, filter: 'blur(8px)', scale: 0.96 }}
            animate={{ opacity: 1, filter: 'blur(0px)', scale: 1 }}
            exit={{ opacity: 0, filter: 'blur(8px)', scale: 1.03 }}
            transition={{ duration: 0.55, ease: [0.22, 1, 0.36, 1] }}
            className="flex flex-col items-center"
          >
            <motion.h1
              style={{ letterSpacing: letterGap, paddingLeft: '0.34em' }}
              className="flex font-display text-[clamp(2.8rem,9.2vw,7.4rem)] font-medium uppercase leading-none text-white drop-shadow-[0_10px_48px_rgba(0,0,0,0.9)]"
            >
              {current.word.split('').map((ch, idx) => (
                <motion.span
                  key={`${current.word}-${idx}`}
                  initial={{ opacity: 0, y: 26 }}
                  animate={{ opacity: 1, y: 0 }}
                  transition={{
                    duration: 0.5,
                    delay: idx * 0.045,
                    ease: [0.22, 1, 0.36, 1],
                  }}
                  className="inline-block"
                >
                  {ch}
                </motion.span>
              ))}
            </motion.h1>

            <motion.div
              initial={{ scaleX: 0 }}
              animate={{ scaleX: 1 }}
              transition={{ duration: 0.65, delay: 0.25, ease: [0.22, 1, 0.36, 1] }}
              className="my-6 h-px w-20 origin-center bg-white/40"
              aria-hidden="true"
            />

            <motion.p
              initial={{ opacity: 0, y: 8 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.5, delay: 0.3 }}
              className="font-mono-tech text-[11px] uppercase tracking-[0.34em] text-white/75 sm:text-xs"
            >
              {current.sub}
            </motion.p>

            <motion.div
              initial={{ opacity: 0, y: 12 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.55, delay: 0.38 }}
              className="mt-9"
            >
              <MagneticButton href={current.href}>{current.cta}</MagneticButton>
            </motion.div>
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
                  layoutId="hero-dot-active"
                  initial={{ scaleX: 0 }}
                  animate={{ scaleX: 1 }}
                  transition={{ duration: 5.8, ease: 'linear' }}
                  className="absolute inset-0 origin-left rounded-full bg-white"
                />
              )}
            </button>
          ))}
        </div>
        <motion.span
          animate={{ y: [0, 4, 0] }}
          transition={{ duration: 2.2, repeat: Infinity, ease: 'easeInOut' }}
          className="font-mono-tech text-[10px] uppercase tracking-[0.24em] text-white/35"
        >
          Click canvas · Scroll
        </motion.span>
      </div>
    </section>
  );
}
