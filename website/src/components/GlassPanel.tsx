import { type ReactNode, useRef } from 'react';
import { motion, useMotionValue, useSpring } from 'framer-motion';

interface GlassPanelProps {
  children: ReactNode;
  className?: string;
  /** Maximum tilt degrees (back/front 3D push under cursor). */
  maxTilt?: number;
  /** Slight forward/back scale lift on hover. */
  lift?: number;
  /** Disable hover tilt on touch/reduced-motion automatically. */
}

/**
 * Interactive 3D frosted glass pane.
 * Gently rocks back/front toward the cursor with spring physics and glides a soft
 * specular highlight across the glass surface — zero React re-renders, GPU-only transforms.
 */
export function GlassPanel({
  children,
  className = '',
  maxTilt = 5.5,
  lift = 1.016,
}: GlassPanelProps) {
  const ref = useRef<HTMLDivElement>(null);
  const rx = useMotionValue(0);
  const ry = useMotionValue(0);
  const tz = useMotionValue(0);
  const sc = useMotionValue(1);

  const springCfg = { stiffness: 210, damping: 24, mass: 0.45 };
  const srx = useSpring(rx, springCfg);
  const sry = useSpring(ry, springCfg);
  const stz = useSpring(tz, springCfg);
  const ssc = useSpring(sc, springCfg);

  function onPointerMove(e: React.PointerEvent<HTMLDivElement>) {
    if (e.pointerType !== 'mouse' || !ref.current) return;
    if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const r = ref.current.getBoundingClientRect();
    const px = (e.clientX - r.left) / r.width;
    const py = (e.clientY - r.top) / r.height;
    const dx = px - 0.5;
    const dy = py - 0.5;

    // Cursor side presses back into the glass; opposite edge comes forward
    rx.set(dy * maxTilt * 2);
    ry.set(-dx * maxTilt * 2);
    tz.set(16);
    sc.set(lift);

    ref.current.style.setProperty('--gx', `${(px * 100).toFixed(1)}%`);
    ref.current.style.setProperty('--gy', `${(py * 100).toFixed(1)}%`);
  }

  function onPointerLeave() {
    rx.set(0);
    ry.set(0);
    tz.set(0);
    sc.set(1);
  }

  function onPointerDown(e: React.PointerEvent<HTMLDivElement>) {
    if (e.pointerType !== 'mouse') return;
    tz.set(-10);
    sc.set(0.992);
  }

  function onPointerUp(e: React.PointerEvent<HTMLDivElement>) {
    if (e.pointerType !== 'mouse') return;
    tz.set(16);
    sc.set(lift);
  }

  return (
    <div style={{ perspective: 1100 }}>
      <motion.div
        ref={ref}
        onPointerMove={onPointerMove}
        onPointerLeave={onPointerLeave}
        onPointerDown={onPointerDown}
        onPointerUp={onPointerUp}
        style={{
          rotateX: srx,
          rotateY: sry,
          z: stz,
          scale: ssc,
          transformStyle: 'preserve-3d',
        }}
        className={`glass-sheen will-change-transform ${className}`}
      >
        <div className="glass-sheen-layer" aria-hidden="true" />
        {children}
      </motion.div>
    </div>
  );
}
