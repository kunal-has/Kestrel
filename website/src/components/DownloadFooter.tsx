import { ArrowUpRight } from 'lucide-react';
import {
  AUTHOR_URL,
  PORTABLE_DOWNLOAD_URL,
  RELEASE_URL,
  REPO_URL,
  SETUP_DOWNLOAD_URL,
} from '../data/kestrelData';

const SUPPORTED = [
  'Legion',
  'LOQ',
  'IdeaPad Gaming',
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
      className="relative border-t border-white/[0.06] bg-[#050507] px-6 pb-14 pt-28 lg:px-10"
    >
      <div className="mx-auto max-w-[1220px]">
        <div className="flex flex-col items-center text-center">
          <p className="font-mono-tech text-[10px] uppercase tracking-[0.3em] text-white/40">
            The Best Lenovo Vantage Alternative You Can Find
          </p>
          <h2
            className="mt-5 font-display text-4xl font-medium uppercase text-white sm:text-6xl"
            style={{ letterSpacing: '0.28em', paddingLeft: '0.28em' }}
          >
            KESTREL
          </h2>
          <p className="mt-5 max-w-md text-[13px] leading-relaxed text-white/45">
            100% standalone for Windows 10 / 11 (x64) with built-in Software Update &amp; restart. Zero extra runtimes required.
          </p>

          {/* Clean single-line supported series strip */}
          <div className="mt-7 flex flex-wrap items-center justify-center gap-x-4 gap-y-2 font-mono-tech text-[10px] uppercase tracking-[0.18em] text-white/35">
            {SUPPORTED.map((s, i) => (
              <span key={s} className="inline-flex items-center gap-4">
                <span>{s}</span>
                {i < SUPPORTED.length - 1 && <span className="text-white/15">·</span>}
              </span>
            ))}
          </div>

          <div className="mt-10 flex flex-wrap items-center justify-center gap-3">
            <a
              href={SETUP_DOWNLOAD_URL}
              className="rounded-full bg-white px-8 py-3 font-mono-tech text-[11px] font-medium uppercase tracking-[0.2em] text-[#050507] transition-opacity hover:opacity-85"
            >
              Setup · 5.93 MB
            </a>
            <a
              href={PORTABLE_DOWNLOAD_URL}
              className="rounded-full border border-white/25 px-8 py-3 font-mono-tech text-[11px] uppercase tracking-[0.2em] text-white transition-colors hover:border-white hover:bg-white/10"
            >
              Portable .exe · 12.24 MB
            </a>
          </div>
        </div>

        <div className="mt-24 flex flex-wrap items-center justify-between gap-4 border-t border-white/[0.06] pt-7 font-mono-tech text-[10px] uppercase tracking-[0.18em] text-white/35">
          <div className="flex items-center gap-3">
            <span>v0.1.1</span>
            <span>·</span>
            <span>MIT / Apache-2.0</span>
            <span>·</span>
            <span>
              Made by{' '}
              <a
                href={AUTHOR_URL}
                target="_blank"
                rel="noreferrer"
                className="text-white hover:underline"
              >
                Kunal
              </a>
            </span>
          </div>
          <div className="flex items-center gap-5">
            <a
              href={RELEASE_URL}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1 transition-colors hover:text-white"
            >
              Release Notes <ArrowUpRight className="h-3 w-3" />
            </a>
            <a
              href={REPO_URL}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1 transition-colors hover:text-white"
            >
              GitHub <ArrowUpRight className="h-3 w-3" />
            </a>
          </div>
        </div>
      </div>
    </footer>
  );
}
