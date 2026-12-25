/**
 * Sculptural dark obsidian geometric facets + studio key-light planes.
 * Gives frosted glass slabs authentic monochrome light & edge refraction behind them
 * with zero JS runtime cost.
 */
export function ObsidianBackdrop() {
  return (
    <div
      aria-hidden="true"
      className="pointer-events-none fixed inset-0 z-0 overflow-hidden bg-[#070709]"
    >
      {/* Faceted matte-black monochrome ridges inspired by sculpted architectural relief */}
      <svg
        viewBox="0 0 1440 900"
        preserveAspectRatio="xMidYMid slice"
        className="h-full w-full opacity-95"
      >
        <defs>
          <linearGradient id="facet-dark-1" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stopColor="#26282e" />
            <stop offset="45%" stopColor="#121318" />
            <stop offset="100%" stopColor="#070709" />
          </linearGradient>
          <linearGradient id="facet-dark-2" x1="100%" y1="0%" x2="0%" y2="100%">
            <stop offset="0%" stopColor="#2f323b" />
            <stop offset="50%" stopColor="#14161c" />
            <stop offset="100%" stopColor="#08080b" />
          </linearGradient>
          <linearGradient id="facet-sheen" x1="0%" y1="0%" x2="100%" y2="25%">
            <stop offset="0%" stopColor="rgba(255,255,255,0.22)" />
            <stop offset="35%" stopColor="rgba(255,255,255,0.03)" />
            <stop offset="100%" stopColor="rgba(255,255,255,0)" />
          </linearGradient>
          <radialGradient id="studio-pool-a" cx="28%" cy="22%" r="48%">
            <stop offset="0%" stopColor="rgba(255,255,255,0.2)" />
            <stop offset="50%" stopColor="rgba(180,186,202,0.06)" />
            <stop offset="100%" stopColor="rgba(7,7,9,0)" />
          </radialGradient>
          <radialGradient id="studio-pool-b" cx="76%" cy="74%" r="52%">
            <stop offset="0%" stopColor="rgba(245,248,255,0.16)" />
            <stop offset="52%" stopColor="rgba(130,136,154,0.05)" />
            <stop offset="100%" stopColor="rgba(7,7,9,0)" />
          </radialGradient>
          <radialGradient id="studio-pool-c" cx="62%" cy="32%" r="32%">
            <stop offset="0%" stopColor="rgba(255,255,255,0.12)" />
            <stop offset="100%" stopColor="rgba(7,7,9,0)" />
          </radialGradient>
        </defs>

        {/* Deep sculpted obsidian shards */}
        <g stroke="rgba(255,255,255,0.08)" strokeWidth="1.2">
          <polygon points="-80,-40 420,-40 280,310 -80,220" fill="url(#facet-dark-1)" />
          <polygon points="420,-40 960,-40 760,250 280,310" fill="url(#facet-dark-2)" />
          <polygon points="960,-40 1520,-40 1520,280 1120,380 760,250" fill="url(#facet-dark-1)" />
          <polygon points="-80,220 280,310 190,640 -80,580" fill="url(#facet-dark-2)" />
          <polygon points="280,310 760,250 860,590 420,690 190,640" fill="url(#facet-dark-1)" />
          <polygon points="760,250 1120,380 1050,740 860,590" fill="url(#facet-dark-2)" />
          <polygon points="1120,380 1520,280 1520,690 1050,740" fill="url(#facet-dark-1)" />
          <polygon points="-80,580 190,640 420,690 250,980 -80,980" fill="url(#facet-dark-1)" />
          <polygon points="420,690 860,590 1050,740 790,980 250,980" fill="url(#facet-dark-2)" />
          <polygon points="1050,740 1520,690 1520,980 790,980" fill="url(#facet-dark-1)" />
        </g>

        {/* Crisp silver bevel highlights catching top-left studio light */}
        <g fill="none" stroke="url(#facet-sheen)" strokeWidth="2.2">
          <path d="M-80 220 L280 310 L760 250 L1120 380 L1520 280" />
          <path d="M420 -40 L280 310 L190 640 L420 690" />
          <path d="M960 -40 L760 250 L860 590 L1050 740" />
          <path d="M-80 580 L190 640 L250 980" />
          <path d="M860 590 L1050 740 L1520 690" />
        </g>

        {/* Soft luminous studio light pools so frosted glass subtly glows & shifts tone */}
        <rect width="1440" height="900" fill="url(#studio-pool-a)" />
        <rect width="1440" height="900" fill="url(#studio-pool-b)" />
        <rect width="1440" height="900" fill="url(#studio-pool-c)" />
      </svg>
    </div>
  );
}
