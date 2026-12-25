import { useEffect, useRef } from 'react';

/**
 * Interactive dot/ASCII field inspired by creative-dev monochrome portfolios.
 * Reacts smoothly to the user's normal OS cursor (zero custom dot/ring overlay).
 */
export function AsciiField({ className = '' }: { className?: string }) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const chars = ['.', ':', '+', '=', '#', '/', '\\', '-'];
    let width = 0;
    let height = 0;
    let rafId = 0;
    const mouse = { x: -999, y: -999 };
    let t = 0;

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

    function onMove(e: PointerEvent) {
      const rect = canvas!.getBoundingClientRect();
      mouse.x = e.clientX - rect.left;
      mouse.y = e.clientY - rect.top;
    }

    function onLeave() {
      mouse.x = -999;
      mouse.y = -999;
    }

    function draw() {
      if (!ctx) return;
      t += 0.018;
      ctx.clearRect(0, 0, width, height);
      ctx.font = '11px "JetBrains Mono", monospace';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';

      const stepX = 22;
      const stepY = 18;
      const cx = width * 0.52;
      const cy = height * 0.5;
      const radius = Math.min(width, height) * 0.42;

      for (let y = stepY / 2; y < height; y += stepY) {
        for (let x = stepX / 2; x < width; x += stepX) {
          // Sculpt a subtle crescent/sphere silhouette echoing reference photo 2 + 3
          const dx = x - cx;
          const dy = y - cy;
          const d = Math.hypot(dx, dy);
          if (d > radius * 1.15) continue;

          const sphere = Math.max(0, 1 - d / radius);
          const wave = Math.sin(dx * 0.025 + t) * Math.cos(dy * 0.025 - t * 0.8);
          const md = Math.hypot(x - mouse.x, y - mouse.y);
          const hoverBoost = md < 120 ? (1 - md / 120) * 0.85 : 0;

          // Subtle directional shading (brighter rim on top-right like moon/eclipse)
          const rim = Math.max(0, (dx * 0.55 - dy * 0.65) / radius);
          const intensity = Math.min(1, sphere * (0.28 + rim * 0.65 + wave * 0.14) + hoverBoost);
          if (intensity < 0.14) continue;

          const charIdx = Math.min(
            chars.length - 1,
            Math.floor(intensity * chars.length)
          );
          ctx.fillStyle =
            hoverBoost > 0.35
              ? `rgba(242, 244, 248, ${Math.min(0.95, 0.35 + hoverBoost)})`
              : `rgba(226, 229, 236, ${Math.min(0.62, intensity * 0.62)})`;

          const push = md < 110 ? ((110 - md) / 110) * 8 : 0;
          const px = md > 0.01 ? x + ((x - mouse.x) / md) * push : x;
          const py = md > 0.01 ? y + ((y - mouse.y) / md) * push : y;

          ctx.fillText(chars[charIdx], px, py);
        }
      }

      if (!reduced) rafId = requestAnimationFrame(draw);
    }

    resize();
    draw();
    window.addEventListener('resize', resize);
    canvas.parentElement?.addEventListener('pointermove', onMove, { passive: true });
    canvas.parentElement?.addEventListener('pointerleave', onLeave);

    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener('resize', resize);
      canvas.parentElement?.removeEventListener('pointermove', onMove);
      canvas.parentElement?.removeEventListener('pointerleave', onLeave);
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
