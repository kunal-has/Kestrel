import { motion } from 'framer-motion';
import { AlertTriangle } from 'lucide-react';
import { SETUP_STEPS } from '../data/kestrelData';
import { SpotlightCard } from './SpotlightCard';

export function SetupGuide() {
  return (
    <section id="setup" className="relative border-b border-[#1E232E]">
      <div className="mx-auto max-w-[1380px] border-x border-[#1E232E] px-4 py-20 sm:px-8 sm:py-28">
        <div className="mb-10 max-w-2xl">
          <div className="inline-flex items-center gap-2 rounded-full border border-[#F5A828]/30 bg-[#F5A828]/10 px-3 py-1 font-mono-tech text-[11px] uppercase tracking-[0.14em] text-[#F5A828]">
            <AlertTriangle className="h-3.5 w-3.5" />
            Before You Start
          </div>
          <h2 className="mt-4 font-display text-3xl font-bold text-[#F2F4F8] sm:text-5xl">
            Three quick steps for flicker-free RGB.
          </h2>
          <p className="mt-3 text-sm leading-relaxed text-[#9CA4B5] sm:text-base">
            Prevent Lenovo Vantage and Windows Dynamic Lighting from fighting Kestrel over the same USB HID keyboard controller (<code className="font-mono-tech text-[#E2E5EC]">0x048D</code>).
          </p>
        </div>

        <div className="grid gap-5 md:grid-cols-3">
          {SETUP_STEPS.map((item, idx) => (
            <motion.div
              key={item.step}
              initial={{ opacity: 0, y: 24 }}
              whileInView={{ opacity: 1, y: 0 }}
              viewport={{ once: true, amount: 0.3 }}
              transition={{ duration: 0.5, delay: idx * 0.08 }}
            >
              <SpotlightCard tilt className="flex h-full flex-col p-6 sm:p-7">
                <span
                  className="font-mono-tech text-xs font-semibold tracking-[0.2em]"
                  style={{ color: item.accent }}
                >
                  STEP {item.step}
                </span>
                <h3 className="mt-3 font-display text-xl font-bold leading-snug text-[#F2F4F8]">
                  {item.title}
                </h3>
                <p className="mt-3 text-sm leading-relaxed text-[#9CA4B5]">{item.body}</p>
              </SpotlightCard>
            </motion.div>
          ))}
        </div>
      </div>
    </section>
  );
}
