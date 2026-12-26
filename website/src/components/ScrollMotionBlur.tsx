import { useEffect, useRef } from 'react';

interface ScrollMotionBlurProps {
  velocityRef: React.MutableRefObject<number>;
}

/**
 * Lightweight optical scroll-velocity edge veil.
 * Sleeps at 0% CPU when idle; wakes on scroll and animates GPU opacity only.
 */
export function ScrollMotionBlur({ velocityRef }: ScrollMotionBlurProps) {
  const topRef = useRef<HTMLDivElement>(null);
  const bottomRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;

    let rafId = 0;
    let active = false;
    let smooth = 0;
    let lastOp = '';

    function tick() {
      const target = Math.min(1, Math.abs(velocityRef.current) / 42);
      velocityRef.current *= 0.84;
      smooth += (target - smooth) * 0.2;

      if (smooth < 0.004 && target < 0.004) {
        smooth = 0;
        if (lastOp !== '0') {
          lastOp = '0';
          if (topRef.current) topRef.current.style.opacity = '0';
          if (bottomRef.current) bottomRef.current.style.opacity = '0';
        }
        active = false;
        return;
      }

      const op = smooth.toFixed(3);
      if (op !== lastOp) {
        lastOp = op;
        if (topRef.current) topRef.current.style.opacity = op;
        if (bottomRef.current) bottomRef.current.style.opacity = op;
      }

      rafId = requestAnimationFrame(tick);
    }

    function wake() {
      if (!active) {
        active = true;
        rafId = requestAnimationFrame(tick);
      }
    }

    window.addEventListener('scroll', wake, { passive: true });
    window.addEventListener('wheel', wake, { passive: true });
    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener('scroll', wake);
      window.removeEventListener('wheel', wake);
    };
  }, [velocityRef]);

  return (
    <div className="pointer-events-none fixed inset-0 z-30 overflow-hidden" aria-hidden="true">
      <div
        ref={topRef}
        style={{ opacity: 0 }}
        className="motion-edge-top absolute left-0 right-0 top-0 h-24 will-change-[opacity]"
      />
      <div
        ref={bottomRef}
        style={{ opacity: 0 }}
        className="motion-edge-bottom absolute bottom-0 left-0 right-0 h-24 will-change-[opacity]"
      />
    </div>
  );
}
