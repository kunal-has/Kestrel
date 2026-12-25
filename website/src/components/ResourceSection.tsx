import { useEffect, useRef, useState } from 'react';
import { motion, useInView } from 'framer-motion';
import { RAM_COMPARISON } from '../data/kestrelData';
import { GlassPanel } from './GlassPanel';

const GAUGES = [
  { target: 11, decimals: 0, unit: 'MB', label: 'Tray Idle RAM', pct: 0.14 },
  { target: 19, decimals: 0, unit: 'MB', label: 'Active Window', pct: 0.22 },
  { target: 0.7, decimals: 1, unit: 'ms', label: '60 Hz HID Commit', pct: 0.92 },
  { target: 0.0, decimals: 1, unit: '%', label: 'Idle RGB CPU', pct: 0.05 },
];

const QUICK_SETUP = [
  { step: '01', title: 'Turn Off Vantage RGB', note: 'Disable effects or uninstall Lenovo Vantage.' },
  { step: '02', title: 'Fn + Space → Off', note: 'Clear prebuilt firmware lights once.' },
  { step: '03', title: 'Dynamic Lighting Off', note: 'One click inside Diagnostics tab.' },
];

function CountUp({ target, decimals }: { target: number; decimals: number }) {
  const ref = useRef<HTMLSpanElement>(null);
  const inView = useInView(ref, { once: true, amount: 0.5 });
  const [val, setVal] = useState(0);

  useEffect(() => {
    if (!inView) return;
    const duration = 950;
    const start = performance.now();
    let raf = 0;

    function tick(now: number) {
      const t = Math.min(1, (now - start) / duration);
      const eased = 1 - Math.pow(1 - t, 3);
      setVal(target * eased);
      if (t < 1) raf = requestAnimationFrame(tick);
    }
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [inView, target]);

  return <span ref={ref}>{val.toFixed(decimals)}</span>;
}

export function ResourceSection() {
  const maxMb = 560;
  const r = 32;
  const c = 2 * Math.PI * r;

  return (
    <section
      id="metrics"
      className="relative bg-transparent px-4 py-20 sm:px-6 lg:py-28"
    >
      <div className="mx-auto max-w-[1220px]">
        <motion.div
          initial={{ opacity: 0, y: 16, filter: 'blur(5px)' }}
          whileInView={{ opacity: 1, y: 0, filter: 'blur(0px)' }}
          viewport={{ once: true, amount: 0.4 }}
          transition={{ duration: 0.55 }}
          className="mb-12 text-center"
        >
          <p className="font-mono-tech text-[10px] uppercase tracking-[0.26em] text-white/50">
            Footprint
          </p>
          <h2 className="mt-3 font-display text-3xl uppercase text-white sm:text-5xl">
            40× lighter than Vantage.
          </h2>
        </motion.div>

        <div className="grid grid-cols-2 gap-4 sm:grid-cols-4">
          {GAUGES.map((g, idx) => (
            <motion.div
              key={g.label}
              initial={{ opacity: 0, y: 18, filter: 'blur(4px)' }}
              whileInView={{ opacity: 1, y: 0, filter: 'blur(0px)' }}
              viewport={{ once: true, amount: 0.35 }}
              transition={{ duration: 0.55, delay: idx * 0.07 }}
            >
              <GlassPanel
                maxTilt={7}
                lift={1.03}
                className="glass-tile flex h-full flex-col items-center px-4 py-9 text-center"
              >
                <svg viewBox="0 0 80 80" className="h-14 w-14" aria-hidden="true">
                  <circle cx="40" cy="40" r={r} fill="none" stroke="rgba(255,255,255,0.12)" strokeWidth="2.5" />
                  <motion.circle
                    cx="40"
                    cy="40"
                    r={r}
                    fill="none"
                    stroke="#FFFFFF"
                    strokeWidth="2.75"
                    strokeLinecap="round"
                    strokeDasharray={c}
                    initial={{ strokeDashoffset: c }}
                    whileInView={{ strokeDashoffset: c * (1 - g.pct) }}
                    viewport={{ once: true, amount: 0.35 }}
                    transition={{ duration: 1.1, delay: idx * 0.08, ease: [0.22, 1, 0.36, 1] }}
                    transform="rotate(-90 40 40)"
                  />
                </svg>
                <div className="mt-5 flex items-baseline gap-1.5">
                  <span className="font-display text-3xl text-white sm:text-4xl">
                    <CountUp target={g.target} decimals={g.decimals} />
                  </span>
                  <span className="font-mono-tech text-[11px] text-white/55">{g.unit}</span>
                </div>
                <span className="mt-1.5 font-mono-tech text-[10px] uppercase tracking-[0.14em] text-white/55">
                  {g.label}
                </span>
              </GlassPanel>
            </motion.div>
          ))}
        </div>

        <GlassPanel
          maxTilt={3.5}
          lift={1.012}
          className="glass-slab mx-auto mt-10 max-w-3xl space-y-6 rounded-[32px] p-8 sm:p-10"
        >
          {RAM_COMPARISON.map((row, idx) => (
            <motion.div
              key={row.name}
              initial={{ opacity: 0, x: -12, filter: 'blur(4px)' }}
              whileInView={{ opacity: 1, x: 0, filter: 'blur(0px)' }}
              viewport={{ once: true, amount: 0.4 }}
              transition={{ duration: 0.48, delay: idx * 0.08 }}
            >
              <div className="mb-2.5 flex items-baseline justify-between gap-2 text-xs">
                <span
                  className={
                    row.highlight
                      ? 'font-medium text-white'
                      : 'text-white/60'
                  }
                >
                  {row.name}
                </span>
                <span
                  className={`font-mono-tech ${
                    row.highlight ? 'text-white' : 'text-white/50'
                  }`}
                >
                  {row.label}
                </span>
              </div>
              <div className="h-2.5 w-full overflow-hidden rounded-full bg-white/[0.1] p-[2px]">
                <motion.div
                  initial={{ scaleX: 0 }}
                  whileInView={{ scaleX: 1 }}
                  viewport={{ once: true, amount: 0.4 }}
                  transition={{ duration: 0.9, delay: idx * 0.09, ease: [0.22, 1, 0.36, 1] }}
                  style={{ width: `${Math.max(4, (row.mb / maxMb) * 100)}%` }}
                  className={`h-full origin-left rounded-full ${
                    row.highlight ? 'optic-bloom bg-white' : 'bg-white/38'
                  }`}
                />
              </div>
            </motion.div>
          ))}
        </GlassPanel>

        <div className="mt-10 grid gap-4 md:grid-cols-3">
          {QUICK_SETUP.map((s, idx) => (
            <motion.div
              key={s.step}
              initial={{ opacity: 0, y: 16, filter: 'blur(4px)' }}
              whileInView={{ opacity: 1, y: 0, filter: 'blur(0px)' }}
              viewport={{ once: true, amount: 0.4 }}
              transition={{ duration: 0.5, delay: idx * 0.08 }}
            >
              <GlassPanel maxTilt={6} lift={1.025} className="glass-tile h-full p-7">
                <span className="font-mono-tech text-[10px] tracking-[0.2em] text-white/45">
                  {s.step}
                </span>
                <h3 className="mt-3 font-display text-base uppercase text-white">{s.title}</h3>
                <p className="mt-2 text-[11.5px] leading-relaxed text-white/60">{s.note}</p>
              </GlassPanel>
            </motion.div>
          ))}
        </div>
      </div>
    </section>
  );
}
