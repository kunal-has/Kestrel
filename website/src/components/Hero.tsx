import { useRef } from 'react';
import { motion, useScroll, useTransform } from 'framer-motion';
import { ArrowDownToLine, ChevronDown, Github } from 'lucide-react';
import { REPO_URL, SETUP_DOWNLOAD_URL } from '../data/kestrelData';
import { MagneticButton } from './MagneticButton';
import { KestrelWindowPreview } from './KestrelWindowPreview';

export function Hero() {
  const sectionRef = useRef<HTMLElement>(null);
  const { scrollYProgress } = useScroll({
    target: sectionRef,
    offset: ['start start', 'end start'],
  });

  const headlineY = useTransform(scrollYProgress, [0, 1], [0, -54]);
  const frameY = useTransform(scrollYProgress, [0, 1], [0, 68]);
  const frameScale = useTransform(scrollYProgress, [0, 0.7], [1, 0.94]);
  const frameRotateX = useTransform(scrollYProgress, [0, 0.7], [6, 0]);

  return (
    <section
      id="top"
      ref={sectionRef}
      className="relative flex min-h-screen flex-col items-center justify-center overflow-x-clip px-4 pb-20 pt-28 sm:px-6 lg:px-8"
    >
      <motion.div
        style={{ y: headlineY }}
        className="mx-auto flex max-w-4xl flex-col items-center text-center"
      >
        <motion.div
          initial={{ opacity: 0, y: 12 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.5, ease: [0.22, 1, 0.36, 1] }}
          className="mb-6 inline-flex items-center gap-2.5 rounded-full border border-[#2E3444] bg-[#191D26]/90 px-4 py-1.5 text-xs font-mono-tech text-[#9CA4B5]"
        >
          <span className="h-2 w-2 rounded-full bg-[#34D374]" aria-hidden="true" />
          <span className="text-[#F2F4F8]">LENOVO VANTAGE ALTERNATIVE</span>
          <span className="text-[#475066]">·</span>
          <span>v0.1.1</span>
          <span className="hidden text-[#475066] sm:inline">·</span>
          <span className="hidden sm:inline">10–15 MB IDLE RAM</span>
        </motion.div>

        <h1 className="font-display text-4xl font-bold leading-[1.03] tracking-tight text-[#F2F4F8] sm:text-6xl lg:text-7xl">
          <span className="block overflow-hidden">
            <motion.span
              initial={{ y: '105%' }}
              animate={{ y: 0 }}
              transition={{ duration: 0.7, ease: [0.22, 1, 0.36, 1] }}
              className="block"
            >
              Every Lenovo hardware control.
            </motion.span>
          </span>
          <span className="block overflow-hidden">
            <motion.span
              initial={{ y: '105%' }}
              animate={{ y: 0 }}
              transition={{ duration: 0.7, delay: 0.1, ease: [0.22, 1, 0.36, 1] }}
              className="block text-[#9CA4B5]"
            >
              At <span className="text-[#E2E5EC]">11 MB</span> of RAM.
            </motion.span>
          </span>
        </h1>

        <motion.p
          initial={{ opacity: 0, y: 16 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.65, delay: 0.2, ease: [0.22, 1, 0.36, 1] }}
          className="mt-6 max-w-2xl text-base leading-relaxed text-[#9CA4B5] sm:text-lg"
        >
          Pure native Rust control center for <strong className="font-medium text-[#F2F4F8]">Legion, LOQ, IdeaPad, Yoga, ThinkBook, ThinkPad, and V-Series</strong>. Replaces 500 MB bloated suites with 10-point fan curves, 60 Hz RGB, Music FFT, Screen Ambilight, and instant AC/Battery rules — zero telemetry, zero dependencies.
        </motion.p>

        <motion.div
          initial={{ opacity: 0, y: 18 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.65, delay: 0.3, ease: [0.22, 1, 0.36, 1] }}
          className="mt-8 flex flex-wrap items-center justify-center gap-3"
        >
          <MagneticButton href={SETUP_DOWNLOAD_URL} variant="primary" cursorLabel="GET">
            <ArrowDownToLine className="h-4 w-4" />
            Download Setup (5.93 MB)
          </MagneticButton>
          <MagneticButton href={REPO_URL} variant="secondary" external cursorLabel="CODE">
            <Github className="h-4 w-4" />
            View on GitHub
          </MagneticButton>
        </motion.div>

        <motion.div
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          transition={{ delay: 0.45, duration: 0.6 }}
          className="mt-5 flex flex-wrap items-center justify-center gap-x-4 gap-y-1 text-xs font-mono-tech text-[#646C7E]"
        >
          <span>Windows 10 / 11 x64</span>
          <span>•</span>
          <span>Zero .NET / WebView2</span>
          <span>•</span>
          <span>Built-in Update &amp; Restart</span>
          <span>•</span>
          <span>Made by Kunal</span>
        </motion.div>
      </motion.div>

      {/* Scroll-linked 3D Hero App Stage */}
      <motion.div
        style={{
          y: frameY,
          scale: frameScale,
          rotateX: frameRotateX,
          transformPerspective: 1400,
        }}
        initial={{ opacity: 0, y: 40 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.85, delay: 0.35, ease: [0.22, 1, 0.36, 1] }}
        className="mx-auto mt-14 w-full max-w-5xl"
      >
        <div className="app-frame overflow-hidden rounded-[22px] p-2 sm:p-3">
          <KestrelWindowPreview
            tabId="overview"
            image="./screenshots/overview.png"
            alt="Kestrel Mission Control Overview showing live CPU/GPU temperatures, fans, and right-side stacked deck"
            accent="#E2E5EC"
          />
        </div>
        <div className="mt-5 flex justify-center">
          <a
            href="#showcase"
            className="inline-flex items-center gap-1.5 text-xs font-mono-tech uppercase tracking-[0.18em] text-[#646C7E] transition-colors hover:text-[#E2E5EC]"
          >
            Scroll to explore all 6 tabs
            <ChevronDown className="h-3.5 w-3.5 animate-bounce" />
          </a>
        </div>
      </motion.div>
    </section>
  );
}
