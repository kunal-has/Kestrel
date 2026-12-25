/**
 * Soft out-of-focus monochrome silk / studio smoke backdrop.
 * Deep obsidian void with ultra-smooth charcoal-silver light billows and fine anti-banding grain.
 * Pure CSS GPU transforms (near-zero CPU, zero jitter).
 */
export function ObsidianBackdrop() {
  return (
    <div
      aria-hidden="true"
      className="pointer-events-none fixed inset-0 z-0 overflow-hidden bg-[#060607]"
    >
      {/* Layer 1: Diagonal soft charcoal light ribbons */}
      <div className="silk-drift-a absolute -inset-[18%] will-change-transform">
        <div
          className="h-full w-full"
          style={{
            background:
              'radial-gradient(38% 34% at 34% 18%, rgba(186,190,198,0.28) 0%, rgba(82,84,92,0.12) 48%, transparent 78%), ' +
              'radial-gradient(42% 38% at 62% 68%, rgba(172,176,184,0.24) 0%, rgba(68,70,78,0.1) 50%, transparent 80%), ' +
              'radial-gradient(34% 48% at 14% 72%, rgba(148,152,160,0.15) 0%, transparent 76%)',
            filter: 'blur(64px)',
          }}
        />
      </div>

      {/* Layer 2: Counter-drifting soft silk sheen bands */}
      <div className="silk-drift-b absolute -inset-[20%] will-change-transform">
        <div
          className="h-full w-full"
          style={{
            background:
              'linear-gradient(128deg, transparent 14%, rgba(188,192,200,0.09) 30%, transparent 46%, rgba(145,150,158,0.075) 62%, transparent 76%), ' +
              'radial-gradient(28% 32% at 82% 24%, rgba(142,146,154,0.11) 0%, transparent 74%)',
            filter: 'blur(52px)',
          }}
        />
      </div>

      {/* Subtle anti-banding velvety film grain matching the soft dark studio reference */}
      <div
        className="absolute inset-0 opacity-[0.045]"
        style={{
          backgroundImage: 'var(--glass-grain)',
          backgroundSize: '180px 180px',
          mixBlendMode: 'screen',
        }}
      />

      {/* Deep obsidian edge falloff so the center glows softly */}
      <div
        className="absolute inset-0"
        style={{
          background:
            'radial-gradient(ellipse 84% 78% at 48% 46%, transparent 28%, rgba(6,6,7,0.68) 100%)',
        }}
      />
    </div>
  );
}
