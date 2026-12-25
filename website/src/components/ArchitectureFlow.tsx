import { motion } from 'framer-motion';
import { SpotlightCard } from './SpotlightCard';

const LAYERS = [
  {
    tag: 'UI LAYER',
    title: 'Sculpted Matte Bento UI',
    detail: 'Pure Rust · egui + DX12 LowPower · 0 Hz when hidden in tray',
    accent: '#E2E5EC',
  },
  {
    tag: 'CORE RUNTIME',
    title: '1-Worker 512 KB Tokio',
    detail: 'Unified 1s/3s telemetry sweep feeds Dashboard + FanEngine together',
    accent: '#34D374',
  },
  {
    tag: 'LIGHTING ACTOR',
    title: '60 Hz Deadline-Paced HID',
    detail: 'Per-Key 960B · 4-Zone 0x048D · LampArray · 0.0% CPU when static',
    accent: '#38D9F0',
  },
  {
    tag: 'FIRMWARE IO',
    title: 'ACPI WMI · EnergyDrv · EC',
    detail: 'GameZone · ITS · ThinkPad BIOS · PWRMGRV · Optional PawnIO EC',
    accent: '#F5A828',
  },
];

export function ArchitectureFlow() {
  return (
    <section className="relative border-b border-[#1E232E]">
      <div className="mx-auto max-w-[1380px] border-x border-[#1E232E] px-4 py-20 sm:px-8 sm:py-24">
        <div className="mb-10 max-w-xl">
          <p className="font-mono-tech text-xs uppercase tracking-[0.2em] text-[#646C7E]">
            {'[/>]'} 07 / Architecture
          </p>
          <h2 className="mt-3 font-display text-3xl font-bold text-[#F2F4F8] sm:text-4xl">
            Clean native stack from pixel to EC.
          </h2>
        </div>

        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          {LAYERS.map((layer, idx) => (
            <motion.div
              key={layer.title}
              initial={{ opacity: 0, y: 20 }}
              whileInView={{ opacity: 1, y: 0 }}
              viewport={{ once: true, amount: 0.3 }}
              transition={{ duration: 0.5, delay: idx * 0.08 }}
            >
              <SpotlightCard tilt className="relative flex h-full flex-col justify-between p-5">
                <div>
                  <div className="flex items-center justify-between">
                    <span
                      className="font-mono-tech text-[10px] tracking-[0.18em]"
                      style={{ color: layer.accent }}
                    >
                      {layer.tag}
                    </span>
                    <span className="font-mono-tech text-xs text-[#475066]">
                      0{idx + 1}
                    </span>
                  </div>
                  <h3 className="mt-3 font-display text-lg font-bold text-[#F2F4F8]">
                    {layer.title}
                  </h3>
                </div>
                <p className="mt-4 text-xs leading-relaxed text-[#9CA4B5]">{layer.detail}</p>
              </SpotlightCard>
            </motion.div>
          ))}
        </div>
      </div>
    </section>
  );
}
