import { useEffect, useState } from 'react';
import { motion } from 'framer-motion';
import { LIGHTING_EFFECTS, RGB_THEMES } from '../data/kestrelData';
import { SpotlightCard } from './SpotlightCard';

const KEY_ROWS = [
  ['ESC', 'F1', 'F2', 'F3', 'F4', 'F5', 'F6', 'F7', 'F8', 'F9', 'F10', 'F11', 'F12', 'DEL'],
  ['~', '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '=', 'BKSP'],
  ['TAB', 'Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P', '[', ']', '\\'],
  ['CAPS', 'A', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L', ';', "'", 'ENTER'],
  ['SHIFT', 'Z', 'X', 'C', 'V', 'B', 'N', 'M', ',', '.', '/', 'SHIFT'],
  ['CTRL', 'FN', 'WIN', 'ALT', 'SPACE', 'ALT', '←', '↓', '↑', '→'],
];

export function LightingLab() {
  const [theme, setTheme] = useState(RGB_THEMES[2]); // Cyber Neon default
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
      if (dist < 1.3) return '#F2F4F8';
      if (dist < 2.6) return colors[colors.length - 1];
    }

    if (effect === 'Static') return baseColor;
    if (effect === 'Breathe') {
      return colors[Math.floor(tick / 12) % colors.length];
    }
    if (effect === 'Comet') {
      const head = tick % totalCols;
      const d = Math.abs(c - head);
      return d <= 2 ? colors[d % colors.length] : '#191D26';
    }
    if (effect === 'Music Sync') {
      const pulse = Math.abs(Math.sin((tick * 0.5) + zoneIdx * 1.3));
      return pulse > 0.45 ? colors[zoneIdx % colors.length] : '#1F242F';
    }
    if (effect === 'Wave' || effect === 'Aurora' || effect === 'Screen Sync') {
      return colors[(zoneIdx + Math.floor(tick / 3)) % colors.length];
    }
    if (effect === 'Fire / Ember') {
      const fire = ['#6B0F1A', '#C81D25', '#F25757', '#F5A828'];
      return fire[(r + c + tick) % fire.length];
    }
    if (effect === 'Thermal') {
      const heat = ['#5294FF', '#38D9F0', '#F5A828', '#F25757'];
      return heat[zoneIdx];
    }
    return baseColor;
  }

  return (
    <section id="lighting" className="relative border-b border-[#1E232E]">
      <div className="mx-auto max-w-[1380px] border-x border-[#1E232E] px-4 py-20 sm:px-8 sm:py-28">
        <div className="mb-10 flex flex-wrap items-end justify-between gap-4 border-b border-[#1E232E] pb-8">
          <div className="max-w-2xl">
            <p className="font-mono-tech text-xs uppercase tracking-[0.2em] text-[#38D9F0]">
              {'[/>]'} 04 / Interactive Lighting Lab
            </p>
            <h2 className="mt-3 font-display text-3xl font-bold text-[#F2F4F8] sm:text-5xl">
              Hover the keys. Test the engine.
            </h2>
            <p className="mt-3 text-sm leading-relaxed text-[#9CA4B5] sm:text-base">
              Real Kestrel ships 12 deadline-paced 60 Hz effects across 4-Zone HID (<code className="font-mono-tech text-[#E2E5EC]">0x048D</code>), Per-Key Spectrum (960B), and LampArray. Play with themes and effects below — hover any key to ripple it.
            </p>
          </div>
          <div className="rounded-full border border-[#2E3444] bg-[#191D26] px-4 py-2 font-mono-tech text-xs text-[#9CA4B5]">
            Active: <span className="text-[#F2F4F8]">{effect}</span> ·{' '}
            <span className="text-[#38D9F0]">{theme.name}</span>
          </div>
        </div>

        <SpotlightCard className="p-5 sm:p-8" cursorLabel="RIPPLE">
          {/* Interactive Wireframe Keyboard */}
          <div
            onMouseLeave={() => setHoveredKey(null)}
            className="overflow-x-auto rounded-2xl border border-[#232834] bg-[#0D0F13] p-4 sm:p-6"
          >
            <div className="min-w-[620px] space-y-2">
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
                          ? ((r * 7 + c * 13 + tick) % 9 === 0 ? 1 : 0.22)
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
                        className={`flex h-9 items-center justify-center rounded-lg border font-mono-tech text-[10px] font-medium transition-colors duration-150 ${
                          isSpace ? 'flex-[4.5]' : isWide ? 'flex-[1.65]' : 'flex-1'
                        }`}
                        style={{
                          backgroundColor: `${color}${Math.round(opacity * 55)
                            .toString(16)
                            .padStart(2, '0')}`,
                          borderColor: `${color}${Math.round(opacity * 170)
                            .toString(16)
                            .padStart(2, '0')}`,
                          color: opacity > 0.7 ? '#F2F4F8' : '#9CA4B5',
                        }}
                      >
                        {key}
                      </motion.button>
                    );
                  })}
                </div>
              ))}
            </div>
            <div className="mt-4 grid grid-cols-4 gap-2">
              {['Zone 1 · Sub-Bass', 'Zone 2 · Low-Mid', 'Zone 3 · Vocals', 'Zone 4 · Air'].map((z, i) => (
                <div key={z} className="flex flex-col items-center gap-1.5">
                  <div
                    className="h-1 w-full rounded-full transition-colors duration-300"
                    style={{ backgroundColor: theme.colors[i % theme.colors.length] }}
                  />
                  <span className="font-mono-tech text-[10px] text-[#646C7E]">{z}</span>
                </div>
              ))}
            </div>
          </div>

          {/* Controls: 12 Effects + 9 Themes */}
          <div className="mt-6 grid gap-6 lg:grid-cols-[1.2fr_1fr]">
            <div>
              <p className="mb-2.5 font-mono-tech text-[11px] uppercase tracking-[0.16em] text-[#646C7E]">
                12 Effects
              </p>
              <div className="flex flex-wrap gap-2">
                {LIGHTING_EFFECTS.map((ef) => {
                  const active = ef === effect;
                  return (
                    <button
                      key={ef}
                      type="button"
                      onClick={() => setEffect(ef)}
                      className={`rounded-full border px-3.5 py-1.5 text-xs font-medium transition-colors ${
                        active
                          ? 'border-[#E2E5EC] bg-[#E2E5EC] text-[#101218]'
                          : 'border-[#2E3444] bg-[#12151C] text-[#9CA4B5] hover:border-[#475066] hover:text-[#F2F4F8]'
                      }`}
                    >
                      {ef}
                    </button>
                  );
                })}
              </div>
            </div>

            <div>
              <p className="mb-2.5 font-mono-tech text-[11px] uppercase tracking-[0.16em] text-[#646C7E]">
                One-Click Themes (OKLCH Gradients)
              </p>
              <div className="flex flex-wrap gap-2">
                {RGB_THEMES.map((t) => {
                  const active = t.id === theme.id;
                  return (
                    <button
                      key={t.id}
                      type="button"
                      onClick={() => setTheme(t)}
                      className={`inline-flex items-center gap-2 rounded-full border px-3 py-1.5 text-xs font-medium transition-colors ${
                        active
                          ? 'border-[#E2E5EC] bg-[#262C38] text-[#F2F4F8]'
                          : 'border-[#232834] bg-[#12151C] text-[#9CA4B5] hover:border-[#475066] hover:text-[#F2F4F8]'
                      }`}
                    >
                      <span className="flex -space-x-1">
                        {t.colors.slice(0, 3).map((c) => (
                          <span
                            key={c}
                            className="h-2.5 w-2.5 rounded-full border border-[#0D0F13]"
                            style={{ backgroundColor: c }}
                          />
                        ))}
                      </span>
                      {t.name}
                    </button>
                  );
                })}
              </div>
            </div>
          </div>
        </SpotlightCard>
      </div>
    </section>
  );
}
