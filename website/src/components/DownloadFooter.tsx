import { useRef } from 'react';
import { motion, useScroll, useTransform } from 'framer-motion';
import { ArrowUpRight } from 'lucide-react';
import {
  AUTHOR_URL,
  PORTABLE_DOWNLOAD_URL,
  RELEASE_URL,
  REPO_URL,
  SETUP_DOWNLOAD_URL,
} from '../data/kestrelData';
import { MagneticButton } from './MagneticButton';

const SUPPORTED = [
  'Legion',
  'LOQ',
  'IdeaPad',
  'Yoga',
  'Slim',
  'ThinkBook',
  'ThinkPad',
  'V-Series',
];

export function DownloadFooter() {
  const ref = useRef<HTMLElement>(null);
  const { scrollYProgress } = useScroll({
    target: ref,
    offset: ['start end', 'center center'],
  });
  const track = useTransform(scrollYProgress, [0, 1], ['0.52em', '0.26em']);
  const scale = useTransform(scrollYProgress, [0, 1], [0.88, 1]);

  return (
    <footer
      id="download"
      ref={ref}
      className="relative overflow-hidden border-t border-white/[0.06] bg-[#050507] px-6 pb-14 pt-28 lg:px-10"
    >
      <div className="mx-auto max-w-[1220px]">
        <div className="flex flex-col items-center text-center">
          <p className="font-mono-tech text-[10px] uppercase tracking-[0.3em] text-white/40">
            Standalone · Windows 10 / 11 x64
          </p>
          <motion.h2
            style={{ letterSpacing: track, scale, paddingLeft: '0.26em' }}
            className="mt-5 font-display text-4xl font-medium uppercase text-white sm:text-6xl lg:text-7xl will-change-transform"
          >
            KESTREL
          </motion.h2>

          <div className="mt-6 flex flex-wrap items-center justify-center gap-x-4 gap-y-2 font-mono-tech text-[10px] uppercase tracking-[0.18em] text-white/35">
            {SUPPORTED.map((s, i) => (
              <span key={s} className="inline-flex items-center gap-4">
                <span>{s}</span>
                {i < SUPPORTED.length - 1 && <span className="text-white/15">·</span>}
              </span>
            ))}
          </div>

          <div className="mt-10 flex flex-wrap items-center justify-center gap-3">
            <MagneticButton href={SETUP_DOWNLOAD_URL} variant="solid">
              Setup · 5.93 MB
            </MagneticButton>
            <MagneticButton href={PORTABLE_DOWNLOAD_URL} variant="outline">
              Portable · 12.24 MB
            </MagneticButton>
          </div>
        </div>

        <div className="mt-24 flex flex-wrap items-center justify-between gap-4 border-t border-white/[0.06] pt-7 font-mono-tech text-[10px] uppercase tracking-[0.18em] text-white/35">
          <div className="flex items-center gap-3">
            <span>v0.1.1</span>
            <span>·</span>
            <span>
              Made by{' '}
              <a href={AUTHOR_URL} target="_blank" rel="noreferrer" className="text-white hover:underline">
                Kunal
              </a>
            </span>
          </div>
          <div className="flex items-center gap-5">
            <a href={RELEASE_URL} target="_blank" rel="noreferrer" className="inline-flex items-center gap-1 transition-colors hover:text-white">
              Release <ArrowUpRight className="h-3 w-3" />
            </a>
            <a href={REPO_URL} target="_blank" rel="noreferrer" className="inline-flex items-center gap-1 transition-colors hover:text-white">
              GitHub <ArrowUpRight className="h-3 w-3" />
            </a>
          </div>
        </div>
      </div>
    </footer>
  );
}
