# Spec: Kestrel Desktop UI v2 — Monochrome Telemetry Grid & Dot-Matrix Typography

## Objective

Redesign Kestrel's desktop UI (`crates/kestrel-app`) into an ultra-clean, high-craft **Monochrome Architectural Telemetry Dashboard** inspired by the two supplied visual references — **without copying either layout verbatim**, **without losing a single existing hardware feature**, and **while keeping RAM and CPU usage strictly identical to v0.1.2** (`10–15 MB` tray idle, `15–22 MB` active window, `< 1%` active CPU, `0 Hz` hidden, `D3cold` sleeping dGPU).

### Design Synthesis (Inspiration Only — Not a Clone)

1. **From Reference 1 (Architectural Dark Dashboard):**
   - **Pure Obsidian Canvas (`#08080A` / `#0C0D10`)** replacing soft blue-tinted gray rounded bubbles (`20px` corners).
   - **Sharp Architectural Grid (`radius 2–4px`)** with whisper-thin `1px` opaque graphite hairlines (`#1E2028`) and crisp illuminated **L-shaped corner ticks (`┌ ┐ └ ┘`)** on primary panels.
   - **Slim Left Vertical Icon Rail (`52px`)** separated by a clean `1px` vertical rule: circular metallic Kestrel emblem at top, grouped crisp hairline navigation icons with subtle square active container (`#1B1D24`), and utility/diagnostics icon anchored at the bottom.
   - **Clean Top Title Bar (`44px`)** separated by a `1px` horizontal rule: small section glyph + active page title on the left, live compact hardware mode/status readouts + frameless window controls (`—`, `□`, `×`) on the right, full-bar window dragging.
   - **High-Craft Monochrome Data Visualizations** (pure `egui::Painter` vectors, zero extra memory):
     - **Segmented pill-bar rows** (sequence of crisp tiny bars for CPU load, Fan 1/2 RPM %, Battery charge/health, Audio 4-band levels).
     - **Hatched / Architectural Radial Ring** (high-contrast monochrome ring with subtle diagonal hatch fill for primary thermal/fan load readouts).
     - **Block Matrix Activity Grid** (rolling 60-second discrete cell intensity heatmap for CPU temp / battery wattage history with a minimal `LOW ░░▒▒▓▓██ HIGH` legend).
     - **Inverted White Data Pills** (`#F2F4F8` bg, `#08080A` text) used sparingly for key active readouts and primary CTAs.
   - **Monochrome-First Color Discipline:** Pure obsidian, graphite, silver, and chalk white across chrome — reserving saturated color strictly for tiny semantic deltas/indicators (`#34D374` healthy/up, `#F5A828` custom, `#F25757` performance/safety `≥92°C`) and the live RGB keyboard preview & 16.7M color picker inside Lighting Studio.

