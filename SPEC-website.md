# Spec: Kestrel Product Showcase Website — V1

## Objective
Build a high-craft, reel-worthy static marketing and documentation website for **Kestrel** (`v0.1.1`, universal Lenovo hardware control center by Kunal) that explains every feature, setup step, supported laptop series, and resource benchmark from `README.md` with tactile cursor-reactive interactions, scroll-driven choreography, live interactive mini-demos, and full-window screenshots of all 6 app tabs.

### Design Contract (Sculpted Matte Obsidian — Inherited from `crates/kestrel-app/src/theme.rs`)
- **Palette:** Strict matte obsidian & chalk-white system — zero generic purple/indigo AI gradients.
  - Surfaces: `#0D0F13` (shell), `#12151C` (inset), `#171A22` (rail), `#191D26` (card), `#1F242F` (card alt), `#262C38` (elevated)
  - Borders: `#232834`, `#282D3A`, `#2E3444`, `#475066` (razor-thin opaque graphite hairlines)
  - Primary CTA / Active Surface: `#E2E5EC` chalk white with `#101218` dark ink
  - Surgical Hardware Accents: Quiet `#5294FF`, Perf `#F25757`, Custom `#F5A828`, OK/RAM `#34D374`, Cyan `#38D9F0`
- **Typography:** Crisp geometric sans (`Space Grotesk` or `Plus Jakarta Sans` + `Inter` body) paired with `JetBrains Mono` for telemetry readouts (`11.3 MB`, `60 Hz`, `0x048D`, `D3cold`), loaded with proper fallback metrics and strict heading hierarchy (one `h1`).
- **Motion Language:** High-contrast spring physics & GPU-composited transforms only (`transform`, `opacity`, `clip-path`). Automatic `prefers-reduced-motion` compliance.
  - **Cursor Interactions:**
    - Subtle trailing custom cursor reticle/glow on desktop pointers (`pointer: fine` only; hidden on touch devices).
    - Reactive graphite rim-light spotlight following the cursor across Bento cards (driven by CSS custom properties / MotionValues — zero React re-renders).
    - Subtle 3D tilt (`±4°`) on hero preview & screenshot frames.
    - Magnetic pull on primary download/CTA buttons.
    - Interactive wireframe keyboard keys & theme chips that ripple and light up on hover/click.
  - **Scroll Choreography:**
    - Smooth inertia scrolling via **Lenis**.
    - Top hairline scroll progress indicator + floating section pill nav with gliding active indicator (`layoutId`).
    - Staggered masked hero reveal with scroll-linked depth parallax on the hero Kestrel window.
    - Scroll-driven Lenovo series ticker (`Legion · LOQ · IdeaPad Gaming · Yoga · Slim · ThinkBook · ThinkPad · V-Series`) shifting with scroll velocity.
    - **Pinned Scroll Showcase:** Sticky app stage that scrubs smoothly across all 6 full-app screenshots (`Overview`, `Thermal`, `Lighting`, `Power`, `Hardware`, `Diagnostics`) with synchronized feature callouts and keyboard-accessible tab buttons.
    - Animated metric counters & comparative RAM bars (`10–15 MB` idle vs `300–700 MB` Electron/WebView2) triggered on viewport entry.
- **Patterns Rejected:** Purple/neon SaaS slop, bloated WebGL scenes that lag laptops, auto-playing audio, fake telemetry claiming to read the visitor's hardware, unlabelled icon buttons, or generic uniform card grids.

## Tech Stack
- **Directory:** `D:\profile editor\website` (isolated from Rust Cargo workspace)
- **Framework:** React 19 + TypeScript + Vite 6
- **Styling:** Tailwind CSS v4 + CSS custom properties matching Kestrel's design tokens
- **Motion:** `framer-motion` (`useScroll`, `useTransform`, `useSpring`, `useMotionValue`, `layoutId`) + `lenis` smooth scroll
- **Icons:** `lucide-react`
- **Build Output:** Pure static bundle (`website/dist/`), deployable directly to GitHub Pages (`kunal-has.github.io/Kestrel/`) or any static host.

## Commands
```powershell
# Run from D:\profile editor\website
npm install
npm run dev          # Local dev server with HMR
npm run build        # Type-check + production static build to dist/
npm run preview      # Preview production build locally
```

