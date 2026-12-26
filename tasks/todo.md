# Task Checklist: Kestrel Desktop UI v2

Source plan: `tasks/plan.md` · Source spec: `SPEC-ui-v2.md`

## Task 1: Embed Doto font & rewrite `theme.rs`
- [x] Compact static `Doto` TTF (`38.1 KB`) saved to `crates/kestrel-app/assets/Doto-SemiBold.ttf` and embedded via `include_bytes!`.
- [x] `theme.rs` rewritten with pure obsidian monochrome tokens (`#08080A` canvas, `#0E0F13` panel, `#1C1E26` opaque hairline, L-corner ticks), `display()` (`Doto`) + unified `mono()`/`sans()` (`CascadiaMono`/`Consolas`) quantized strictly to 6 total atlas buckets.
- [x] Unit tests added in `theme.rs` verifying `<= 6` atlas buckets and valid `<100 KB` TTF.

## Task 2: Upgrade `widgets.rs` with architectural monochrome visualizations
- [x] Added `segmented_meter_row`, `hatched_radial_dial`, `block_heatmap`, `keycap_hint`, `inverted_pill`, `hairline_divider`, and reskinned `toggle_switch`, `segmented_bar`, `pill_grid`, `hairline_slider_f32`, `battery_cell_bar`, `draw_sparkline`, `pill_badge`, `star_action_capsule`.

## Task 3: Rebuild `app.rs` shell layout
- [x] `52px` slim left vertical icon rail with circular metallic Kestrel emblem, grouped hairline icons, active square box, live battery `%` pill, and bottom-anchored Diagnostics.
- [x] `44px` top header bar with Doto title, 1-click Thermal Mode switcher, frameless window buttons, and full-bar drag.
- [x] `26px` bottom keyboard-nav strip (`^1 OVERVIEW` … `^6 DIAG`) with working `Ctrl+1..6` hotkeys + live CPU/Fan/version readout.
- [x] Permanent `276px` right column removed; `0 Hz` hidden tray repaint and working-set trim preserved.

## Task 4: Rebuild `views/overview.rs`
- [x] Row 1: Focal 4-column KPI hero (`CPU`, `dGPU`, `Fan 1/2`, `Power`) + live waveform + dual hatched architectural radial dials.
- [x] Row 2 (3-column grid): 22-segment pill-bar subsystem meters, Quick Controls + live 24-cell RGB strip, and rolling 60s thermal block heatmap matrix.

## Task 5: Upgrade `views/thermal.rs` & `views/power.rs`
- [x] `thermal.rs`: Sharp architectural 10-point curve editor, Doto stat readouts, crisp `2px` safety hatch & tooltips.
- [x] `power.rs`: Big Doto battery percentage hero, 20-segment battery cell bar, dual sparkline + wattage block heatmap matrix, charge/ThinkPad limits, and AC/Battery automation rules.

## Task 6: Upgrade `views/hardware.rs`, `views/diagnostics.rs`, & polish `views/lighting.rs`
- [x] `hardware.rs`: Sharp architectural Hz tiles with Doto readouts, GPU MUX, input/BIOS toggles, autostart, Software Update card.
- [x] `diagnostics.rs`: Architectural probe grid, live sensor table, Conflict Guard, WMI inspector, self-tests.
- [x] `lighting.rs`: Full 12-effect / 10-theme / 16.7M picker / Music FFT / Screen Sync / Presets / Events parity reskinned to sharp `2px` obsidian hairlines & square theme chips.

## Task 7: Thermal & Autostart Reliability Fixes
- [x] `WM_ENDSESSION` (`wparam != 0`) steps `Performance (3)` / `Custom (255)` down to `Balanced (2)` + `WindowsPowerMode::Balanced`; `WM_QUERYENDSESSION` no longer double-writes WMI.
- [x] `WmiThermalProvider::set_mode` skips redundant `SetSmartFanMode` write when firmware is already in target mode; `backend.rs` syncs Windows Power Mode overlay + `FanEngine::sync_external_thermal_mode`.
- [x] `set_autostart_enabled(true)` writes clean Task Scheduler XML with `DisallowStartIfOnBatteries=false` and `StopIfGoingOnBatteries=false` (+ unit test).

## Verification Checkpoint
- [x] `cargo clippy --workspace --all-targets -- -D warnings` passed (0 warnings, 0 errors).
- [x] `cargo test -p hw-core -p hw-wmi -p hw-keyboard -p hw-power -p hw-ec -p hw-fan` passed (29 passed, 0 failed).
- [ ] Local release build (`Kestrel.exe` / Setup) & GitHub push intentionally paused per user instruction.
