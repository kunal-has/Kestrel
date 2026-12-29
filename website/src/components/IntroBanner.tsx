import { useEffect, useRef } from 'react';
import { motion, useInView } from 'framer-motion';

/**
 * Intro summary statement paired with an interactive dot-wave canvas.
 * Automatically pauses when scrolled out of view.
 */
export function IntroBanner() {
  const sectionRef = useRef<HTMLElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const inView = useInView(sectionRef, { amount: 0.05 });
  const inViewRef = useRef(inView);
  inViewRef.current = inView;

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d', { alpha: true });
    if (!ctx) return;

    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    let width = 0;
    let height = 0;
    let rafId = 0;
    let time = 0;
    let lastTs = 0;

    const pointer = { x: -999, y: -999, active: false };

    interface RibbonDot {
      u: number;      // 0..1 across width
      v: number;      // -1..1 across ribbon thickness
      layer: number;  // 0 = ribbon dense core, 1 = scattered outer stars
      size: number;
      alpha: number;
      seed: number;
      yNorm: number;
    }

    let dots: RibbonDot[] = [];

    function buildDots() {
      const ribbonCount = Math.min(1350, Math.max(650, Math.floor(width * 0.95)));
      const starCount = Math.min(180, Math.max(90, Math.floor(width * 0.14)));
      const list: RibbonDot[] = [];

      const hash = (i: number, k: number) => {
        const x = Math.sin(i * 91.3458 + k * 47.153) * 43758.5453;
        return x - Math.floor(x);
      };

      for (let i = 0; i < ribbonCount; i++) {
        // Gaussian-like concentration toward center of ribbon
        const r1 = hash(i, 1);
        const r2 = hash(i, 2);
        const v = (r1 + r2 - 1.0); // -1..1 triangular distribution (dense core)
        list.push({
          u: hash(i, 3),
          v,
          layer: 0,
          size: 0.55 + hash(i, 4) * 1.15,
          alpha: 0.22 + (1 - Math.abs(v)) * 0.62,
          seed: hash(i, 5) * Math.PI * 2,
          yNorm: 0,
        });
      }

      for (let i = 0; i < starCount; i++) {
        const idx = i + 5000;
        list.push({
          u: hash(idx, 1),
          v: 0,
          layer: 1,
          size: 0.8 + hash(idx, 2) * 1.8,
          alpha: 0.25 + hash(idx, 3) * 0.65,
          seed: hash(idx, 4) * Math.PI * 2,
          yNorm: 0.08 + hash(idx, 5) * 0.84,
        });
      }

      dots = list;
    }

    function resize() {
      const parent = canvas!.parentElement;
      if (!parent) return;
      width = parent.clientWidth;
      height = width < 640 ? 220 : 310;
      const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
      canvas!.width = Math.floor(width * dpr);
      canvas!.height = Math.floor(height * dpr);
      canvas!.style.width = `${width}px`;
      canvas!.style.height = `${height}px`;
      ctx!.setTransform(dpr, 0, 0, dpr, 0, 0);
      buildDots();
    }

    function onMove(e: PointerEvent) {
      const rect = canvas!.getBoundingClientRect();
      pointer.x = e.clientX - rect.left;
      pointer.y = e.clientY - rect.top;
      pointer.active = true;
    }

    function onLeave() {
      pointer.active = false;
    }

    function draw(ts: number) {
      rafId = requestAnimationFrame(draw);
      if (!inViewRef.current || width === 0 || height === 0) return;

      const dt = lastTs ? Math.min(0.05, (ts - lastTs) / 1000) : 0.016;
      lastTs = ts;
      if (!reduced) time += dt;

      ctx!.clearRect(0, 0, width, height);

      const midY = height * 0.5;
      const amp = height * 0.2;
      const ribbonH = height * 0.22;
      const repelR = 115;
      const repelR2 = repelR * repelR;

      for (let i = 0; i < dots.length; i++) {
        const d = dots[i];
        let x: number;
        let y: number;
        let alpha = d.alpha;

        if (d.layer === 0) {
          const u = (d.u + time * 0.014) % 1;
          x = u * width;
          // Multi-harmonic sculpted ribbon wave (mimics flowing stippled constellation)
          const w1 = Math.sin(u * Math.PI * 3.1 - time * 0.55);
          const w2 = Math.cos(u * Math.PI * 5.8 + time * 0.35 + d.v * 1.6);
          const pinch = 0.55 + 0.45 * Math.sin(u * Math.PI * 2.4 + time * 0.28);
          y = midY + w1 * amp * 0.65 + w2 * amp * 0.22 + d.v * ribbonH * pinch;
          // Subtle shimmer along the crest
          alpha *= 0.72 + 0.28 * Math.sin(time * 1.8 + d.seed);
        } else {
          x = d.u * width;
          y = d.yNorm * height + Math.sin(time * 0.6 + d.seed) * 4;
          alpha *= 0.55 + 0.45 * Math.sin(time * 1.5 + d.seed);
        }

        // Gentle pointer gravity ripple
        if (pointer.active) {
          const dx = x - pointer.x;
          const dy = y - pointer.y;
          const dist2 = dx * dx + dy * dy;
          if (dist2 < repelR2 && dist2 > 0.1) {
            const dist = Math.sqrt(dist2);
            const force = (1 - dist / repelR) * 26;
            x += (dx / dist) * force;
            y += (dy / dist) * force;
            alpha = Math.min(1, alpha + (1 - dist / repelR) * 0.35);
          }
        }

        ctx!.fillStyle = `rgba(234, 230, 220, ${alpha.toFixed(2)})`;
        ctx!.beginPath();
        ctx!.arc(x, y, d.size, 0, Math.PI * 2);
        ctx!.fill();
      }
    }

    resize();
    rafId = requestAnimationFrame(draw);

    window.addEventListener('resize', resize, { passive: true });
    canvas.addEventListener('pointermove', onMove, { passive: true });
    canvas.addEventListener('pointerleave', onLeave, { passive: true });
    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener('resize', resize);
      canvas.removeEventListener('pointermove', onMove);
      canvas.removeEventListener('pointerleave', onLeave);
    };
  }, []);

  return (
    <section
      ref={sectionRef}
      aria-label="Philosophy"
      className="relative border-b border-[#EAE6DC]/12 bg-[#121211] pt-16 sm:pt-24"
    >
      {/* Intro statement */}
      <div className="mx-auto max-w-[1440px] px-4 sm:px-8 lg:px-12">
        <motion.p
          initial={{ opacity: 0, y: 14 }}
          whileInView={{ opacity: 1, y: 0 }}
          viewport={{ once: true, amount: 0.35 }}
          transition={{ duration: 0.7, ease: [0.22, 1, 0.36, 1] }}
          className="font-mono-tech text-[clamp(0.95rem,1.85vw,1.42rem)] font-normal uppercase leading-[1.6] tracking-[0.04em] text-[#EAE6DC]/90 sm:indent-[14vw]"
        >
          KESTREL REPLACES LENOVO VANTAGE AND MSI AFTERBURNER WITH ONE 10–15 MB NATIVE RUST APP FOR
          EVERY LENOVO LAPTOP.
        </motion.p>
      </div>

      {/* Full-bleed interactive stippled point-cloud ribbon */}
      <div className="relative mt-8 w-full overflow-hidden sm:mt-12">
        <canvas
          ref={canvasRef}
          aria-label="Interactive constellation particle wave"
          className="block w-full cursor-crosshair touch-pan-y"
        />
      </div>
    </section>
  );
}
