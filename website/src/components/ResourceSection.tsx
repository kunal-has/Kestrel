import { motion } from 'framer-motion';
import { RAM_COMPARISON, SETUP_STEPS } from '../data/kestrelData';

const GAUGES = [
  { value: '11', unit: 'MB', label: 'Tray Idle RAM', pct: 0.14 },
  { value: '19', unit: 'MB', label: 'Active Window', pct: 0.22 },
  { value: '0.7', unit: 'ms', label: '60 Hz HID Commit', pct: 0.92 },
  { value: '0.0', unit: '%', label: 'Idle RGB CPU', pct: 0.04 },
];

/** Clean, minimalist resource gauges + comparison bars + 3-step setup. */
export function ResourceSection() {
  const maxMb = 560;
  const r = 32;
  const c = 2 * Math.PI * r;

  return (
    <section
      id="metrics"
      className="relative border-t border-white/[0.06] bg-[#050507] px-6 py-24 lg:px-10 lg:py-32"
    >
      <div className="mx-auto max-w-[1220px]">
        <div className="mb-14 text-center">
          <p className="font-mono-tech text-[10px] uppercase tracking-[0.3em] text-white/40">
            Resource Footprint
          </p>
          <h2 className="mt-4 font-display text-3xl font-medium text-white sm:text-5xl">
            40× lighter than Lenovo Vantage.
          </h2>
          <p className="mx-auto mt-3 max-w-lg text-[13px] text-white/45">
            Pure native Rust + DX12 LowPower renderer. Keeps your RTX dGPU asleep in D3cold.
          </p>
        </div>

        {/* 4 Stark Monochrome Radial Gauges */}
        <div className="grid grid-cols-2 divide-x divide-y divide-white/[0.06] border-y border-white/[0.06] sm:grid-cols-4 sm:divide-y-0">
          {GAUGES.map((g, idx) => (
            <motion.div
              key={g.label}
              initial={{ opacity: 0, y: 16 }}
              whileInView={{ opacity: 1, y: 0 }}
              viewport={{ once: true, amount: 0.3 }}
              transition={{ duration: 0.55, delay: idx * 0.07 }}
              className="flex flex-col items-center py-10 text-center"
            >
              <svg viewBox="0 0 80 80" className="h-14 w-14" aria-hidden="true">
                <circle
                  cx="40"
                  cy="40"
                  r={r}
                  fill="none"
                  stroke="rgba(255,255,255,0.08)"
                  strokeWidth="1.75"
                />
                <motion.circle
                  cx="40"
                  cy="40"
                  r={r}
                  fill="none"
                  stroke="#FFFFFF"
                  strokeWidth="2"
                  strokeLinecap="round"
                  strokeDasharray={c}
                  initial={{ strokeDashoffset: c }}
                  whileInView={{ strokeDashoffset: c * (1 - g.pct) }}
                  viewport={{ once: true, amount: 0.3 }}
                  transition={{ duration: 1.05, delay: idx * 0.07, ease: [0.22, 1, 0.36, 1] }}
                  transform="rotate(-90 40 40)"
                />
              </svg>
              <div className="mt-5 flex items-baseline gap-1">
                <span className="font-display text-3xl font-medium text-white sm:text-4xl">
                  {g.value}
                </span>
                <span className="font-mono-tech text-[11px] text-white/40">{g.unit}</span>
              </div>
              <span className="mt-1.5 font-mono-tech text-[10px] uppercase tracking-[0.18em] text-white/40">
                {g.label}
              </span>
            </motion.div>
          ))}
        </div>

        {/* Minimal RAM Comparison Bars */}
        <div className="mx-auto mt-16 max-w-3xl space-y-6">
          {RAM_COMPARISON.map((row, idx) => (
            <div key={row.name}>
              <div className="mb-2 flex items-baseline justify-between gap-2 text-xs">
                <span className={row.highlight ? 'font-medium text-white' : 'text-white/45'}>
                  {row.name}
                </span>
                <span className={`font-mono-tech ${row.highlight ? 'text-white' : 'text-white/40'}`}>
                  {row.label}
                </span>
              </div>
              <div className="h-[2px] w-full bg-white/[0.08]">
                <motion.div
                  initial={{ scaleX: 0 }}
                  whileInView={{ scaleX: 1 }}
                  viewport={{ once: true, amount: 0.4 }}
                  transition={{ duration: 0.85, delay: idx * 0.07, ease: [0.22, 1, 0.36, 1] }}
                  style={{ width: `${Math.max(3, (row.mb / maxMb) * 100)}%` }}
                  className={`h-full origin-left ${row.highlight ? 'bg-white' : 'bg-white/25'}`}
                />
              </div>
            </div>
          ))}
        </div>

        {/* Compact 3-Step First-Time Setup */}
        <div className="mt-24 grid gap-10 border-t border-white/[0.06] pt-14 md:grid-cols-3">
          {SETUP_STEPS.map((s) => (
            <div key={s.step}>
              <span className="font-mono-tech text-[10px] tracking-[0.22em] text-white/35">
                {s.step}
              </span>
              <h3 className="mt-2.5 font-display text-base font-medium leading-snug text-white">
                {s.title}
              </h3>
              <p className="mt-2.5 text-[12.5px] leading-relaxed text-white/45">{s.body}</p>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
