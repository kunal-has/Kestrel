# Implementation Plan: Kestrel Desktop UI v2

Source spec: `SPEC-ui-v2.md`

## Overview
Rebuild Kestrel's desktop UI (`crates/kestrel-app`) into an ultra-clean **Monochrome Architectural Telemetry Dashboard** (Reference 1) paired with **Dot-Matrix Display (`Doto`) + Technical Monospace (`CascadiaMono`/`Consolas`)** typography (Reference 2), while keeping RAM (`10–15 MB` tray idle, `15–22 MB` active window), CPU (`< 1%` active, `0 Hz` hidden), and dGPU (`D3cold`) strictly unchanged. Finish with the 3 diagnosed thermal/autostart backend fixes.

## Architecture Decisions
- **6-Size Quantized Dual-Font Atlas:** Embed one compact static `Doto` TTF (`<= 80 KB`) via `include_bytes!` for display headings & hero KPI numbers (`14.0`, `20.0`, `28.0`) and load system `CascadiaMono.ttf` / `consola.ttf` for all UI/mono text (`10.0`, `11.5`, `13.0`). Total = 6 unique glyph atlas sizes (identical GPU memory to v0.1.2).
- **Zero-Allocation Architectural Primitives:** Replace soft `20px` bubbles with sharp `2px` `#0C0D10` panels, `1px` opaque `#1C1E26` borders, illuminated L-corner ticks (`┌ ┐ └ ┘`), segmented horizontal pill meters, diagonal hatched monochrome radial rings, and a rolling 60s thermal/wattage block matrix heatmap — all painted directly via `egui::Painter`.
- **Full-Width Grid Shell:** Replace the `276px` permanent right stacked-card column with a `52px` left vertical icon rail, a `44px` top header bar (page title + 1-click Thermal/RGB quick bar + frameless window controls), and a `24px` bottom keyboard shortcut strip (`Ctrl+1..6`).
- **Preserve All Hardware & Lighting Logic:** `lighting.rs` retains all 12 effects, 10 themes, 16.7M HSV picker, Music FFT 4-band meter, Screen Sync, Reactive overlay, Presets, and Events & Automations — reskinned automatically through shared `theme` / `widgets` tokens plus targeted visual polish.

## Task List

### Phase 1: Foundation (Font, Theme & Core Widgets)
- [ ] Task 1: Embed compact static `Doto` display font and rewrite `theme.rs` with obsidian architectural palette, corner-tick frames, and 6-size font quantization + unit tests.
- [ ] Task 2: Upgrade `widgets.rs` with monochrome architectural primitives (segmented pill meters, hatched radial gauge, rolling block heatmap matrix, inverted keycap badges, sharp toggles/sliders/segmented bars).

### Checkpoint: Foundation
- [ ] `cargo check --bin kestrel` & `cargo test -p kestrel-app` pass with 0 warnings.

### Phase 2: App Shell & All 6 Views
- [ ] Task 3: Rebuild `app.rs` shell (`52px` left icon rail with metallic Kestrel emblem, `44px` top header bar with live Thermal/Slot switcher & window buttons, `24px` bottom `Ctrl+1..6` shortcut strip, zero permanent right column).
- [ ] Task 4: Rebuild `views/overview.rs` (multi-metric KPI hero with hatched thermal/fan dial, segmented hardware bars, rolling 60s thermal heatmap matrix, quick controls & live RGB/battery strip).
- [ ] Task 5: Upgrade `views/thermal.rs` & `views/power.rs` (architectural 10-point curve grid, segmented battery/wattage matrix, charge limits, AC/Battery rules).
- [ ] Task 6: Upgrade `views/hardware.rs`, `views/diagnostics.rs`, and polish `views/lighting.rs` to match the sharp obsidian hairline + Doto/Mono aesthetic cleanly without losing a single lighting feature.

### Checkpoint: Complete UI v2
- [ ] `cargo clippy --workspace --all-targets` passes with 0 warnings.
- [ ] Zero overlapping text or broken widget bindings across all 6 views.

### Phase 3: Thermal & Autostart Reliability Fixes
- [ ] Task 7: Apply the 3 diagnosed backend/system fixes (sign-out calm-down to `Balanced` on real `WM_ENDSESSION`, skip redundant `SetSmartFanMode` writes + sync Windows Power Mode overlay + sync `FanEngine` mode, and fix `KestrelAutostart` XML battery flags) + unit tests.

### Checkpoint: Final Verification
- [ ] `cargo clippy --workspace --all-targets` & full workspace unit tests pass with 0 warnings.
- [ ] Do NOT build release EXE/installer or push to GitHub until user explicitly approves.

## Risks and Mitigations
| Risk | Impact | Mitigation |
|------|--------|------------|
| Dot-matrix font bloats binary or GPU glyph atlas RAM | High | Use a single static weight TTF (`<= 80 KB`), quantize strictly to 3 Display + 3 Mono sizes (6 total), and verify with a unit test. |
| `lighting.rs` (2409 lines) regressions | High | Keep `theme::hero_card`, `theme::card`, `theme::bento_header`, `widgets::*` signatures backward-compatible while reskinning their internals + targeted polish in `lighting.rs`. |
| Unintended hardware side effects during sign-out/mode switch | Med | Keep `WmiFanController` & `WmiThermalProvider` changes minimal, verified by unit tests, and never touch `hw-keyboard/src/screen_sync.rs`. |
