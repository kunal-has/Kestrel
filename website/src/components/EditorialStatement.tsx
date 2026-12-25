import { useRef } from 'react';
import { motion, useScroll, useTransform, type MotionValue } from 'framer-motion';

const LINE = 'The best Lenovo Vantage alternative you can find.';

function Word({
  word,
  progress,
  range,
}: {
  word: string;
  progress: MotionValue<number>;
  range: [number, number];
}) {
  const opacity = useTransform(progress, range, [0.18, 1]);
  const y = useTransform(progress, range, [6, 0]);
  return (
    <motion.span style={{ opacity, y }} className="inline-block mr-[0.26em] will-change-transform">
      {word}
    </motion.span>
  );
}

export function EditorialStatement() {
  const ref = useRef<HTMLElement>(null);
  const { scrollYProgress } = useScroll({
    target: ref,
    offset: ['start 0.85', 'center 0.45'],
  });

  const words = LINE.split(' ');

  return (
    <section
      ref={ref}
      aria-label="Positioning"
      className="relative border-t border-white/[0.06] bg-[#050507] px-6 py-28 lg:px-10 lg:py-40"
    >
      <div className="mx-auto max-w-[1040px] text-center">
        <h2 className="font-display text-3xl font-medium leading-[1.18] tracking-tight text-white sm:text-5xl lg:text-[4rem]">
          {words.map((word, i) => {
            const start = i / words.length;
            const end = start + 1 / words.length;
            return <Word key={`${word}-${i}`} word={word} progress={scrollYProgress} range={[start, end]} />;
          })}
        </h2>

        <motion.p
          initial={{ opacity: 0, y: 14 }}
          whileInView={{ opacity: 1, y: 0 }}
          viewport={{ once: true, amount: 0.5 }}
          transition={{ duration: 0.65, delay: 0.1 }}
          className="mx-auto mt-8 flex flex-wrap items-center justify-center gap-x-4 gap-y-2 font-mono-tech text-[11px] uppercase tracking-[0.22em] text-white/45"
        >
          <span>10–15 MB RAM</span>
          <span className="text-white/20">·</span>
          <span>Pure Rust</span>
          <span className="text-white/20">·</span>
          <span>Zero Telemetry</span>
          <span className="text-white/20">·</span>
          <span>No Browser Bloat</span>
        </motion.p>
      </div>
    </section>
  );
}
