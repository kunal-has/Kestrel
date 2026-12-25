import { useEffect, useRef, useState } from 'react';
import { motion, useInView } from 'framer-motion';
import { RAM_COMPARISON } from '../data/kestrelData';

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
      className="relative border-t border-white/[0.07] bg-transparent px-6 py-24 lg:px-10 lg:py-32"
    >
      <div className="mx-auto max-w-[1220px]">
        <motion.div
          initial={{ opacity: 0, y: 16, filter: 'blur(5px)' }}
          whileInView={{ opacity: 1, y: 0, filter: 'blur(0px)' }}
          viewport={{ once: true, amount: 0.4 }}
          transition={{ duration: 0.55 }}
          className="mb-14 text-center"
        >
          <p className="font-mono-tech text-[10px] uppercase tracking-[0.3em] text-white/45">
            [ Footprint ]
          </p>
          <h2 className="mt-4 font-display text-3xl uppercase text-white sm:text-5xl">
            40× lighter than Vantage.
          </h2>
        </motion.div>

        <div className="hud-glass hud-ticks grid grid-cols-2 divide-x divide-y divide-white/[0.08] sm:grid-cols-4 sm:divide-y-0">
          {GAUGES.map((g, idx) => (
            <motion.div
              key={g.label}
              initial={{ opacity: 0, y: 18, filter: 'blur(4px)' }}
              whileInView={{ opacity: 1, y: 0, filter: 'blur(0px)' }}
              viewport={{ once: true, amount: 0.35 }}
              transition={{ duration: 0.55, delay: idx * 0.08 }}
              whileHover={{ y: -3 }}
              className="group flex flex-col items-center py-10 text-center transition-colors hover:bg-white/[0.03]"
            >
              <svg viewBox="0 0 80 80" className="h-14 w-14" aria-hidden="true">
                <circle cx="40" cy="40" r={r} fill="none" stroke="rgba(255,255,255,0.1)" strokeWidth="1.75" />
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
                  viewport={{ once: true, amount: 0.35 }}
                  transition={{ duration: 1.1, delay: idx * 0.08, ease: [0.22, 1, 0.36, 1] }}
                  transform="rotate(-90 40 40)"
                />
              </svg>
              <div className="mt-5 flex items-baseline gap-1.5">
                <span className="font-display text-3xl text-white sm:text-4xl">
                  <CountUp target={g.target} decimals={g.decimals} />
                </span>
                <span className="font-mono-tech text-[11px] text-white/45">{g.unit}</span>
              </div>
              <span className="mt-1.5 font-mono-tech text-[10px] uppercase tracking-[0.18em] text-white/45 transition-colors group-hover:text-white/80">
                {g.label}
              </span>
            </motion.div>
          ))}
        </div>

        {/* Segmented dot-matrix RAM comparison card */}
        <div className="hud-glass hud-notch mx-auto mt-14 max-w-3xl space-y-6 p-7 sm:p-9">
          {RAM_COMPARISON.map((row, idx) => (
            <motion.div
              key={row.name}
              initial={{ opacity: 0, x: -14, filter: 'blur(4px)' }}
              whileInView={{ opacity: 1, x: 0, filter: 'blur(0px)' }}
              viewport={{ once: true, amount: 0.4 }}
              transition={{ duration: 0.48, delay: idx * 0.08 }}
              className="group"
            >
              <div className="mb-2.5 flex items-baseline justify-between gap-2 text-xs">
                <span
                  className={
                    row.highlight
                      ? 'font-medium uppercase tracking-[0.08em] text-white'
                      : 'uppercase tracking-[0.08em] text-white/50 transition-colors group-hover:text-white/80'
                  }
                >
                  {row.name}
                </span>
                <span
                  className={`font-mono-tech ${
                    row.highlight ? 'text-white' : 'text-white/45'
                  }`}
                >
                  {row.label}
                </span>
              </div>
              <div className="seg-bar h-2.5 w-full overflow-hidden bg-white/[0.1]">
                <motion.div
                  initial={{ scaleX: 0 }}
                  whileInView={{ scaleX: 1 }}
                  viewport={{ once: true, amount: 0.4 }}
                  transition={{ duration: 0.9, delay: idx * 0.09, ease: [0.22, 1, 0.36, 1] }}
                  style={{ width: `${Math.max(4, (row.mb / maxMb) * 100)}%` }}
                  className={`h-full origin-left ${
                    row.highlight ? 'bg-white' : 'bg-white/32'
                  }`}
                />
              </div>
            </motion.div>
          ))}
        </div>

        <div className="mt-16 grid gap-5 md:grid-cols-3">
          {QUICK_SETUP.map((s, idx) => (
            <motion.div
              key={s.step}
              initial={{ opacity: 0, y: 16, filter: 'blur(4px)' }}
              whileInView={{ opacity: 1, y: 0, filter: 'blur(0px)' }}
              viewport={{ once: true, amount: 0.4 }}
              transition={{ duration: 0.5, delay: idx * 0.09 }}
              whileHover={{ y: -3 }}
              className="hud-glass hud-notch p-6 transition-colors hover:border-white/35"
            >
              <span className="font-mono-tech text-[10px] tracking-[0.22em] text-white/40">
                [ {s.step} ]
              </span>
              <h3 className="mt-3 font-display text-sm uppercase text-white">{s.title}</h3>
              <p className="mt-2 text-[11.5px] leading-relaxed text-white/50">{s.note}</p>
            </motion.div>
          ))}
        </div>
      </div>
    </section>
  );
}
