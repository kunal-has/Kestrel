import { useEffect, useState } from 'react';
import { motion } from 'framer-motion';
import { LIGHTING_EFFECTS, RGB_THEMES } from '../data/kestrelData';

const KEY_ROWS = [
  ['ESC', 'F1', 'F2', 'F3', 'F4', 'F5', 'F6', 'F7', 'F8', 'F9', 'F10', 'F11', 'F12', 'DEL'],
  ['~', '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '=', 'BKSP'],
  ['TAB', 'Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P', '[', ']', '\\'],
  ['CAPS', 'A', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L', ';', "'", 'ENTER'],
  ['SHIFT', 'Z', 'X', 'C', 'V', 'B', 'N', 'M', ',', '.', '/', 'SHIFT'],
  ['CTRL', 'FN', 'WIN', 'ALT', 'SPACE', 'ALT', '←', '↓', '↑', '→'],
];

interface KeyRipple {
  r: number;
  c: number;
  startedAt: number;
}

export function LightingLab() {
  const [theme, setTheme] = useState(RGB_THEMES[1]);
  const [effect, setEffect] = useState('Wave');
  const [tick, setTick] = useState(0);
  const [hoveredKey, setHoveredKey] = useState<{ r: number; c: number } | null>(null);
  const [ripple, setRipple] = useState<KeyRipple | null>(null);

  useEffect(() => {
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduced) return;
    const id = window.setInterval(() => {
      setTick((t) => t + 1);
      setRipple((prev) => (prev && Date.now() - prev.startedAt > 900 ? null : prev));
    }, 65);
    return () => window.clearInterval(id);
  }, []);

  function getKeyState(r: number, c: number, totalCols: number) {
    const colors = theme.colors;
    const zoneIdx = Math.min(3, Math.floor((c / totalCols) * 4));
    let color = colors[zoneIdx % colors.length];
    let opacity = 0.72;

    if (effect === 'Breathe') {
      color = colors[Math.floor(tick / 18) % colors.length];
      opacity = 0.25 + 0.75 * Math.abs(Math.sin(tick * 0.12));
    } else if (effect === 'Comet') {
      const head = tick % totalCols;
      const d = Math.abs(c - head);
      color = d <= 2 ? colors[d % colors.length] : '#171920';
      opacity = d <= 2 ? 1 - d * 0.22 : 0.35;
    } else if (effect === 'Music Sync') {
      const pulse = Math.abs(Math.sin(tick * 0.38 + zoneIdx * 1.4));
      color = colors[zoneIdx % colors.length];
      opacity = 0.2 + pulse * 0.8;
    } else if (effect === 'Wave' || effect === 'Aurora' || effect === 'Screen Sync') {
      color = colors[(zoneIdx + Math.floor(tick / 4)) % colors.length];
      opacity = 0.45 + 0.45 * Math.abs(Math.sin(tick * 0.18 + c * 0.45));
    } else if (effect === 'Fire / Ember') {
      const fire = ['#6B0F1A', '#C81D25', '#F25757', '#F5A828'];
      color = fire[(r + c + Math.floor(tick / 2)) % fire.length];
      opacity = 0.65;
    } else if (effect === 'Starlight') {
      const spark = (r * 7 + c * 13 + Math.floor(tick / 2)) % 11 === 0;
      opacity = spark ? 1 : 0.2;
    } else if (effect === 'Thermal') {
      color = ['#5294FF', '#38D9F0', '#F5A828', '#F25757'][zoneIdx];
      opacity = 0.75;
    }

    if (hoveredKey) {
      const hd = Math.hypot(hoveredKey.r - r, hoveredKey.c - c);
      if (hd < 1.2) {
        color = '#FFFFFF';
        opacity = 1;
      } else if (hd < 2.5) {
        color = colors[colors.length - 1];
        opacity = 0.92;
      }
    }

    if (ripple) {
      const elapsed = (Date.now() - ripple.startedAt) / 1000;
      const ringR = elapsed * 14;
      const dist = Math.hypot(ripple.r - r, ripple.c - c);
      const band = Math.abs(dist - ringR);
      if (band < 1.4) {
        color = '#FFFFFF';
        opacity = Math.max(opacity, 1 - elapsed * 0.9);
      }
    }

    return { color, opacity };
  }

  return (
    <section
      id="lighting"
      className="relative border-t border-white/[0.06] bg-[#050507] px-6 py-24 lg:px-10 lg:py-32"
    >
      <div className="mx-auto max-w-[1220px]">
        <motion.div
          initial={{ opacity: 0, y: 16 }}
          whileInView={{ opacity: 1, y: 0 }}
          viewport={{ once: true, amount: 0.4 }}
          className="mb-12 flex flex-wrap items-end justify-between gap-4"
        >
          <div>
            <p className="font-mono-tech text-[10px] uppercase tracking-[0.3em] text-white/40">
              60 Hz Lighting Lab
            </p>
            <h2 className="mt-3 font-display text-3xl font-medium text-white sm:text-5xl">
              Hover or click any key.
            </h2>
          </div>
          <span className="font-mono-tech text-[11px] uppercase tracking-[0.18em] text-white/50">
            {effect} / <span className="text-white">{theme.name}</span>
          </span>
        </motion.div>

        <motion.div
          initial={{ opacity: 0, scale: 0.98 }}
          whileInView={{ opacity: 1, scale: 1 }}
          viewport={{ once: true, amount: 0.25 }}
          transition={{ duration: 0.6 }}
          onMouseLeave={() => setHoveredKey(null)}
          className="overflow-x-auto border border-white/[0.08] bg-[#08090C] p-6 sm:p-10"
        >
          <div className="min-w-[640px] space-y-2">
            {KEY_ROWS.map((row, r) => (
              <div key={r} className="flex gap-1.5">
                {row.map((key, c) => {
                  const { color, opacity } = getKeyState(r, c, row.length);
                  const isSpace = key === 'SPACE';
                  const isWide = ['BKSP', 'TAB', 'CAPS', 'ENTER', 'SHIFT'].includes(key);
                  return (
                    <motion.button
                      key={`${r}-${c}-${key}`}
                      type="button"
                      onMouseEnter={() => setHoveredKey({ r, c })}
                      onClick={() => setRipple({ r, c, startedAt: Date.now() })}
                      whileTap={{ scale: 0.88, y: 1.5 }}
                      aria-label={`Key ${key}`}
                      className={`flex h-9 items-center justify-center border font-mono-tech text-[10px] transition-colors duration-100 ${
                        isSpace ? 'flex-[4.5]' : isWide ? 'flex-[1.65]' : 'flex-1'
                      }`}
                      style={{
                        backgroundColor: `${color}${Math.round(opacity * 62)
                          .toString(16)
                          .padStart(2, '0')}`,
                        borderColor: `${color}${Math.round(opacity * 175)
                          .toString(16)
                          .padStart(2, '0')}`,
                        color: opacity > 0.72 ? '#FFFFFF' : 'rgba(255,255,255,0.45)',
                      }}
                    >
                      {key}
                    </motion.button>
                  );
                })}
              </div>
            ))}
          </div>
        </motion.div>

        <div className="mt-8 flex flex-col gap-6 lg:flex-row lg:items-center lg:justify-between">
          <div className="flex flex-wrap gap-1.5">
            {LIGHTING_EFFECTS.map((ef) => {
              const active = ef === effect;
              return (
                <button
                  key={ef}
                  type="button"
                  onClick={() => setEffect(ef)}
                  className={`relative rounded-full px-3.5 py-1.5 text-[11px] transition-colors ${
                    active ? 'text-[#050507]' : 'text-white/45 hover:text-white'
                  }`}
                >
                  {active && (
                    <motion.span
                      layoutId="rgb-effect-pill"
                      transition={{ type: 'spring', stiffness: 420, damping: 32 }}
                      className="absolute inset-0 rounded-full bg-white"
                    />
                  )}
                  <span className="relative z-10">{ef}</span>
                </button>
              );
            })}
          </div>

          <div className="flex flex-wrap gap-2">
            {RGB_THEMES.slice(0, 6).map((t) => (
              <motion.button
                key={t.id}
                type="button"
                whileHover={{ scale: 1.15 }}
                whileTap={{ scale: 0.9 }}
                title={t.name}
                aria-label={`Theme ${t.name}`}
                onClick={() => setTheme(t)}
                className={`flex h-6 w-6 items-center justify-center rounded-full border p-0.5 transition-colors ${
                  t.id === theme.id ? 'border-white' : 'border-white/15'
                }`}
              >
                <span
                  className="h-full w-full rounded-full"
                  style={{ background: `linear-gradient(135deg, ${t.colors[0]}, ${t.colors[t.colors.length - 1]})` }}
                />
              </motion.button>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}
