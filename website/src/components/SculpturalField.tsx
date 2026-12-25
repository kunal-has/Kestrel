import { useEffect, useRef } from 'react';

/**
 * Interactive ASCII glyph sphere (. : + = # / \) layered subtly over a soft
 * monochrome silk halo & drifting stars — parts smoothly around the cursor.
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

    const stars = Array.from({ length: 95 }, (_, i) => ({
      x: ((i * 73.137) % 100) / 100,
      y: ((i * 41.913 + 17) % 100) / 100,
      r: i % 5 === 0 ? 1.35 : i % 3 === 0 ? 0.9 : 0.6,
      a: 0.12 + ((i * 29) % 45) / 100,
      speed: 0.003 + (i % 6) * 0.0014,
      depth: 0.35 + (i % 4) * 0.22,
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

    function onLeave() {
      pointer.x = -999;
      pointer.y = -999;
      pointer.tnx = 0;
      pointer.tny = 0;
    }

    function frame() {
      if (!ctx) return;
      time += 0.013;
      pointer.nx += (pointer.tnx - pointer.nx) * 0.045;
      pointer.ny += (pointer.tny - pointer.ny) * 0.045;

      ctx.clearRect(0, 0, width, height);

      // Quiet drifting monochrome dust/starfield
      for (const st of stars) {
        const sx = ((st.x * width + pointer.nx * -18 * st.depth) % width + width) % width;
        const sy =
          ((st.y * height - time * 14 * st.speed * 100 + pointer.ny * -14 * st.depth) % height +
            height) %
          height;
        const tw = 0.65 + 0.35 * Math.sin(time * 1.6 + st.x * 40);
        ctx.fillStyle = `rgba(245, 246, 248, ${st.a * tw})`;
        ctx.beginPath();
        ctx.arc(sx, sy, st.r, 0, Math.PI * 2);
        ctx.fill();
      }

      const cx = width * 0.5 + pointer.nx * 14;
      const cy = height * 0.5 + pointer.ny * 10;
      const radius = Math.min(width * 0.25, height * 0.35, 270);

      // Soft monochrome atmospheric halo behind the ASCII sphere
      const halo = ctx.createRadialGradient(
        cx - radius * 0.14,
        cy - radius * 0.22,
        radius * 0.06,
        cx,
        cy,
        radius * 1.55
      );
      halo.addColorStop(0, 'rgba(215, 220, 232, 0.09)');
      halo.addColorStop(0.5, 'rgba(70, 76, 92, 0.04)');
      halo.addColorStop(1, 'rgba(5, 5, 7, 0)');
      ctx.fillStyle = halo;
      ctx.beginPath();
      ctx.arc(cx, cy, radius * 1.55, 0, Math.PI * 2);
      ctx.fill();

      // Clean sculptural crescent rim arc framing the ASCII mass
      const arcGrad = ctx.createLinearGradient(
        cx - radius * 0.7,
        cy - radius,
        cx + radius * 0.9,
        cy + radius * 0.8
      );
      arcGrad.addColorStop(0, 'rgba(255,255,255,0)');
      arcGrad.addColorStop(0.32, 'rgba(255,255,255,0.34)');
      arcGrad.addColorStop(0.65, 'rgba(255,255,255,0.06)');
      arcGrad.addColorStop(1, 'rgba(255,255,255,0)');
      ctx.strokeStyle = arcGrad;
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.arc(cx, cy, radius * 1.08, -Math.PI * 0.8, Math.PI * 0.14);
      ctx.stroke();

      // Interactive ASCII glyph sphere (. : + = # / \ -) that parts & glows on cursor hover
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
          const wave = Math.sin(dx * 0.024 + time * 1.2) * Math.cos(dy * 0.024 - time * 0.9);
          const rim = Math.max(0, (dx * 0.48 - dy * 0.58) / radius);

          const md = Math.hypot(x - pointer.x, y - pointer.y);
          const hover = md < 130 ? (1 - md / 130) * 0.9 : 0;

          const intensity = Math.min(1, sphere * (0.28 + rim * 0.62 + wave * 0.18) + hover);
          if (intensity < 0.14) continue;

          const idx = Math.min(glyphs.length - 1, Math.floor(intensity * glyphs.length));
          const push = md < 120 && md > 0.01 ? ((120 - md) / 120) * 10 : 0;
          const px = md > 0.01 ? x + ((x - pointer.x) / md) * push : x;
          const py = md > 0.01 ? y + ((y - pointer.y) / md) * push : y;

          ctx.fillStyle =
            hover > 0.25
              ? `rgba(255, 255, 255, ${Math.min(0.95, 0.35 + hover)})`
              : `rgba(226, 229, 236, ${Math.min(0.55, intensity * 0.58)})`;

          ctx.fillText(glyphs[idx], px, py);
        }
      }

      if (!reduced) rafId = requestAnimationFrame(frame);
    }

    resize();
    frame();
    window.addEventListener('resize', resize);
    window.addEventListener('pointermove', onPointerMove, { passive: true });
    document.addEventListener('mouseleave', onLeave);

    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener('resize', resize);
      window.removeEventListener('pointermove', onPointerMove);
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
