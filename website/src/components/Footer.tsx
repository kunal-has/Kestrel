import { useState } from 'react';
import { ArrowUpRight, Check, Copy } from 'lucide-react';
import {
  AUTHOR_URL,
  CHANGELOG_V017,
  PORTABLE_DOWNLOAD_URL,
  PORTABLE_SHA256,
  PORTABLE_SIZE,
  RELEASE_URL,
  REPO_URL,
  SETUP_DOWNLOAD_URL,
  SETUP_SHA256,
  SETUP_SIZE,
  VERSION,
} from '../data/content';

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

const FIRST_STEPS = [
  { n: '01', text: 'Turn off lighting in Lenovo Vantage (or uninstall Vantage).' },
  { n: '02', text: 'Press Fn + Space once to turn off built-in firmware lighting.' },
  { n: '03', text: 'Disable Windows Dynamic Lighting in Diagnostics → Conflict Guard.' },
];

export function Footer() {
  const [copied, setCopied] = useState<'setup' | 'portable' | null>(null);

  const copyHash = (kind: 'setup' | 'portable', hash: string) => {
    if (navigator.clipboard?.writeText) {
      void navigator.clipboard.writeText(hash);
      setCopied(kind);
      window.setTimeout(() => setCopied((c) => (c === kind ? null : c)), 1800);
    }
  };

  return (
    <footer id="download" className="relative bg-[#121211]">
      <div className="mx-auto max-w-[1440px] px-4 pb-28 pt-16 sm:px-8 sm:pb-28 sm:pt-24 lg:px-12 lg:pb-16">
        <div className="grid grid-cols-1 gap-12 border-b border-[#EAE6DC]/12 pb-16 lg:grid-cols-[1.2fr_1fr]">
          {/* Left: Giant Italic Download Lockup */}
          <div>
            <span className="font-mono-tech text-[9.5px] uppercase tracking-[0.22em] text-[#847F76]">
              STANDALONE · WINDOWS 10 / 11 X64 · ZERO DEPENDENCIES
            </span>
            <h2 className="mt-3 font-display text-5xl uppercase leading-[0.92] text-[#EAE6DC] sm:text-7xl">
              Download
              <br />
              Kestrel v{VERSION}
            </h2>

            <div className="mt-8 flex flex-wrap items-center gap-3">
              <a href={SETUP_DOWNLOAD_URL} className="btn-ivory px-7 py-4">
                Setup Installer · {SETUP_SIZE}
              </a>
              <a href={PORTABLE_DOWNLOAD_URL} className="btn-outline px-6 py-4">
                Portable Binary · {PORTABLE_SIZE}
              </a>
            </div>

            <div className="mt-6 flex flex-wrap gap-2 font-mono-tech text-[9.5px] tracking-[0.1em] text-[#847F76]">
              <button
                type="button"
                onClick={() => copyHash('setup', SETUP_SHA256)}
                title={`Copy Setup SHA-256: ${SETUP_SHA256}`}
                className="inline-flex items-center gap-1.5 border border-[#EAE6DC]/15 bg-[#171715] px-3 py-1.5 transition-colors hover:border-[#EAE6DC]/40 hover:text-[#EAE6DC]"
              >
                <span>
                  SETUP SHA-256 · {SETUP_SHA256.slice(0, 10)}…{SETUP_SHA256.slice(-6)}
                </span>
                {copied === 'setup' ? (
                  <Check className="h-3 w-3 text-[#34D374]" />
                ) : (
                  <Copy className="h-3 w-3 opacity-60" />
                )}
              </button>
              <button
                type="button"
                onClick={() => copyHash('portable', PORTABLE_SHA256)}
                title={`Copy Portable SHA-256: ${PORTABLE_SHA256}`}
                className="inline-flex items-center gap-1.5 border border-[#EAE6DC]/15 bg-[#171715] px-3 py-1.5 transition-colors hover:border-[#EAE6DC]/40 hover:text-[#EAE6DC]"
              >
                <span>
                  PORTABLE · {PORTABLE_SHA256.slice(0, 10)}…{PORTABLE_SHA256.slice(-6)}
                </span>
                {copied === 'portable' ? (
                  <Check className="h-3 w-3 text-[#34D374]" />
                ) : (
                  <Copy className="h-3 w-3 opacity-60" />
                )}
              </button>
            </div>
          </div>

          {/* Right: First-Time Setup & Supported Families */}
          <div className="flex flex-col justify-between gap-8 border-t border-[#EAE6DC]/12 pt-8 lg:border-l lg:border-t-0 lg:pl-12 lg:pt-0">
            <div>
              <div className="font-mono-tech text-[10px] uppercase tracking-[0.2em] text-[#EAE6DC]">
                What&apos;s New in v{VERSION}
              </div>
              <ul className="mt-3.5 space-y-2.5">
                {CHANGELOG_V017.map((item) => (
                  <li
                    key={item.tag}
                    className="flex items-start gap-2.5 font-mono-tech text-[10px] leading-[1.65] text-[#847F76]"
                  >
                    <span className="mt-0.5 shrink-0 border border-[#EAE6DC]/20 px-1.5 py-0.5 text-[8.5px] uppercase tracking-[0.14em] text-[#EAE6DC]/85">
                      {item.tag}
                    </span>
                    <span>{item.text}</span>
                  </li>
                ))}
              </ul>
            </div>

            <div className="border-t border-[#EAE6DC]/10 pt-5">
              <div className="font-mono-tech text-[10px] uppercase tracking-[0.2em] text-[#EAE6DC]">
                First-Time Setup
              </div>
              <ol className="mt-3.5 space-y-2.5">
                {FIRST_STEPS.map((s) => (
                  <li
                    key={s.n}
                    className="flex items-start gap-3 font-mono-tech text-[10.5px] leading-[1.7] text-[#847F76]"
                  >
                    <span className="text-[#EAE6DC]/75">{s.n}</span>
                    <span>{s.text}</span>
                  </li>
                ))}
              </ol>
            </div>

            <div className="border-t border-[#EAE6DC]/10 pt-5">
              <div className="font-mono-tech text-[9.5px] uppercase tracking-[0.2em] text-[#56524C]">
                Universal Lenovo Support
              </div>
              <div className="mt-2.5 flex flex-wrap gap-x-3 gap-y-1.5 font-mono-tech text-[10px] uppercase tracking-[0.16em] text-[#BFB9AD]">
                {SUPPORTED.map((s, i) => (
                  <span key={s} className="inline-flex items-center gap-3">
                    <span>{s}</span>
                    {i < SUPPORTED.length - 1 && <span className="text-[#56524C]">/</span>}
                  </span>
                ))}
              </div>
            </div>
          </div>
        </div>

        {/* Bottom Colophon */}
        <div className="mt-8 flex flex-wrap items-center justify-between gap-4 font-mono-tech text-[10px] uppercase tracking-[0.2em] text-[#847F76]">
          <div className="flex items-center gap-3">
            <span>Kestrel v{VERSION}</span>
            <span className="text-[#56524C]">·</span>
            <span>
              Made by{' '}
              <a
                href={AUTHOR_URL}
                target="_blank"
                rel="noopener noreferrer"
                className="text-[#EAE6DC] hover:underline"
              >
                Kunal
              </a>
            </span>
          </div>
          <div className="flex items-center gap-6">
            <a
              href={RELEASE_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-1 transition-colors hover:text-[#EAE6DC]"
            >
              Release Notes <ArrowUpRight className="h-3 w-3" />
            </a>
            <a
              href={REPO_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-1 transition-colors hover:text-[#EAE6DC]"
            >
              GitHub <ArrowUpRight className="h-3 w-3" />
            </a>
          </div>
        </div>
      </div>
    </footer>
  );
}
