import { useEffect, useState } from 'react';
import { motion, useMotionValue, useSpring } from 'framer-motion';

export function CustomCursor() {
  const [enabled, setEnabled] = useState(false);
  const [label, setLabel] = useState<string | null>(null);
  const [active, setActive] = useState(false);
  const [visible, setVisible] = useState(false);

  const rawX = useMotionValue(-100);
  const rawY = useMotionValue(-100);

  const dotX = useSpring(rawX, { stiffness: 900, damping: 45, mass: 0.2 });
  const dotY = useSpring(rawY, { stiffness: 900, damping: 45, mass: 0.2 });
  const ringX = useSpring(rawX, { stiffness: 260, damping: 28, mass: 0.45 });
  const ringY = useSpring(rawY, { stiffness: 260, damping: 28, mass: 0.45 });

  useEffect(() => {
    const finePointer = window.matchMedia('(pointer: fine)');
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)');
    if (!finePointer.matches || reduced.matches) return;
    setEnabled(true);

    const onMove = (e: PointerEvent) => {
      rawX.set(e.clientX);
      rawY.set(e.clientY);
      setVisible(true);

      const target = (e.target as HTMLElement | null)?.closest<HTMLElement>(
        '[data-cursor], a, button, [role="tab"]'
      );
      if (target) {
        setActive(true);
        setLabel(target.dataset.cursor ?? null);
      } else {
        setActive(false);
        setLabel(null);
      }
    };

    const onLeave = () => setVisible(false);

    window.addEventListener('pointermove', onMove, { passive: true });
    document.addEventListener('mouseleave', onLeave);
    return () => {
      window.removeEventListener('pointermove', onMove);
      document.removeEventListener('mouseleave', onLeave);
    };
  }, [rawX, rawY]);

  if (!enabled) return null;

  return (
    <div className="pointer-events-none fixed inset-0 z-[100]" aria-hidden="true">
      {/* Subtle atmospheric cursor glow following pointer */}
      <motion.div
        style={{ x: ringX, y: ringY }}
        animate={{ opacity: visible ? 1 : 0 }}
        transition={{ duration: 0.25 }}
        className="fixed -left-36 -top-36 h-72 w-72 rounded-full bg-[radial-gradient(circle,rgba(226,229,236,0.065),transparent_65%)]"
      />

      {/* Outer precision ring */}
      <motion.div
        style={{ x: ringX, y: ringY }}
        animate={{
          opacity: visible ? 1 : 0,
          scale: label ? 1 : active ? 1.55 : 1,
          width: label ? 'auto' : 30,
          height: label ? 28 : 30,
        }}
        transition={{ type: 'spring', stiffness: 360, damping: 28 }}
        className={`fixed -translate-x-1/2 -translate-y-1/2 rounded-full border flex items-center justify-center ${
          label
            ? 'border-[#E2E5EC]/40 bg-[#12151C]/90 px-3 backdrop-blur-md text-[10px] font-mono-tech uppercase tracking-[0.14em] text-[#E2E5EC]'
            : 'border-[#E2E5EC]/35 bg-transparent'
        }`}
      >
        {label}
      </motion.div>

      {/* Crisp center dot */}
      <motion.div
        style={{ x: dotX, y: dotY }}
        animate={{ opacity: visible && !label ? 1 : 0, scale: active ? 0.5 : 1 }}
        transition={{ duration: 0.15 }}
        className="fixed -left-1 -top-1 h-2 w-2 rounded-full bg-[#E2E5EC]"
      />
    </div>
  );
}
