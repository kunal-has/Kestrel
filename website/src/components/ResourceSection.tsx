import { motion } from 'framer-motion';
import { RAM_COMPARISON, RESOURCE_ROWS, WHY_SO_LEAN } from '../data/kestrelData';

const GAUGES = [
  { value: '11', unit: 'MB', label: 'Tray Idle RAM', pct: 0.14 },
  { value: '19', unit: 'MB', label: 'Active Window', pct: 0.22 },
  { value: '0.7', unit: 'ms', label: '60 Hz HID Commit', pct: 0.92 },
  { value: '0.0', unit: '%', label: 'Static RGB CPU', pct: 0.04 },
];

/** Stark monochromatic radial arc gauges + RAM comparison (InSpace inspired). */
export function ResourceSection() {
  const maxMb = 560;
  const r = 34;
  const c = 2 * Math.PI * r;

  return (
    <section id="metrics" className="relative border-t border-white/[0.06] bg-[#050507] px-6 py-24 lg:px-12 lg:py-32">
      <div className="mx-auto max-w-[1380px]">
        <div className="grid gap-8 border-b border-white/[0.08] pb-12 lg:grid-cols-[1.2fr_1fr] lg:items-end">
          <div>
            <p className="font-mono-tech text-[10px] uppercase tracking-[0.28em] text-white/40">
              02 / Measured Footprint
            </p>
            <h2 className="mt-3 font-display text-4xl font-medium leading-[1.06] text-white sm:text-6xl">
              Forty times lighter
              <br />
              <span className="text-white/40">than Lenovo Vantage.</span>
            </h2>
          </div>
          <p className="max-w-md text-[14px] leading-relaxed text-white/55">
            Measured live on a Lenovo LOQ 83DV (16-thread CPU, RTX dGPU, Windows 11 x64). Built so battery goes to your work — never to a background hardware utility.
          </p>
        </div>

        {/* 4 Stark Aerospace Radial Arc Gauges */}
        <div className="grid grid-cols-2 divide-x divide-y divide-white/[0.07] border-b border-white/[0.08] sm:grid-cols-4 sm:divide-y-0">
          {GAUGES.map((g, idx) => (
            <motion.div
              key={g.label}
              initial={{ opacity: 0, y: 18 }}
              whileInView={{ opacity: 1, y: 0 }}
              viewport={{ once: true, amount: 0.3 }}
              transition={{ duration: 0.55, delay: idx * 0.08 }}
              className="flex flex-col items-start px-5 py-10 sm:px-8"
            >
              <svg viewBox="0 0 84 84" className="h-16 w-16" aria-hidden="true">
                <circle
                  cx="42"
                  cy="42"
                  r={r}
                  fill="none"
                  stroke="rgba(255,255,255,0.08)"
                  strokeWidth="2"
                />
                <motion.circle
                  cx="42"
                  cy="42"
                  r={r}
                  fill="none"
                  stroke="#FFFFFF"
                  strokeWidth="2.5"
                  strokeLinecap="round"
                  strokeDasharray={c}
                  initial={{ strokeDashoffset: c }}
                  whileInView={{ strokeDashoffset: c * (1 - g.pct) }}
                  viewport={{ once: true, amount: 0.3 }}
                  transition={{ duration: 1.1, delay: idx * 0.08, ease: [0.22, 1, 0.36, 1] }}
                  transform="rotate(-90 42 42)"
                />
              </svg>
              <div className="mt-6 flex items-baseline gap-1.5">
                <span className="font-display text-4xl font-medium tracking-tight text-white sm:text-5xl">
                  {g.value}
                </span>
                <span className="font-mono-tech text-xs text-white/45">{g.unit}</span>
              </div>
              <span className="mt-2 font-mono-tech text-[10px] uppercase tracking-[0.2em] text-white/45">
                {g.label}
              </span>
            </motion.div>
          ))}
        </div>

        {/* Clean Monochrome Comparison Bars */}
        <div className="mt-16 grid gap-12 lg:grid-cols-[1.2fr_1fr]">
          <div className="space-y-7">
            <h3 className="font-mono-tech text-[11px] uppercase tracking-[0.24em] text-white/45">
              Working-Set Memory Comparison (MB)
            </h3>
            {RAM_COMPARISON.map((row, idx) => (
              <div key={row.name}>
                <div className="mb-2 flex items-baseline justify-between gap-2">
                  <div>
                    <span className={`text-sm ${row.highlight ? 'font-medium text-white' : 'text-white/50'}`}>
                      {row.name}
                    </span>
                    <span className="ml-3 hidden text-xs text-white/30 sm:inline">{row.note}</span>
                  </div>
                  <span
                    className={`font-mono-tech text-xs ${
                      row.highlight ? 'text-white' : 'text-white/45'
                    }`}
                  >
                    {row.label}
                  </span>
                </div>
                <div className="h-[3px] w-full bg-white/[0.08]">
                  <motion.div
                    initial={{ scaleX: 0 }}
                    whileInView={{ scaleX: 1 }}
                    viewport={{ once: true, amount: 0.4 }}
                    transition={{ duration: 0.9, delay: idx * 0.08, ease: [0.22, 1, 0.36, 1] }}
                    style={{ width: `${Math.max(3, (row.mb / maxMb) * 100)}%` }}
                    className={`h-full origin-left ${row.highlight ? 'bg-white' : 'bg-white/25'}`}
                  />
                </div>
              </div>
            ))}
          </div>

          {/* 5 Concise Engineering Principles */}
          <div className="divide-y divide-white/[0.07] border-y border-white/[0.07]">
            {WHY_SO_LEAN.map((item) => (
              <div key={item.title} className="grid grid-cols-[90px_1fr] gap-4 py-4">
                <div className="font-mono-tech text-[11px] text-white/80">
                  {item.stat}{' '}
                  <span className="text-[10px] text-white/35">{item.unit}</span>
                </div>
                <div>
                  <h4 className="text-xs font-medium text-white">{item.title}</h4>
                  <p className="mt-1 text-[12px] leading-relaxed text-white/45">{item.desc}</p>
                </div>
              </div>
            ))}
          </div>
        </div>

        {/* Clean Hairline State Table */}
        <div className="mt-16 overflow-x-auto border-t border-white/[0.08]">
          <table className="w-full min-w-[680px] border-collapse text-left text-xs">
            <thead>
              <tr className="border-b border-white/[0.08] font-mono-tech text-[10px] uppercase tracking-[0.2em] text-white/35">
                <th className="py-4 pr-6 font-normal">State / Workload</th>
                <th className="py-4 pr-6 font-normal">RAM</th>
                <th className="py-4 pr-6 font-normal">CPU</th>
                <th className="py-4 pr-6 font-normal">dGPU</th>
                <th className="py-4 font-normal">Behavior</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-white/[0.06]">
              {RESOURCE_ROWS.map((row) => (
                <tr key={row.state} className="transition-colors hover:bg-white/[0.025]">
                  <td className="py-4 pr-6 font-medium text-white/90">{row.state}</td>
                  <td className="py-4 pr-6 font-mono-tech text-white">{row.ram}</td>
                  <td className="py-4 pr-6 font-mono-tech text-white/75">{row.cpu}</td>
                  <td className="py-4 pr-6 font-mono-tech text-white/60">{row.dgpu}</td>
                  <td className="py-4 text-white/45">{row.behavior}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </section>
  );
}
