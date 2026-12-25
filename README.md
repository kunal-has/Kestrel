<div align="center">

# Kestrel

**Ultra-Light, Universal Hardware Control Center for All Lenovo Laptops**

*Pure Native Rust · Sculpted Matte Bento UI · ~15–25 MB RAM · Zero Telemetry · Zero Bloat*

[![Release](https://img.shields.io/github/v/release/kunal-has/Kestrel?style=flat-square&color=E2E5EC&labelColor=191D26)](https://github.com/kunal-has/Kestrel/releases/latest)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20x64-191D26?style=flat-square)](https://github.com/kunal-has/Kestrel/releases/latest)
[![Built With](https://img.shields.io/badge/Built%20With-Pure%20Rust%20%2B%20DX12-191D26?style=flat-square)](https://www.rust-lang.org/)
[![RAM Usage](https://img.shields.io/badge/RAM-15--25%20MB%20Active%20%7C%2015--18%20MB%20Idle-34D374?style=flat-square&labelColor=191D26)](#-pc-resource-usage-ram-cpu--gpu)
[![License](https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-191D26?style=flat-square)](Cargo.toml)

[**Download Kestrel v0.1.1 Setup (.exe)**](https://github.com/kunal-has/Kestrel/releases/latest) · [**Portable Binary**](https://github.com/kunal-has/Kestrel/releases/latest) · [**Report an Issue**](https://github.com/kunal-has/Kestrel/issues)

</div>

---

> [!IMPORTANT]
> ### Before You Start — Prevent Lighting Conflicts (`Lenovo Vantage` & `Fn + Space`)
>
> To let **Kestrel** take clean, flicker-free control of your Lenovo keyboard lighting (4-Zone RGB, Per-Key Spectrum, or LampArray):
>
> 1. **Disable Lighting Effects in Lenovo Vantage — or Uninstall Vantage Completely:**
>    Lenovo Vantage (and Legion Space / Legion Zone) runs background services that continuously write to the same USB HID keyboard controller (`0x048D`) and ACPI WMI endpoints. Open **Lenovo Vantage → Lighting / Spectrum** and turn **off** its lighting effects — or **uninstall Lenovo Vantage completely**, as Kestrel natively replaces its thermal modes, fan curves, battery conservation/rapid charge, GPU MUX, display refresh rate, and lighting controls without background telemetry or bloatware.
> 2. **Turn Off Prebuilt Hardware Lights with `Fn + Space`:**
>    Lenovo laptops store prebuilt factory lighting profiles directly inside the keyboard's embedded controller (EC), cycled by **`Fn + Space`**. Press **`Fn + Space`** to cycle the laptop's prebuilt firmware lighting to **Off** before letting Kestrel drive your slots. Once running, Kestrel actively intercepts **`Fn + Space`** (via both Lenovo WMI event streams and direct ITE `0x048D` HID hardware state detection) so pressing `Fn + Space` smoothly cycles **Kestrel's own quick slots** (`Off → Slot 1 → Slot 2 → Slot 3 → Slot 4`).
> 3. **Disable Windows Dynamic Lighting:**
>    Turn off **Dynamic Lighting** in Windows Settings — or flip it off with 1 click inside Kestrel's **Diagnostics → Conflict Guard** tab, where you can also safely pause conflicting Lenovo background services (`LenovoVantageService`, `LITSSVC`, `ImControllerService`) and `\Lenovo\` scheduled tasks.

---

## Architecture Overview

```mermaid
flowchart LR
    UI["Kestrel Sculpted Matte Bento UI\n(Pure Rust · egui + DX12 LowPower)"]
    BE["Async Hardware Backend\n(Single-Worker Tokio + 1s Telemetry)"]
    ACT["Lighting Actor\n(Phase-Locked 60Hz HID + Preview · 0% Idle CPU)"]
    WMI["Lenovo ACPI / WMI\n(GameZone · ITS · ThinkPad BIOS)"]
    DRV["EnergyDrv & Power\n(AcpiVpc · PWRMGRV · Win32 Battery)"]
    HID["USB HID RGB\n(Per-Key 960B · 4-Zone 0x048D · LampArray)"]
    EC["PawnIO EC\n(Signed Kernel Driver · Optional)"]

    UI <--> BE
    BE --> WMI
    BE --> DRV
    BE --> EC
    BE <--> ACT
    ACT --> HID
```

---

## PC Resource Usage (RAM, CPU & GPU)

Unlike Electron, Chromium, or WebView2 hardware utilities (which routinely consume **300–700 MB** of RAM and keep discrete GPUs awake), Kestrel is compiled to a **single native Rust binary** using a lean **DX12-only low-memory `wgpu`** pipeline with automatic Windows working-set trimming and `0`-CPU idle sleeps.

Measured live on a **Lenovo LOQ (16-thread CPU, RTX dGPU, Windows 11 x64)**:

| State / Workload | Working Set RAM (Task Manager) | CPU Usage | Discrete GPU (`dGPU`) | Notes |
| :--- | :---: | :---: | :---: | :--- |
| **Hidden in System Tray (Idle / Static / Hardware Native)** | **15 – 18 MB** | **< 0.3%** | **Asleep (`D3cold`)** | Automatic Win32 `SetProcessWorkingSetSize` trim after DXGI releases swapchain; UI repaints paused (`0 Hz`). |
| **Window Open — Mission Control (Live 1s Telemetry)** | **15 – 25 MB** *(22.4 MB measured)* | **~0.8 – 1.5%** | **Asleep (`D3cold`)** | Settled working-set trimming + DX12 `LowPower` iGPU; zero NVML wake-ups while dGPU sleeps. |
| **Lighting Studio — Static / Idle Reactive / Thermal** | **18 – 26 MB** | **~0.5 – 1.2%** | **Asleep (`D3cold`)** | Compositor sleeps automatically when visually static; wakes in `< 0.5 ms` on keypress. |
| **Lighting Studio — Active 60 Hz Wave / Music / Screen Sync** | **25 – 45 MB** | **~1.5 – 3.5%** | **Asleep (`D3cold`)** | Drift-free **60 Hz** deadline-paced USB HID + preview (`Auto-Pace` scales 15–60 Hz automatically). |
| **Hardware Native Lighting Mode** | **15 – 20 MB** | **0.0% (Lighting)** | **Asleep (`D3cold`)** | Sends one ITE firmware HID packet and puts the lighting compositor completely to sleep. |

### Binary & Installer Footprint
- **Windows Setup Installer (`Kestrel-0.1.1-Setup.exe`)**: **`5.92 MB`** (LZMA2 compressed, Start Menu & optional Desktop shortcuts, clean uninstall, automatic upgrade-in-place).
- **Standalone Portable (`Kestrel.exe`)**: **`12.2 MB`** (zero DLLs, zero .NET / WebView2 / Electron runtime required).

---

## Universal Support for ALL Lenovo Laptops

Kestrel probes every ACPI WMI, EnergyDrv, ThinkPad BIOS, Power Manager, HID, and Win32 subsystem **independently at runtime** and adapts its UI natively to your exact hardware—never showing dead buttons or fake data.

| Lenovo Series | Thermal Profiles | Fan Control | Battery & Charge Limits | Keyboard Lighting | Hardware & BIOS Toggles |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Legion** (5 / 5 Pro / 7 / Slim) | GameZone WMI (`Fn + Q` synced) | 10-Point WMI Curve + Max Speed | EnergyDrv + GameZone WMI (Conservation / Rapid) | Per-Key Spectrum (960B), 4-Zone (`0x048D`), 24-Zone LampArray | Refresh Rate, GPU MUX / G-Sync, Overdrive, Win/Touchpad/Fn Lock |
| **LOQ** (15 / 16 / Essential) | GameZone WMI (`Fn + Q` synced) | 10-Point WMI Curve + Max Speed | EnergyDrv + GameZone WMI (Conservation / Rapid) | 4-Zone (`0x048D`) + White Backlight | Refresh Rate, GPU MUX / G-Sync, Overdrive, Win/Touchpad/Fn Lock |
| **IdeaPad Gaming** | GameZone WMI (`Fn + Q` synced) | WMI / EnergyDrv Fan Control | EnergyDrv + GameZone WMI | 4-Zone (`0x048D`) / White Backlight | Refresh Rate, Always-On USB, Fn/Win/Touchpad Lock |
| **IdeaPad / Slim / Yoga / ThinkBook** | Lenovo ITS (`Battery Saver / Intelligent / Extreme`) + Power Overlay | EnergyDrv / Read-Only Telemetry | EnergyDrv (Conservation / Rapid) + Win32 SetupAPI | 4-Zone / LampArray / EnergyDrv & WMI White Backlight | Refresh Rate, Always-On USB, Fn Lock |
| **ThinkPad** (X1 / T / P / E / L / Z) | Windows Power Overlay + Native Modes | PawnIO EC (signed) / Read-Only | ThinkPad `PWRMGRV` / `IBMPmDrv` Custom Start–Stop % Thresholds | White Backlight / HID LampArray | ThinkPad BIOS `Fn Lock`, `Fn/Ctrl Swap`, `Always-On USB`, `Flip to Boot`, Refresh Rate |
| **V-Series / Other Lenovo** | Windows Power Overlay | Read-Only Telemetry | Win32 SetupAPI Health, Wear, Voltage, Rate & Cycles | Auto-detected if present | Refresh Rate, Windows Admin Autostart, Diagnostics |

---

## Key Features

### Sculpted Matte Bento Interface
- **Floating Left Icon Pill Rail** with rotating 4-point star emblem, smoothly gliding chalk-white active orb, and bottom live battery `%` orb.
- **Persistent Right Bento Column** with live **Overlapping Stacked Card Deck** (instant Thermal Profile switching from any tab, or Quick Slots `1–4 / Off` inside Lighting Studio) and hover-fanning **Layered Swatch Card**.
- **Silky VSync-Locked Animations** (`AutoVsync`, 1-frame swapchain latency) that smoothly ease hover, tab transitions, radial dials, and cards—then auto-sleep to 0% UI CPU when settled.

### Lighting Studio (12 Effects + Music Sync + Screen Sync + Presets)
- **12 Perfected Effects** in a clean 2×6 capsule grid:
  1. **Static** (All Zones / Per-Zone `1–4` / Per-Key Spectrum with `WASD`, `Arrows`, `F-Row`, `Numpad`, `Modifiers` group chips + 16.7M HSV/HEX picker + saved favorites)
  2. **Breathe** (sine-squared breathing with min-brightness floor)
  3. **Wave** (85° high-contrast phase spread, 4 directions: `Left`, `Right`, `Center-Out`, `Bounce`)
  4. **Screen Sync** (native Win32 GDI `StretchBlt` Ambilight with `Vibrance`, `Smoothness`, `Brightness Floor`, `Ignore Black Bars`, and `Full Screen / Bottom Edge / Cinema Crop`)
  5. **Music Sync** (WASAPI Loopback with proper 32-bit IEEE Float `WAVEFORMATEXTENSIBLE` decoding, zero-lag drain loop, auto device switching + manual `Audio Source` output selector, live 4-band FFT meter, adaptive rolling peak AGC, and 5 visualizers: `4-Band EQ`, `Center Bass Shockwave`, `Beat Color Jump`, `Bass Flash`, `Audio Wave`)
  6. **Reactive** (zero-logging coordinate-only `WH_KEYBOARD_LL` hook: `Zone Ripple`, `Key Flash`, `Typing Speed Heat`)
  7. **Aurora** · 8. **Comet** · 9. **Fire / Ember** · 10. **Starlight** · 11. **Thermal** (live CPU/GPU/Max temperature shift) · 12. **Hardware Native (0% CPU)**
- **10 One-Click Color Themes** (`Rainbow`, `Obsidian Ice`, `Cyber Neon`, `Crimson Ember`, `Midnight Violet`, `Emerald Aurora`, `Sunset Gold`, `Ocean`, `Pure White`, `Custom 2-Color`) using vivid OKLCH / shortest-arc HSV gradients.
- **Stackable Typing Ripple Overlay**: Layer soft keypress blooms on top of Static, Wave, Aurora, Music, or Screen Sync.
- **10 Built-In + Unlimited Custom Presets** with JSON Import/Export and **`Fn + Space` 4-Slot Ring** synchronization (`350 ms` crossfade).
- **Events & Automations Drawer**: AC Plug-In/Unplug waves, `Fn + Q` mode pulse, Volume/Brightness 900ms level bar, Auto-Dim after idle, Switch Slot on Battery, Sync Lighting with `Fn + Q`, Warm-White LED Calibration, and **60 Hz HID Refresh Rate pacing** (`Auto-Pace (60Hz) / 30 / 45 / 60 Hz` with 1 ms Windows timer precision while animating and 0%-CPU idle release).

### Thermal, Fans & Safety
- **10-Point Oscilloscope Fan Curve Editor** with translucent area fill, live operating point dot, `Quiet / Balanced / Aggressive` presets, hysteresis (`2–8°C`), and ramp smoothing.
- **Hard-Locked Safety Floor**: Curves can never drop below 100% fan duty at `≥92°C CPU` or `≥84°C GPU`; automatic BIOS fan restoration on exit, sleep, Ctrl+C, or panic.

### Power, Display, Conflict Guard & Built-in GitHub Auto-Updater
- **Full Win32 SetupAPI Battery Diagnostics**: Health %, Wear %, Cycle Count, Design vs Full Wh, Voltage, Cell Temp, Charge/Discharge Wattage Sparkline, Conservation Mode, Rapid Charge, ThinkPad Start/Stop % Thresholds, Always-On USB, Flip to Boot, and optional AC/Battery rules.
- **Display & Input**: One-click internal panel refresh rate tiles (`EnumDisplaySettingsW`), GPU MUX (`Hybrid / dGPU / iGPU / Auto`), Overdrive, G-Sync, Win Key / Touchpad / Fn Lock, ThinkPad `Fn/Ctrl` swap, and `Fn + F9` Smart Key remapping.
- **Diagnostics & Conflict Guard**: Live 1s raw sensor probe table, WMI method & fan-table inspector, live hardware self-tests, Windows Dynamic Lighting toggle, Lenovo service pause/restore, and `\Lenovo\` scheduled task manager.
- **Zero-Bloat GitHub Auto-Updater** (*Hardware & Display → GitHub Updates*): Automatically checks [GitHub Releases](https://github.com/kunal-has/Kestrel/releases) on launch (optional) or on demand, verifies PE downloads, and upgrades in place with 1 click.

---

## Installation

### Option 1: Windows Installer *(Recommended)*
1. Download **`Kestrel-0.1.1-Setup.exe`** from the [**Latest GitHub Release**](https://github.com/kunal-has/Kestrel/releases/latest).
2. Run the installer (Administrator privileges are requested for Lenovo ACPI WMI / EnergyDrv / HID access).
3. Launch **Kestrel** from your Start Menu or Desktop shortcut.

### Option 2: Standalone Portable Executable
1. Download **`Kestrel.exe`** from the [**Latest GitHub Release**](https://github.com/kunal-has/Kestrel/releases/latest).
2. Place it anywhere and run it directly — no installation required.

> **Admin Autostart:** Toggle **Launch at Windows Startup (Admin)** inside *Hardware & Display* to register a clean Windows Scheduled Task (`KestrelAutostart`) that launches Kestrel silently to your system tray (`--minimized`) with zero UAC popups on boot.

---

## Building From Source

### Prerequisites
- Windows 10 / 11 (x64)
- [Rust toolchain](https://rustup.rs/) (`stable-x86_64-pc-windows-msvc`)
- Visual Studio 2022 Build Tools (Desktop development with C++)
- *(Optional)* [Inno Setup 6](https://jrsoftware.org/isinfo.php) to compile `installer/Kestrel.iss`

### Build & Test
```powershell
cargo test --release -p hw-core -p hw-wmi -p hw-keyboard -p hw-power -p hw-ec
cargo build --release --bin kestrel
```
The compiled binary is written to `target\release\kestrel.exe`. To build the Windows Setup installer:
```powershell
Copy-Item target\release\kestrel.exe Kestrel.exe -Force
ISCC.exe installer\Kestrel.iss
```

---

## License

Dual-licensed under **MIT** or **Apache-2.0**.
