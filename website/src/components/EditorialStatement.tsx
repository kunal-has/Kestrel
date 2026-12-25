import { useRef } from 'react';
import { motion, useScroll, useTransform, type MotionValue } from 'framer-motion';

const LINE = 'The best Lenovo Vantage alternative you can find.';
const TAGS = ['10–15 MB RAM', 'Pure Rust', 'Zero Telemetry', 'No Browser Bloat'];

function Word({
  word,
  progress,
  range,
}: {
  word: string;
  progress: MotionValue<number>;
  range: [number, number];
}) {
  const opacity = useTransform(progress, range, [0.2, 1]);
  const y = useTransform(progress, range, [6, 0]);
  return (
    <motion.span style={{ opacity, y }} className="mr-[0.28em] inline-block will-change-transform">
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
      className="relative border-t border-white/[0.07] bg-transparent px-6 py-28 lg:px-10 lg:py-36"
    >
      <div className="hud-glass hud-ticks mx-auto max-w-[1060px] px-6 py-16 text-center sm:px-12 sm:py-20">
        <h2 className="font-display text-3xl uppercase leading-[1.24] text-white sm:text-5xl lg:text-[3.45rem]">
          {words.map((word, i) => {
            const start = i / words.length;
            const end = start + 1 / words.length;
            return (
              <Word
                key={`${word}-${i}`}
                word={word}
                progress={scrollYProgress}
                range={[start, end]}
              />
            );
          })}
        </h2>

        <motion.div
          initial={{ opacity: 0, y: 12, filter: 'blur(4px)' }}
          whileInView={{ opacity: 1, y: 0, filter: 'blur(0px)' }}
          viewport={{ once: true, amount: 0.5 }}
          transition={{ duration: 0.55, delay: 0.08 }}
          className="mx-auto mt-10 flex flex-wrap items-center justify-center gap-2.5"
        >
          {TAGS.map((tag) => (
            <span
              key={tag}
              className="hud-glass-soft rounded-full px-3.5 py-1.5 font-mono-tech text-[10px] uppercase tracking-[0.2em] text-white/75"
            >
              {tag}
            </span>
          ))}
        </motion.div>
      </div>
    </section>
  );
}
