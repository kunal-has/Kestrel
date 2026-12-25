import { useRef } from 'react';
import {
  motion,
  useAnimationFrame,
  useMotionValue,
  useScroll,
  useSpring,
  useTransform,
  useVelocity,
} from 'framer-motion';
import { MARQUEE_ITEMS } from '../data/kestrelData';

function wrap(min: number, max: number, v: number) {
  const range = max - min;
  return ((((v - min) % range) + range) % range) + min;
}

export function SeriesMarquee() {
  const baseX = useMotionValue(0);
  const { scrollY } = useScroll();
  const scrollVelocity = useVelocity(scrollY);
  const smoothVelocity = useSpring(scrollVelocity, { damping: 50, stiffness: 360 });
  const velocityFactor = useTransform(smoothVelocity, [0, 1200], [0, 4], { clamp: false });
  const direction = useRef(1);

  useAnimationFrame((_, delta) => {
    let moveBy = direction.current * -1.4 * (delta / 1000);
    const vf = velocityFactor.get();
    if (vf < 0) direction.current = -1;
    else if (vf > 0) direction.current = 1;
    moveBy += direction.current * moveBy * Math.min(Math.abs(vf), 3.5);
    baseX.set(baseX.get() + moveBy);
  });

  const x = useTransform(baseX, (v) => `${wrap(-50, 0, v)}%`);

  const row = [...MARQUEE_ITEMS, ...MARQUEE_ITEMS];

  return (
    <section
      aria-label="Supported Lenovo series and highlights"
      className="relative overflow-hidden border-y border-[#232834] bg-[#12151C]/70 py-5"
    >
      <motion.div style={{ x }} className="flex w-max items-center gap-8 whitespace-nowrap will-change-transform">
        {row.map((item, idx) => (
          <div key={`${item}-${idx}`} className="flex items-center gap-8">
            <span className="font-display text-sm font-semibold tracking-[0.22em] text-[#9CA4B5] sm:text-base">
              {item}
            </span>
            <span className="h-1.5 w-1.5 rounded-full bg-[#475066]" aria-hidden="true" />
          </div>
        ))}
      </motion.div>
    </section>
  );
}
