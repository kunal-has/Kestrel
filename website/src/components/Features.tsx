import { ArrowUpRight } from 'lucide-react';
import { RAM_COMPARISON, REPO_URL } from '../data/content';

export function Features() {
  const maxMb = 560;

  return (
    <section
      id="capabilities"
      className="relative border-b border-[#EAE6DC]/12 bg-[#121211] py-16 sm:py-24"
    >
      <div className="mx-auto max-w-[1440px] px-4 sm:px-8 lg:px-12">
        <div className="mb-10 flex items-end justify-between border-b border-[#EAE6DC]/12 pb-6">
          <div>
            <span className="font-mono-tech text-[9.5px] uppercase tracking-[0.22em] text-[#847F76]">
              BENCHMARKED · STANDALONE · ZERO TELEMETRY
            </span>
            <h2 className="mt-2 font-display text-4xl uppercase leading-none text-[#EAE6DC] sm:text-5xl">
              Features
            </h2>
          </div>

          <a
            href={REPO_URL}
            target="_blank"
            rel="noopener noreferrer"
            aria-label="Inspect source on GitHub"
            className="flex h-10 w-10 items-center justify-center border border-[#EAE6DC]/20 font-mono-tech text-[#EAE6DC] transition-colors hover:border-[#EAE6DC] hover:bg-[#EAE6DC]/10"
          >
            <ArrowUpRight className="h-4 w-4 stroke-[1.5]" />
          </a>
        </div>

        <div className="grid grid-cols-1 gap-6 sm:grid-cols-2 lg:grid-cols-4">
          {/* Card 1: RAM Footprint */}
          <article className="group flex flex-col">
            <div className="surface-card overflow-hidden">
              <div className="flex items-center justify-between border-b border-[#EAE6DC]/10 px-4 py-2.5 font-mono-tech text-[9.5px] uppercase tracking-[0.18em] text-[#847F76]">
                <span>01 · FOOTPRINT</span>
                <span className="text-[#EAE6DC]">40× LIGHTER</span>
              </div>
              <div className="flex aspect-[1575/985] w-full flex-col justify-center space-y-2.5 bg-[#0A0A09] p-4">
                {RAM_COMPARISON.map((row) => {
                  const shortName = row.name
                    .replace('Tray Idle', 'Idle')
                    .replace('Window Open', 'Active')
                    .replace('Typical ', '')
                    .replace(' / Web Suites', '');
                  return (
                    <div key={row.name}>
                      <div className="mb-1 flex justify-between font-mono-tech text-[9px] uppercase tracking-[0.06em]">
                        <span className={row.highlight ? 'text-[#EAE6DC]' : 'text-[#847F76]'}>
                          {shortName}
                        </span>
                        <span className={row.highlight ? 'text-[#EAE6DC]' : 'text-[#56524C]'}>
                          {row.label}
                        </span>
                      </div>
                      <div className="h-1.5 w-full bg-[#EAE6DC]/10">
                        <div
                          style={{ width: `${Math.max(4, (row.mb / maxMb) * 100)}%` }}
                          className={`h-full ${row.highlight ? 'bg-[#E5DFD3]' : 'bg-[#EAE6DC]/28'}`}
                        />
                      </div>
                    </div>
                  );
                })}
              </div>
            </div>
            <h3 className="mt-4 font-mono-tech text-[11px] font-medium uppercase tracking-[0.16em] text-[#EAE6DC]">
              10–15 MB Idle RAM
            </h3>
            <p className="mt-2 font-mono-tech text-[10.5px] leading-[1.7] text-[#847F76]">
              Single Rust binary with no browser engine. Keeps your dGPU asleep in the tray.
            </p>
          </article>

          {/* Card 2: Keyboard Lighting */}
          <article className="group flex flex-col">
            <div className="surface-card overflow-hidden">
              <div className="flex items-center justify-between border-b border-[#EAE6DC]/10 px-4 py-2.5 font-mono-tech text-[9.5px] uppercase tracking-[0.18em] text-[#847F76]">
                <span>02 · LIGHTING</span>
                <span className="text-[#EAE6DC]">60 HZ HID</span>
              </div>
              <div className="overflow-hidden bg-[#0A0A09]">
                <img
                  src="./screenshots/lighting.png"
                  alt="Kestrel Lighting"
                  width={1575}
                  height={985}
                  className="block h-auto w-full transition-transform duration-500 group-hover:scale-[1.03]"
                />
              </div>
            </div>
            <h3 className="mt-4 font-mono-tech text-[11px] font-medium uppercase tracking-[0.16em] text-[#EAE6DC]">
              RGB &amp; White Music Pulse
            </h3>
            <p className="mt-2 font-mono-tech text-[10.5px] leading-[1.7] text-[#847F76]">
              Supports Per-Key, 4-Zone RGB, and White keyboards with Music FFT and Screen Sync.
            </p>
          </article>

          {/* Card 3: Power & Battery */}
          <article className="group flex flex-col">
            <div className="surface-card overflow-hidden">
              <div className="flex items-center justify-between border-b border-[#EAE6DC]/10 px-4 py-2.5 font-mono-tech text-[9.5px] uppercase tracking-[0.18em] text-[#847F76]">
                <span>03 · POWER</span>
                <span className="text-[#EAE6DC]">AC / DC RULES</span>
              </div>
              <div className="overflow-hidden bg-[#0A0A09]">
                <img
                  src="./screenshots/power.png"
                  alt="Kestrel Power and Battery"
                  width={1575}
                  height={985}
                  className="block h-auto w-full transition-transform duration-500 group-hover:scale-[1.03]"
                />
              </div>
            </div>
            <h3 className="mt-4 font-mono-tech text-[11px] font-medium uppercase tracking-[0.16em] text-[#EAE6DC]">
              Battery &amp; AC Automation
            </h3>
            <p className="mt-2 font-mono-tech text-[10.5px] leading-[1.7] text-[#847F76]">
              Charge limits, ThinkPad thresholds, and instant profile + Hz switching on unplug.
            </p>
          </article>

          {/* Card 4: Diagnostics & Conflict Guard */}
          <article className="group flex flex-col">
            <div className="surface-card overflow-hidden">
              <div className="flex items-center justify-between border-b border-[#EAE6DC]/10 px-4 py-2.5 font-mono-tech text-[9.5px] uppercase tracking-[0.18em] text-[#847F76]">
                <span>04 · DIAGNOSTICS</span>
                <span className="text-[#EAE6DC]">CONFLICT GUARD</span>
              </div>
              <div className="overflow-hidden bg-[#0A0A09]">
                <img
                  src="./screenshots/diagnostics.png"
                  alt="Kestrel Diagnostics"
                  width={1575}
                  height={985}
                  className="block h-auto w-full transition-transform duration-500 group-hover:scale-[1.03]"
                />
              </div>
            </div>
            <h3 className="mt-4 font-mono-tech text-[11px] font-medium uppercase tracking-[0.16em] text-[#EAE6DC]">
              Conflict Guard &amp; Self-Update
            </h3>
            <p className="mt-2 font-mono-tech text-[10.5px] leading-[1.7] text-[#847F76]">
              1-click pause for Vantage services &amp; Dynamic Lighting, plus verified in-app updates.
            </p>
          </article>
        </div>
      </div>
    </section>
  );
}
