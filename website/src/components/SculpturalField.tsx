import { useEffect, useRef } from 'react';

/**
 * Fullscreen sculptural dark monochrome silk/sphere + starfield canvas
 * directly inspired by the "ABSTRACT" and "InSpace" references.
 * Responds fluidly to the user's normal OS cursor with zero custom cursor overlay.
 */
export function SculpturalField({ className = '' }: { className?: string }) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    let width = 0;
    let height = 0;
    let rafId = 0;
    let time = 0;

    const mouse = { x: 0, y: 0, tx: 0, ty: 0 };

    // Deterministic ambient dust/starfield particles
    const stars = Array.from({ length: 130 }, (_, i) => ({
      x: ((i * 73.137) % 100) / 100,
      y: ((i * 41.913 + 17) % 100) / 100,
      r: (i % 5 === 0 ? 1.45 : i % 3 === 0 ? 1.0 : 0.65),
      a: 0.14 + ((i * 29) % 55) / 100,
      speed: 0.004 + (i % 7) * 0.0018,
      depth: 0.4 + (i % 4) * 0.25,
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
      mouse.tx = (e.clientX / window.innerWidth - 0.5) * 2;
      mouse.ty = (e.clientY / window.innerHeight - 0.5) * 2;
    }

    function drawSphereSilk(cx: number, cy: number, radius: number, t: number) {
      if (!ctx) return;

      // Subtle atmospheric halo behind sculptural mass
      const halo = ctx.createRadialGradient(
        cx - radius * 0.18,
        cy - radius * 0.25,
        radius * 0.05,
        cx,
        cy,
        radius * 1.65
      );
      halo.addColorStop(0, 'rgba(210, 214, 224, 0.11)');
      halo.addColorStop(0.45, 'rgba(90, 96, 110, 0.06)');
      halo.addColorStop(1, 'rgba(5, 5, 7, 0)');
      ctx.fillStyle = halo;
      ctx.beginPath();
      ctx.arc(cx, cy, radius * 1.65, 0, Math.PI * 2);
      ctx.fill();

      // Organic sculpted dark monochrome ribbon layers
      const layers = 44;
      for (let l = 0; l < layers; l++) {
        const u = (l / (layers - 1)) * 2 - 1; // -1..1 latitude
        const latR = Math.sqrt(Math.max(0, 1 - u * u)) * radius;
        const yBase = cy + u * radius * 0.88;

        ctx.beginPath();
        const segs = 76;
        let maxLit = 0;
        for (let s = 0; s <= segs; s++) {
          const theta = (s / segs) * Math.PI * 2;
          const ripple =
            Math.sin(theta * 3 + u * 4.2 + t * 0.9 + mouse.x * 1.2) * 0.085 +
            Math.cos(theta * 5 - u * 3.1 - t * 0.65 + mouse.y * 0.9) * 0.048 +
            Math.sin(theta * 2 + t * 0.5) * 0.04;
          const rr = latR * (1 + ripple);
          const px = cx + Math.cos(theta) * rr + mouse.x * 14 * u;
          const py = yBase + Math.sin(theta) * rr * 0.26 + mouse.y * 10 * (1 - Math.abs(u));
          if (s === 0) ctx.moveTo(px, py);
          else ctx.lineTo(px, py);

          const lit = Math.max(0, -u * 0.55 + Math.cos(theta - 0.9) * 0.45);
          if (lit > maxLit) maxLit = lit;
        }

        // Dramatic soft monochrome silk fill + rim edge highlight
        const alphaBase = 0.04 + (1 - Math.abs(u)) * 0.08;
        ctx.fillStyle = `rgba(18, 20, 26, ${alphaBase + 0.14})`;
        ctx.fill();

        const rimShade = Math.round(95 + maxLit * 145);
        const rimAlpha = 0.06 + Math.pow(maxLit, 1.8) * 0.28;
        ctx.strokeStyle = `rgba(${rimShade}, ${rimShade + 3}, ${Math.min(255, rimShade + 8)}, ${rimAlpha})`;
        ctx.lineWidth = l % 4 === 0 ? 1.15 : 0.7;
        ctx.stroke();
      }

      // Signature sculptural crescent highlight arc (echoing NatGeo moon + InSpace eclipse)
      const rimGrad = ctx.createLinearGradient(
        cx - radius * 0.6,
        cy - radius,
        cx + radius * 0.85,
        cy + radius * 0.85
      );
      rimGrad.addColorStop(0, 'rgba(255, 255, 255, 0)');
      rimGrad.addColorStop(0.28, 'rgba(255, 255, 255, 0.42)');
      rimGrad.addColorStop(0.55, 'rgba(255, 255, 255, 0.08)');
      rimGrad.addColorStop(1, 'rgba(255, 255, 255, 0)');

      ctx.strokeStyle = rimGrad;
      ctx.lineWidth = 1.25;
      ctx.beginPath();
      ctx.arc(cx, cy, radius * 1.14, -Math.PI * 0.78, Math.PI * 0.12);
      ctx.stroke();
    }

    function frame() {
      if (!ctx) return;
      time += 0.012;
      mouse.x += (mouse.tx - mouse.x) * 0.045;
      mouse.y += (mouse.ty - mouse.y) * 0.045;

      ctx.clearRect(0, 0, width, height);

      // Drifting monochrome starfield
      for (const st of stars) {
        const px = ((st.x * width + mouse.x * -22 * st.depth) % width + width) % width;
        const py =
          ((st.y * height - time * 16 * st.speed * 100 + mouse.y * -18 * st.depth) % height +
            height) %
          height;
        const twinkle = 0.65 + 0.35 * Math.sin(time * 1.9 + st.x * 40);
        ctx.fillStyle = `rgba(245, 246, 248, ${st.a * twinkle})`;
        ctx.beginPath();
        ctx.arc(px, py, st.r, 0, Math.PI * 2);
        ctx.fill();
      }

      const radius = Math.min(width * 0.25, height * 0.33, 250);
      drawSphereSilk(width * 0.5 + mouse.x * 16, height * 0.49 + mouse.y * 12, radius, time);

      if (!reduced) rafId = requestAnimationFrame(frame);
    }

    resize();
    frame();
    window.addEventListener('resize', resize);
    window.addEventListener('pointermove', onPointerMove, { passive: true });

    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener('resize', resize);
      window.removeEventListener('pointermove', onPointerMove);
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