2. **From Reference 2 (Dot-Matrix Display + Technical Monospace Typography):**
   - **Dot-Matrix Display Typeface (`Doto` static single-weight `.ttf`, ~50–70 KB embedded via `include_bytes!`)** for major page titles, hero telemetry numbers (`44°C`, `2,600`, `80%`), and section headings — matching the Kestrel website's brand identity.
   - **Crisp Technical Monospace (`CascadiaMono.ttf` / `consola.ttf`, loaded from `C:\Windows\Fonts\`, 0 bytes binary overhead)** for body copy, labels, tables, buttons, and metadata, with `UPPERCASE` tracked micro-labels and restrained `[ 01 ]` / `Fn+Q` / `Fn+Space` inverted keycap badges.
   - **Optional Bottom Keyboard Hint Strip (Ultra-Compact `24px`, single hairline):** Minimal `Ctrl+1..6` tab shortcuts + `Fn+Q` / `Fn+Space` status + live `v0.1.x` tag (configurable / open question below).

### User Stories & Functional Parity
- Every existing control across all 6 tabs (**Overview**, **Thermal & Fans**, **Lighting Studio**, **Power & Battery**, **Hardware & Display**, **Diagnostics**) remains 100% wired to `BackendCmd` / `BackendEvent` and adapts dynamically to each Lenovo laptop family (`Legion`, `LOQ`, `IdeaPad`, `Yoga`, `ThinkBook`, `ThinkPad`, `V-Series`).
- Switching Thermal Modes (`Quiet`, `Balanced`, `Performance`, `Custom`) stays reachable in 1 click from any screen (via a sleek compact top-bar / header mode selector or collapsible right inspector strip — replacing the bulky `276px` permanent right stacked-card column so the main grid has way more breathing room).

---

## Tech Stack

- **Language:** Rust (`edition = "2021"`, stable MSVC x86_64)
- **GUI Framework:** `eframe 0.38.1` (`egui` + `wgpu` DX12-only `LowPower` backend — **zero new Rust crate dependencies**)
- **Fonts:**
  - Display: Single static `Doto` TTF (`crates/kestrel-app/assets/Doto-SemiBold.ttf`, ~55 KB, SIL OFL 1.1) embedded via `include_bytes!`.
  - UI / Mono: Windows system `CascadiaMono.ttf` → `consola.ttf` fallback (loaded from `C:\Windows\Fonts\`, 0 KB binary cost).
  - Fallback proportional (for rare Unicode glyphs): Windows `segoeui.ttf` appended as secondary fallback in the family list only when needed (or skipped if mono covers all UI glyphs cleanly, saving RAM).
- **Hardware Crates (Untouched by UI work):** `hw-core`, `hw-wmi`, `hw-energydrv`, `hw-ec`, `hw-power`, `hw-fan`, `hw-keyboard`

---

## Commands

> **Note:** Local builds and releases remain paused until explicitly requested by the user.

```powershell
# Type-check & lint (fast verification)
cargo clippy --workspace --all-targets

# Unit tests across hardware & app crates
cargo test --release -p hw-core -p hw-wmi -p hw-keyboard -p hw-power -p hw-ec -p hw-fan

# Release binary build (only when user requests build)
cargo build --release --bin kestrel

# Installer build (only when user requests release)
& 'C:\Users\kayst\AppData\Local\Programs\Inno Setup 6\ISCC.exe' 'D:\profile editor\installer\Kestrel.iss'
```

---

## Project Structure

Only UI files under `crates/kestrel-app/` change for the redesign:

```text
crates/kestrel-app/
├── assets/
│   ├── Doto-SemiBold.ttf      # NEW: compact single-weight dot-matrix display font (~55 KB)
│   ├── icon.ico               # EXISTING: metallic chrome Kestrel icon (untouched)
│   └── icon_{32,64,128}.rgba  # EXISTING: pre-baked tray/window/emblem icons (untouched)
└── src/
    ├── theme.rs               # REWRITE: Obsidian palette, corner-tick frames, 6-step quantized Doto + Mono fonts
    ├── widgets.rs             # REWRITE: Segmented pill meters, hatched arc dial, heatmap grid, inverted keycaps, crisp toggles/sliders
    ├── app.rs                 # REWRITE: Slim 52px left icon rail, 44px top header bar, quick Thermal/Slot switcher, Ctrl+1..6 hotkeys
    └── views/
        ├── overview.rs        # REWRITE: 2-tier architectural grid (KPI hero + hatched dial + segmented bars + rolling heatmap + quick controls)
        ├── thermal.rs         # REWRITE: Monochrome grid curve editor, discrete step readout, hysteresis & mode bar
        ├── lighting.rs        # RESKIN: Same 12 effects, 10 themes, 16.7M picker, Music FFT meter, Screen Sync, Presets & Events in v2 visual language
        ├── power.rs           # REWRITE: Segmented battery bars, rolling wattage matrix, charge modes/ThinkPad thresholds, AC/Battery rules
        ├── hardware.rs        # REWRITE: Display Hz, GPU MUX, input/BIOS toggles, autostart, Software Update card in architectural hairline layout
        └── diagnostics.rs     # REWRITE: Monospace sensor probe table, raw fan table inspector, 1-click Conflict Guard
```

---

## Code Style

- **Zero per-frame heap allocations in paint loops** — pre-size buffers or draw directly onto `ui.painter()`.
- **Strict 6-size font quantization** across the entire app so `egui`'s GPU glyph atlas never bloats RAM:
  - `Display (Doto)`: `14.0`, `20.0`, `28.0` (3 steps)
  - `Mono (Cascadia/Consolas)`: `10.0`, `11.5`, `13.0` (3 steps)
  - Total = **6 rasterized font sizes** (identical atlas footprint to v0.1.2!).
- **Opaque matte color tokens only** for borders and panels — never premultiplied translucent white strokes that cause glare/banding on DX12.
- **Idiomatic painter primitive example:**

```rust
/// Architectural panel frame with 1px opaque graphite border and crisp L-corner ticks.
pub fn grid_panel<R>(
    ui: &mut egui::Ui,
    corner_ticks: bool,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let resp = egui::Frame::new()
        .fill(BG_PANEL) // #0C0D10
        .stroke(Stroke::new(1.0, BORDER_GRID)) // #1C1E26
        .corner_radius(CornerRadius::same(2))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add_contents(ui)
        });
    if corner_ticks {
        paint_corner_ticks(ui.painter(), resp.response.rect, 7.0, TICK_BRIGHT);
    }
    resp
}

