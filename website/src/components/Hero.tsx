import { useRef } from 'react';
import { motion, useScroll, useTransform } from 'framer-motion';
import { ArrowDownToLine, ArrowUpRight, Github } from 'lucide-react';
import { REPO_URL, SETUP_DOWNLOAD_URL } from '../data/kestrelData';
import { AsciiField } from './AsciiField';
import { MagneticButton } from './MagneticButton';
import { ScrambleText } from './ScrambleText';

export function Hero() {
  const sectionRef = useRef<HTMLElement>(null);
  const { scrollYProgress } = useScroll({
    target: sectionRef,
    offset: ['start start', 'end start'],
  });

  const leftTextX = useTransform(scrollYProgress, [0, 1], [0, -72]);
  const rightTextX = useTransform(scrollYProgress, [0, 1], [0, 72]);
  const sphereScale = useTransform(scrollYProgress, [0, 1], [1, 1.18]);
  const frameY = useTransform(scrollYProgress, [0, 1], [0, 64]);

  return (
    <section
      id="top"
      ref={sectionRef}
      className="relative overflow-x-clip border-b border-[#1E232E] pt-14"
    >
      {/* Top monumental pixel wordmark + meta strip (Photo 3 inspired) */}
      <div className="mx-auto max-w-[1380px] border-x border-[#1E232E] px-4 pb-8 pt-8 sm:px-8 sm:pt-12">
        <div className="flex flex-wrap items-center justify-between gap-4 border-b border-[#1E232E] pb-5 font-mono-tech text-[11px] uppercase tracking-[0.16em] text-[#9CA4B5]">
          <div className="flex items-center gap-2.5">
            <span className="h-2 w-2 rounded-full bg-[#34D374]" aria-hidden="true" />
            <span className="text-[#F2F4F8]">Lenovo Vantage Alternative</span>
          </div>
          <div className="hidden items-center gap-6 text-[#5D6577] md:flex">
            <span>{'[/]'} 10–15 MB IDLE RAM</span>
            <span>{'[/]'} 60 HZ RGB</span>
            <span>{'[/]'} PURE RUST + DX12</span>
          </div>
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="inline-flex items-center gap-1 text-[#9CA4B5] transition-colors hover:text-[#F2F4F8]"
          >
            <ScrambleText text="MADE BY KUNAL" />
            <ArrowUpRight className="h-3.5 w-3.5" />
          </a>
        </div>

        {/* Monumental editorial centerpiece with interactive ASCII eclipse */}
        <div className="relative py-12 sm:py-20">
          <motion.div
            style={{ scale: sphereScale }}
            className="pointer-events-auto absolute inset-0 mx-auto max-w-2xl opacity-90"
          >
            <AsciiField />
          </motion.div>

          <div className="relative z-10 flex flex-col items-center justify-center text-center">
            <motion.p
              initial={{ opacity: 0, y: 10 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.5 }}
              className="font-pixel text-[11px] uppercase tracking-[0.26em] text-[#9CA4B5] sm:text-xs"
            >
              Universal Lenovo Hardware Control
            </motion.p>

            {/* Split-motion display headline framing the eclipse (Photo 2 inspired) */}
            <h1 className="mt-6 flex flex-col items-center font-display text-4xl font-bold leading-[0.98] tracking-tight text-[#F2F4F8] sm:text-6xl lg:text-[5.5rem]">
              <motion.span
                style={{ x: leftTextX }}
                initial={{ opacity: 0, y: 24 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.7, ease: [0.22, 1, 0.36, 1] }}
                className="block will-change-transform"
              >
                Control <span className="font-pixel font-normal text-[#E2E5EC]">every</span>
              </motion.span>
              <motion.span
                style={{ x: rightTextX }}
                initial={{ opacity: 0, y: 24 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.7, delay: 0.08, ease: [0.22, 1, 0.36, 1] }}
                className="block text-[#9CA4B5] will-change-transform"
              >
                watt at <span className="text-[#34D374]">11 MB</span>.
              </motion.span>
            </h1>

            <motion.p
              initial={{ opacity: 0, y: 14 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.65, delay: 0.18 }}
              className="mt-7 max-w-xl text-sm leading-relaxed text-[#9CA4B5] sm:text-base"
            >
              Replaces 500 MB background suites on{' '}
              <strong className="font-medium text-[#F2F4F8]">
                Legion, LOQ, IdeaPad, Yoga, ThinkBook, ThinkPad &amp; V-Series
              </strong>
              . Custom 10-point fan curves, 60 Hz RGB, Music FFT, Screen Ambilight, and zero telemetry.
            </motion.p>

            <motion.div
              initial={{ opacity: 0, y: 16 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.65, delay: 0.26 }}
              className="mt-8 flex flex-wrap items-center justify-center gap-3"
            >
              <MagneticButton href={SETUP_DOWNLOAD_URL} variant="primary" className="!rounded-none">
                <ArrowDownToLine className="h-4 w-4" />
                Download Setup · 5.93 MB
              </MagneticButton>
              <MagneticButton href={REPO_URL} variant="secondary" external className="!rounded-none">
                <Github className="h-4 w-4" />
                Source on GitHub
              </MagneticButton>
            </motion.div>
          </div>
        </div>

        {/* Hairline bottom spec strip */}
        <div className="grid grid-cols-2 divide-x divide-y divide-[#1E232E] border border-[#1E232E] font-mono-tech text-[11px] sm:grid-cols-4 sm:divide-y-0">
          {[
            ['IDLE RAM', '10 – 15 MB', '#34D374'],
            ['ACTIVE WINDOW', '15 – 22 MB', '#E2E5EC'],
            ['HID LATENCY', '0.7 ms @ 60 Hz', '#38D9F0'],
            ['STANDALONE', 'Zero Runtimes', '#F5A828'],
          ].map(([k, v, col]) => (
            <div key={k} className="bg-[#0A0C10]/85 px-4 py-3.5">
              <div className="text-[10px] tracking-[0.16em] text-[#5D6577]">{k}</div>
              <div className="mt-1 font-semibold" style={{ color: col }}>
                {v}
              </div>
            </div>
          ))}
        </div>

        {/* Editorial hero app plate */}
        <motion.div
          style={{ y: frameY }}
          initial={{ opacity: 0, y: 36 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.85, delay: 0.32, ease: [0.22, 1, 0.36, 1] }}
          className="relative mt-8 overflow-hidden border border-[#32394A] bg-[#0A0C10] p-1.5 sm:p-2.5 will-change-transform"
        >
          <div className="aspect-[1475/950] w-full overflow-hidden bg-[#060709]">
            <img
              src="./screenshots/overview.png"
              alt="Kestrel Mission Control Overview showing live CPU and GPU temperatures, fans, and right-side stacked deck"
              className="h-full w-full object-contain"
            />
          </div>
          <div className="mt-2 flex items-center justify-between px-1 font-mono-tech text-[10px] uppercase tracking-[0.14em] text-[#5D6577]">
            <span>[01] LIVE CAPTURE · LENOVO LOQ 83DV</span>
            <span className="hidden sm:inline">1475×950 LOSSLESS PNG · ZERO TELEMETRY</span>
          </div>
        </motion.div>
      </div>
    </section>
  );
}
