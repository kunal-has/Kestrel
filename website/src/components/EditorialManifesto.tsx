import { useRef } from 'react';
import { motion, useScroll, useTransform } from 'framer-motion';

const STATEMENTS = [
  ['11 MB', 'OVER', '520 MB'],
  ['NATIVE RUST', 'OVER', 'ELECTRON'],
  ['SILENCE', 'OVER', 'BLOATWARE'],
  ['CONTROL', 'OVER', 'TELEMETRY'],
];

/**
 * Stepped scroll-shifting manifesto inspired by Yannick Gregoire's brutalist
 * typographic rhythm ("CALM OVER CHAOS").
 */
export function EditorialManifesto() {
  const ref = useRef<HTMLElement>(null);
  const { scrollYProgress } = useScroll({
    target: ref,
    offset: ['start end', 'end start'],
  });

  const shiftEven = useTransform(scrollYProgress, [0, 1], [-36, 36]);
  const shiftOdd = useTransform(scrollYProgress, [0, 1], [36, -36]);

  return (
    <section
      ref={ref}
      aria-label="Design philosophy"
      className="overflow-x-clip border-b border-[#1E232E] bg-[#060709]"
    >
      <div className="mx-auto max-w-[1380px] border-x border-[#1E232E] px-4 py-16 sm:px-8 sm:py-24">
        <div className="mb-10 flex items-center justify-between font-mono-tech text-[11px] uppercase tracking-[0.18em] text-[#5D6577]">
          <span>{'[/>]'} MANIFESTO</span>
          <span>PURE NATIVE ENGINEERING</span>
        </div>

        <div className="space-y-4 sm:space-y-5">
          {STATEMENTS.map(([left, mid, right], idx) => (
            <motion.div
              key={left}
              style={{ x: idx % 2 === 0 ? shiftEven : shiftOdd }}
              className="grid grid-cols-[1fr_auto_1fr] items-baseline gap-3 border-b border-[#1E232E] pb-4 will-change-transform sm:gap-8 sm:pb-5"
            >
              <span className="font-pixel text-lg text-[#F2F4F8] sm:text-3xl lg:text-4xl">
                {left}
              </span>
              <span className="font-mono-tech text-[10px] uppercase tracking-[0.26em] text-[#5D6577] sm:text-xs">
                {mid}
              </span>
              <span className="text-right font-pixel text-lg text-[#5D6577] sm:text-3xl lg:text-4xl">
                {right}
              </span>
            </motion.div>
          ))}
        </div>
      </div>
    </section>
  );
}
