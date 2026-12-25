import { useState } from 'react';
import { motion } from 'framer-motion';
import { ShieldCheck } from 'lucide-react';
import { SpotlightCard } from './SpotlightCard';

const TEMPS = [35, 42, 48, 55, 62, 69, 76, 82, 88, 92];
const PRESETS: Record<string, number[]> = {
  Quiet: [1, 1, 2, 2, 3, 4, 5, 7, 9, 10],
  Balanced: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
  Aggressive: [2, 3, 4, 5, 7, 8, 9, 10, 10, 10],
};

export function FanCurveDemo() {
  const [preset, setPreset] = useState<'Quiet' | 'Balanced' | 'Aggressive'>('Balanced');
  const [levels, setLevels] = useState<number[]>(PRESETS.Balanced);

  function selectPreset(name: 'Quiet' | 'Balanced' | 'Aggressive') {
    setPreset(name);
    setLevels(PRESETS[name]);
  }

  function bumpStep(idx: number, delta: number) {
    setLevels((prev) =>
      prev.map((val, i) => {
        if (i !== idx) return val;
        // Mirror Lenovo minimum safety floor: step 9 >= 3, step 10 >= 5, ≥92°C locked to 10
        const minFloor = i === 9 ? 10 : i === 8 ? 3 : 1;
        return Math.min(10, Math.max(minFloor, val + delta));
      })
    );
  }

  const width = 620;
  const height = 220;
  const padX = 34;
  const padY = 22;
  const pts = levels.map((lvl, i) => {
    const x = padX + (i / (levels.length - 1)) * (width - padX * 2);
    const y = height - padY - ((lvl - 1) / 9) * (height - padY * 2);
    return { x, y, lvl, temp: TEMPS[i] };
  });

  const lineD = pts.map((p, i) => `${i === 0 ? 'M' : 'L'} ${p.x} ${p.y}`).join(' ');
  const areaD = `${lineD} L ${pts[pts.length - 1].x} ${height - padY} L ${pts[0].x} ${height - padY} Z`;

  return (
    <section className="relative border-b border-[#1E232E]">
      <div className="mx-auto max-w-[1380px] border-x border-[#1E232E] px-4 py-20 sm:px-8 sm:py-24">
        <div className="grid gap-8 lg:grid-cols-[1fr_1.4fr] lg:items-center">
          <div>
            <p className="font-mono-tech text-xs uppercase tracking-[0.2em] text-[#F5A828]">
              {'[/>]'} 05 / Hardware-Safe Fan Control
            </p>
            <h2 className="mt-3 font-display text-3xl font-bold text-[#F2F4F8] sm:text-4xl">
              Discrete 10-step curves that respect firmware.
            </h2>
            <p className="mt-4 text-sm leading-relaxed text-[#9CA4B5]">
              Instead of blindly spamming raw RPM values that trigger WMI <code className="font-mono-tech text-[#E2E5EC]">0x80041001</code> errors, Kestrel writes discrete firmware steps <code className="font-mono-tech text-[#E2E5EC]">1..=10</code> and filters disabled <code className="font-mono-tech text-[#E2E5EC]">127°C</code> sensor sentinel rows.
            </p>

            <div className="mt-6 flex flex-wrap gap-2">
              {(['Quiet', 'Balanced', 'Aggressive'] as const).map((name) => (
                <button
                  key={name}
                  type="button"
                  onClick={() => selectPreset(name)}
                  className={`rounded-full border px-4 py-2 text-xs font-medium transition-colors ${
                    preset === name
                      ? 'border-[#E2E5EC] bg-[#E2E5EC] text-[#101218]'
                      : 'border-[#2E3444] bg-[#191D26] text-[#9CA4B5] hover:text-[#F2F4F8]'
                  }`}
                >
                  {name}
                </button>
              ))}
            </div>

            <div className="mt-6 flex items-start gap-3 rounded-2xl border border-[#34D374]/25 bg-[#34D374]/5 p-4 text-xs leading-relaxed text-[#9CA4B5]">
              <ShieldCheck className="mt-0.5 h-4 w-4 shrink-0 text-[#34D374]" />
              <span>
                <strong className="font-medium text-[#F2F4F8]">Locked safety floor:</strong> 92°C CPU / 84°C GPU forces step 10 in Custom mode, and BIOS fan control is restored automatically on exit, sleep, or Ctrl+C.
              </span>
            </div>
          </div>

          <SpotlightCard className="p-5 sm:p-6">
            <div className="mb-3 flex flex-wrap items-center justify-between gap-2 text-xs">
              <span className="font-mono-tech text-[#9CA4B5]">
                LENOVO_FAN_METHOD::Fan_Set_Table
              </span>
              <span className="font-mono-tech text-[#F5A828]">
                Applied [{levels.join(', ')}]
              </span>
            </div>

            <svg viewBox={`0 0 ${width} ${height}`} className="h-auto w-full rounded-xl border border-[#232834] bg-[#0D0F13]">
              {[0.25, 0.5, 0.75].map((f) => (
                <line
                  key={f}
                  x1={padX}
                  x2={width - padX}
                  y1={padY + f * (height - padY * 2)}
                  y2={padY + f * (height - padY * 2)}
                  stroke="#232834"
                  strokeDasharray="4 4"
                />
              ))}
              <motion.path
                d={areaD}
                animate={{ d: areaD }}
                transition={{ type: 'spring', stiffness: 260, damping: 26 }}
                fill="rgba(245, 168, 40, 0.14)"
              />
              <motion.path
                d={lineD}
                animate={{ d: lineD }}
                transition={{ type: 'spring', stiffness: 260, damping: 26 }}
                fill="none"
                stroke="#F5A828"
                strokeWidth="2.5"
                strokeLinejoin="round"
              />
              {pts.map((p, i) => (
                <g key={p.temp}>
                  <motion.circle
                    cx={p.x}
                    cy={p.y}
                    r={6}
                    animate={{ cy: p.y }}
                    transition={{ type: 'spring', stiffness: 260, damping: 26 }}
                    fill={i === 9 ? '#F25757' : '#E2E5EC'}
                    stroke="#0D0F13"
                    strokeWidth={2}
                  />
                  <text
                    x={p.x}
                    y={height - 5}
                    textAnchor="middle"
                    fill="#646C7E"
                    fontSize="10"
                    fontFamily="JetBrains Mono, monospace"
                  >
                    {p.temp}°
                  </text>
                </g>
              ))}
            </svg>

            <div className="mt-4 grid grid-cols-5 gap-2 sm:grid-cols-10">
              {levels.map((lvl, i) => (
                <button
                  key={TEMPS[i]}
                  type="button"
                  onClick={() => bumpStep(i, lvl >= 10 ? -4 : 1)}
                  title={`Adjust ${TEMPS[i]}°C fan step`}
                  className="rounded-lg border border-[#232834] bg-[#12151C] py-1.5 font-mono-tech text-[11px] text-[#F2F4F8] transition-colors hover:border-[#475066] hover:bg-[#1F242F]"
                >
                  {lvl}
                </button>
              ))}
            </div>
            <p className="mt-2 text-center font-mono-tech text-[10px] text-[#646C7E]">
              Click any step above to nudge its firmware level (step 10 locks at 92°C safety floor)
            </p>
          </SpotlightCard>
        </div>
      </div>
    </section>
  );
}
