import { ArrowUpRight } from 'lucide-react';
import {
  AUTHOR_URL,
  PORTABLE_DOWNLOAD_URL,
  RELEASE_URL,
  REPO_URL,
  SETUP_DOWNLOAD_URL,
} from '../data/kestrelData';

export function DownloadFooter() {
  return (
    <footer
      id="download"
      className="relative border-t border-white/[0.08] bg-[#050507] px-6 pb-16 pt-28 lg:px-12"
    >
      <div className="mx-auto max-w-[1380px]">
        <div className="flex flex-col items-center text-center">
          <p className="font-mono-tech text-[10px] uppercase tracking-[0.32em] text-white/40">
            The Best Lenovo Vantage Alternative You Can Find
          </p>
          <h2
            className="mt-5 font-display text-4xl font-medium uppercase text-white sm:text-6xl lg:text-7xl"
            style={{ letterSpacing: '0.2em', paddingLeft: '0.2em' }}
          >
            KESTREL
          </h2>
          <p className="mt-5 max-w-lg text-[13px] leading-relaxed text-white/50">
            Standalone Windows 10 / 11 (x64) binary with built-in Software Update &amp; automatic restart. No .NET, WebView2, Electron, or Vantage required.
          </p>

          <div className="mt-10 flex flex-wrap items-center justify-center gap-4">
            <a
              href={SETUP_DOWNLOAD_URL}
              className="rounded-full bg-white px-8 py-3 font-mono-tech text-[11px] font-medium uppercase tracking-[0.2em] text-[#050507] transition-opacity hover:opacity-88"
            >
              Setup Installer · 5.93 MB
            </a>
            <a
              href={PORTABLE_DOWNLOAD_URL}
              className="rounded-full border border-white/30 px-8 py-3 font-mono-tech text-[11px] uppercase tracking-[0.2em] text-white transition-colors hover:border-white hover:bg-white/10"
            >
              Portable .exe · 12.24 MB
            </a>
          </div>
        </div>

        <div className="mt-24 flex flex-wrap items-center justify-between gap-4 border-t border-white/[0.08] pt-8 font-mono-tech text-[10px] uppercase tracking-[0.18em] text-white/40">
          <div className="flex items-center gap-4">
            <span>Kestrel v0.1.1</span>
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
          <div className="flex items-center gap-6">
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