/// Segmented horizontal pill-bar meter (inspired by Reference 1 Traffic Sources).
pub fn segmented_meter(
    ui: &mut egui::Ui,
    fraction: f32,
    segments: usize,
    active_color: Color32,
) {
    let avail_w = ui.available_width().max(80.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 6.0), Sense::hover());
    let p = ui.painter();
    let gap = 2.5;
    let seg_w = ((rect.width() - gap * (segments - 1) as f32) / segments as f32).max(2.0);
    let lit = (fraction.clamp(0.0, 1.0) * segments as f32).round() as usize;
    for i in 0..segments {
        let x0 = rect.min.x + i as f32 * (seg_w + gap);
        let seg = Rect::from_min_max(Pos2::new(x0, rect.min.y), Pos2::new(x0 + seg_w, rect.max.y));
        p.rect_filled(seg, CornerRadius::same(1), if i < lit { active_color } else { BG_CELL_OFF });
    }
}
```

---

## Testing Strategy

1. **Compile & Lint Gate:** `cargo clippy --workspace --all-targets` passes with **0 warnings and 0 errors**.
2. **Unit Test Gate:** All existing unit tests in `hw-core`, `hw-wmi`, `hw-keyboard`, `hw-power`, `hw-ec`, `hw-fan` continue to pass (`cargo test --release ...`), plus pure unit tests in `kestrel-app` for font-size quantization (asserting `<= 6` unique `(FontFamily, u32)` buckets) and heatmap/meter math.
3. **Layout & Visual Audit (when built):**
   - Verify zero overlapping or clipped text at minimum size (`1060×700`), default size (`1180×760`), and maximized across all 6 tabs.
   - Verify live 60 Hz keyboard wireframe preview in Lighting Studio and live 1s telemetry updates on Overview & Thermal.
4. **Resource Budget Verification (when built):**
   - Measure Task Manager `WorkingSet64` and CPU % in System Tray (hidden) and Open Window (Overview):
     - Tray Idle RAM: `10–15 MB` (`< 0.1%` CPU, `0 Hz` repaint)
     - Window Open RAM: `15–22 MB` (`< 1.0%` CPU, `D3cold` dGPU)

---

## Boundaries

- **Always:**
  - Preserve 100% of existing Kestrel functionality, hardware commands, and universal Lenovo family adaptation.
  - Keep font quantization at `≤ 6` sizes total and avoid continuous idle repaint loops (`ctx.request_repaint()` only during active <200 ms transitions or live lighting preview).
  - Use opaque matte borders (`Color32::from_rgb`) to guarantee crisp, glare-free lines in DX12.
  - Keep the circular metallic chrome Kestrel emblem in the top-left rail, window titlebar/taskbar, and system tray.
- **Ask First:**
  - Adding any new Rust crate dependency to `Cargo.toml`.
  - Bundling a font file larger than `100 KB`.
  - Modifying any hardware crate (`hw-core`, `hw-wmi`, `hw-keyboard`, `hw-fan`, `hw-power`, `hw-ec`, `hw-energydrv`).
  - Running `cargo build`, building an installer, or pushing/releasing on GitHub.
- **Never:**
  - Touch `crates/hw-keyboard/src/screen_sync.rs` (working Win32 `StretchBlt` Screen Sync capture engine).
  - Re-introduce WebView2, Vulkan/OpenGL backends, MSAA, or background polling loops that wake a sleeping `D3cold` dGPU.
  - Copy proprietary text, branding, or unrelated business metrics from the reference screenshots.
  - Drop or hide existing Lighting Studio features (12 effects, 10 themes, 16.7M picker, Music FFT 4-band meter, Reactive overlay, Presets, Events & Automations).

---

## Success Criteria

- [ ] App shell features a `52px` hairline left icon rail (with metallic Kestrel emblem), `44px` top header bar (title, quick hardware mode control, frameless window buttons), and obsidian `#08080A` architectural grid panels with `1px` borders and crisp L-corner ticks.
- [ ] Display headings and hero metrics render in embedded dot-matrix `Doto` font; all body/UI text renders in crisp Windows monospace (`CascadiaMono` / `Consolas`); total unique rasterized `(family, size)` combinations `<= 6`.
- [ ] Overview includes bespoke monochrome hardware visualizations: multi-metric KPI header, hatched/architectural radial gauge, segmented pill-bar rows, and a rolling 60-second thermal intensity block matrix.
- [ ] All 6 tabs (`Overview`, `Thermal`, `Lighting`, `Power`, `Hardware`, `Diagnostics`) share the unified v2 design language with zero overlapping text at `1060×700`, `1180×760`, and maximized.
- [ ] Zero new Rust dependencies; `cargo clippy --workspace --all-targets` produces 0 warnings; all workspace tests pass.
- [ ] Resource footprint stays within `10–15 MB` idle tray RAM, `15–22 MB` active window RAM, `< 1%` active CPU, and `D3cold` sleeping dGPU.

