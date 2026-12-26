import { ArrowUpRight } from 'lucide-react';
import {
  AUTHOR_URL,
  PORTABLE_DOWNLOAD_URL,
  PORTABLE_SHA256,
  RELEASE_URL,
  REPO_URL,
  SETUP_DOWNLOAD_URL,
  SETUP_SHA256,
} from '../data/kestrelData';
import { MagneticButton } from './MagneticButton';
import { SculpturalField } from './SculpturalField';
import { GlassPanel } from './GlassPanel';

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
      className="relative overflow-hidden bg-transparent"
    >
      {/* Full-band interactive ASCII glyph field between the top and bottom borders */}
      <div className="relative flex min-h-[560px] flex-col items-center justify-center overflow-hidden px-4 py-24 sm:px-6">
        <div className="absolute inset-0">
          <SculpturalField variant="field" />
        </div>

        <div className="relative z-10 w-full max-w-2xl">
          <div
            aria-hidden="true"
            className="slow-spin pointer-events-none absolute -inset-8 rounded-full border border-dashed border-white/[0.08]"
          />
          <GlassPanel
            className="glass-slab flex w-full flex-col items-center rounded-[36px] px-6 py-16 text-center sm:px-14"
          >
            <p className="font-mono-tech text-[10px] uppercase tracking-[0.26em] text-white/60">
              Standalone · Windows 10 / 11 x64
            </p>
            <h2
              className="mt-5 font-display text-[2.1rem] uppercase text-white sm:text-6xl"
              style={{ letterSpacing: '0.14em', paddingLeft: '0.14em' }}
            >
              KESTREL
            </h2>

            <div className="mt-6 flex flex-wrap items-center justify-center gap-x-3.5 gap-y-2 font-mono-tech text-[10px] uppercase tracking-[0.16em] text-white/55">
              {SUPPORTED.map((s, i) => (
                <span key={s} className="inline-flex items-center gap-3.5">
                  <span>{s}</span>
                  {i < SUPPORTED.length - 1 && <span className="text-white/25">·</span>}
                </span>
              ))}
            </div>

            <div className="mt-10 flex flex-wrap items-center justify-center gap-3">
              <MagneticButton href={SETUP_DOWNLOAD_URL} variant="solid">
                Setup · 6.20 MB
              </MagneticButton>
              <MagneticButton href={PORTABLE_DOWNLOAD_URL} variant="outline">
                Portable · 12.60 MB
              </MagneticButton>
            </div>

            <div className="mt-6 flex flex-col items-center gap-1 font-mono-tech text-[9.5px] tracking-[0.08em] text-white/40">
              <span title={`Setup SHA-256: ${SETUP_SHA256}`}>
                SETUP SHA-256 · {SETUP_SHA256.slice(0, 12)}…{SETUP_SHA256.slice(-8)}
              </span>
              <span title={`Portable SHA-256: ${PORTABLE_SHA256}`}>
                PORTABLE SHA-256 · {PORTABLE_SHA256.slice(0, 12)}…{PORTABLE_SHA256.slice(-8)}
              </span>
            </div>
          </GlassPanel>
        </div>
      </div>

      <div className="mx-auto flex max-w-[1160px] flex-wrap items-center justify-between gap-4 px-6 pb-10 pt-2 font-mono-tech text-[10px] uppercase tracking-[0.18em] text-white/50">
        <div className="flex items-center gap-3">
          <span>v0.1.5</span>
          <span>·</span>
          <span>
            Made by{' '}
            <a href={AUTHOR_URL} target="_blank" rel="noopener noreferrer" className="text-white hover:underline">
              Kunal
            </a>
          </span>
        </div>
        <div className="flex items-center gap-5">
          <a href={RELEASE_URL} target="_blank" rel="noopener noreferrer" className="inline-flex items-center gap-1 transition-colors hover:text-white">
            Release <ArrowUpRight className="h-3 w-3" />
          </a>
          <a href={REPO_URL} target="_blank" rel="noopener noreferrer" className="inline-flex items-center gap-1 transition-colors hover:text-white">
            GitHub <ArrowUpRight className="h-3 w-3" />
          </a>
        </div>
      </div>
    </footer>
  );
}
