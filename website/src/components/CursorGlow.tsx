import { useEffect, useRef } from 'react';

/**
 * Subtle ambient spotlight that follows the pointer.
 * Disabled automatically on touch devices and prefers-reduced-motion.
 */
export function CursorGlow() {
  const glowRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (typeof window === 'undefined') return;
    const coarse = window.matchMedia('(pointer: coarse)').matches;
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (coarse || reduced) return;

    let rafId = 0;
    let visible = false;
    let tx = window.innerWidth * 0.5;
    let ty = window.innerHeight * 0.5;
    let gx = tx;
    let gy = ty;

    function onMove(e: PointerEvent) {
      tx = e.clientX;
      ty = e.clientY;
      if (!visible) {
        visible = true;
        gx = tx;
        gy = ty;
        if (glowRef.current) glowRef.current.style.opacity = '1';
      }
    }

    function onLeave() {
      visible = false;
      if (glowRef.current) glowRef.current.style.opacity = '0';
    }

    function tick() {
      rafId = requestAnimationFrame(tick);
      if (!visible) return;

      gx += (tx - gx) * 0.12;
      gy += (ty - gy) * 0.12;

      if (glowRef.current) {
        glowRef.current.style.transform = `translate3d(${(gx - 230).toFixed(1)}px, ${(gy - 230).toFixed(1)}px, 0)`;
      }
    }

    window.addEventListener('pointermove', onMove, { passive: true });
    document.addEventListener('pointerleave', onLeave, { passive: true });
    rafId = requestAnimationFrame(tick);

    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener('pointermove', onMove);
      document.removeEventListener('pointerleave', onLeave);
    };
  }, []);

  return (
    <div
      ref={glowRef}
      aria-hidden="true"
      style={{
        opacity: 0,
        width: 460,
        height: 460,
        background:
          'radial-gradient(circle, rgba(234, 230, 220, 0.085) 0%, rgba(229, 223, 211, 0.03) 38%, transparent 72%)',
      }}
      className="pointer-events-none fixed left-0 top-0 z-20 transition-opacity duration-300 will-change-transform"
    />
  );
}
