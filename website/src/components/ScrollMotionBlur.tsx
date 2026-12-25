import { useEffect, useRef } from 'react';

interface ScrollMotionBlurProps {
  velocityRef: React.MutableRefObject<number>;
}

/**
 * Lightweight optical motion-blur vignette driven by scroll velocity.
 * Animates only GPU-composited opacity & transform — zero scroll jitter.
 */
export function ScrollMotionBlur({ velocityRef }: ScrollMotionBlurProps) {
  const topRef = useRef<HTMLDivElement>(null);
  const bottomRef = useRef<HTMLDivElement>(null);
  const streakRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduced) return;

    let rafId = 0;
    let smooth = 0;
    let lastOp = '';

    function tick() {
      const target = Math.min(1, Math.abs(velocityRef.current) / 38);
      velocityRef.current *= 0.86;
      smooth += (target - smooth) * 0.18;
      if (smooth < 0.002) smooth = 0;

      const op = smooth.toFixed(3);
      if (op !== lastOp) {
        lastOp = op;
        if (topRef.current) topRef.current.style.opacity = op;
        if (bottomRef.current) bottomRef.current.style.opacity = op;
        if (streakRef.current) {
          streakRef.current.style.opacity = (smooth * 0.42).toFixed(3);
          streakRef.current.style.transform = `scaleY(${(1 + smooth * 0.035).toFixed(3)})`;
        }
      }

      rafId = requestAnimationFrame(tick);
    }

    rafId = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(rafId);
  }, [velocityRef]);

  return (
    <div className="pointer-events-none fixed inset-0 z-30 overflow-hidden" aria-hidden="true">
      <div
        ref={topRef}
        style={{ opacity: 0 }}
        className="motion-edge-top absolute left-0 right-0 top-0 h-28 will-change-[opacity]"
      />
      <div
        ref={bottomRef}
        style={{ opacity: 0 }}
        className="motion-edge-bottom absolute bottom-0 left-0 right-0 h-28 will-change-[opacity]"
      />
      <div
        ref={streakRef}
        style={{ opacity: 0 }}
        className="absolute inset-0 bg-[linear-gradient(90deg,transparent_0%,rgba(255,255,255,0.035)_20%,transparent_48%,rgba(255,255,255,0.03)_76%,transparent_100%)] will-change-[opacity,transform]"
      />
    </div>
  );
}
