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

export function LightingLab() {
  const [theme, setTheme] = useState(RGB_THEMES[1]); // Obsidian Ice default to stay ultra-sleek
  const [effect, setEffect] = useState('Wave');
  const [tick, setTick] = useState(0);
  const [hoveredKey, setHoveredKey] = useState<{ r: number; c: number } | null>(null);

  useEffect(() => {
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduced || effect === 'Static' || effect === 'Hardware Native') return;
    const id = window.setInterval(() => setTick((t) => t + 1), 95);
    return () => window.clearInterval(id);
  }, [effect]);

  function getKeyColor(r: number, c: number, totalCols: number) {
    const colors = theme.colors;
    const zoneIdx = Math.min(3, Math.floor((c / totalCols) * 4));
    const baseColor = colors[zoneIdx % colors.length];

    if (hoveredKey) {
      const dist = Math.hypot(hoveredKey.r - r, hoveredKey.c - c);
      if (dist < 1.3) return '#FFFFFF';
      if (dist < 2.6) return colors[colors.length - 1];
    }

    if (effect === 'Static') return baseColor;
    if (effect === 'Breathe') return colors[Math.floor(tick / 12) % colors.length];
    if (effect === 'Comet') {
      const head = tick % totalCols;
      const d = Math.abs(c - head);
      return d <= 2 ? colors[d % colors.length] : '#16181F';
    }
    if (effect === 'Music Sync') {
      const pulse = Math.abs(Math.sin(tick * 0.5 + zoneIdx * 1.3));
      return pulse > 0.45 ? colors[zoneIdx % colors.length] : '#1A1D24';
    }
    if (effect === 'Wave' || effect === 'Aurora' || effect === 'Screen Sync') {
      return colors[(zoneIdx + Math.floor(tick / 3)) % colors.length];
    }
    if (effect === 'Fire / Ember') {
      const fire = ['#6B0F1A', '#C81D25', '#F25757', '#F5A828'];
      return fire[(r + c + tick) % fire.length];
    }
    if (effect === 'Thermal') {
      return ['#5294FF', '#38D9F0', '#F5A828', '#F25757'][zoneIdx];
    }
    return baseColor;
  }

  return (
    <section
      id="lighting"
      className="relative border-t border-white/[0.06] bg-[#050507] px-6 py-24 lg:px-12 lg:py-32"
    >
      <div className="mx-auto max-w-[1380px]">
        <div className="mb-12 flex flex-wrap items-end justify-between gap-6 border-b border-white/[0.08] pb-10">
          <div className="max-w-xl">
            <p className="font-mono-tech text-[10px] uppercase tracking-[0.28em] text-white/40">
              04 / Interactive 60 Hz Lighting Lab
            </p>
            <h2 className="mt-3 font-display text-4xl font-medium text-white sm:text-5xl">
              Hover the keys.
            </h2>
            <p className="mt-3 text-[13px] leading-relaxed text-white/50">
              12 deadline-paced 60 Hz effects across 4-Zone (<code className="font-mono-tech text-white/80">0x048D</code>), Per-Key Spectrum (960B), and LampArray — dropping cleanly to 0% lighting CPU when idle.
            </p>
          </div>
          <div className="font-mono-tech text-[11px] uppercase tracking-[0.18em] text-white/55">
            {effect} <span className="mx-2 text-white/25">/</span>{' '}
            <span className="text-white">{theme.name}</span>
          </div>
        </div>

        {/* Bare dramatic pitch-black keyboard surface */}
        <div
          onMouseLeave={() => setHoveredKey(null)}
          className="overflow-x-auto border border-white/[0.08] bg-[#08090C] p-6 sm:p-10"
        >
          <div className="min-w-[640px] space-y-2">
            {KEY_ROWS.map((row, r) => (
              <div key={r} className="flex gap-1.5">
                {row.map((key, c) => {
                  const color = getKeyColor(r, c, row.length);
                  const isSpace = key === 'SPACE';
                  const isWide = ['BKSP', 'TAB', 'CAPS', 'ENTER', 'SHIFT'].includes(key);
                  const opacity =
                    effect === 'Breathe'
                      ? 0.35 + 0.65 * Math.abs(Math.sin(tick * 0.16))
                      : effect === 'Starlight'
                        ? (r * 7 + c * 13 + tick) % 9 === 0
                          ? 1
                          : 0.22
                        : hoveredKey && Math.hypot(hoveredKey.r - r, hoveredKey.c - c) < 1.3
                          ? 1
                          : 0.78;
                  return (
                    <motion.button
                      key={`${r}-${c}-${key}`}
                      type="button"
                      onMouseEnter={() => setHoveredKey({ r, c })}
                      whileTap={{ scale: 0.92 }}
                      aria-label={`Simulate keypress on ${key}`}
                      className={`flex h-9 items-center justify-center border font-mono-tech text-[10px] transition-colors duration-150 ${
                        isSpace ? 'flex-[4.5]' : isWide ? 'flex-[1.65]' : 'flex-1'
                      }`}
                      style={{
                        backgroundColor: `${color}${Math.round(opacity * 52)
                          .toString(16)
                          .padStart(2, '0')}`,
                        borderColor: `${color}${Math.round(opacity * 155)
                          .toString(16)
                          .padStart(2, '0')}`,
                        color: opacity > 0.7 ? '#FFFFFF' : 'rgba(255,255,255,0.45)',
                      }}
                    >
                      {key}
                    </motion.button>
                  );
                })}
              </div>
            ))}
          </div>
          <div className="mt-6 grid grid-cols-4 gap-3">
            {['Zone 1 · Sub-Bass', 'Zone 2 · Low-Mid', 'Zone 3 · Vocals', 'Zone 4 · Air'].map(
              (z, i) => (
                <div key={z} className="space-y-2">
                  <div
                    className="h-[2px] w-full transition-colors duration-300"
                    style={{ backgroundColor: theme.colors[i % theme.colors.length] }}
                  />
                  <span className="block font-mono-tech text-[9px] uppercase tracking-[0.16em] text-white/35">
                    {z}
                  </span>
                </div>
              )
            )}
          </div>
        </div>

        {/* Clean minimal selectors */}
        <div className="mt-8 grid gap-8 lg:grid-cols-[1.25fr_1fr]">
          <div>
            <p className="mb-3 font-mono-tech text-[10px] uppercase tracking-[0.22em] text-white/35">
              12 Effects
            </p>
            <div className="flex flex-wrap gap-2">
              {LIGHTING_EFFECTS.map((ef) => (
                <button
                  key={ef}
                  type="button"
                  onClick={() => setEffect(ef)}
                  className={`rounded-full border px-3.5 py-1.5 text-[11px] transition-all ${
                    ef === effect
                      ? 'border-white bg-white text-[#050507]'
                      : 'border-white/12 text-white/55 hover:border-white/40 hover:text-white'
                  }`}
                >
                  {ef}
                </button>
              ))}
            </div>
          </div>

          <div>
            <p className="mb-3 font-mono-tech text-[10px] uppercase tracking-[0.22em] text-white/35">
              Themes
            </p>
            <div className="flex flex-wrap gap-2">
              {RGB_THEMES.map((t) => (
                <button
                  key={t.id}
                  type="button"
                  onClick={() => setTheme(t)}
                  className={`inline-flex items-center gap-2 rounded-full border px-3 py-1.5 text-[11px] transition-all ${
                    t.id === theme.id
                      ? 'border-white/80 text-white'
                      : 'border-white/12 text-white/50 hover:border-white/35 hover:text-white'
                  }`}
                >
                  <span className="flex -space-x-1">
                    {t.colors.slice(0, 3).map((c) => (
                      <span
                        key={c}
                        className="h-2 w-2 rounded-full border border-[#050507]"
                        style={{ backgroundColor: c }}
                      />
                    ))}
                  </span>
                  {t.name}
                </button>
              ))}
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
