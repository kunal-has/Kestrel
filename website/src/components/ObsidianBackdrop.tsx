/**
 * Fluid monochrome silk ambient backdrop.
 * Pure GPU-composited wide radial gradients animating strictly `translate3d` + `scale`
 * (zero `filter: blur()`, zero SVG noise, zero main-thread cost — locked 60–144 FPS).
 */
export function ObsidianBackdrop() {
  return (
    <div
      aria-hidden="true"
      className="pointer-events-none fixed inset-0 z-0 overflow-hidden bg-[#060607]"
    >
      <div
        className="aurora-a absolute -inset-[12%]"
        style={{
          backgroundImage:
            'radial-gradient(50% 44% at 26% 18%, rgba(196,202,216,0.20) 0%, rgba(86,90,104,0.08) 42%, transparent 74%), ' +
            'radial-gradient(54% 48% at 72% 72%, rgba(180,186,200,0.17) 0%, rgba(72,76,90,0.07) 44%, transparent 76%)',
        }}
      />
      <div
        className="aurora-b absolute -inset-[12%]"
        style={{
          backgroundImage:
            'radial-gradient(46% 36% at 80% 22%, rgba(164,170,184,0.13) 0%, transparent 70%), ' +
            'radial-gradient(42% 40% at 18% 78%, rgba(148,154,168,0.11) 0%, transparent 72%)',
        }}
      />
      <div
        className="absolute inset-0"
        style={{
          background:
            'radial-gradient(ellipse 84% 78% at 48% 46%, transparent 28%, rgba(6,6,7,0.72) 100%)',
        }}
      />
    </div>
  );
}
