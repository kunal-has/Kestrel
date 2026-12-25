import { useState } from 'react';
import { LENOVO_FAMILIES, SETUP_STEPS } from '../data/kestrelData';

type Filter = 'all' | 'gaming' | 'creator' | 'business';

const FILTERS: { id: Filter; label: string }[] = [
  { id: 'all', label: 'All Lenovo' },
  { id: 'gaming', label: 'Legion / LOQ' },
  { id: 'creator', label: 'IdeaPad / Yoga' },
  { id: 'business', label: 'ThinkPad / V' },
];

export function SetupAndCompatibility() {
  const [filter, setFilter] = useState<Filter>('all');
  const rows = filter === 'all' ? LENOVO_FAMILIES : LENOVO_FAMILIES.filter((f) => f.tier === filter);

  return (
    <>
      <section
        id="setup"
        className="border-t border-white/[0.06] bg-[#050507] px-6 py-24 lg:px-12 lg:py-28"
      >
        <div className="mx-auto max-w-[1380px]">
          <p className="font-mono-tech text-[10px] uppercase tracking-[0.28em] text-white/40">
            06 / Before You Start
          </p>
          <h2 className="mt-3 max-w-2xl font-display text-4xl font-medium text-white sm:text-5xl">
            Clean control in three steps.
          </h2>
          <div className="mt-14 grid gap-10 border-t border-white/[0.08] pt-10 md:grid-cols-3">
            {SETUP_STEPS.map((s) => (
              <div key={s.step}>
                <span className="font-mono-tech text-[11px] text-white/35">STEP {s.step}</span>
                <h3 className="mt-3 font-display text-lg font-medium leading-snug text-white">
                  {s.title}
                </h3>
                <p className="mt-3 text-[13px] leading-relaxed text-white/50">{s.body}</p>
              </div>
            ))}
          </div>
        </div>
      </section>

      <section
        id="compatibility"
        className="border-t border-white/[0.06] bg-[#08090C] px-6 py-24 lg:px-12 lg:py-28"
      >
        <div className="mx-auto max-w-[1380px]">
          <div className="flex flex-wrap items-end justify-between gap-6 border-b border-white/[0.08] pb-10">
            <div>
              <p className="font-mono-tech text-[10px] uppercase tracking-[0.28em] text-white/40">
                07 / Universal Probing
              </p>
              <h2 className="mt-3 font-display text-4xl font-medium text-white sm:text-5xl">
                Every Lenovo lineup.
              </h2>
            </div>
            <div className="flex flex-wrap gap-2">
              {FILTERS.map((f) => (
                <button
                  key={f.id}
                  type="button"
                  onClick={() => setFilter(f.id)}
                  className={`rounded-full border px-4 py-1.5 text-[11px] transition-all ${
                    filter === f.id
                      ? 'border-white bg-white text-[#050507]'
                      : 'border-white/12 text-white/55 hover:border-white/40 hover:text-white'
                  }`}
                >
                  {f.label}
                </button>
              ))}
            </div>
          </div>

          <div className="overflow-x-auto">
            <table className="w-full min-w-[820px] border-collapse text-left text-xs">
              <thead>
                <tr className="border-b border-white/[0.08] font-mono-tech text-[10px] uppercase tracking-[0.2em] text-white/35">
                  <th className="py-4 pr-6 font-normal">Series</th>
                  <th className="py-4 pr-6 font-normal">Thermals</th>
                  <th className="py-4 pr-6 font-normal">Fans</th>
                  <th className="py-4 pr-6 font-normal">Battery</th>
                  <th className="py-4 pr-6 font-normal">Lighting</th>
                  <th className="py-4 font-normal">Hardware</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-white/[0.06]">
                {rows.map((row) => (
                  <tr key={row.series} className="transition-colors hover:bg-white/[0.025]">
                    <td className="py-5 pr-6 align-top">
                      <div className="font-display text-sm font-medium text-white">{row.series}</div>
                      <div className="mt-0.5 text-[11px] text-white/35">{row.models}</div>
                    </td>
                    <td className="py-5 pr-6 align-top text-white/55">{row.thermal}</td>
                    <td className="py-5 pr-6 align-top text-white/55">{row.fans}</td>
                    <td className="py-5 pr-6 align-top text-white/55">{row.battery}</td>
                    <td className="py-5 pr-6 align-top text-white/55">{row.lighting}</td>
                    <td className="py-5 align-top text-white/55">{row.hardware}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </section>
    </>
  );
}
