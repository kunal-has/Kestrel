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
 * cursor parting, and click shockwaves. Auto-pauses off-screen.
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
    let rafId = 0;
    let running = false;
    let inView = true;
    let lastTs = 0;
    let time = 0;

    const pointer = { x: -999, y: -999, nx: 0, ny: 0, tnx: 0, tny: 0 };
    const waves: Shockwave[] = [];

    const starCount = compact ? 55 : 85;
    const stars = Array.from({ length: starCount }, (_, i) => ({
      x: ((i * 73.137) % 100) / 100,
      y: ((i * 41.913 + 17) % 100) / 100,
      r: i % 5 === 0 ? 1.25 : 0.75,
      a: 0.14 + ((i * 29) % 42) / 100,
      speed: 0.003 + (i % 6) * 0.0014,
      depth: 0.35 + (i % 4) * 0.2,
    }));

    function resize() {
      const parent = canvas!.parentElement;
      if (!parent) return;
      width = parent.clientWidth;
      height = parent.clientHeight;
      const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
      canvas!.width = Math.max(1, Math.floor(width * dpr));
      canvas!.height = Math.max(1, Math.floor(height * dpr));
      ctx!.setTransform(dpr, 0, 0, dpr, 0, 0);
    }

    function onPointerMove(e: PointerEvent) {
      const rect = canvas!.getBoundingClientRect();
      if (rect.bottom < 0 || rect.top > window.innerHeight) return;
      pointer.x = e.clientX - rect.left;
      pointer.y = e.clientY - rect.top;
      pointer.tnx = (e.clientX / window.innerWidth - 0.5) * 2;
      pointer.tny = (e.clientY / window.innerHeight - 0.5) * 2;
    }

    function onPointerDown(e: PointerEvent) {
      const rect = canvas!.getBoundingClientRect();
      if (
        e.clientY < rect.top ||
        e.clientY > rect.bottom ||
        e.clientX < rect.left ||
        e.clientX > rect.right
      ) {
        return;
      }
      waves.push({
        x: e.clientX - rect.left,
        y: e.clientY - rect.top,
        r: 0,
        alpha: 1,
      });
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
      const dt = lastTs ? Math.min(0.05, (ts - lastTs) / 1000) : 0.016;
      lastTs = ts;
      time += dt;

      const lerp = 1 - Math.exp(-4.5 * dt);
      pointer.nx += (pointer.tnx - pointer.nx) * lerp;
      pointer.ny += (pointer.tny - pointer.ny) * lerp;

      for (let i = waves.length - 1; i >= 0; i--) {
        waves[i].r += 460 * dt;
        waves[i].alpha *= Math.pow(0.18, dt);
        if (waves[i].alpha < 0.03) waves.splice(i, 1);
      }

      ctx.clearRect(0, 0, width, height);

      // Drifting ambient stars
      for (const st of stars) {
        const sx = ((st.x * width + pointer.nx * -18 * st.depth) % width + width) % width;
        const sy =
          ((st.y * height - time * 1100 * st.speed + pointer.ny * -14 * st.depth) % height +
            height) %
          height;
        const tw = 0.65 + 0.35 * Math.sin(time * 2.0 + st.x * 40);
        ctx.fillStyle = `rgba(245, 246, 248, ${st.a * tw})`;
        ctx.fillRect(sx, sy, st.r * 1.3, st.r * 1.3);
      }

      const cx = width * 0.5 + pointer.nx * 14;
      const cy = height * 0.5 + pointer.ny * 10;
      const isField = variant === 'field';

      const breathe = 1 + Math.sin(time * 1.15) * 0.025;
      const maxR = compact ? 225 : 275;
      const radius = Math.min(width * 0.25, height * (compact ? 0.43 : 0.36), maxR) * breathe;

      if (!isField) {
        // Soft radial glow behind ASCII sphere
        const halo = ctx.createRadialGradient(
          cx - radius * 0.14,
          cy - radius * 0.2,
          radius * 0.05,
          cx,
          cy,
          radius * 1.5
        );
        halo.addColorStop(0, 'rgba(225, 230, 242, 0.085)');
        halo.addColorStop(0.55, 'rgba(70, 76, 92, 0.035)');
        halo.addColorStop(1, 'rgba(5, 5, 7, 0)');
        ctx.fillStyle = halo;
        ctx.beginPath();
        ctx.arc(cx, cy, radius * 1.5, 0, Math.PI * 2);
        ctx.fill();

        // Orbiting shimmer arc + dot
        ctx.strokeStyle = 'rgba(255, 255, 255, 0.08)';
        ctx.lineWidth = 1;
        ctx.beginPath();
        ctx.arc(cx, cy, radius * 1.12, 0, Math.PI * 2);
        ctx.stroke();

        const orbitAngle = time * 0.42;
        ctx.strokeStyle = 'rgba(255, 255, 255, 0.4)';
        ctx.lineWidth = 1.2;
        ctx.beginPath();
        ctx.arc(cx, cy, radius * 1.12, orbitAngle, orbitAngle + Math.PI * 0.38);
        ctx.stroke();

        const dotX = cx + Math.cos(orbitAngle + Math.PI * 0.38) * radius * 1.12;
        const dotY = cy + Math.sin(orbitAngle + Math.PI * 0.38) * radius * 1.12;
        ctx.fillStyle = 'rgba(255,255,255,0.9)';
        ctx.beginPath();
        ctx.arc(dotX, dotY, 2.1, 0, Math.PI * 2);
        ctx.fill();
      }

      // Interactive ASCII glyph field (. : + = # / \ -)
      ctx.font = '11px "JetBrains Mono", monospace';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';

      const stepX = isField ? 30 : compact ? 25 : 23;
      const stepY = isField ? 26 : compact ? 21 : 19;
      const startX = isField ? stepX * 0.5 : Math.max(0, Math.floor((cx - radius * 1.15) / stepX) * stepX);
      const endX = isField ? width : Math.min(width, cx + radius * 1.15);
      const startY = isField ? stepY * 0.5 : Math.max(0, Math.floor((cy - radius * 1.15) / stepY) * stepY);
      const endY = isField ? height : Math.min(height, cy + radius * 1.15);

      for (let y = startY; y <= endY; y += stepY) {
        for (let x = startX; x <= endX; x += stepX) {
          const dx = x - cx;
          const dy = y - cy;
          const d = Math.hypot(dx, dy);
          if (!isField && d > radius * 1.04) continue;

          const wave = Math.sin(dx * 0.02 + time * 1.35) * Math.cos(dy * 0.022 - time * 0.95);
          const base = isField
            ? 0.22 + (wave * 0.5 + 0.5) * 0.22
            : Math.max(0, 1 - d / radius) * (0.28 + Math.max(0, (dx * 0.48 - dy * 0.58) / radius) * 0.6 + wave * 0.2);

          const md = Math.hypot(x - pointer.x, y - pointer.y);
          const hover = md < 155 ? (1 - md / 155) * 0.92 : 0;

          let shockBoost = 0;
          let shockPushX = 0;
          let shockPushY = 0;
          for (const w of waves) {
            const wd = Math.hypot(x - w.x, y - w.y);
            const band = Math.abs(wd - w.r);
            if (band < 48 && wd > 0.01) {
              const str = (1 - band / 48) * w.alpha;
              if (str > shockBoost) shockBoost = str;
              shockPushX += ((x - w.x) / wd) * str * 12;
              shockPushY += ((y - w.y) / wd) * str * 12;
            }
          }

          const intensity = Math.min(1, base + hover + shockBoost);
          if (intensity < 0.14) continue;

          const idx = Math.min(glyphs.length - 1, Math.floor(intensity * glyphs.length));
          const push = md < 130 && md > 0.01 ? ((130 - md) / 130) * 10 : 0;
          const px = (md > 0.01 ? x + ((x - pointer.x) / md) * push : x) + shockPushX;
          const py = (md > 0.01 ? y + ((y - pointer.y) / md) * push : y) + shockPushY;

          ctx.fillStyle =
            hover > 0.2 || shockBoost > 0.2
              ? `rgba(255,255,255,${Math.min(0.96, 0.34 + Math.max(hover, shockBoost))})`
              : isField
                ? `rgba(226,229,236,${Math.min(0.28, intensity * 0.42)})`
                : `rgba(226,229,236,${Math.min(0.54, intensity * 0.56)})`;

          ctx.fillText(glyphs[idx], px, py);
        }
      }

      if (!reduced && inView) rafId = requestAnimationFrame(drawFrame);
    }

    function start() {
      if (running || !inView) return;
      running = true;
      lastTs = 0;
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
          if (reduced) drawFrame(0);
          else start();
        } else {
          stop();
        }
      },
      { threshold: 0.02 }
    );

    resize();
    observer.observe(canvas);
    window.addEventListener('resize', resize);
    window.addEventListener('pointermove', onPointerMove, { passive: true });
    window.addEventListener('pointerdown', onPointerDown, { passive: true });
    document.addEventListener('mouseleave', onLeave);

    return () => {
      stop();
      observer.disconnect();
      window.removeEventListener('resize', resize);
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
