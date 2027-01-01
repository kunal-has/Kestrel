# Changelog

All notable changes to **Kestrel** are documented in this file.

## [v0.1.7] — 2027-01-02

### Screen Sync Keyboard — Color Correction & True Black Off
- **True Black = LEDs Off:** Removed the minimum brightness floor (`avg_val.max(0.08)`) and dark-blue fallback in Screen Sync so black and near-black scenes smoothly turn keyboard LEDs completely **off** (`#000000`), including true hardware blackout on 4-Zone ITE, Spectrum, and LampArray (`intensity = 0`) controllers.
- **Per-Zone Isolation:** Tightened Screen Sync Gaussian bleed (`sigma = 1.15`) so black areas on one side of the screen stay off instead of bleeding color from adjacent bright zones.
- **Full LED Color Correction Controls:** Added **LED Gamma** (`1.0–3.0`, matches linear PWM keyboard LEDs to sRGB monitors so oranges, reds, and shadows look accurate), **Black Cutoff** (`0–25%`), **Color Temperature** (Cool ↔ Warm), **Red / Green / Blue Gain** sliders (`40–120%`), expanded **Vibrance** (`0.5–2.5x`), a live 4-zone preview strip (`OFF` badge when dark), and 1-click presets (**Lenovo Balanced**, **Neutral**, **Warm Cinema**, **Vivid**).

### Single-Lit White Keyboard — Music Sync Fixed
- **Correct Lenovo EnergyDrv KBLC Protocol:** Switched `EnergyDrv` white backlight control to the verified `0x83102144` (`KBLC`) IOCTL (`0x01` capability, `0x22`/`0x32` status, `0x00023`–`0x20023` / `0x00033`–`0x30033` level commands) with automatic 2-level / 3-level detection instead of the non-working `0x831020F4` call.
- **Automatic WMI Fallback:** Added a composite white backlight provider (`EnergyDrv KBLC` → `LENOVO_GAMEZONE_DATA::SetKeyboardLight` → `LENOVO_LIGHTING_METHOD::Set_Lighting_Current_Status`) so IdeaPad, Yoga, ThinkBook, LOQ, and Legion single-lit keyboards all drive physical LEDs reliably.
- **Crisp Beat & Trough Pacing:** Replaced the beat-latch logic with a rising-edge beat detector + mandatory post-beat trough (`Off` / `Low`) so single-lit white keyboards (including 1-level Off/On and 2-level Off/Low/High models) visibly dance to every kick instead of locking solid High.
- **Immediate Audio Device List & Diagnostics:** Fixed the white-FX live frame forwarder so the Windows audio output dropdown populates immediately even before playback starts, and surfaces any hardware write warning in the UI.

### Sleep & Resume Reliability
- **No More Quitting on Laptop Sleep:** Removed aggressive `wgpu` DX12 `memory_budget_thresholds` (`50%` / `85%`) that caused false `OutOfMemory` / device-loss aborts when DXGI memory budgets reset during Modern Standby or S3 sleep.
- **Sleep-Aware Renderer & Non-Panicking GPU Errors:** Added `PBT_APMSUSPEND` / `PBT_APMRESUMEAUTOMATIC` suspension tracking to pause GPU repaints and working-set trims while asleep, attached non-panicking `wgpu` uncaptured-error & device-lost handlers, and switched release builds from `panic = "abort"` to `panic = "unwind"` so transient background errors cannot terminate the app.
- **Persistent Diagnostics Log:** Startup, power events, GPU adapter selection, and panics now log cleanly to `%APPDATA%\Kestrel\kestrel.log`.

### Universal Laptop Launch & Installer Fixes
- **Zero VC++ Redistributable Dependency:** Statically linked the MSVC C runtime (`+crt-static`) — `Kestrel.exe` no longer imports `VCRUNTIME140.dll` and opens out of the box on fresh Windows 10/11 laptops.
- **Fixed Installer Post-Install Launch:** Removed `runascurrentuser` from Inno Setup `[Run]` so the elevated installer launches `Kestrel.exe` directly without hitting Win32 Error 740 (`ERROR_ELEVATION_REQUIRED`).
- **Universal GPU Fallback Chain:** Replaced strict DX12-only startup with automatic adapter fallback (`DX12 Integrated → DX12 Discrete → DX12 WARP → Vulkan → OpenGL`), adaptive adapter limits, safe `SetDllDirectoryW("")` DLL hygiene (no longer breaking GPU `DriverStore` paths), resilient single-instance mutex/window restore, and a native error dialog if graphics init ever fails.

---

## [v0.1.6]
- Kestrel UI floating pill navbar, NVAPI/NVML GPU Tuning tab with 3 profile slots, 10-point EC fan curves, 60 Hz 12-effect RGB & white backlight studio, Conflict Guard, and SHA-256 verified self-updater.
