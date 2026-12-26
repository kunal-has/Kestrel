import { useEffect, useRef } from 'react';

interface Shockwave {
  x: number;
  y: number;
  r: number;
  alpha: number;
}

interface SculpturalFieldProps {
  className?: string;
  compact?: boolean;
  /** 'globe' renders the sphere + orbiting ring; 'field' fills the entire band edge-to-edge with interactive glyphs only. */
  variant?: 'globe' | 'field';
}

/**
 * Interactive ASCII glyph effect (. : + = # / \) with drifting stars,
 * cursor parting, and click shockwaves.
 * Optimized for zero GC allocations (globalAlpha instead of rgba strings),
 * squared-distance culling, cached bounds, 30 FPS pacing, and auto-pause off-screen.
 */
export function SculpturalField({
  className = '',
  compact = false,
  variant = 'globe',
}: SculpturalFieldProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d', { alpha: true });
    if (!ctx) return;

    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const glyphs = ['.', ':', '+', '=', '#', '/', '\\', '-'];
    let width = 0;
    let height = 0;
    let rectTop = 0;
    let rectLeft = 0;
    let rafId = 0;
    let running = false;
    let inView = true;
    let lastTs = 0;
    let lastDraw = 0;
    let time = 0;

    const pointer = { x: -999, y: -999, nx: 0, ny: 0, tnx: 0, tny: 0 };
    const waves: Shockwave[] = [];

    const starCount = compact ? 36 : 54;
    const stars = Array.from({ length: starCount }, (_, i) => ({
      x: ((i * 73.137) % 100) / 100,
      y: ((i * 41.913 + 17) % 100) / 100,
      r: i % 5 === 0 ? 1.4 : 0.9,
      a: 0.14 + ((i * 29) % 42) / 100,
      speed: 0.0028 + (i % 6) * 0.0012,
      depth: 0.35 + (i % 4) * 0.2,
    }));

    function updateRect() {
      const r = canvas!.getBoundingClientRect();
      rectTop = r.top;
      rectLeft = r.left;
    }

    function resize() {
      const parent = canvas!.parentElement;
      if (!parent) return;
      width = parent.clientWidth;
      height = parent.clientHeight;
      canvas!.width = Math.max(1, width);
      canvas!.height = Math.max(1, height);
      ctx!.setTransform(1, 0, 0, 1, 0, 0);
      updateRect();
    }

    function onPointerMove(e: PointerEvent) {
      if (!inView) return;
      pointer.x = e.clientX - rectLeft;
      pointer.y = e.clientY - rectTop;
      pointer.tnx = (e.clientX / window.innerWidth - 0.5) * 2;
      pointer.tny = (e.clientY / window.innerHeight - 0.5) * 2;
    }

    function onPointerDown(e: PointerEvent) {
      if (!inView) return;
      updateRect();
      const lx = e.clientX - rectLeft;
      const ly = e.clientY - rectTop;
      if (lx < 0 || lx > width || ly < 0 || ly > height) return;
      waves.push({ x: lx, y: ly, r: 0, alpha: 1 });
      if (waves.length > 3) waves.shift();
    }

    function onLeave() {
      pointer.x = -999;
      pointer.y = -999;
      pointer.tnx = 0;
      pointer.tny = 0;
    }

    function drawFrame(ts: number) {
      if (!ctx || !running) return;
      if (!reduced && inView) rafId = requestAnimationFrame(drawFrame);

      // Smooth 30 FPS pacing: visually buttery for slow drift, halves GPU blur work
      if (!reduced && lastDraw && ts - lastDraw < 31) return;
      lastDraw = ts;

      const dt = lastTs ? Math.min(0.06, (ts - lastTs) / 1000) : 0.032;
      lastTs = ts;
      time += dt;

      const lerp = 1 - Math.exp(-5 * dt);
      pointer.nx += (pointer.tnx - pointer.nx) * lerp;
      pointer.ny += (pointer.tny - pointer.ny) * lerp;

      for (let i = waves.length - 1; i >= 0; i--) {
        waves[i].r += 440 * dt;
        waves[i].alpha *= Math.pow(0.18, dt);
        if (waves[i].alpha < 0.03) waves.splice(i, 1);
      }

      ctx.clearRect(0, 0, width, height);

      // Drifting ambient stars (single fillStyle, globalAlpha only)
      ctx.fillStyle = '#F5F6F8';
      for (const st of stars) {
        const sx = ((st.x * width + pointer.nx * -16 * st.depth) % width + width) % width;
        const sy =
          ((st.y * height - time * 1000 * st.speed + pointer.ny * -12 * st.depth) % height +
            height) %
          height;
        ctx.globalAlpha = st.a * (0.65 + 0.35 * Math.sin(time * 2.0 + st.x * 40));
        ctx.fillRect(sx, sy, st.r, st.r);
      }

      const cx = width * 0.5 + pointer.nx * 14;
      const cy = height * 0.5 + pointer.ny * 10;
      const isField = variant === 'field';

      ctx.font = '11px "JetBrains Mono", monospace';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';

      const stepX = isField ? 36 : compact ? 28 : 26;
      const stepY = isField ? 32 : compact ? 24 : 22;
      const hasWaves = waves.length > 0;
      const ptrActive = pointer.x > -500;
      const hoverR2 = 150 * 150;

      ctx.fillStyle = '#E2E5EC';

      for (let y = stepY * 0.5; y <= height; y += stepY) {
        const dy = y - cy;
        const cosY = Math.cos(dy * 0.022 - time * 0.95);
        const pyDiff = y - pointer.y;
        const pyDiff2 = pyDiff * pyDiff;

        for (let x = stepX * 0.5; x <= width; x += stepX) {
          const dx = x - cx;
          const wave = Math.sin(dx * 0.02 + time * 1.35) * cosY;
          const base = 0.22 + (wave * 0.5 + 0.5) * 0.22;

          let hover = 0;
          let pushX = 0;
          let pushY = 0;
          if (ptrActive && pyDiff2 < hoverR2) {
            const pxDiff = x - pointer.x;
            const d2 = pxDiff * pxDiff + pyDiff2;
            if (d2 < hoverR2 && d2 > 0.01) {
              const md = Math.sqrt(d2);
              hover = (1 - md / 150) * 0.9;
              if (md < 125) {
                const push = ((125 - md) / 125) * 9;
                pushX = (pxDiff / md) * push;
                pushY = (pyDiff / md) * push;
              }
            }
          }

          let shockBoost = 0;
          if (hasWaves) {
            for (const w of waves) {
              const wx = x - w.x;
              const wy = y - w.y;
              const wd = Math.sqrt(wx * wx + wy * wy);
              const band = Math.abs(wd - w.r);
              if (band < 48 && wd > 0.01) {
                const str = (1 - band / 48) * w.alpha;
                if (str > shockBoost) shockBoost = str;
                pushX += (wx / wd) * str * 11;
                pushY += (wy / wd) * str * 11;
              }
            }
          }

          const intensity = Math.min(1, base + hover + shockBoost);
          if (intensity < 0.14) continue;

          const idx = Math.min(glyphs.length - 1, (intensity * glyphs.length) | 0);
          ctx.globalAlpha =
            hover > 0.2 || shockBoost > 0.2
              ? Math.min(0.95, 0.34 + (hover > shockBoost ? hover : shockBoost))
              : Math.min(0.26, intensity * 0.4);

          ctx.fillText(glyphs[idx], x + pushX, y + pushY);
        }
      }
      ctx.globalAlpha = 1;
    }

    function start() {
      if (running || !inView) return;
      running = true;
      lastTs = 0;
      lastDraw = 0;
      rafId = requestAnimationFrame(drawFrame);
    }

    function stop() {
      running = false;
      cancelAnimationFrame(rafId);
    }

    const observer = new IntersectionObserver(
      (entries) => {
        inView = entries[0]?.isIntersecting ?? true;
        if (inView) {
          updateRect();
          if (reduced) drawFrame(0);
          else start();
        } else {
          stop();
        }
      },
      { threshold: 0.01 }
    );

    resize();
    observer.observe(canvas);
    window.addEventListener('resize', resize, { passive: true });
    window.addEventListener('scroll', updateRect, { passive: true });
    window.addEventListener('pointermove', onPointerMove, { passive: true });
    window.addEventListener('pointerdown', onPointerDown, { passive: true });
    document.addEventListener('mouseleave', onLeave);

    return () => {
      stop();
      observer.disconnect();
      window.removeEventListener('resize', resize);
      window.removeEventListener('scroll', updateRect);
      window.removeEventListener('pointermove', onPointerMove);
      window.removeEventListener('pointerdown', onPointerDown);
      document.removeEventListener('mouseleave', onLeave);
    };
  }, [compact, variant]);

  return (
    <canvas
      ref={canvasRef}
      aria-hidden="true"
      className={`pointer-events-none block h-full w-full ${className}`}
    />
  );
}
