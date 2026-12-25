import { useEffect, useRef } from 'react';

interface Shockwave {
  x: number;
  y: number;
  r: number;
  alpha: number;
}

/**
 * Interactive ASCII glyph sphere (. : + = # / \) with drifting starfield.
 * - Hover: glyphs smoothly part & brighten toward white.
 * - Click anywhere: emits a silky concentric shockwave ripple across the sphere.
 */
export function SculpturalField({ className = '' }: { className?: string }) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const glyphs = ['.', ':', '+', '=', '#', '/', '\\', '-'];
    let width = 0;
    let height = 0;
    let rafId = 0;
    let time = 0;

    const pointer = { x: -999, y: -999, nx: 0, ny: 0, tnx: 0, tny: 0 };
    const waves: Shockwave[] = [];

    const stars = Array.from({ length: 110 }, (_, i) => ({
      x: ((i * 73.137) % 100) / 100,
      y: ((i * 41.913 + 17) % 100) / 100,
      r: i % 5 === 0 ? 1.4 : i % 3 === 0 ? 0.95 : 0.6,
      a: 0.14 + ((i * 29) % 48) / 100,
      speed: 0.004 + (i % 6) * 0.0018,
      depth: 0.35 + (i % 4) * 0.24,
    }));

    function resize() {
      const parent = canvas!.parentElement;
      if (!parent) return;
      width = parent.clientWidth;
      height = parent.clientHeight;
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      canvas!.width = Math.max(1, Math.floor(width * dpr));
      canvas!.height = Math.max(1, Math.floor(height * dpr));
      ctx!.setTransform(dpr, 0, 0, dpr, 0, 0);
    }

    function onPointerMove(e: PointerEvent) {
      const rect = canvas!.getBoundingClientRect();
      pointer.x = e.clientX - rect.left;
      pointer.y = e.clientY - rect.top;
      pointer.tnx = (e.clientX / window.innerWidth - 0.5) * 2;
      pointer.tny = (e.clientY / window.innerHeight - 0.5) * 2;
    }

    function onPointerDown(e: PointerEvent) {
      const rect = canvas!.getBoundingClientRect();
      waves.push({
        x: e.clientX - rect.left,
        y: e.clientY - rect.top,
        r: 0,
        alpha: 1,
      });
      if (waves.length > 4) waves.shift();
    }

    function onLeave() {
      pointer.x = -999;
      pointer.y = -999;
      pointer.tnx = 0;
      pointer.tny = 0;
    }

    function frame() {
      if (!ctx) return;
      time += 0.016;
      pointer.nx += (pointer.tnx - pointer.nx) * 0.055;
      pointer.ny += (pointer.tny - pointer.ny) * 0.055;

      // Advance click shockwaves
      for (let i = waves.length - 1; i >= 0; i--) {
        waves[i].r += 8.5;
        waves[i].alpha *= 0.962;
        if (waves[i].alpha < 0.03) waves.splice(i, 1);
      }

      ctx.clearRect(0, 0, width, height);

      // Drifting monochrome starfield
      for (const st of stars) {
        const sx = ((st.x * width + pointer.nx * -22 * st.depth) % width + width) % width;
        const sy =
          ((st.y * height - time * 18 * st.speed * 100 + pointer.ny * -16 * st.depth) % height +
            height) %
          height;
        const tw = 0.6 + 0.4 * Math.sin(time * 2.1 + st.x * 40);
        ctx.fillStyle = `rgba(245, 246, 248, ${st.a * tw})`;
        ctx.beginPath();
        ctx.arc(sx, sy, st.r, 0, Math.PI * 2);
        ctx.fill();
      }

      const cx = width * 0.5 + pointer.nx * 18;
      const cy = height * 0.5 + pointer.ny * 12;
      const breathe = 1 + Math.sin(time * 1.1) * 0.028;
      const radius = Math.min(width * 0.26, height * 0.36, 285) * breathe;

      // Atmospheric halo
      const halo = ctx.createRadialGradient(
        cx - radius * 0.14,
        cy - radius * 0.22,
        radius * 0.05,
        cx,
        cy,
        radius * 1.6
      );
      halo.addColorStop(0, 'rgba(225, 230, 242, 0.1)');
      halo.addColorStop(0.5, 'rgba(70, 76, 92, 0.045)');
      halo.addColorStop(1, 'rgba(5, 5, 7, 0)');
      ctx.fillStyle = halo;
      ctx.beginPath();
      ctx.arc(cx, cy, radius * 1.6, 0, Math.PI * 2);
      ctx.fill();

      // Slowly rotating outer orbital shimmer ring + orbiting dot
      ctx.strokeStyle = 'rgba(255, 255, 255, 0.08)';
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.arc(cx, cy, radius * 1.14, 0, Math.PI * 2);
      ctx.stroke();

      const orbitAngle = time * 0.45;
      ctx.strokeStyle = 'rgba(255, 255, 255, 0.42)';
      ctx.lineWidth = 1.25;
      ctx.beginPath();
      ctx.arc(cx, cy, radius * 1.14, orbitAngle, orbitAngle + Math.PI * 0.42);
      ctx.stroke();

      const dotX = cx + Math.cos(orbitAngle + Math.PI * 0.42) * radius * 1.14;
      const dotY = cy + Math.sin(orbitAngle + Math.PI * 0.42) * radius * 1.14;
      ctx.fillStyle = 'rgba(255,255,255,0.9)';
      ctx.beginPath();
      ctx.arc(dotX, dotY, 2.2, 0, Math.PI * 2);
      ctx.fill();

      // Interactive ASCII glyph sphere (. : + = # / \ -)
      ctx.font = '11px "JetBrains Mono", monospace';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';

      const stepX = 22;
      const stepY = 18;
      const startX = Math.max(0, Math.floor((cx - radius * 1.2) / stepX) * stepX);
      const endX = Math.min(width, cx + radius * 1.2);
      const startY = Math.max(0, Math.floor((cy - radius * 1.2) / stepY) * stepY);
      const endY = Math.min(height, cy + radius * 1.2);

      for (let y = startY; y <= endY; y += stepY) {
        for (let x = startX; x <= endX; x += stepX) {
          const dx = x - cx;
          const dy = y - cy;
          const d = Math.hypot(dx, dy);
          if (d > radius * 1.06) continue;

          const sphere = Math.max(0, 1 - d / radius);
          const wave = Math.sin(dx * 0.028 + time * 1.6) * Math.cos(dy * 0.026 - time * 1.1);
          const rim = Math.max(0, (dx * 0.5 - dy * 0.6) / radius);

          const md = Math.hypot(x - pointer.x, y - pointer.y);
          const hover = md < 145 ? (1 - md / 145) * 0.95 : 0;

          let shockBoost = 0;
          let shockPushX = 0;
          let shockPushY = 0;
          for (const w of waves) {
            const wd = Math.hypot(x - w.x, y - w.y);
            const band = Math.abs(wd - w.r);
            if (band < 48 && wd > 0.01) {
              const str = (1 - band / 48) * w.alpha;
              shockBoost = Math.max(shockBoost, str);
              shockPushX += ((x - w.x) / wd) * str * 14;
              shockPushY += ((y - w.y) / wd) * str * 14;
            }
          }

          const intensity = Math.min(
            1,
            sphere * (0.28 + rim * 0.62 + wave * 0.22) + hover + shockBoost
          );
          if (intensity < 0.14) continue;

          const idx = Math.min(glyphs.length - 1, Math.floor(intensity * glyphs.length));
          const push = md < 130 && md > 0.01 ? ((130 - md) / 130) * 12 : 0;
          const px = (md > 0.01 ? x + ((x - pointer.x) / md) * push : x) + shockPushX;
          const py = (md > 0.01 ? y + ((y - pointer.y) / md) * push : y) + shockPushY;

          ctx.fillStyle =
            hover > 0.2 || shockBoost > 0.2
              ? `rgba(255, 255, 255, ${Math.min(1, 0.4 + Math.max(hover, shockBoost))})`
              : `rgba(226, 229, 236, ${Math.min(0.58, intensity * 0.6)})`;

          ctx.fillText(glyphs[idx], px, py);
        }
      }

      if (!reduced) rafId = requestAnimationFrame(frame);
    }

    resize();
    frame();
    window.addEventListener('resize', resize);
    window.addEventListener('pointermove', onPointerMove, { passive: true });
    window.addEventListener('pointerdown', onPointerDown, { passive: true });
    document.addEventListener('mouseleave', onLeave);

    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener('resize', resize);
      window.removeEventListener('pointermove', onPointerMove);
      window.removeEventListener('pointerdown', onPointerDown);
      document.removeEventListener('mouseleave', onLeave);
    };
  }, []);

  return (
    <canvas
      ref={canvasRef}
      aria-hidden="true"
      className={`pointer-events-none block h-full w-full ${className}`}
    />
  );
}
