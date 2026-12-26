import { useEffect, useRef, useState } from 'react';
import { motion, useInView } from 'framer-motion';
import { LIGHTING_EFFECTS, RGB_THEMES, type RgbTheme } from '../data/kestrelData';

const KEY_ROWS = [
  ['ESC', 'F1', 'F2', 'F3', 'F4', 'F5', 'F6', 'F7', 'F8', 'F9', 'F10', 'F11', 'F12', 'DEL'],
  ['~', '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '=', 'BKSP'],
  ['TAB', 'Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P', '[', ']', '\\'],
  ['CAPS', 'A', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L', ';', "'", 'ENTER'],
  ['SHIFT', 'Z', 'X', 'C', 'V', 'B', 'N', 'M', ',', '.', '/', 'SHIFT'],
  ['CTRL', 'FN', 'WIN', 'ALT', 'SPACE', 'ALT', '←', '↓', '↑', '→'],
];

interface KeyBox {
  r: number;
  c: number;
  totalCols: number;
  label: string;
  x: number;
  y: number;
  w: number;
  h: number;
  cx: number;
  cy: number;
}

interface Ripple {
  cx: number;
  cy: number;
  startedAt: number;
}

function hexToRgb(hex: string): [number, number, number] {
  const n = parseInt(hex.slice(1), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function lerpRgb(
  a: [number, number, number],
  b: [number, number, number],
  t: number
): [number, number, number] {
  return [
    (a[0] + (b[0] - a[0]) * t) | 0,
    (a[1] + (b[1] - a[1]) * t) | 0,
    (a[2] + (b[2] - a[2]) * t) | 0,
  ];
}

function samplePalette(palette: [number, number, number][], pos: number): [number, number, number] {
  const len = palette.length;
  if (len === 1) return palette[0];
  const wrapped = ((pos % len) + len) % len;
  const i0 = Math.floor(wrapped);
  const i1 = (i0 + 1) % len;
  return lerpRgb(palette[i0], palette[i1], wrapped - i0);
}

function roundRectPath(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number
) {
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.lineTo(x + w - r, y);
  ctx.quadraticCurveTo(x + w, y, x + w, y + r);
  ctx.lineTo(x + w, y + h - r);
  ctx.quadraticCurveTo(x + w, y + h, x + w - r, y + h);
  ctx.lineTo(x + r, y + h);
  ctx.quadraticCurveTo(x, y + h, x, y + h - r);
  ctx.lineTo(x, y + r);
  ctx.quadraticCurveTo(x, y, x + r, y);
  ctx.closePath();
}

const FIRE_PALETTE: [number, number, number][] = [
  hexToRgb('#6B0F1A'),
  hexToRgb('#C81D25'),
  hexToRgb('#F25757'),
  hexToRgb('#F5A828'),
];

const THERMAL_PALETTE: [number, number, number][] = [
  hexToRgb('#5294FF'),
  hexToRgb('#38D9F0'),
  hexToRgb('#F5A828'),
  hexToRgb('#F25757'),
];

export function LightingLab() {
  const sectionRef = useRef<HTMLElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const inView = useInView(sectionRef, { amount: 0.08 });
  const [theme, setTheme] = useState<RgbTheme>(RGB_THEMES[1]);
  const [effect, setEffect] = useState('Wave');

  const themeRef = useRef(theme);
  const effectRef = useRef(effect);
  const inViewRef = useRef(inView);
  themeRef.current = theme;
  effectRef.current = effect;
  inViewRef.current = inView;

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d', { alpha: true });
    if (!ctx) return;

    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    let width = 0;
    let height = 0;
    let keys: KeyBox[] = [];
    let rect: DOMRect | null = null;
    let rafId = 0;
    let time = 0;
    let lastTs = 0;

    const pointer = { x: -999, y: -999, active: false };
    const ripples: Ripple[] = [];

    function buildLayout(w: number, h: number) {
      const gapX = 6;
      const gapY = 7;
      const rows = KEY_ROWS.length;
      const keyH = Math.floor((h - gapY * (rows - 1)) / rows);
      const list: KeyBox[] = [];

      for (let r = 0; r < rows; r++) {
        const row = KEY_ROWS[r];
        const weights = row.map((k) =>
          k === 'SPACE'
            ? 4.6
            : ['BKSP', 'TAB', 'CAPS', 'ENTER', 'SHIFT'].includes(k)
              ? 1.65
              : 1.0
        );
        const totalWeight = weights.reduce((a, b) => a + b, 0);
        const usableW = w - gapX * (row.length - 1);
        let x = 0;
        const y = r * (keyH + gapY);

        for (let c = 0; c < row.length; c++) {
          const kw = (weights[c] / totalWeight) * usableW;
          list.push({
            r,
            c,
            totalCols: row.length,
            label: row[c],
            x,
            y,
            w: kw,
            h: keyH,
            cx: x + kw * 0.5,
            cy: y + keyH * 0.5,
          });
          x += kw + gapX;
        }
      }
      keys = list;
    }

    function resize() {
      const parent = canvas!.parentElement;
      if (!parent) return;
      width = Math.max(600, parent.clientWidth);
      height = 266;
      const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
      canvas!.width = Math.floor(width * dpr);
      canvas!.height = Math.floor(height * dpr);
      canvas!.style.width = `${width}px`;
      canvas!.style.height = `${height}px`;
      ctx!.setTransform(dpr, 0, 0, dpr, 0, 0);
      buildLayout(width, height);
      rect = canvas!.getBoundingClientRect();
    }

    function onEnter() {
      rect = canvas!.getBoundingClientRect();
      pointer.active = true;
    }

    function onMove(e: PointerEvent) {
      if (!rect) rect = canvas!.getBoundingClientRect();
      pointer.x = e.clientX - rect.left;
      pointer.y = e.clientY - rect.top;
      pointer.active = true;
    }

    function onLeave() {
      pointer.active = false;
      pointer.x = -999;
      pointer.y = -999;
    }

    function onDown(e: PointerEvent) {
      rect = canvas!.getBoundingClientRect();
      const x = e.clientX - rect.left;
      const y = e.clientY - rect.top;
      ripples.push({ cx: x, cy: y, startedAt: performance.now() });
      if (ripples.length > 4) ripples.shift();
    }

    function draw(ts: number) {
      rafId = requestAnimationFrame(draw);
      if (!inViewRef.current) return;

      const dt = lastTs ? Math.min(0.05, (ts - lastTs) / 1000) : 0.016;
      lastTs = ts;
      if (!reduced) time += dt;

      const now = performance.now();
      for (let i = ripples.length - 1; i >= 0; i--) {
        if (now - ripples[i].startedAt > 950) ripples.splice(i, 1);
      }

      const palette = themeRef.current.colors.map(hexToRgb);
      const ef = effectRef.current;

      ctx!.clearRect(0, 0, width, height);
      ctx!.font = '500 10px "JetBrains Mono", monospace';
      ctx!.textAlign = 'center';
      ctx!.textBaseline = 'middle';

      const hoverR2 = 120 * 120;

      for (let i = 0; i < keys.length; i++) {
        const k = keys[i];
        const nx = k.cx / width;
        const zoneIdx = Math.min(3, Math.floor(nx * 4));
        let rgb: [number, number, number] = palette[zoneIdx % palette.length];
        let level = 0.68;

        if (ef === 'Static' || ef === 'Hardware Native') {
          rgb = samplePalette(palette, nx * palette.length);
          level = 0.72;
        } else if (ef === 'Breathe') {
          rgb = samplePalette(palette, time * 0.25);
          level = 0.22 + 0.78 * (0.5 + 0.5 * Math.sin(time * 2.1));
        } else if (ef === 'Comet') {
          const headX = ((time * 0.65) % 1.25 - 0.12) * width;
          const dist = headX - k.cx;
          if (dist >= -24 && dist < 210) {
            const falloff = Math.max(0, 1 - Math.abs(dist) / 210);
            rgb = samplePalette(palette, (1 - falloff) * palette.length);
            level = 0.18 + falloff * falloff * 0.82;
          } else {
            rgb = [32, 36, 48];
            level = 0.28;
          }
        } else if (ef === 'Music Sync') {
          const beat =
            Math.pow(0.5 + 0.5 * Math.sin(time * 5.2 + zoneIdx * 1.35), 1.8) *
            (0.65 + 0.35 * Math.sin(time * 2.3 + k.r * 0.4));
          rgb = palette[zoneIdx % palette.length];
          level = 0.16 + beat * 0.84;
        } else if (ef === 'Wave' || ef === 'Aurora' || ef === 'Screen Sync') {
          const speed = ef === 'Aurora' ? 0.55 : 0.95;
          rgb = samplePalette(palette, nx * palette.length - time * speed);
          level = 0.42 + 0.52 * (0.5 + 0.5 * Math.sin(nx * 6.0 - time * 2.8 + k.r * 0.35));
        } else if (ef === 'Fire / Ember') {
          const n = 0.5 + 0.5 * Math.sin(k.c * 1.7 + time * 4.8 + Math.cos(k.r * 2.3 - time * 3.1));
          rgb = samplePalette(FIRE_PALETTE, n * FIRE_PALETTE.length);
          level = 0.4 + n * 0.58;
        } else if (ef === 'Starlight') {
          const tw = Math.pow(0.5 + 0.5 * Math.sin(time * 3.2 + k.r * 13.7 + k.c * 29.3), 8);
          rgb = samplePalette(palette, nx * palette.length);
          level = 0.18 + tw * 0.82;
        } else if (ef === 'Thermal') {
          rgb = samplePalette(THERMAL_PALETTE, nx * 3.0);
          level = 0.72;
        } else if (ef === 'Reactive') {
          rgb = samplePalette(palette, nx * palette.length);
          level = 0.16;
        }

        // Smooth cursor hover bloom (zero React state!)
        let whiteMix = 0;
        if (pointer.active) {
          const dx = k.cx - pointer.x;
          const dy = k.cy - pointer.y;
          const d2 = dx * dx + dy * dy;
          if (d2 < hoverR2) {
            const h = 1 - Math.sqrt(d2) / 120;
            whiteMix = Math.max(whiteMix, h * h);
            level = Math.max(level, 0.35 + h * 0.65);
          }
        }

        // Smooth 60 FPS click shockwave ripple
        for (let rIdx = 0; rIdx < ripples.length; rIdx++) {
          const rp = ripples[rIdx];
          const elapsed = (now - rp.startedAt) / 1000;
          const waveR = elapsed * 540;
          const d = Math.hypot(k.cx - rp.cx, k.cy - rp.cy);
          const band = Math.abs(d - waveR);
          if (band < 68) {
            const str = (1 - band / 68) * Math.max(0, 1 - elapsed / 0.95);
            whiteMix = Math.max(whiteMix, str);
            level = Math.max(level, str);
          }
        }

        if (whiteMix > 0.01) {
          rgb = lerpRgb(rgb, [255, 255, 255], whiteMix);
        }

        const bgAlpha = 0.08 + level * 0.26;
        const borderAlpha = 0.16 + level * 0.62;
        const textAlpha = 0.45 + level * 0.55;

        roundRectPath(ctx!, k.x, k.y, k.w, k.h, 11);
        ctx!.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${bgAlpha.toFixed(2)})`;
        ctx!.fill();
        ctx!.lineWidth = 1;
        ctx!.strokeStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${borderAlpha.toFixed(2)})`;
        ctx!.stroke();

        ctx!.fillStyle = `rgba(255,255,255,${textAlpha.toFixed(2)})`;
        ctx!.fillText(k.label, k.cx, k.cy + 0.5);
      }
    }

    resize();
    rafId = requestAnimationFrame(draw);

    window.addEventListener('resize', resize, { passive: true });
    canvas.addEventListener('pointerenter', onEnter, { passive: true });
    canvas.addEventListener('pointermove', onMove, { passive: true });
    canvas.addEventListener('pointerleave', onLeave, { passive: true });
    canvas.addEventListener('pointerdown', onDown, { passive: true });

    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener('resize', resize);
      canvas.removeEventListener('pointerenter', onEnter);
      canvas.removeEventListener('pointermove', onMove);
      canvas.removeEventListener('pointerleave', onLeave);
      canvas.removeEventListener('pointerdown', onDown);
    };
  }, []);

  return (
    <section
      id="lighting"
      ref={sectionRef}
      className="relative bg-transparent px-4 py-20 sm:px-6 lg:py-28"
    >
      <div className="mx-auto max-w-[1220px]">
        <motion.div
          initial={{ opacity: 0, y: 12 }}
          whileInView={{ opacity: 1, y: 0 }}
          viewport={{ once: true, amount: 0.4 }}
          transition={{ duration: 0.42 }}
          className="mb-10 flex flex-wrap items-end justify-between gap-4"
        >
          <div>
            <p className="font-mono-tech text-[10px] uppercase tracking-[0.26em] text-white/50">
              60 Hz Lighting Lab
            </p>
            <h2 className="mt-3 font-display text-3xl uppercase text-white sm:text-5xl">
              Hover or click any key.
            </h2>
          </div>
          <span className="glass-pill rounded-full px-4 py-1.5 font-mono-tech text-[10.5px] uppercase tracking-[0.16em] text-white/70">
            {effect} · <span className="text-white">{theme.name}</span>
          </span>
        </motion.div>

        {/* Rock-solid frosted glass slab (no 3D tilt fighting cursor key-clicks) */}
        <div className="glass-slab overflow-x-auto rounded-[32px] p-6 sm:p-10">
          <div className="min-w-[600px]">
            <canvas
              ref={canvasRef}
              aria-label="Interactive 60 Hz RGB keyboard preview"
              className="block cursor-pointer touch-pan-y"
            />
          </div>
        </div>

        <div className="mt-7 flex flex-col items-center gap-4 lg:flex-row lg:justify-between">
          <div className="glass-pill flex flex-wrap justify-center gap-1 rounded-full p-1.5">
            {LIGHTING_EFFECTS.map((ef) => {
              const active = ef === effect;
              return (
                <button
                  key={ef}
                  type="button"
                  onClick={() => setEffect(ef)}
                  className={`relative rounded-full px-3.5 py-1.5 text-[10.5px] uppercase tracking-[0.08em] transition-colors ${
                    active ? 'font-medium text-[#070709]' : 'text-white/60 hover:text-white'
                  }`}
                >
                  {active && (
                    <motion.span
                      layoutId="rgb-effect-pill"
                      transition={{ type: 'spring', stiffness: 420, damping: 34 }}
                      className="optic-bloom absolute inset-0 rounded-full bg-white"
                    />
                  )}
                  <span className="relative z-10">{ef}</span>
                </button>
              );
            })}
          </div>

          <div className="glass-pill flex flex-wrap gap-2 rounded-full px-3.5 py-2">
            {RGB_THEMES.slice(0, 6).map((t) => (
              <button
                key={t.id}
                type="button"
                title={t.name}
                aria-label={`Theme ${t.name}`}
                onClick={() => setTheme(t)}
                className={`flex h-6 w-6 items-center justify-center rounded-full border p-0.5 transition-transform hover:scale-110 ${
                  t.id === theme.id ? 'border-white optic-bloom' : 'border-white/25'
                }`}
              >
                <span
                  className="h-full w-full rounded-full"
                  style={{
                    background: `linear-gradient(135deg, ${t.colors[0]}, ${t.colors[t.colors.length - 1]})`,
                  }}
                />
              </button>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}
