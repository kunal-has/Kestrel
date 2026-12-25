import { useState } from 'react';
import { motion } from 'framer-motion';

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

  function bumpStep(idx: number) {
    setLevels((prev) =>
      prev.map((val, i) => {
        if (i !== idx) return val;
        const minFloor = i === 9 ? 10 : i === 8 ? 3 : 1;
        return val >= 10 ? minFloor : val + 1;
      })
    );
  }

  const width = 640;
  const height = 220;
  const padX = 36;
  const padY = 24;
  const pts = levels.map((lvl, i) => ({
    x: padX + (i / (levels.length - 1)) * (width - padX * 2),
    y: height - padY - ((lvl - 1) / 9) * (height - padY * 2),
    lvl,
    temp: TEMPS[i],
  }));

  const lineD = pts.map((p, i) => `${i === 0 ? 'M' : 'L'} ${p.x} ${p.y}`).join(' ');
  const areaD = `${lineD} L ${pts[pts.length - 1].x} ${height - padY} L ${pts[0].x} ${height - padY} Z`;

  return (
    <section className="relative border-t border-white/[0.06] bg-[#08090C] px-6 py-24 lg:px-12 lg:py-28">
      <div className="mx-auto grid max-w-[1380px] gap-12 lg:grid-cols-[1fr_1.45fr] lg:items-center">
        <div>
          <p className="font-mono-tech text-[10px] uppercase tracking-[0.28em] text-white/40">
            05 / Hardware-Safe Fan Curve
          </p>
          <h2 className="mt-3 font-display text-4xl font-medium text-white sm:text-5xl">
            Precision without the jet engine.
          </h2>
          <p className="mt-4 text-[13px] leading-relaxed text-white/50">
            Writes discrete firmware steps <code className="font-mono-tech text-white/80">1..=10</code> directly to <code className="font-mono-tech text-white/80">Fan_Set_Table</code> while rejecting disabled <code className="font-mono-tech text-white/80">127°C</code> sensor sentinel rows. Safety floor locks step 10 at ≥92°C CPU / ≥84°C GPU.
          </p>
          <div className="mt-7 flex flex-wrap gap-2">
            {(['Quiet', 'Balanced', 'Aggressive'] as const).map((name) => (
              <button
                key={name}
                type="button"
                onClick={() => selectPreset(name)}
                className={`rounded-full border px-4 py-1.5 text-[11px] transition-all ${
                  preset === name
                    ? 'border-white bg-white text-[#050507]'
                    : 'border-white/15 text-white/55 hover:border-white/45 hover:text-white'
                }`}
              >
                {name}
              </button>
            ))}
          </div>
        </div>

        <div className="border border-white/[0.08] bg-[#050507] p-6">
          <div className="mb-4 flex items-center justify-between font-mono-tech text-[10px] uppercase tracking-[0.18em] text-white/40">
            <span>FSS0..FSS9 Firmware Table</span>
            <span className="text-white/80">[{levels.join(', ')}]</span>
          </div>
          <svg viewBox={`0 0 ${width} ${height}`} className="h-auto w-full">
            {[0.25, 0.5, 0.75].map((f) => (
              <line
                key={f}
                x1={padX}
                x2={width - padX}
                y1={padY + f * (height - padY * 2)}
                y2={padY + f * (height - padY * 2)}
                stroke="rgba(255,255,255,0.06)"
                strokeDasharray="3 5"
              />
            ))}
            <motion.path
              animate={{ d: areaD }}
              transition={{ type: 'spring', stiffness: 250, damping: 28 }}
              fill="rgba(255,255,255,0.06)"
            />
            <motion.path
              animate={{ d: lineD }}
              transition={{ type: 'spring', stiffness: 250, damping: 28 }}
              fill="none"
              stroke="#FFFFFF"
              strokeWidth="1.75"
            />
            {pts.map((p, i) => (
              <g key={p.temp}>
                <motion.circle
                  cx={p.x}
                  animate={{ cy: p.y }}
                  r={4.5}
                  transition={{ type: 'spring', stiffness: 250, damping: 28 }}
                  fill={i === 9 ? '#F25757' : '#FFFFFF'}
                />
                <text
                  x={p.x}
                  y={height - 6}
                  textAnchor="middle"
                  fill="rgba(255,255,255,0.35)"
                  fontSize="10"
                  fontFamily="JetBrains Mono, monospace"
                >
                  {p.temp}°
                </text>
              </g>
            ))}
          </svg>
          <div className="mt-4 grid grid-cols-5 gap-1.5 sm:grid-cols-10">
            {levels.map((lvl, i) => (
              <button
                key={TEMPS[i]}
                type="button"
                onClick={() => bumpStep(i)}
                className="border border-white/10 py-1.5 font-mono-tech text-[11px] text-white/75 transition-colors hover:border-white/50 hover:text-white"
              >
                {lvl}
              </button>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}
