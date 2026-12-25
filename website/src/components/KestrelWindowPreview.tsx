import { useState } from 'react';
import { Activity, Cpu, Fan, Flame, HardDrive, Keyboard, Shield, Thermometer, Zap } from 'lucide-react';

interface KestrelWindowPreviewProps {
  tabId: string;
  image: string;
  alt: string;
  accent: string;
}

const RAIL_ICONS = [
  { id: 'overview', Icon: Activity },
  { id: 'thermal', Icon: Thermometer },
  { id: 'lighting', Icon: Keyboard },
  { id: 'power', Icon: Zap },
  { id: 'hardware', Icon: HardDrive },
  { id: 'diagnostics', Icon: Shield },
];

export function KestrelWindowPreview({ tabId, image, alt, accent }: KestrelWindowPreviewProps) {
  const [imgFailed, setImgFailed] = useState(false);

  if (!imgFailed) {
    return (
      <div className="relative aspect-[16/10] w-full overflow-hidden rounded-[14px] bg-[#0D0F13]">
        <img
          src={image}
          alt={alt}
          loading={tabId === 'overview' ? 'eager' : 'lazy'}
          onError={() => setImgFailed(true)}
          className="h-full w-full object-cover object-top"
        />
      </div>
    );
  }

  // Fallback: high-fidelity Sculpted Matte Bento live UI replica matching theme.rs
  return (
    <div
      className="relative aspect-[16/10] w-full overflow-hidden rounded-[14px] border border-[#232834] bg-[#0D0F13] p-2.5 sm:p-3.5 text-left select-none"
      role="img"
      aria-label={alt}
    >
      <div className="grid h-full grid-cols-[44px_1fr] gap-2.5 sm:grid-cols-[54px_1fr_190px] sm:gap-3 lg:grid-cols-[54px_1fr_220px]">
        {/* Left Floating Icon Rail */}
        <div className="flex flex-col items-center gap-2.5">
          <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-full border border-[#232834] bg-[#171A22] sm:h-10 sm:w-10">
            <svg width="14" height="14" viewBox="0 0 24 24" className="text-[#E2E5EC]">
              <path
                fill="currentColor"
                d="M12 2L14.4 9.6L22 12L14.4 14.4L12 22L9.6 14.4L2 12L9.6 9.6L12 2Z"
              />
            </svg>
          </div>
          <div className="flex w-full flex-1 flex-col items-center justify-between rounded-[22px] border border-[#232834] bg-[#171A22] py-3">
            <div className="flex flex-col items-center gap-2">
              {RAIL_ICONS.map(({ id, Icon }) => {
                const active = id === tabId;
                return (
                  <div
                    key={id}
                    className={`relative flex h-7 w-7 items-center justify-center rounded-full sm:h-8 sm:w-8 ${
                      active ? 'bg-[#E2E5EC]/15 text-[#EEF0F6]' : 'text-[#646C7E]'
                    }`}
                  >
                    <Icon className="h-3.5 w-3.5" />
                    {active && (
                      <span
                        className="absolute -right-[14px] h-3.5 w-3.5 rounded-full border-[2.5px] border-[#0D0F13] bg-[#E2E5EC] sm:-right-[16px]"
                        style={{ boxShadow: `0 0 0 1px ${accent}55` }}
                      />
                    )}
                  </div>
                );
              })}
            </div>
            <div className="flex h-8 w-8 items-center justify-center rounded-full bg-[#E2E5EC] text-[9px] font-mono-tech font-semibold text-[#101218]">
              94%
            </div>
          </div>
        </div>

        {/* Center Sculpted Bento Stage */}
        <div className="flex flex-col gap-2.5 overflow-hidden">
          <div className="flex items-center justify-between rounded-[14px] border border-[#232834] bg-[#191D26] px-3 py-2">
            <div className="flex items-center gap-2">
              <span className="rounded-full bg-[#E2E5EC] px-2.5 py-0.5 text-[10px] font-semibold text-[#101218]">
                {tabId.toUpperCase()}
              </span>
              <span className="hidden text-[11px] text-[#9CA4B5] sm:inline">
                Kestrel v0.1.1 · Lenovo LOQ 15
              </span>
            </div>
            <span className="flex items-center gap-1.5 rounded-full border border-[#2E3444] bg-[#12151C] px-2 py-0.5 text-[10px] font-mono-tech text-[#34D374]">
              <span className="h-1.5 w-1.5 rounded-full bg-[#34D374]" />
              11.3 MB
            </span>
          </div>

          {tabId === 'overview' && (
            <div className="grid flex-1 grid-cols-2 gap-2.5">
              <div className="flex flex-col justify-between rounded-[16px] border border-[#232834] bg-[#191D26] p-3">
                <div className="flex items-center justify-between text-[10px] text-[#9CA4B5]">
                  <span>CPU PACKAGE</span>
                  <Cpu className="h-3.5 w-3.5 text-[#5294FF]" />
                </div>
                <div className="font-mono-tech text-2xl font-semibold text-[#F2F4F8] sm:text-3xl">47°C</div>
                <div className="h-1.5 w-full overflow-hidden rounded-full bg-[#12151C]">
                  <div className="h-full w-[42%] rounded-full bg-[#5294FF]" />
                </div>
              </div>
              <div className="flex flex-col justify-between rounded-[16px] border border-[#232834] bg-[#191D26] p-3">
                <div className="flex items-center justify-between text-[10px] text-[#9CA4B5]">
                  <span>NVIDIA dGPU</span>
                  <Flame className="h-3.5 w-3.5 text-[#34D374]" />
                </div>
                <div className="font-mono-tech text-xl font-semibold text-[#34D374] sm:text-2xl">D3cold</div>
                <div className="text-[10px] font-mono-tech text-[#646C7E]">0W · Asleep</div>
              </div>
              <div className="col-span-2 flex flex-col justify-between rounded-[16px] border border-[#232834] bg-[#191D26] p-3">
                <div className="flex items-center justify-between text-[10px] text-[#9CA4B5]">
                  <span className="flex items-center gap-1.5">
                    <Fan className="h-3.5 w-3.5" />
                    DUAL COOLING FANS · BALANCED
                  </span>
                  <span className="font-mono-tech text-[#F2F4F8]">2,600 / 2,400 RPM</span>
                </div>
                <div className="mt-2 grid grid-cols-12 items-end gap-1.5 h-12">
                  {[24, 30, 38, 42, 36, 48, 44, 52, 46, 40, 38, 42].map((h, i) => (
                    <div
                      key={i}
                      className="rounded-t bg-[#E2E5EC]/75"
                      style={{ height: `${h}%`, opacity: 0.4 + i * 0.05 }}
                    />
                  ))}
                </div>
              </div>
            </div>
          )}

          {tabId === 'thermal' && (
            <div className="flex flex-1 flex-col gap-2.5">
              <div className="flex-1 rounded-[16px] border border-[#232834] bg-[#191D26] p-3">
                <div className="flex items-center justify-between text-[10px] text-[#9CA4B5]">
                  <span>10-POINT FIRMWARE FAN TABLE (FSS0..FSS9)</span>
                  <span className="font-mono-tech text-[#F5A828]">Steps 1..=10</span>
                </div>
                <svg viewBox="0 0 320 110" className="mt-2 h-[78%] w-full">
                  <path
                    d="M10 92 L44 88 L78 82 L112 72 L146 60 L180 48 L214 38 L248 26 L282 18 L310 12 L310 100 L10 100 Z"
                    fill="rgba(245,168,40,0.16)"
                  />
                  <polyline
                    points="10,92 44,88 78,82 112,72 146,60 180,48 214,38 248,26 282,18 310,12"
                    fill="none"
                    stroke="#F5A828"
                    strokeWidth="2.5"
                    strokeLinejoin="round"
                  />
                  {[92, 88, 82, 72, 60, 48, 38, 26, 18, 12].map((y, i) => (
                    <circle key={i} cx={10 + i * 33.3} cy={y} r="3.5" fill="#E2E5EC" />
                  ))}
                </svg>
              </div>
              <div className="grid grid-cols-3 gap-2">
                {['Quiet', 'Balanced', 'Aggressive'].map((preset, i) => (
                  <div
                    key={preset}
                    className={`rounded-full border px-2 py-1.5 text-center text-[10px] font-medium ${
                      i === 1
                        ? 'border-[#E2E5EC] bg-[#E2E5EC] text-[#101218]'
                        : 'border-[#2E3444] bg-[#191D26] text-[#9CA4B5]'
                    }`}
                  >
                    {preset}
                  </div>
                ))}
              </div>
            </div>
          )}

          {tabId === 'lighting' && (
            <div className="flex flex-1 flex-col gap-2.5">
              <div className="flex-1 rounded-[16px] border border-[#232834] bg-[#191D26] p-3">
                <div className="mb-2 flex items-center justify-between text-[10px] text-[#9CA4B5]">
                  <span>4-ZONE HID RGB · 0x048D</span>
                  <span className="font-mono-tech text-[#38D9F0]">60 Hz · 1.3 ms</span>
                </div>
                <div className="grid grid-cols-12 gap-1">
                  {Array.from({ length: 48 }).map((_, i) => {
                    const zoneColors = ['#F25757', '#F5A828', '#38D9F0', '#9B5DE5'];
                    const z = Math.floor((i % 12) / 3);
                    return (
                      <div
                        key={i}
                        className="h-3.5 rounded-[3px] border border-white/10 sm:h-4"
                        style={{ backgroundColor: `${zoneColors[z]}66` }}
                      />
                    );
                  })}
                </div>
              </div>
              <div className="grid grid-cols-4 gap-1.5">
                {['Wave', 'Screen Sync', 'Music FFT', 'Reactive'].map((m, i) => (
                  <div
                    key={m}
                    className={`rounded-full border px-1.5 py-1 text-center text-[9px] font-medium sm:text-[10px] ${
                      i === 2
                        ? 'border-[#E2E5EC] bg-[#E2E5EC] text-[#101218]'
                        : 'border-[#2E3444] bg-[#191D26] text-[#9CA4B5]'
                    }`}
                  >
                    {m}
                  </div>
                ))}
              </div>
            </div>
          )}

          {tabId === 'power' && (
            <div className="grid flex-1 grid-cols-2 gap-2.5">
              <div className="rounded-[16px] border border-[#232834] bg-[#191D26] p-3">
                <div className="text-[10px] text-[#9CA4B5]">BATTERY HEALTH</div>
                <div className="mt-1 font-mono-tech text-2xl font-semibold text-[#34D374]">96.4%</div>
                <div className="mt-2 text-[10px] font-mono-tech text-[#646C7E]">42 Cycles · 57.8 / 60 Wh</div>
              </div>
              <div className="rounded-[16px] border border-[#232834] bg-[#191D26] p-3">
                <div className="text-[10px] text-[#9CA4B5]">CONSERVATION</div>
                <div className="mt-1 font-mono-tech text-xl font-semibold text-[#F2F4F8]">Enabled</div>
                <div className="mt-2 text-[10px] font-mono-tech text-[#646C7E]">Cap at 80% on AC</div>
              </div>
              <div className="col-span-2 rounded-[16px] border border-[#232834] bg-[#191D26] p-3">
                <div className="flex items-center justify-between text-[10px] text-[#9CA4B5]">
                  <span>AC / BATTERY AUTOMATION</span>
                  <span className="font-mono-tech text-[#34D374]">GUID_ACDC_POWER_SOURCE</span>
                </div>
                <div className="mt-2 grid grid-cols-2 gap-2 text-[10px]">
                  <div className="rounded-lg border border-[#2E3444] bg-[#12151C] px-2.5 py-1.5 text-[#F2F4F8]">
                    Plugged: Perf · 144 Hz
                  </div>
                  <div className="rounded-lg border border-[#2E3444] bg-[#12151C] px-2.5 py-1.5 text-[#9CA4B5]">
                    Battery: Quiet · 60 Hz
                  </div>
                </div>
              </div>
            </div>
          )}

          {tabId === 'hardware' && (
            <div className="flex flex-1 flex-col gap-2.5">
              <div className="rounded-[16px] border border-[#232834] bg-[#191D26] p-3">
                <div className="text-[10px] text-[#9CA4B5]">DISPLAY &amp; REFRESH RATE</div>
                <div className="mt-2 grid grid-cols-3 gap-1.5">
                  {['60 Hz', '144 Hz', 'Hybrid MUX'].map((opt, i) => (
                    <div
                      key={opt}
                      className={`rounded-full border px-2 py-1 text-center text-[10px] font-medium ${
                        i === 1
                          ? 'border-[#E2E5EC] bg-[#E2E5EC] text-[#101218]'
                          : 'border-[#2E3444] bg-[#12151C] text-[#9CA4B5]'
                      }`}
                    >
                      {opt}
                    </div>
                  ))}
                </div>
              </div>
              <div className="flex flex-1 flex-col justify-between rounded-[16px] border border-[#232834] bg-[#191D26] p-3">
                <div className="flex items-center justify-between">
                  <span className="rounded-full bg-[#E2E5EC] px-2.5 py-0.5 text-[10px] font-semibold text-[#101218]">
                    Software Update
                  </span>
                  <span className="font-mono-tech text-[10px] text-[#34D374]">v0.1.1 · Current</span>
                </div>
                <div className="flex items-center justify-between text-[10px] text-[#9CA4B5]">
                  <span>Made by Kunal</span>
                  <span className="font-mono-tech text-[#5294FF]">github.com/kunal-has ↗</span>
                </div>
              </div>
            </div>
          )}

          {tabId === 'diagnostics' && (
            <div className="flex flex-1 flex-col gap-2">
              <div className="rounded-[16px] border border-[#232834] bg-[#191D26] p-3">
                <div className="text-[10px] text-[#9CA4B5]">CONFLICT GUARD</div>
                <div className="mt-2 space-y-1.5 text-[10px]">
                  {[
                    ['Windows Dynamic Lighting', 'Disabled'],
                    ['LenovoVantageService', 'Paused'],
                    ['LENOVO_FAN_METHOD', 'Active'],
                  ].map(([name, status]) => (
                    <div
                      key={name}
                      className="flex items-center justify-between rounded-lg border border-[#232834] bg-[#12151C] px-2.5 py-1.5"
                    >
                      <span className="text-[#F2F4F8]">{name}</span>
                      <span className="font-mono-tech text-[#34D374]">{status}</span>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          )}
        </div>

        {/* Right Persistent Stacked Bento Column */}
        <div className="hidden flex-col gap-2.5 sm:flex">
          <div className="flex items-center justify-between rounded-full border border-[#232834] bg-[#1F242F] px-3 py-1.5 text-[10px] font-mono-tech text-[#F2F4F8]">
            <span className="flex items-center gap-1.5">
              <span className="h-1.5 w-1.5 rounded-full bg-[#34D374]" />
              47°C · 2,600 RPM
            </span>
          </div>
          <div className="relative flex-1 rounded-[16px] border border-[#232834] bg-[#191D26] p-2.5">
            <div className="space-y-1.5">
              {['Quiet', 'Balanced', 'Performance', 'Custom'].map((mode, i) => (
                <div
                  key={mode}
                  className={`flex items-center justify-between rounded-xl px-2.5 py-2 text-[10px] font-medium ${
                    i === 1
                      ? 'bg-[#E2E5EC] text-[#101218]'
                      : 'border border-[#2E3444] bg-[#232833] text-[#9CA4B5]'
                  }`}
                >
                  <span>{mode}</span>
                  <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: i === 1 ? '#101218' : '#475066' }} />
                </div>
              ))}
            </div>
          </div>
        </div>
      </div>

      <div className="pointer-events-none absolute bottom-2 right-3 rounded-full border border-[#2E3444] bg-[#12151C]/90 px-2.5 py-0.5 font-mono-tech text-[9px] text-[#646C7E]">
        Live preview · drop {tabId}.png to show capture
      </div>
    </div>
  );
}
