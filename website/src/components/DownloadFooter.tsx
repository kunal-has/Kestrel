import { ArrowUpRight } from 'lucide-react';
import {
  AUTHOR_URL,
  PORTABLE_DOWNLOAD_URL,
  RELEASE_URL,
  REPO_URL,
  SETUP_DOWNLOAD_URL,
} from '../data/kestrelData';
import { MagneticButton } from './MagneticButton';
import { SculpturalField } from './SculpturalField';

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
  return (
    <footer
      id="download"
      className="relative overflow-hidden border-t border-white/[0.08] bg-transparent"
    >
      {/* Full-band interactive ASCII glyph field between the top and bottom borders */}
      <div className="relative flex min-h-[560px] flex-col items-center justify-center overflow-hidden px-6 py-24 lg:px-10">
        <div className="absolute inset-0">
          <SculpturalField variant="field" />
        </div>

        <div className="hud-glass hud-ticks hud-notch relative z-10 flex max-w-3xl flex-col items-center px-5 py-14 text-center sm:px-14 sm:py-16">
          <p className="font-mono-tech text-[10px] uppercase tracking-[0.28em] text-white/55">
            [ Standalone · Windows 10 / 11 x64 ]
          </p>
          <h2
            className="mt-5 font-display text-[2.1rem] uppercase text-white sm:text-6xl lg:text-7xl"
            style={{ letterSpacing: '0.16em', paddingLeft: '0.16em' }}
          >
            KESTREL
          </h2>

          <div className="mt-6 flex flex-wrap items-center justify-center gap-x-4 gap-y-2 font-mono-tech text-[10px] uppercase tracking-[0.18em] text-white/50">
            {SUPPORTED.map((s, i) => (
              <span key={s} className="inline-flex items-center gap-4">
                <span>{s}</span>
                {i < SUPPORTED.length - 1 && <span className="text-white/20">·</span>}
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
      </div>

      <div className="relative z-10 mx-auto flex max-w-[1220px] flex-wrap items-center justify-between gap-4 border-t border-white/[0.08] px-6 py-8 font-mono-tech text-[10px] uppercase tracking-[0.18em] text-white/40 lg:px-10">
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
    </footer>
  );
}