---

## Out of Scope (Deferred)

- **Light / Inverted theme toggle** (`^I INVERT` from Reference 2) — deferred to V2.1 to avoid doubling surface tokens and risking contrast regressions.
- **Website screenshots refresh & `v0.1.3` GitHub Release** — deferred until the user builds, visually inspects, and explicitly asks to release.
- **Custom user-configurable accent color picker for app chrome** — deferred; keep monochrome discipline first.

---

## Decisions Locked (Approved)

1. **Quick Thermal Mode & RGB Switcher:** Replace the bulky `276px` permanent right stacked-card column with a sleek 1-click **Thermal Mode** (`QUIET | BAL | PERF | CUSTOM`) switcher in the **top `44px` header bar** (plus RGB slot switcher when on Lighting). Gives the main architectural grid maximum breathing room.
2. **Bottom `24px` Keyboard Shortcut Bar:** Included — ultra-clean monochrome hairline strip with inverted keycap hints (`^1 OVERVIEW` … `^6 DIAG`), live `Fn+Q` / `Fn+Space` status, and working `Ctrl+1..6` hotkeys.
3. **Earlier Hardware/Autostart Bug Fixes:** Queued as a dedicated final slice after the UI redesign (sign-out calm-down to `Balanced`, skipping redundant `SetSmartFanMode` writes + syncing Windows Power Mode overlay, and fixing `KestrelAutostart` battery flags). Still **zero local release builds / GitHub pushes** until explicitly asked.
