import { ArrowDownToLine, ArrowUpRight, FileCode2, Github, RefreshCw } from 'lucide-react';
import {
  AUTHOR_URL,
  PORTABLE_DOWNLOAD_URL,
  RELEASE_URL,
  REPO_URL,
  SETUP_DOWNLOAD_URL,
} from '../data/kestrelData';
import { MagneticButton } from './MagneticButton';
import { SpotlightCard } from './SpotlightCard';

export function DownloadFooter() {
  return (
    <footer className="relative border-t border-[#1E232E] bg-[#060709]">
      <div className="mx-auto max-w-[1380px] border-x border-[#1E232E] px-4 pb-24 pt-20 sm:px-8 sm:pt-24">
        <SpotlightCard className="p-8 sm:p-12">
          <div className="grid gap-8 lg:grid-cols-[1.2fr_1fr] lg:items-center">
            <div>
              <span className="inline-flex items-center gap-2 rounded-full border border-[#34D374]/30 bg-[#34D374]/10 px-3 py-1 font-mono-tech text-xs text-[#34D374]">
                Lenovo Vantage Alternative · 100% Standalone
              </span>
              <h2 className="mt-4 font-display text-3xl font-bold text-[#F2F4F8] sm:text-5xl">
                Download Kestrel v0.1.1
              </h2>
              <p className="mt-4 max-w-xl text-sm leading-relaxed text-[#9CA4B5] sm:text-base">
                Works out of the box on Windows 10 and Windows 11 (x64) with zero extra downloads — no .NET, WebView2, Electron, VC++ Redistributable, or Lenovo Vantage needed.
              </p>

              <div className="mt-7 flex flex-wrap gap-3">
                <MagneticButton href={SETUP_DOWNLOAD_URL} variant="primary" cursorLabel="GET">
                  <ArrowDownToLine className="h-4 w-4" />
                  Setup Installer · 5.93 MB
                </MagneticButton>
                <MagneticButton href={PORTABLE_DOWNLOAD_URL} variant="secondary" cursorLabel="EXE">
                  <FileCode2 className="h-4 w-4" />
                  Portable Kestrel.exe · 12.24 MB
                </MagneticButton>
              </div>
            </div>

            <div className="space-y-3">
              <div className="rounded-2xl border border-[#232834] bg-[#12151C] p-4">
                <div className="flex items-center gap-2 text-sm font-semibold text-[#F2F4F8]">
                  <RefreshCw className="h-4 w-4 text-[#5294FF]" />
                  Built-in Software Update
                </div>
                <p className="mt-1.5 text-xs leading-relaxed text-[#9CA4B5]">
                  Open <strong className="text-[#F2F4F8]">Hardware &amp; Display → Software Update</strong> to check for updates and install in place with automatic restart.
                </p>
              </div>
              <a
                href={RELEASE_URL}
                target="_blank"
                rel="noreferrer"
                className="flex items-center justify-between rounded-2xl border border-[#232834] bg-[#12151C] p-4 text-sm text-[#9CA4B5] transition-colors hover:border-[#475066] hover:text-[#F2F4F8]"
              >
                <span>View full v0.1.1 release notes &amp; SHA-256</span>
                <ArrowUpRight className="h-4 w-4" />
              </a>
            </div>
          </div>
        </SpotlightCard>

        <div className="mt-12 flex flex-wrap items-center justify-between gap-4 border-t border-[#232834] pt-8 text-xs text-[#646C7E]">
          <div className="flex items-center gap-2.5">
            <svg width="14" height="14" viewBox="0 0 24 24" className="text-[#E2E5EC]" aria-hidden="true">
              <path
                fill="currentColor"
                d="M12 2L14.4 9.6L22 12L14.4 14.4L12 22L9.6 14.4L2 12L9.6 9.6L12 2Z"
              />
            </svg>
            <span className="font-display font-semibold text-[#F2F4F8]">Kestrel</span>
            <span>·</span>
            <span>MIT / Apache-2.0</span>
            <span>·</span>
            <span>
              Made by{' '}
              <a
                href={AUTHOR_URL}
                target="_blank"
                rel="noreferrer"
                className="text-[#E2E5EC] underline-offset-4 hover:underline"
              >
                Kunal
              </a>
            </span>
          </div>

          <div className="flex items-center gap-4">
            <a
              href={REPO_URL}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1.5 transition-colors hover:text-[#F2F4F8]"
            >
              <Github className="h-3.5 w-3.5" />
              kunal-has/Kestrel
            </a>
            <a
              href={AUTHOR_URL}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1 font-mono-tech transition-colors hover:text-[#F2F4F8]"
            >
              github.com/kunal-has
              <ArrowUpRight className="h-3 w-3" />
            </a>
          </div>
        </div>
      </div>
    </footer>
  );
}
