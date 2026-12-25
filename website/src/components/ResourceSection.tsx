import { motion } from 'framer-motion';
import { RAM_COMPARISON, RESOURCE_ROWS, WHY_SO_LEAN } from '../data/kestrelData';
import { SpotlightCard } from './SpotlightCard';

export function ResourceSection() {
  const maxMb = 560;

  return (
    <section id="footprint" className="relative border-b border-[#1E232E]">
      <div className="mx-auto max-w-[1380px] border-x border-[#1E232E] px-4 py-20 sm:px-8 sm:py-28">
        <div className="mb-12 grid gap-6 border-b border-[#1E232E] pb-8 lg:grid-cols-[1.2fr_1fr] lg:items-end">
          <div>
            <p className="font-mono-tech text-[11px] uppercase tracking-[0.2em] text-[#34D374]">
              {'[/>]'} 03 / Measured Resource Footprint
            </p>
            <h2 className="mt-3 font-display text-4xl font-bold text-[#F2F4F8] sm:text-6xl">
              Up to <span className="font-pixel font-normal text-[#34D374]">40×</span> lighter than bloated suites.
            </h2>
          </div>
          <p className="text-sm leading-relaxed text-[#9CA4B5] sm:text-base">
            Measured live on a Lenovo LOQ (16-thread CPU, RTX dGPU, Windows 11 x64). Built so your laptop spends battery on your work and games — not on a hardware utility.
          </p>
        </div>

        {/* Animated RAM Comparison Bars */}
        <SpotlightCard className="p-6 sm:p-8">
          <div className="mb-6 flex flex-wrap items-center justify-between gap-2">
            <h3 className="font-display text-lg font-semibold text-[#F2F4F8]">
              Idle &amp; Active Working-Set Memory (MB)
            </h3>
            <span className="rounded-full border border-[#34D374]/30 bg-[#34D374]/10 px-3 py-1 font-mono-tech text-xs text-[#34D374]">
              11.3 MB verified live in tray
            </span>
          </div>

          <div className="space-y-5">
            {RAM_COMPARISON.map((row, idx) => (
              <div key={row.name}>
                <div className="mb-1.5 flex flex-wrap items-baseline justify-between gap-2">
                  <div className="flex items-center gap-2">
                    <span className={`text-sm font-medium ${row.highlight ? 'text-[#F2F4F8]' : 'text-[#9CA4B5]'}`}>
                      {row.name}
                    </span>
                    <span className="hidden text-xs text-[#646C7E] sm:inline">{row.note}</span>
                  </div>
                  <span
                    className={`font-mono-tech text-sm font-semibold ${
                      row.highlight ? 'text-[#34D374]' : 'text-[#9CA4B5]'
                    }`}
                  >
                    {row.label}
                  </span>
                </div>
                <div className="h-3 w-full overflow-hidden rounded-full bg-[#12151C] border border-[#232834]">
                  <motion.div
                    initial={{ scaleX: 0 }}
                    whileInView={{ scaleX: 1 }}
                    viewport={{ once: true, amount: 0.4 }}
                    transition={{ duration: 0.85, delay: idx * 0.08, ease: [0.22, 1, 0.36, 1] }}
                    style={{ width: `${Math.max(4, (row.mb / maxMb) * 100)}%` }}
                    className={`h-full origin-left rounded-full ${
                      row.highlight ? 'bg-[#34D374]' : 'bg-[#475066]'
                    }`}
                  />
                </div>
              </div>
            ))}
          </div>
        </SpotlightCard>

        {/* Detailed Resource Table */}
        <SpotlightCard className="mt-6 overflow-hidden">
          <div className="overflow-x-auto">
            <table className="w-full min-w-[680px] border-collapse text-left text-sm">
              <thead>
                <tr className="border-b border-[#232834] bg-[#12151C] font-mono-tech text-[11px] uppercase tracking-[0.14em] text-[#646C7E]">
                  <th className="px-5 py-3.5">App State / Workload</th>
                  <th className="px-5 py-3.5">RAM</th>
                  <th className="px-5 py-3.5">CPU</th>
                  <th className="px-5 py-3.5">dGPU State</th>
                  <th className="px-5 py-3.5">Runtime Behavior</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[#232834]">
                {RESOURCE_ROWS.map((row) => (
                  <tr
                    key={row.state}
                    className="transition-colors hover:bg-[#1F242F]/70"
                  >
                    <td className="px-5 py-3.5 font-medium text-[#F2F4F8]">{row.state}</td>
                    <td className="px-5 py-3.5 font-mono-tech font-semibold text-[#34D374]">
                      {row.ram}
                    </td>
                    <td className="px-5 py-3.5 font-mono-tech text-[#F2F4F8]">{row.cpu}</td>
                    <td className="px-5 py-3.5 font-mono-tech text-[#38D9F0]">{row.dgpu}</td>
                    <td className="px-5 py-3.5 text-xs text-[#9CA4B5]">{row.behavior}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </SpotlightCard>

        {/* Why So Lean Bento Grid */}
        <div className="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-5">
          {WHY_SO_LEAN.map((item, idx) => (
            <motion.div
              key={item.title}
              initial={{ opacity: 0, y: 20 }}
              whileInView={{ opacity: 1, y: 0 }}
              viewport={{ once: true, amount: 0.3 }}
              transition={{ duration: 0.5, delay: idx * 0.06 }}
            >
              <SpotlightCard tilt className="flex h-full flex-col p-5">
                <div className="flex items-baseline gap-1.5">
                  <span className="font-display text-2xl font-bold text-[#E2E5EC]">{item.stat}</span>
                  <span className="font-mono-tech text-[10px] uppercase tracking-[0.14em] text-[#646C7E]">
                    {item.unit}
                  </span>
                </div>
                <h4 className="mt-3 text-sm font-semibold text-[#F2F4F8]">{item.title}</h4>
                <p className="mt-2 text-xs leading-relaxed text-[#9CA4B5]">{item.desc}</p>
              </SpotlightCard>
            </motion.div>
          ))}
        </div>
      </div>
    </section>
  );
}
