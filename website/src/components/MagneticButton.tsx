import { type ReactNode, useRef } from 'react';
import { motion, useMotionValue, useSpring } from 'framer-motion';

interface MagneticButtonProps {
  href: string;
  children: ReactNode;
  variant?: 'outline' | 'solid';
}

export function MagneticButton({ href, children, variant = 'outline' }: MagneticButtonProps) {
  const ref = useRef<HTMLAnchorElement>(null);
  const rectRef = useRef<DOMRect | null>(null);
  const x = useMotionValue(0);
  const y = useMotionValue(0);
  const sx = useSpring(x, { stiffness: 320, damping: 22, mass: 0.3 });
  const sy = useSpring(y, { stiffness: 320, damping: 22, mass: 0.3 });

  function onEnter(e: React.PointerEvent<HTMLAnchorElement>) {
    if (e.pointerType !== 'mouse' || !ref.current) return;
    rectRef.current = ref.current.getBoundingClientRect();
  }

  function onMove(e: React.PointerEvent<HTMLAnchorElement>) {
    if (e.pointerType !== 'mouse' || !rectRef.current) return;
    const r = rectRef.current;
    x.set((e.clientX - (r.left + r.width / 2)) * 0.26);
    y.set((e.clientY - (r.top + r.height / 2)) * 0.26);
  }

  const style =
    variant === 'solid'
      ? 'optic-bloom bg-white text-[#070709] hover:bg-white/92 font-medium'
      : 'glass-pill text-white hover:bg-white/15';

  return (
    <motion.a
      ref={ref}
      href={href}
      onPointerEnter={onEnter}
      onPointerMove={onMove}
      onPointerLeave={() => {
        rectRef.current = null;
        x.set(0);
        y.set(0);
      }}
      style={{ x: sx, y: sy }}
      whileTap={{ scale: 0.94 }}
      className={`group relative inline-flex items-center justify-center overflow-hidden rounded-full px-8 py-3.5 font-mono-tech text-[11px] uppercase tracking-[0.2em] transition-colors duration-200 will-change-transform ${style}`}
    >
      <span className="pointer-events-none absolute inset-0 -translate-x-full bg-[linear-gradient(105deg,transparent_20%,rgba(255,255,255,0.38)_50%,transparent_80%)] transition-transform duration-700 group-hover:translate-x-full" />
      <span className="relative z-10">{children}</span>
    </motion.a>
  );
}
