import { useRef, useState } from 'react';
import { AnimatePresence, motion, useMotionValueEvent, useScroll } from 'framer-motion';
import { Check } from 'lucide-react';
import { APP_TABS } from '../data/kestrelData';
import { KestrelWindowPreview } from './KestrelWindowPreview';
import { SpotlightCard } from './SpotlightCard';

export function AppShowcase() {
  const [activeIndex, setActiveIndex] = useState(0);
  const trackRef = useRef<HTMLDivElement>(null);

  const { scrollYProgress } = useScroll({
    target: trackRef,
    offset: ['start start', 'end end'],
  });

  useMotionValueEvent(scrollYProgress, 'change', (latest) => {
    const idx = Math.min(APP_TABS.length - 1, Math.max(0, Math.floor(latest * APP_TABS.length)));
    setActiveIndex(idx);
  });

  const current = APP_TABS[activeIndex];

  return (
    <section id="showcase" className="relative border-b border-[#1E232E]">
      <div className="mx-auto max-w-[1380px] border-x border-[#1E232E] px-4 py-20 sm:px-8 sm:py-28">
        <div className="mb-12 border-b border-[#1E232E] pb-8 max-w-3xl">
          <p className="font-mono-tech text-[11px] uppercase tracking-[0.2em] text-[#5D6577]">
            {'[/>]'} 01 / Full App Tour
          </p>
          <h2 className="mt-3 font-display text-4xl font-bold text-[#F2F4F8] sm:text-6xl">
            Six focused tabs.{' '}
            <span className="font-pixel font-normal text-[#9CA4B5]">Zero clutter.</span>
          </h2>
          <p className="mt-4 max-w-xl text-sm text-[#9CA4B5] sm:text-base">
            Scroll through the pinned showcase below — or jump directly to any tab — to see how Kestrel handles every Lenovo subsystem cleanly.
          </p>
        </div>

        {/* Clickable Tab Pills (keyboard-accessible WAI-ARIA tablist) */}
        <div
          role="tablist"
          aria-label="Kestrel application tabs"
          className="mb-8 flex flex-wrap gap-2 lg:hidden"
        >
          {APP_TABS.map((tab, i) => {
            const active = i === activeIndex;
            return (
              <button
                key={tab.id}
                role="tab"
                type="button"
                aria-selected={active}
                onClick={() => setActiveIndex(i)}
                className={`rounded-full border px-4 py-2 text-xs font-medium transition-colors ${
                  active
                    ? 'border-[#E2E5EC] bg-[#E2E5EC] text-[#101218]'
                    : 'border-[#2E3444] bg-[#191D26] text-[#9CA4B5] hover:text-[#F2F4F8]'
                }`}
              >
                {tab.label}
              </button>
            );
          })}
        </div>

        {/* Desktop Pinned Scroll-Scrubbed Track */}
        <div ref={trackRef} className="relative lg:h-[340vh]">
          <div className="lg:sticky lg:top-24">
            {/* Desktop Tab Selector */}
            <div
              role="tablist"
              aria-label="Kestrel application tabs"
              className="mb-6 hidden flex-wrap items-center gap-2 lg:flex"
            >
              {APP_TABS.map((tab, i) => {
                const active = i === activeIndex;
                return (
                  <button
                    key={tab.id}
                    role="tab"
                    type="button"
                    aria-selected={active}
                    onClick={() => setActiveIndex(i)}
                    data-cursor="OPEN"
                    className={`relative rounded-full border px-4 py-2 text-xs font-medium transition-colors ${
                      active
                        ? 'border-[#E2E5EC] text-[#101218]'
                        : 'border-[#232834] bg-[#191D26] text-[#9CA4B5] hover:border-[#475066] hover:text-[#F2F4F8]'
                    }`}
                  >
                    {active && (
                      <motion.span
                        layoutId="showcase-tab-pill"
                        transition={{ type: 'spring', stiffness: 420, damping: 32 }}
                        className="absolute inset-0 rounded-full bg-[#E2E5EC]"
                      />
                    )}
                    <span className="relative z-10 flex items-center gap-2">
                      <span
                        className="h-1.5 w-1.5 rounded-full"
                        style={{ backgroundColor: active ? '#101218' : tab.accent }}
                      />
                      {tab.label}
                    </span>
                  </button>
                );
              })}
              <span className="ml-auto font-mono-tech text-xs text-[#646C7E]">
                {String(activeIndex + 1).padStart(2, '0')} / {String(APP_TABS.length).padStart(2, '0')}
              </span>
            </div>

            <div className="grid items-center gap-6 lg:grid-cols-[1.45fr_1fr]">
              <SpotlightCard tilt className="p-2.5 sm:p-3" cursorLabel="INSPECT">
                <AnimatePresence mode="wait">
                  <motion.div
                    key={current.id}
                    initial={{ opacity: 0, y: 12, scale: 0.985 }}
                    animate={{ opacity: 1, y: 0, scale: 1 }}
                    exit={{ opacity: 0, y: -12, scale: 0.985 }}
                    transition={{ duration: 0.3, ease: [0.22, 1, 0.36, 1] }}
                  >
                    <KestrelWindowPreview
                      tabId={current.id}
                      image={current.image}
                      alt={`${current.label} — ${current.title}`}
                      accent={current.accent}
                    />
                  </motion.div>
                </AnimatePresence>
              </SpotlightCard>

              <SpotlightCard className="p-6 sm:p-8">
                <AnimatePresence mode="wait">
                  <motion.div
                    key={current.id}
                    initial={{ opacity: 0, y: 14 }}
                    animate={{ opacity: 1, y: 0 }}
                    exit={{ opacity: 0, y: -10 }}
                    transition={{ duration: 0.28, ease: [0.22, 1, 0.36, 1] }}
                  >
                    <span
                      className="inline-flex items-center gap-2 font-mono-tech text-xs uppercase tracking-[0.16em]"
                      style={{ color: current.accent }}
                    >
                      <span
                        className="h-1.5 w-1.5 rounded-full"
                        style={{ backgroundColor: current.accent }}
                      />
                      {current.kicker}
                    </span>
                    <h3 className="mt-3 font-display text-2xl font-bold text-[#F2F4F8] sm:text-3xl">
                      {current.title}
                    </h3>
                    <p className="mt-3 text-sm leading-relaxed text-[#9CA4B5]">
                      {current.summary}
                    </p>

                    <ul className="mt-5 space-y-2.5">
                      {current.highlights.map((item) => (
                        <li key={item} className="flex items-start gap-2.5 text-sm text-[#F2F4F8]">
                          <span className="mt-0.5 flex h-5 w-5 shrink-0 items-center justify-center rounded-full border border-[#2E3444] bg-[#12151C] text-[#34D374]">
                            <Check className="h-3 w-3" />
                          </span>
                          <span>{item}</span>
                        </li>
                      ))}
                    </ul>

                    <div className="mt-6 rounded-xl border border-[#232834] bg-[#12151C] p-3.5 text-xs leading-relaxed text-[#9CA4B5]">
                      <span className="font-mono-tech uppercase tracking-[0.12em] text-[#E2E5EC]">
                        Usage Tip ·{' '}
                      </span>
                      {current.usageTip}
                    </div>
                  </motion.div>
                </AnimatePresence>
              </SpotlightCard>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
