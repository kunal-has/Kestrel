import { useEffect } from 'react';
import { motion, useMotionValue, useSpring } from 'framer-motion';

/** Subtle non-intrusive ambient light tracking the pointer (no ring, no dot). */
export function CustomCursor() {
  const rawX = useMotionValue(-400);
  const rawY = useMotionValue(-400);
  const glowX = useSpring(rawX, { stiffness: 180, damping: 32, mass: 0.6 });
  const glowY = useSpring(rawY, { stiffness: 180, damping: 32, mass: 0.6 });

  useEffect(() => {
    const fine = window.matchMedia('(pointer: fine)');
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)');
    if (!fine.matches || reduced.matches) return;

    const onMove = (e: PointerEvent) => {
      rawX.set(e.clientX);
      rawY.set(e.clientY);
    };
    const onLeave = () => {
      rawX.set(-400);
      rawY.set(-400);
    };

    window.addEventListener('pointermove', onMove, { passive: true });
    document.addEventListener('mouseleave', onLeave);
    return () => {
      window.removeEventListener('pointermove', onMove);
      document.removeEventListener('mouseleave', onLeave);
    };
  }, [rawX, rawY]);

  return (
    <div className="pointer-events-none fixed inset-0 z-30 overflow-hidden" aria-hidden="true">
      <motion.div
        style={{ x: glowX, y: glowY }}
        className="fixed -left-56 -top-56 h-[28rem] w-[28rem] rounded-full bg-[radial-gradient(circle,rgba(226,229,236,0.038),transparent_65%)]"
      />
    </div>
  );
}
