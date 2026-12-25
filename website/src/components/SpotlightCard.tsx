import { type ReactNode, useRef } from 'react';
import { motion, useMotionValue, useSpring } from 'framer-motion';

interface SpotlightCardProps {
  children: ReactNode;
  className?: string;
  tilt?: boolean;
  cursorLabel?: string;
}

export function SpotlightCard({
  children,
  className = '',
  tilt = false,
  cursorLabel,
}: SpotlightCardProps) {
  const ref = useRef<HTMLDivElement>(null);
  const rotateX = useMotionValue(0);
  const rotateY = useMotionValue(0);
  const smoothX = useSpring(rotateX, { stiffness: 260, damping: 24 });
  const smoothY = useSpring(rotateY, { stiffness: 260, damping: 24 });

  function handlePointerMove(e: React.PointerEvent<HTMLDivElement>) {
    const el = ref.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const y = e.clientY - rect.top;
    el.style.setProperty('--mx', `${x}px`);
    el.style.setProperty('--my', `${y}px`);

    if (tilt && e.pointerType === 'mouse') {
      const px = (x / rect.width) - 0.5;
      const py = (y / rect.height) - 0.5;
      rotateY.set(px * 6);
      rotateX.set(-py * 6);
    }
  }

  function handlePointerLeave() {
    rotateX.set(0);
    rotateY.set(0);
  }

  return (
    <motion.div
      ref={ref}
      onPointerMove={handlePointerMove}
      onPointerLeave={handlePointerLeave}
      data-cursor={cursorLabel}
      style={
        tilt
          ? {
              rotateX: smoothX,
              rotateY: smoothY,
              transformPerspective: 1000,
              transformStyle: 'preserve-3d',
            }
          : undefined
      }
      className={`spotlight-card ${className}`}
    >
      {children}
    </motion.div>
  );
}
