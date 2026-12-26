/**
 * Soft out-of-focus monochrome silk / studio smoke backdrop.
 * Uses pure GPU-composited wide radial gradients with ZERO live CSS filter: blur()
 * and ZERO SVG feTurbulence so glass panels above stay locked at 60–144 FPS.
 */
export function ObsidianBackdrop() {
  return (
    <div
      aria-hidden="true"
      className="pointer-events-none fixed inset-0 z-0 overflow-hidden bg-[#060607]"
    >
      {/* Layer 1: Wide soft charcoal light billows (naturally smooth, no blur filter needed) */}
      <div
        className="silk-drift-a absolute -inset-[14%] will-change-transform"
        style={{
          background:
            'radial-gradient(52% 46% at 32% 18%, rgba(190,194,204,0.22) 0%, rgba(86,90,100,0.09) 42%, transparent 74%), ' +
            'radial-gradient(56% 50% at 66% 70%, rgba(176,180,190,0.19) 0%, rgba(72,76,86,0.08) 44%, transparent 76%), ' +
            'radial-gradient(48% 58% at 14% 74%, rgba(152,156,166,0.13) 0%, transparent 72%)',
        }}
      />

      {/* Layer 2: Counter-drifting silk sheen */}
      <div
        className="silk-drift-b absolute -inset-[16%] will-change-transform"
        style={{
          background:
            'radial-gradient(46% 36% at 80% 24%, rgba(160,164,174,0.13) 0%, transparent 70%), ' +
            'linear-gradient(128deg, transparent 16%, rgba(188,192,200,0.065) 32%, transparent 48%, rgba(150,154,164,0.055) 64%, transparent 78%)',
        }}
      />

      {/* Deep obsidian edge falloff so the center glows softly */}
      <div
        className="absolute inset-0"
        style={{
          background:
            'radial-gradient(ellipse 84% 78% at 48% 46%, transparent 28%, rgba(6,6,7,0.7) 100%)',
        }}
      />
    </div>
  );
}
