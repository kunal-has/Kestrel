import { type ReactNode, useRef } from 'react';
import { motion, useMotionValue, useSpring } from 'framer-motion';

interface GlassPanelProps {
  children: ReactNode;
  className?: string;
  /** Maximum tilt degrees (back/front 3D push under cursor). */
  maxTilt?: number;
  /** Slight forward/back scale lift on hover. */
  lift?: number;
}

const REDUCED_MOTION =
  typeof window !== 'undefined' &&
  window.matchMedia('(prefers-reduced-motion: reduce)').matches;

/**
 * Interactive 3D frosted glass pane.
 * Caches layout bounds on pointerenter (zero reflow on move) and translates the
 * specular sheen on the GPU compositor thread (zero parent repaint).
 */
export function GlassPanel({
  children,
  className = '',
  maxTilt = 5.5,
  lift = 1.016,
}: GlassPanelProps) {
  const ref = useRef<HTMLDivElement>(null);
  const sheenRef = useRef<HTMLDivElement>(null);
  const rectRef = useRef<DOMRect | null>(null);

  const rx = useMotionValue(0);
  const ry = useMotionValue(0);
  const sc = useMotionValue(1);

  const springCfg = { stiffness: 220, damping: 26, mass: 0.4 };
  const srx = useSpring(rx, springCfg);
  const sry = useSpring(ry, springCfg);
  const ssc = useSpring(sc, springCfg);

  function onPointerEnter(e: React.PointerEvent<HTMLDivElement>) {
    if (e.pointerType !== 'mouse' || REDUCED_MOTION || !ref.current) return;
    rectRef.current = ref.current.getBoundingClientRect();
    sc.set(lift);
  }

  function onPointerMove(e: React.PointerEvent<HTMLDivElement>) {
    if (e.pointerType !== 'mouse' || REDUCED_MOTION) return;
    const r = rectRef.current;
    if (!r || r.width === 0 || r.height === 0) return;

    const lx = e.clientX - r.left;
    const ly = e.clientY - r.top;
    const dx = lx / r.width - 0.5;
    const dy = ly / r.height - 0.5;

    rx.set(dy * maxTilt * 2);
    ry.set(-dx * maxTilt * 2);

    if (sheenRef.current) {
      sheenRef.current.style.transform = `translate3d(${lx.toFixed(0)}px, ${ly.toFixed(0)}px, 0)`;
    }
  }

  function onPointerLeave() {
    rectRef.current = null;
    rx.set(0);
    ry.set(0);
    sc.set(1);
  }

  function onPointerDown(e: React.PointerEvent<HTMLDivElement>) {
    if (e.pointerType !== 'mouse' || REDUCED_MOTION) return;
    sc.set(0.992);
  }

  function onPointerUp(e: React.PointerEvent<HTMLDivElement>) {
    if (e.pointerType !== 'mouse' || REDUCED_MOTION) return;
    sc.set(lift);
  }

  return (
    <div style={{ perspective: 1100 }}>
      <motion.div
        ref={ref}
        onPointerEnter={onPointerEnter}
        onPointerMove={onPointerMove}
        onPointerLeave={onPointerLeave}
        onPointerDown={onPointerDown}
        onPointerUp={onPointerUp}
        style={{
          rotateX: srx,
          rotateY: sry,
          scale: ssc,
        }}
        className={`glass-sheen will-change-transform ${className}`}
      >
        <div ref={sheenRef} className="glass-sheen-layer" aria-hidden="true" />
        {children}
      </motion.div>
    </div>
  );
}
