import { useEffect, useRef, useState } from 'react';
import { AnimatePresence, motion, useScroll, useTransform } from 'framer-motion';
import { ChevronDown, ChevronLeft, ChevronRight } from 'lucide-react';
import { MARQUEE_ITEMS, SETUP_DOWNLOAD_URL } from '../data/kestrelData';
import { SculpturalField } from './SculpturalField';
import { MagneticButton } from './MagneticButton';
import { GlassPanel } from './GlassPanel';

const HERO_SLIDES = [
  {
    word: 'KESTREL',
    sub: 'The best Lenovo Vantage alternative',
    cta: 'Download v0.1.5',
    href: SETUP_DOWNLOAD_URL,
  },
  {
    word: 'SILENT',
    sub: '10–15 MB idle RAM · 0% telemetry',
    cta: 'See Footprint',
    href: '#metrics',
  },
  {
    word: 'FLUID',
    sub: '60 Hz RGB · White Music Pulse · GPU Tuning',
    cta: 'Lighting Lab',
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

  const titleY = useTransform(scrollYProgress, [0, 1], [0, -64]);
  const titleScale = useTransform(scrollYProgress, [0, 0.8], [1, 1.05]);
  const titleOpacity = useTransform(scrollYProgress, [0, 0.75], [1, 0]);
  const fieldScale = useTransform(scrollYProgress, [0, 1], [1, 1.08]);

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
      className="relative flex min-h-screen w-full items-center justify-center overflow-hidden bg-transparent px-4 pt-20 sm:px-6"
    >
      <motion.div style={{ scale: fieldScale }} className="absolute inset-0 will-change-transform">
        <SculpturalField variant="field" />
      </motion.div>
      <div className="hero-vignette pointer-events-none absolute inset-0" aria-hidden="true" />

      <motion.button
        type="button"
        onClick={prev}
        whileHover={{ scale: 1.08 }}
        whileTap={{ scale: 0.92 }}
        aria-label="Previous slide"
        className="glass-pill absolute left-6 top-1/2 z-20 hidden h-11 w-11 -translate-y-1/2 items-center justify-center rounded-full text-white/75 transition-colors hover:bg-white/15 hover:text-white md:flex lg:left-12"
      >
        <ChevronLeft className="h-4 w-4 stroke-[1.5]" />
      </motion.button>

      <motion.button
        type="button"
        onClick={next}
        whileHover={{ scale: 1.08 }}
        whileTap={{ scale: 0.92 }}
        aria-label="Next slide"
        className="glass-pill absolute right-6 top-1/2 z-20 hidden h-11 w-11 -translate-y-1/2 items-center justify-center rounded-full text-white/75 transition-colors hover:bg-white/15 hover:text-white md:flex lg:right-12"
      >
        <ChevronRight className="h-4 w-4 stroke-[1.5]" />
      </motion.button>

      <motion.div
        style={{ y: titleY, scale: titleScale, opacity: titleOpacity }}
        className="relative z-10 mx-auto w-full max-w-3xl will-change-transform"
      >
        {/* Subtle orbiting ambient halo behind the hero slab (pure CSS transform) */}
        <div
          aria-hidden="true"
          className="pulse-ring pointer-events-none absolute -inset-6 rounded-[44px] border border-white/[0.08]"
        />
        <GlassPanel
          className="glass-slab flex flex-col items-center rounded-[36px] px-6 py-16 text-center sm:px-14 sm:py-20"
        >
          <AnimatePresence mode="wait">
            <motion.div
              key={current.word}
              initial={{ opacity: 0, y: 10 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -8 }}
              transition={{ duration: 0.3, ease: [0.22, 1, 0.36, 1] }}
              className="flex flex-col items-center"
            >
              <h1
                className="flex font-display text-[clamp(2.2rem,8vw,6rem)] uppercase leading-none text-white"
                style={{ letterSpacing: '0.14em', paddingLeft: '0.14em' }}
              >
                {current.word.split('').map((ch, idx) => (
                  <motion.span
                    key={`${current.word}-${idx}`}
                    initial={{ opacity: 0, y: 14 }}
                    animate={{ opacity: 1, y: 0 }}
                    transition={{
                      duration: 0.34,
                      delay: idx * 0.03,
                      ease: [0.22, 1, 0.36, 1],
                    }}
                    className="inline-block"
                  >
                    {ch}
                  </motion.span>
                ))}
              </h1>

              <p className="mt-6 max-w-md text-[12px] tracking-[0.06em] text-white/75 sm:text-[13px]">
                {current.sub}
              </p>

              <div className="mt-10">
                <MagneticButton
                  href={current.href}
                  variant={slideIdx === 0 ? 'solid' : 'outline'}
                >
                  {current.cta}
                </MagneticButton>
              </div>
            </motion.div>
          </AnimatePresence>
        </GlassPanel>
      </motion.div>

      <div className="absolute bottom-6 left-0 right-0 z-20 flex flex-col items-center gap-4">
        <div className="glass-pill flex items-center gap-2 rounded-full px-3 py-2" role="tablist" aria-label="Hero slides">
          {HERO_SLIDES.map((s, i) => (
            <button
              key={s.word}
              type="button"
              role="tab"
              aria-selected={i === slideIdx}
              aria-label={s.word}
              onClick={() => setSlideIdx(i)}
              className="relative h-1.5 w-7 overflow-hidden rounded-full bg-white/20"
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

        {/* Seamless infinite capability marquee (pure GPU translate3d) */}
        <div className="w-full overflow-hidden border-y border-white/[0.06] py-2.5">
          <div className="marquee-track flex items-center gap-8 font-mono-tech text-[10px] uppercase tracking-[0.22em] text-white/45">
            {[...MARQUEE_ITEMS, ...MARQUEE_ITEMS].map((item, idx) => (
              <span key={`${item}-${idx}`} className="inline-flex shrink-0 items-center gap-8">
                <span>{item}</span>
                <span className="h-1 w-1 rounded-full bg-white/25" />
              </span>
            ))}
          </div>
        </div>

        <a
          href="#orbit"
          aria-label="Scroll to screens"
          className="float-bob text-white/45 transition-colors hover:text-white"
        >
          <ChevronDown className="h-4 w-4 stroke-[1.5]" />
        </a>
      </div>
    </section>
  );
}
