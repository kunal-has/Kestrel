import { type ReactNode, useRef } from 'react';
import { motion, useMotionValue, useSpring } from 'framer-motion';

interface MagneticButtonProps {
  href: string;
  children: ReactNode;
  variant?: 'primary' | 'secondary';
  className?: string;
  external?: boolean;
  cursorLabel?: string;
}

export function MagneticButton({
  href,
  children,
  variant = 'primary',
  className = '',
  external = false,
  cursorLabel,
}: MagneticButtonProps) {
  const ref = useRef<HTMLAnchorElement>(null);
  const x = useMotionValue(0);
  const y = useMotionValue(0);
  const sx = useSpring(x, { stiffness: 320, damping: 20, mass: 0.35 });
  const sy = useSpring(y, { stiffness: 320, damping: 20, mass: 0.35 });

  function handleMove(e: React.PointerEvent<HTMLAnchorElement>) {
    if (e.pointerType !== 'mouse' || !ref.current) return;
    const rect = ref.current.getBoundingClientRect();
    x.set((e.clientX - (rect.left + rect.width / 2)) * 0.24);
    y.set((e.clientY - (rect.top + rect.height / 2)) * 0.24);
  }

  function handleLeave() {
    x.set(0);
    y.set(0);
  }

  const base =
    variant === 'primary'
      ? 'bg-[#E2E5EC] text-[#101218] hover:bg-[#EEF0F6] border border-[#E2E5EC]'
      : 'bg-[#191D26] text-[#F2F4F8] hover:bg-[#262C38] border border-[#2E3444] hover:border-[#475066]';

  return (
    <motion.a
      ref={ref}
      href={href}
      target={external ? '_blank' : undefined}
      rel={external ? 'noreferrer' : undefined}
      onPointerMove={handleMove}
      onPointerLeave={handleLeave}
      data-cursor={cursorLabel}
      style={{ x: sx, y: sy }}
      whileTap={{ scale: 0.96 }}
      className={`group relative inline-flex items-center justify-center gap-2 overflow-hidden rounded-full px-6 py-3 text-sm font-semibold transition-colors ${base} ${className}`}
    >
      <span className="pointer-events-none absolute inset-0 -translate-x-full bg-[linear-gradient(105deg,transparent_25%,rgba(255,255,255,0.4)_50%,transparent_75%)] transition-transform duration-700 group-hover:translate-x-full" />
      <span className="relative z-10 inline-flex items-center gap-2">{children}</span>
    </motion.a>
  );
}
