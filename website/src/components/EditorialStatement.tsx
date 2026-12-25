import { motion } from 'framer-motion';

/** Quiet, confident positioning band placed between Hero and OrbitalShowcase. */
export function EditorialStatement() {
  return (
    <section
      aria-label="Why Kestrel"
      className="relative border-t border-white/[0.06] bg-[#050507] px-6 py-24 lg:px-12 lg:py-32"
    >
      <div className="mx-auto max-w-[1060px] text-center">
        <motion.p
          initial={{ opacity: 0, y: 12 }}
          whileInView={{ opacity: 1, y: 0 }}
          viewport={{ once: true, amount: 0.4 }}
          transition={{ duration: 0.55 }}
          className="font-mono-tech text-[10px] uppercase tracking-[0.3em] text-white/40"
        >
          Why Switch
        </motion.p>
        <motion.h2
          initial={{ opacity: 0, y: 20 }}
          whileInView={{ opacity: 1, y: 0 }}
          viewport={{ once: true, amount: 0.4 }}
          transition={{ duration: 0.7, delay: 0.06, ease: [0.22, 1, 0.36, 1] }}
          className="mt-5 font-display text-3xl font-medium leading-[1.18] tracking-tight text-white sm:text-5xl lg:text-[3.4rem]"
        >
          The best Lenovo Vantage alternative{' '}
          <span className="text-white/40">you can find.</span>
        </motion.h2>
        <motion.p
          initial={{ opacity: 0, y: 18 }}
          whileInView={{ opacity: 1, y: 0 }}
          viewport={{ once: true, amount: 0.4 }}
          transition={{ duration: 0.7, delay: 0.14, ease: [0.22, 1, 0.36, 1] }}
          className="mx-auto mt-6 max-w-2xl text-[14px] leading-[1.75] text-white/55 sm:text-[15px]"
        >
          No 500 MB browser wrapper. No background telemetry services. No constant GPU wake-ups.
          Kestrel talks straight to your Lenovo’s ACPI WMI, EnergyDrv, ThinkPad BIOS, and USB HID
          controller — giving you custom 10-step fan curves, 60 Hz RGB with Music FFT &amp; Screen
          Sync, battery charge limits, instant AC/Battery automation, refresh-rate switching, and
          conflict cleanup in a single <strong className="font-medium text-white">12 MB</strong>{' '}
          executable that idles at <strong className="font-medium text-white">10–15 MB RAM</strong>.
        </motion.p>
      </div>
    </section>
  );
}
