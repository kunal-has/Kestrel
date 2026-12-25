import { useState } from 'react';
import { motion } from 'framer-motion';
import { LENOVO_FAMILIES } from '../data/kestrelData';
import { SpotlightCard } from './SpotlightCard';

type Filter = 'all' | 'gaming' | 'creator' | 'business';

const FILTERS: { id: Filter; label: string }[] = [
  { id: 'all', label: 'All Lenovo' },
  { id: 'gaming', label: 'Legion / LOQ / Gaming' },
  { id: 'creator', label: 'IdeaPad / Yoga / ThinkBook' },
  { id: 'business', label: 'ThinkPad / V-Series' },
];

export function CompatibilityMatrix() {
  const [filter, setFilter] = useState<Filter>('all');

  const rows =
    filter === 'all' ? LENOVO_FAMILIES : LENOVO_FAMILIES.filter((f) => f.tier === filter);

  return (
    <section id="compatibility" className="relative border-b border-[#1E232E]">
      <div className="mx-auto max-w-[1380px] border-x border-[#1E232E] px-4 py-20 sm:px-8 sm:py-28">
        <div className="mb-10 flex flex-wrap items-end justify-between gap-4">
          <div className="max-w-2xl">
            <p className="font-mono-tech text-xs uppercase tracking-[0.2em] text-[#5294FF]">
              {'[/>]'} 06 / Universal Hardware Probing
            </p>
            <h2 className="mt-3 font-display text-3xl font-bold text-[#F2F4F8] sm:text-5xl">
              Built for every Lenovo lineup.
            </h2>
            <p className="mt-3 text-sm leading-relaxed text-[#9CA4B5] sm:text-base">
              Kestrel probes every WMI namespace, EnergyDrv IOCTL, ThinkPad BIOS interface, and HID endpoint independently at startup — showing only controls your laptop genuinely supports.
            </p>
          </div>

          <div className="flex flex-wrap gap-1.5" role="group" aria-label="Filter Lenovo laptop families">
            {FILTERS.map((f) => {
              const active = filter === f.id;
              return (
                <button
                  key={f.id}
                  type="button"
                  onClick={() => setFilter(f.id)}
                  className={`relative rounded-full border px-3.5 py-1.5 text-xs font-medium transition-colors ${
                    active
                      ? 'border-[#E2E5EC] text-[#101218]'
                      : 'border-[#2E3444] bg-[#191D26] text-[#9CA4B5] hover:text-[#F2F4F8]'
                  }`}
                >
                  {active && (
                    <motion.span
                      layoutId="compat-filter-pill"
                      transition={{ type: 'spring', stiffness: 420, damping: 32 }}
                      className="absolute inset-0 rounded-full bg-[#E2E5EC]"
                    />
                  )}
                  <span className="relative z-10">{f.label}</span>
                </button>
              );
            })}
          </div>
        </div>

        <SpotlightCard className="overflow-hidden">
          <div className="overflow-x-auto">
            <table className="w-full min-w-[820px] border-collapse text-left text-sm">
              <thead>
                <tr className="border-b border-[#232834] bg-[#12151C] font-mono-tech text-[11px] uppercase tracking-[0.14em] text-[#646C7E]">
                  <th className="px-5 py-3.5">Series</th>
                  <th className="px-5 py-3.5">Thermal Profiles</th>
                  <th className="px-5 py-3.5">Fan Control</th>
                  <th className="px-5 py-3.5">Battery / Charge</th>
                  <th className="px-5 py-3.5">Lighting</th>
                  <th className="px-5 py-3.5">Hardware &amp; BIOS</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[#232834]">
                {rows.map((row) => (
                  <tr key={row.series} className="transition-colors hover:bg-[#1F242F]/70">
                    <td className="px-5 py-4 align-top">
                      <div className="font-display font-semibold text-[#F2F4F8]">{row.series}</div>
                      <div className="mt-0.5 text-xs text-[#646C7E]">{row.models}</div>
                    </td>
                    <td className="px-5 py-4 align-top text-xs text-[#9CA4B5]">{row.thermal}</td>
                    <td className="px-5 py-4 align-top text-xs text-[#9CA4B5]">{row.fans}</td>
                    <td className="px-5 py-4 align-top text-xs text-[#9CA4B5]">{row.battery}</td>
                    <td className="px-5 py-4 align-top text-xs text-[#9CA4B5]">{row.lighting}</td>
                    <td className="px-5 py-4 align-top text-xs text-[#9CA4B5]">{row.hardware}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </SpotlightCard>
      </div>
    </section>
  );
}
