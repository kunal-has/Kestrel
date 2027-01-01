import { useEffect, useRef } from 'react';
import { motion, useInView } from 'framer-motion';
import {
  PORTABLE_DOWNLOAD_URL,
  PORTABLE_SIZE,
  SETUP_DOWNLOAD_URL,
  SETUP_SIZE,
  VERSION,
} from '../data/content';

/**
 * Full-bleed hero canvas with Kestrel emblem and subtle background particles.
 * Pauses automatically when off-screen.
 */
export function Hero() {
  const sectionRef = useRef<HTMLElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const inView = useInView(sectionRef, { amount: 0.05 });
  const inViewRef = useRef(inView);
  inViewRef.current = inView;

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d', { alpha: false });
    if (!ctx) return;

    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    let width = 0;
    let height = 0;
    let rafId = 0;
    let time = 0;
    let lastTs = 0;

    const pointer = { x: 0.5, y: 0.42, tx: 0.5, ty: 0.42 };

    // Fluid spring-physics state for clicking the Kestrel emblem
    const fluid = {
      cx: 0,
      cy: 0,
      radius: 140,
      rot: 0,
      rotVel: 0,
      scale: 1,
      scaleVel: 0,
      flash: 0,
      hover: 0,
      isHover: false,
      ripples: [] as { startedAt: number; delay: number }[],
    };

    // Preload Kestrel's real 512x512 metallic chrome emblem for the hero mist
    const emblemImg = new Image();
    let emblemReady = false;
    emblemImg.onload = () => {
      emblemReady = true;
    };
    emblemImg.src = './icon-512.png';

    interface Mote {
      x: number;
      y: number;
      r: number;
      vx: number;
      vy: number;
      phase: number;
      alpha: number;
    }

    let motes: Mote[] = [];

    function seedMotes() {
      const count = Math.min(95, Math.max(42, Math.floor((width * height) / 16000)));
      motes = Array.from({ length: count }, (_, i) => {
        const s = (n: number) => {
          const v = Math.sin(i * 127.1 + n * 311.7) * 43758.5453;
          return v - Math.floor(v);
        };
        return {
          x: s(1),
          y: s(2),
          r: 0.6 + s(3) * 1.4,
          vx: (s(4) - 0.5) * 0.008,
          vy: -0.003 - s(5) * 0.007,
          phase: s(6) * Math.PI * 2,
          alpha: 0.14 + s(7) * 0.48,
        };
      });
    }

    function resize() {
      const parent = canvas!.parentElement;
      if (!parent) return;
      width = parent.clientWidth;
      height = parent.clientHeight;
      const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
      canvas!.width = Math.floor(width * dpr);
      canvas!.height = Math.floor(height * dpr);
      canvas!.style.width = `${width}px`;
      canvas!.style.height = `${height}px`;
      ctx!.setTransform(dpr, 0, 0, dpr, 0, 0);
      seedMotes();
    }

    function onPointerMove(e: PointerEvent) {
      if (!width || !height) return;
      const rect = canvas!.getBoundingClientRect();
      const lx = e.clientX - rect.left;
      const ly = e.clientY - rect.top;
      pointer.tx = lx / width;
      pointer.ty = ly / height;
      const dist = Math.hypot(lx - fluid.cx, ly - fluid.cy);
      fluid.isHover = dist <= fluid.radius * 1.18;
      if (sectionRef.current) {
        sectionRef.current.style.cursor = fluid.isHover ? 'pointer' : '';
      }
    }

    function onPointerDown(e: PointerEvent) {
      const target = e.target as HTMLElement | null;
      if (target?.closest('a, button')) return;
      if (!width || !height) return;
      const rect = canvas!.getBoundingClientRect();
      const lx = e.clientX - rect.left;
      const ly = e.clientY - rect.top;
      const dist = Math.hypot(lx - fluid.cx, ly - fluid.cy);
      if (dist <= fluid.radius * 1.35) {
        // Trigger silky viscous spin, elastic jelly bloom, mist flash & twin liquid shockwaves
        fluid.rotVel += 4.2;
        fluid.scaleVel -= 1.65;
        fluid.flash = 1.0;
        const now = performance.now();
        fluid.ripples.push({ startedAt: now, delay: 0 });
        fluid.ripples.push({ startedAt: now, delay: 140 });
        if (fluid.ripples.length > 6) fluid.ripples.splice(0, 2);

        // Gently swirl nearby starlight motes outward
        for (let i = 0; i < motes.length; i++) {
          const m = motes[i];
          const mx = m.x * width - fluid.cx;
          const my = m.y * height - fluid.cy;
          const d = Math.hypot(mx, my) + 1;
          if (d < fluid.radius * 2.6) {
            const kick = (1 - d / (fluid.radius * 2.6)) * 0.045;
            m.vx += (mx / d) * kick - (my / d) * kick * 0.6;
            m.vy += (my / d) * kick + (mx / d) * kick * 0.6;
          }
        }
      }
    }

    function drawKestrelEmblem(
      cx: number,
      cy: number,
      radius: number,
      glowAlpha: number,
      rot: number,
      scale: number,
      flash: number
    ) {
      // Soft atmospheric backlit halo behind Kestrel's real chrome icon
      const haloBoost = 1 + flash * 0.55 + fluid.hover * 0.18;
      const halo = ctx!.createRadialGradient(
        cx,
        cy,
        radius * 0.12,
        cx,
        cy,
        radius * (2.4 + flash * 0.45)
      );
      halo.addColorStop(0, `rgba(244, 239, 229, ${(0.24 * glowAlpha * haloBoost).toFixed(3)})`);
      halo.addColorStop(0.32, `rgba(214, 206, 192, ${(0.1 * glowAlpha * haloBoost).toFixed(3)})`);
      halo.addColorStop(0.68, `rgba(140, 134, 124, ${(0.03 * glowAlpha).toFixed(3)})`);
      halo.addColorStop(1, 'rgba(18, 18, 17, 0)');
      ctx!.fillStyle = halo;
      ctx!.beginPath();
      ctx!.arc(cx, cy, radius * (2.4 + flash * 0.45), 0, Math.PI * 2);
      ctx!.fill();

      // Twin expanding liquid light rings triggered on click
      const now = performance.now();
      for (let i = fluid.ripples.length - 1; i >= 0; i--) {
        const rp = fluid.ripples[i];
        const age = (now - rp.startedAt - rp.delay) / 1000;
        if (age < 0) continue;
        if (age > 1.35) {
          fluid.ripples.splice(i, 1);
          continue;
        }
        const t = age / 1.35;
        const eased = 1 - Math.pow(1 - t, 3);
        const rRing = radius * (0.95 + eased * 1.9);
        const alpha = (1 - t) * (1 - t) * 0.42;
        ctx!.save();
        ctx!.strokeStyle = `rgba(234, 230, 220, ${alpha.toFixed(3)})`;
        ctx!.lineWidth = 1.4 - t * 0.9;
        ctx!.beginPath();
        ctx!.arc(cx, cy, rRing, 0, Math.PI * 2);
        ctx!.stroke();
        ctx!.restore();
      }

      if (emblemReady) {
        const size = radius * 2.35;
        ctx!.save();
        ctx!.translate(cx, cy);
        ctx!.rotate(rot);
        ctx!.scale(scale, scale);
        // 'screen' melts the icon's pure black backdrop seamlessly into #121211 mist
        ctx!.globalCompositeOperation = 'screen';
        ctx!.globalAlpha = Math.min(1, (0.78 + flash * 0.22 + fluid.hover * 0.08) * glowAlpha);
        ctx!.drawImage(emblemImg, -size * 0.5, -size * 0.5, size, size);
        ctx!.restore();
      }
    }

    function draw(ts: number) {
      rafId = requestAnimationFrame(draw);
      if (!inViewRef.current || width === 0 || height === 0) return;

      const dt = lastTs ? Math.min(0.05, (ts - lastTs) / 1000) : 0.016;
      lastTs = ts;
      if (!reduced) time += dt;

      // Smooth inertial pointer follow
      pointer.x += (pointer.tx - pointer.x) * 0.045;
      pointer.y += (pointer.ty - pointer.y) * 0.045;

      // Base warm matte charcoal void
      ctx!.fillStyle = '#121211';
      ctx!.fillRect(0, 0, width, height);

      // Slow volumetric mist plumes (warm parchment haze)
      const driftX = (pointer.x - 0.5) * width * 0.08;
      const driftY = (pointer.y - 0.5) * height * 0.06;

      const isMobile = width < 640;
      const cx = width * (isMobile ? 0.5 : 0.52) + driftX + Math.sin(time * 0.28) * (isMobile ? 8 : 18);
      const cy = height * (isMobile ? 0.36 : 0.41) + driftY + Math.cos(time * 0.22) * (isMobile ? 6 : 12);

      const fog1 = ctx!.createRadialGradient(cx, cy, 10, cx, cy, Math.max(width, height) * 0.58);
      fog1.addColorStop(0, 'rgba(226, 220, 208, 0.14)');
      fog1.addColorStop(0.32, 'rgba(182, 175, 162, 0.065)');
      fog1.addColorStop(0.7, 'rgba(30, 29, 27, 0.02)');
      fog1.addColorStop(1, 'rgba(18, 18, 17, 0)');
      ctx!.fillStyle = fog1;
      ctx!.fillRect(0, 0, width, height);

      // Secondary asymmetric mist veil
      const fog2x = width * 0.34 - driftX * 0.6 + Math.cos(time * 0.19) * 32;
      const fog2y = height * 0.56 - driftY * 0.5;
      const fog2 = ctx!.createRadialGradient(fog2x, fog2y, 10, fog2x, fog2y, width * 0.45);
      fog2.addColorStop(0, 'rgba(205, 198, 186, 0.065)');
      fog2.addColorStop(1, 'rgba(18, 18, 17, 0)');
      ctx!.fillStyle = fog2;
      ctx!.fillRect(0, 0, width, height);

      // Real Kestrel chrome emblem emerging through the mist with fluid click/tap physics
      const emblemR = Math.min(width, height) * (isMobile ? 0.28 : 0.23);
      fluid.cx = cx;
      fluid.cy = cy;
      fluid.radius = emblemR;

      // Viscous rotational damping + elastic spring scale
      if (!reduced) {
        fluid.rot += fluid.rotVel * dt;
        fluid.rotVel *= Math.pow(0.08, dt);
        const targetScale = fluid.isHover ? 1.035 : 1.0;
        const springF = (targetScale - fluid.scale) * 120;
        fluid.scaleVel = (fluid.scaleVel + springF * dt) * Math.pow(0.008, dt);
        fluid.scale += fluid.scaleVel * dt;
        fluid.flash *= Math.pow(0.06, dt);
        fluid.hover += ((fluid.isHover ? 1 : 0) - fluid.hover) * 0.1;
      }

      const breath = 0.92 + 0.08 * Math.sin(time * 0.9);
      drawKestrelEmblem(cx, cy, emblemR, breath, fluid.rot, fluid.scale, fluid.flash);

      // Drifting warm starlight dust motes (gently damp back to calm drift after swirl)
      for (let i = 0; i < motes.length; i++) {
        const m = motes[i];
        if (!reduced) {
          m.x = (m.x + m.vx * dt + 1) % 1;
          m.y = (m.y + m.vy * dt + 1) % 1;
          m.vx *= Math.pow(0.55, dt);
          m.vy += (-0.005 - m.vy) * 0.6 * dt;
        }
        const px = m.x * width + driftX * (0.25 + m.r * 0.25);
        const py = m.y * height + driftY * (0.25 + m.r * 0.25);
        const twinkle = 0.55 + 0.45 * Math.sin(time * 1.4 + m.phase);
        ctx!.fillStyle = `rgba(234, 230, 220, ${(m.alpha * twinkle).toFixed(3)})`;
        ctx!.beginPath();
        ctx!.arc(px, py, m.r, 0, Math.PI * 2);
        ctx!.fill();
      }

      // Bottom fade gradient so foreground text stays readable
      const bottomFade = ctx!.createLinearGradient(0, height * 0.55, 0, height);
      bottomFade.addColorStop(0, 'rgba(18, 18, 17, 0)');
      bottomFade.addColorStop(1, 'rgba(18, 18, 17, 0.96)');
      ctx!.fillStyle = bottomFade;
      ctx!.fillRect(0, height * 0.55, width, height * 0.45);
    }

    resize();
    rafId = requestAnimationFrame(draw);

    window.addEventListener('resize', resize, { passive: true });
    window.addEventListener('pointermove', onPointerMove, { passive: true });
    const sec = sectionRef.current;
    sec?.addEventListener('pointerdown', onPointerDown, { passive: true });
    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener('resize', resize);
      window.removeEventListener('pointermove', onPointerMove);
      sec?.removeEventListener('pointerdown', onPointerDown);
    };
  }, []);

  return (
    <section
      id="top"
      ref={sectionRef}
      className="relative flex min-h-[100svh] w-full flex-col justify-between overflow-hidden border-b border-[#EAE6DC]/12 bg-[#121211] pt-14"
    >
      {/* Full-bleed atmospheric volumetric mist + starlight canvas */}
      <canvas
        ref={canvasRef}
        aria-hidden="true"
        className="pointer-events-none absolute inset-0 h-full w-full"
      />

      {/* Top corner info */}
      <div className="relative z-10 mx-auto flex w-full max-w-[1440px] items-start justify-between px-4 pt-6 sm:px-8 sm:pt-8 lg:px-12">
        <motion.p
          initial={{ opacity: 0, y: 6 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.7, ease: [0.22, 1, 0.36, 1] }}
          className="max-w-[230px] font-mono-tech text-[9.5px] uppercase leading-[1.6] tracking-[0.14em] text-[#EAE6DC]/65"
        >
          Native hardware control for Lenovo laptops. Built in Rust.
        </motion.p>

        <motion.div
          initial={{ opacity: 0, y: 6 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.7, delay: 0.08, ease: [0.22, 1, 0.36, 1] }}
          className="hidden text-right font-mono-tech text-[9.5px] uppercase leading-[1.65] tracking-[0.16em] text-[#EAE6DC]/60 sm:block"
        >
          <div>10–15 MB IDLE RAM</div>
          <div>NVAPI + EC FAN TABLES</div>
          <div>60 HZ RGB &amp; WHITE FX</div>
          <div>WINDOWS 10 / 11 X64</div>
        </motion.div>
      </div>

      {/* Bottom hero title and download buttons */}
      <div className="relative z-10 mx-auto flex w-full max-w-[1440px] flex-col items-start justify-between gap-7 px-4 pb-20 pt-20 sm:px-8 sm:pb-24 lg:flex-row lg:items-end lg:gap-8 lg:px-12 lg:pb-16 lg:pt-24">
        <motion.div
          initial={{ opacity: 0, y: 18 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.85, ease: [0.22, 1, 0.36, 1] }}
        >
          <h1 className="font-display text-[clamp(3.1rem,8.8vw,7.4rem)] uppercase leading-[0.88] text-[#EAE6DC]">
            KESTREL
            <br />
            FOR LENOVO
          </h1>
          <p className="mt-5 font-mono-tech text-[10.5px] uppercase tracking-[0.2em] text-[#847F76]">
            Lightweight Lenovo Vantage &amp; Afterburner alternative
          </p>
        </motion.div>

        <motion.div
          initial={{ opacity: 0, y: 14 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.85, delay: 0.14, ease: [0.22, 1, 0.36, 1] }}
          className="flex w-full flex-col items-start gap-3 sm:w-auto lg:items-end"
        >
          <div className="font-mono-tech text-[11px] uppercase tracking-[0.2em] text-[#EAE6DC]/80">
            RELEASE v{VERSION} · STANDALONE
          </div>
          <div className="flex w-full flex-wrap items-center gap-2.5 sm:w-auto">
            <a href={SETUP_DOWNLOAD_URL} className="btn-ivory flex-1 px-6 py-3.5 sm:flex-none">
              Download Setup · {SETUP_SIZE}
            </a>
            <a href={PORTABLE_DOWNLOAD_URL} className="btn-outline flex-1 px-5 py-3.5 sm:flex-none">
              Portable · {PORTABLE_SIZE}
            </a>
          </div>
        </motion.div>
      </div>
    </section>
  );
}
