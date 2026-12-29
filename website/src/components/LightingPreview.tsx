import { useEffect, useRef, useState } from 'react';
import { useInView } from 'framer-motion';
import { RGB_THEMES, type RgbTheme } from '../data/content';

const FULL_ROWS = [
  ['ESC', 'F1', 'F2', 'F3', 'F4', 'F5', 'F6', 'F7', 'F8', 'F9', 'F10', 'F11', 'F12', 'DEL'],
  ['~', '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '=', '⌫'],
  ['TAB', 'Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P', '[', ']', '\\'],
  ['CAPS', 'A', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L', ';', "'", 'ENTER'],
  ['SHIFT', 'Z', 'X', 'C', 'V', 'B', 'N', 'M', ',', '.', '/', 'SHIFT'],
  ['CTRL', 'FN', 'WIN', 'ALT', 'SPACE', 'ALT', '←', '↓', '↑', '→'],
];

// Clean 10-column spacious mobile layout so Android phones have zero cramped keycaps
const MOBILE_ROWS = [
  ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0'],
  ['Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P'],
  ['A', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L', '↵'],
  ['Z', 'X', 'C', 'V', 'B', 'N', 'M', ',', '.', '⌫'],
  ['FN', 'ALT', 'SPACE', '←', '↑', '→'],
];

const LAB_EFFECTS = ['Wave', 'Music Sync', 'Aurora', 'Breathe', 'Starlight', 'Reactive'];

interface KeyBox {
  r: number;
  c: number;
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

export function LightingPreview() {
  const sectionRef = useRef<HTMLElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const inView = useInView(sectionRef, { amount: 0.08 });
  const [theme, setTheme] = useState<RgbTheme>(RGB_THEMES[1]);
  const [effect, setEffect] = useState('Wave');
  const [whiteMode, setWhiteMode] = useState(false);

  const themeRef = useRef(theme);
  const effectRef = useRef(effect);
  const whiteModeRef = useRef(whiteMode);
  const inViewRef = useRef(inView);
  themeRef.current = theme;
  effectRef.current = effect;
  whiteModeRef.current = whiteMode;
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
      const compact = w < 620;
      const sourceRows = compact ? MOBILE_ROWS : FULL_ROWS;
      const gapX = compact ? 5 : 6;
      const gapY = compact ? 5 : 6;
      const rows = sourceRows.length;
      const keyH = Math.floor((h - gapY * (rows - 1)) / rows);
      const list: KeyBox[] = [];

      for (let r = 0; r < rows; r++) {
        const row = sourceRows[r];
        const weights = row.map((k) =>
          k === 'SPACE'
            ? compact
              ? 4.2
              : 4.8
            : ['TAB', 'CAPS', 'ENTER', 'SHIFT', '⌫'].includes(k) && !compact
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
      width = Math.max(260, parent.clientWidth);
      height = width < 620 ? 220 : width < 900 ? 245 : 272;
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
      ripples.push({
        cx: e.clientX - rect.left,
        cy: e.clientY - rect.top,
        startedAt: performance.now(),
      });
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
      const isWhiteOnly = whiteModeRef.current;

      const whiteBeat = Math.pow(0.5 + 0.5 * Math.sin(time * 5.6), 3.2);
      const whiteGroove = 0.5 + 0.5 * Math.sin(time * 2.1);
      const whiteStepLevel = isWhiteOnly
        ? ef === 'Breathe'
          ? 0.12 + 0.88 * (0.5 + 0.5 * Math.sin(time * 2.2))
          : whiteBeat > 0.55
            ? 1.0
            : whiteGroove > 0.35
              ? 0.42
              : 0.08
        : 0;

      ctx!.clearRect(0, 0, width, height);
      const fontSize = width < 620 ? 9.5 : 10;
      ctx!.font = `500 ${fontSize}px "JetBrains Mono", monospace`;
      ctx!.textAlign = 'center';
      ctx!.textBaseline = 'middle';

      const hoverR2 = 115 * 115;

      for (let i = 0; i < keys.length; i++) {
        const k = keys[i];
        const nx = k.cx / width;
        const zoneIdx = Math.min(3, Math.floor(nx * 4));
        let rgb: [number, number, number] = palette[zoneIdx % palette.length];
        let level = 0.65;

        if (isWhiteOnly) {
          rgb = [234, 230, 220];
          level = whiteStepLevel;
        } else if (ef === 'Breathe') {
          rgb = samplePalette(palette, time * 0.25);
          level = 0.2 + 0.8 * (0.5 + 0.5 * Math.sin(time * 2.1));
        } else if (ef === 'Music Sync') {
          const beat =
            Math.pow(0.5 + 0.5 * Math.sin(time * 5.2 + zoneIdx * 1.35), 1.8) *
            (0.65 + 0.35 * Math.sin(time * 2.3 + k.r * 0.4));
          rgb = palette[zoneIdx % palette.length];
          level = 0.16 + beat * 0.84;
        } else if (ef === 'Wave' || ef === 'Aurora') {
          const speed = ef === 'Aurora' ? 0.52 : 0.92;
          rgb = samplePalette(palette, nx * palette.length - time * speed);
          level = 0.4 + 0.55 * (0.5 + 0.5 * Math.sin(nx * 6.0 - time * 2.6 + k.r * 0.35));
        } else if (ef === 'Starlight') {
          const tw = Math.pow(0.5 + 0.5 * Math.sin(time * 3.2 + k.r * 13.7 + k.c * 29.3), 8);
          rgb = samplePalette(palette, nx * palette.length);
          level = 0.16 + tw * 0.84;
        } else if (ef === 'Reactive') {
          rgb = samplePalette(palette, nx * palette.length);
          level = 0.15;
        }

        let whiteMix = 0;
        if (pointer.active) {
          const dx = k.cx - pointer.x;
          const dy = k.cy - pointer.y;
          const d2 = dx * dx + dy * dy;
          if (d2 < hoverR2) {
            const h = 1 - Math.sqrt(d2) / 115;
            whiteMix = Math.max(whiteMix, h * h);
            level = Math.max(level, 0.35 + h * 0.65);
          }
        }

        for (let rIdx = 0; rIdx < ripples.length; rIdx++) {
          const rp = ripples[rIdx];
          const elapsed = (now - rp.startedAt) / 1000;
          const waveR = elapsed * 520;
          const d = Math.hypot(k.cx - rp.cx, k.cy - rp.cy);
          const band = Math.abs(d - waveR);
          if (band < 64) {
            const str = (1 - band / 64) * Math.max(0, 1 - elapsed / 0.95);
            whiteMix = Math.max(whiteMix, str);
            level = Math.max(level, str);
          }
        }

        if (whiteMix > 0.01) {
          rgb = lerpRgb(rgb, [245, 242, 235], whiteMix);
        }

        const bgAlpha = 0.06 + level * 0.22;
        const borderAlpha = 0.14 + level * 0.52;
        const textAlpha = 0.45 + level * 0.53;

        ctx!.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${bgAlpha.toFixed(2)})`;
        ctx!.fillRect(k.x, k.y, k.w, k.h);
        ctx!.lineWidth = 1;
        ctx!.strokeStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${borderAlpha.toFixed(2)})`;
        ctx!.strokeRect(k.x + 0.5, k.y + 0.5, k.w - 1, k.h - 1);

        ctx!.fillStyle = `rgba(234,230,220,${textAlpha.toFixed(2)})`;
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
      className="relative border-b border-[#EAE6DC]/12 bg-[#121211] py-16 sm:py-24"
    >
      <div className="mx-auto max-w-[1440px] px-4 sm:px-8 lg:px-12">
        {/* Clean Minimal Header */}
        <div className="mb-8 flex flex-wrap items-end justify-between gap-4 border-b border-[#EAE6DC]/12 pb-5 sm:mb-10 sm:pb-6">
          <div>
            <span className="font-mono-tech text-[9.5px] uppercase tracking-[0.22em] text-[#847F76]">
              60 HZ USB HID · TAP OR HOVER ANY KEY
            </span>
            <h2 className="mt-2 font-display text-3xl uppercase leading-none text-[#EAE6DC] sm:text-5xl">
              Lighting Engine
            </h2>
          </div>

          <div className="flex border border-[#EAE6DC]/18 bg-[#151513]">
            <button
              type="button"
              onClick={() => setWhiteMode(false)}
              className={`min-h-[38px] px-4 font-mono-tech text-[10px] uppercase tracking-[0.16em] transition-colors ${
                !whiteMode
                  ? 'bg-[#E5DFD3] font-medium text-[#141413]'
                  : 'text-[#847F76] hover:text-[#EAE6DC]'
              }`}
            >
              RGB
            </button>
            <button
              type="button"
              onClick={() => {
                setWhiteMode(true);
                setEffect('Music Sync');
              }}
              className={`min-h-[38px] px-4 font-mono-tech text-[10px] uppercase tracking-[0.16em] transition-colors ${
                whiteMode
                  ? 'bg-[#E5DFD3] font-medium text-[#141413]'
                  : 'text-[#847F76] hover:text-[#EAE6DC]'
              }`}
            >
              White LED
            </button>
          </div>
        </div>

        {/* Single Clean Borderless-Feel Canvas Stage */}
        <div className="border border-[#EAE6DC]/14 bg-[#151513] p-3 sm:p-6 lg:p-8">
          <canvas
            ref={canvasRef}
            aria-label="Interactive 60 Hz keyboard lighting preview"
            className="block w-full cursor-pointer touch-pan-y"
          />
        </div>

        {/* Minimal Single-Row Control Strip (No nested clutter) */}
        <div className="mt-5 flex flex-wrap items-center justify-between gap-4">
          <div className="no-scrollbar flex max-w-full items-center gap-1 overflow-x-auto">
            {LAB_EFFECTS.map((ef) => {
              const active = ef === effect;
              return (
                <button
                  key={ef}
                  type="button"
                  onClick={() => setEffect(ef)}
                  className={`min-h-[36px] shrink-0 whitespace-nowrap border px-3.5 font-mono-tech text-[10px] uppercase tracking-[0.14em] transition-colors ${
                    active
                      ? 'border-[#E5DFD3] bg-[#E5DFD3] font-medium text-[#141413]'
                      : 'border-[#EAE6DC]/14 bg-transparent text-[#847F76] hover:border-[#EAE6DC]/35 hover:text-[#EAE6DC]'
                  }`}
                >
                  {ef}
                </button>
              );
            })}
          </div>

          {!whiteMode && (
            <div className="flex items-center gap-2">
              {RGB_THEMES.slice(0, 6).map((t) => (
                <button
                  key={t.id}
                  type="button"
                  title={t.name}
                  aria-label={`Theme ${t.name}`}
                  onClick={() => setTheme(t)}
                  className={`h-6 w-6 border p-0.5 transition-transform hover:scale-110 ${
                    t.id === theme.id ? 'border-[#EAE6DC]' : 'border-[#EAE6DC]/20'
                  }`}
                >
                  <span
                    className="block h-full w-full"
                    style={{
                      background: `linear-gradient(135deg, ${t.colors[0]}, ${t.colors[t.colors.length - 1]})`,
                    }}
                  />
                </button>
              ))}
            </div>
          )}
        </div>
      </div>
    </section>
  );
}