## Project Structure
```text
website/
  index.html
  package.json
  vite.config.ts
  tsconfig.json
  public/
    screenshots/            # Crisp PNG captures of all 6 live Kestrel tabs
      overview.png
      thermal.png
      lighting.png
      power.png
      hardware.png
      diagnostics.png
  src/
    main.tsx
    index.css               # Design tokens, spotlight CSS vars, typography, reduced-motion
    data/
      kestrelData.ts        # RAM benchmarks, Lenovo matrix, 12 effects, setup steps, release URLs
    components/
      CustomCursor.tsx      # Desktop-only subtle cursor glow + context label
      ScrollProgress.tsx    # Top hairline progress bar + floating glass pill nav
      SpotlightCard.tsx     # Reusable mouse-tracking border spotlight + subtle 3D tilt card
      MagneticButton.tsx    # Magnetic pull CTA button
      Hero.tsx              # Kinetic headline, live-measured 11.3 MB badge, 3D tilt hero frame
      SeriesMarquee.tsx     # Scroll-velocity Lenovo lineup ticker
      AppShowcase.tsx       # Pinned scroll-scrubbed 6-tab screenshot tour + clickable tabs
      ResourceSection.tsx   # RAM/CPU/GPU comparison bars + table + 5 "Why 10-15 MB?" cards
      LightingLab.tsx       # Interactive live wireframe keyboard (hover ripple + 10 themes + 12 effect chips)
      FanCurveDemo.tsx      # Interactive 10-point curve preview + quiet/balanced/aggressive presets
      SetupGuide.tsx        # 3-step Lenovo Vantage / Fn+Space / Dynamic Lighting conflict guide
      CompatibilityMatrix.tsx # Filterable universal Lenovo laptop support matrix
      ArchitectureFlow.tsx  # Clean interactive Rust → WMI/HID/EnergyDrv/DX12 diagram
      DownloadFooter.tsx    # v0.1.1 Setup & Portable cards, standalone notice, Made by Kunal footer
```

## Code Style
- Clean TypeScript with strict mode enabled (`noUnusedLocals`, `noUnusedParameters`).
- Functional React components under ~200 lines each; data strictly separated in `src/data/kestrelData.ts`.
- All motion uses `useMotionValue` / `useSpring` or CSS variables so mouse movement never triggers React state re-renders.
- Example spotlight pattern:
  ```tsx
  function handleMove(e: React.PointerEvent<HTMLDivElement>) {
    const rect = e.currentTarget.getBoundingClientRect();
    e.currentTarget.style.setProperty('--mx', `${e.clientX - rect.left}px`);
    e.currentTarget.style.setProperty('--my', `${e.clientY - rect.top}px`);
  }
  ```

## Testing & Verification Strategy
- `npx tsc --noEmit` — zero TypeScript errors.
- `npm run build` — clean production bundle with zero warnings/errors.
- Runtime visual verification in a real browser (desktop `1440px`, tablet `1024px`, mobile `375px`):
  - Zero console errors or broken image paths.
  - Verify cursor spotlight, tilt, magnetic buttons, Lenis scroll, pinned 6-tab showcase, interactive keyboard lab, and fan curve demo.
  - Keyboard Tab navigation across all buttons/tabs/links + visible focus rings.
  - `prefers-reduced-motion` check (disables parallax, tilt, marquee drift, and custom cursor cleanly).
- Note: no separate unit test framework added for a pure static showcase site.

## Boundaries
- **Always:**
  - Keep `crates/` and `Kestrel.exe` completely untouched (do NOT modify or break `screen_sync.rs` or any Rust code).
  - Match exact factual numbers from `README.md` and live measurement (`11.3 MB` observed in tray, `10–15 MB` idle, `15–22 MB` active, `5.93 MB` Setup installer, `12.24 MB` portable `.exe`, `v0.1.1`, `https://github.com/kunal-has/Kestrel`).
  - Keep `website/node_modules/` and `website/dist/` gitignored.
- **Ask first:**
  - Adding a GitHub Pages deployment workflow (`.github/workflows/pages.yml`) and pushing `website/` to GitHub.
  - Capturing live screenshots of the running `Kestrel.exe` window (temporarily brings Kestrel forward on screen to click/capture its 6 tabs).
- **Never:**
  - Reuse old bug/WIP screenshots from `.user_uploaded/` on the public website.
  - Add tracking scripts, analytics, external video embeds, or heavy unoptimized images.

## Success Criteria
- All 6 real, crisp Kestrel app screenshots (`Overview`, `Thermal`, `Lighting`, `Power`, `Hardware`, `Diagnostics`) are displayed cleanly with usage explanations.
- Every section matches the factual content of `README.md` (resource usage, Lenovo Vantage / `Fn + Space` guide, universal Lenovo matrix, 12 lighting effects, custom fan curve safety, standalone zero-dependency usage, built-in Software Update, Made by Kunal).
- Hovering the cursor triggers visible, silky feedback (spotlight rims, 3D tilt, magnetic CTAs, interactive keyboard keys) and scrolling triggers smooth choreography (progress bar, velocity marquee, parallax hero, pinned 6-tab tour, reveal counters).
- Zero horizontal overflow at `375px`, `768px`, `1024px`, and `1440px`; `npm run build` passes cleanly with zero errors.

## Out of Scope (Deferred — V2)
- Live GitHub API download-count fetching (keep static zero-network fast load for V1; direct release links work immediately).
- Multi-language (i18n) translation.
- Dedicated dark/light theme switcher (Kestrel's brand identity is Sculpted Matte Obsidian).
- Embedded video demo loop (can add recorded MP4 reel once captured separately).

## Open Questions
1. **Screenshots:** Should I capture fresh PNG screenshots directly from your currently running `Kestrel.exe` across all 6 tabs, or would you prefer to provide your own screenshots?
2. **Deployment:** Should I also add a GitHub Pages workflow (`.github/workflows/pages.yml`) so it auto-publishes to `https://kunal-has.github.io/Kestrel/` when pushed?
