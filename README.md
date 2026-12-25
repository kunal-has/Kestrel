<div align="center">

# Kestrel

**Ultra-Light, Universal Hardware Control Center for All Lenovo Laptops**

*Pure Native Rust · Sculpted Matte Bento UI · ~10–15 MB Idle RAM · Standalone Single Binary · Zero Telemetry*

[![Release](https://img.shields.io/github/v/release/kunal-has/Kestrel?style=flat-square&color=E2E5EC&labelColor=191D26)](https://github.com/kunal-has/Kestrel/releases/latest)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20x64-191D26?style=flat-square)](https://github.com/kunal-has/Kestrel/releases/latest)
[![Built With](https://img.shields.io/badge/Built%20With-Pure%20Rust%20%2B%20DX12-191D26?style=flat-square)](https://www.rust-lang.org/)
[![RAM Usage](https://img.shields.io/badge/RAM-10--15%20MB%20Idle%20%7C%2015--22%20MB%20Active-34D374?style=flat-square&labelColor=191D26)](#pc-resource-usage-ram-cpu--gpu)
[![Author](https://img.shields.io/badge/Made%20By-Kunal-E2E5EC?style=flat-square&labelColor=191D26)](https://github.com/kunal-has)
[![License](https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-191D26?style=flat-square)](Cargo.toml)

[**Download Kestrel v0.1.2 Setup (.exe)**](https://github.com/kunal-has/Kestrel/releases/latest) · [**Portable Binary (.exe)**](https://github.com/kunal-has/Kestrel/releases/latest) · [**Live Website**](https://kunal-has.github.io/Kestrel/) · [**Report an Issue**](https://github.com/kunal-has/Kestrel/issues)

</div>

---

## Screenshots

<p align="center">
  <img src="website/public/screenshots/overview.png" alt="Kestrel Mission Control Overview" width="49%" />
  <img src="website/public/screenshots/thermal.png" alt="Kestrel Thermal and 10-Point Fan Curve" width="49%" />
</p>
<p align="center">
  <img src="website/public/screenshots/lighting.png" alt="Kestrel 60 Hz Lighting Studio" width="49%" />
  <img src="website/public/screenshots/power.png" alt="Kestrel Power and Battery Diagnostics" width="49%" />
</p>
<p align="center">
  <img src="website/public/screenshots/hardware.png" alt="Kestrel Hardware, Display and Software Update" width="49%" />
  <img src="website/public/screenshots/diagnostics.png" alt="Kestrel Live Sensor Probes and Diagnostics" width="49%" />
</p>

> Explore the interactive product site with live demos at **[kunal-has.github.io/Kestrel](https://kunal-has.github.io/Kestrel/)**.

---

## What Is Kestrel?

**Kestrel** is a standalone native Windows hardware control center built in pure Rust for **all Lenovo laptops** — **Legion**, **LOQ**, **IdeaPad Gaming**, **IdeaPad / Slim / Yoga**, **ThinkBook**, **ThinkPad**, and **V-Series**.

It replaces heavy manufacturer suites like Lenovo Vantage, Legion Space, and background telemetry services with a responsive DirectX 12 interface that sits around **10–15 MB of RAM** in your system tray, keeps your discrete NVIDIA/AMD GPU asleep (`D3cold`), and gives you direct hardware control over thermal modes, custom 10-point fan curves, 60 Hz keyboard RGB / Music Sync / Screen Sync, battery conservation & charge thresholds, AC/Battery power automation, display refresh rates, GPU MUX, and conflicting Lenovo services.

- **100% Standalone — Nothing Else Required:** No `.NET`, no `WebView2`, no Electron, no Visual C++ Redistributable, and no Lenovo Vantage or System Interface Foundation required. Download the installer or portable `.exe` and run it directly on Windows 10 or Windows 11 (x64).
- **Zero Telemetry, Zero Background Bloat:** Makes zero network requests unless you explicitly click **Check for Updates** (or enable the optional startup update check).

---

> [!IMPORTANT]
> ### First-Time Setup — Prevent Keyboard Lighting Conflicts (`Lenovo Vantage` & `Fn + Space`)
>
> To give **Kestrel** clean, flicker-free ownership of your Lenovo keyboard lighting (4-Zone RGB, Per-Key Spectrum, or LampArray):
>
> 1. **Disable Lighting Effects in Lenovo Vantage — or Uninstall Vantage Completely:**
>    Lenovo Vantage (and Legion Space / Legion Zone) runs background services that continuously write to the same USB HID keyboard controller (`0x048D`) and ACPI WMI endpoints. Open **Lenovo Vantage → Lighting / Spectrum** and turn **off** its lighting effects — or **uninstall Lenovo Vantage completely**, since Kestrel directly handles thermal modes, fan curves, battery conservation/rapid charge, GPU MUX, display refresh rate, and RGB controls without background bloatware.
> 2. **Turn Off Prebuilt Firmware Lights with `Fn + Space`:**
>    Lenovo laptops store factory lighting profiles inside the keyboard's embedded controller (EC), cycled with **`Fn + Space`**. Press **`Fn + Space`** to cycle the built-in firmware lighting to **Off** before letting Kestrel drive your lighting slots. Once Kestrel is running, it intercepts **`Fn + Space`** (via Lenovo WMI hardware events and direct ITE `0x048D` HID state polling) so pressing `Fn + Space` cycles **Kestrel's own quick slots** (`Off → Slot 1 → Slot 2 → Slot 3 → Slot 4`) with a smooth `350 ms` crossfade.
> 3. **Disable Windows Dynamic Lighting:**
>    Turn off **Dynamic Lighting** in Windows Settings — or disable it in 1 click inside Kestrel's **Diagnostics → Conflict Guard** tab, where you can also pause conflicting Lenovo background services (`LenovoVantageService`, `LITSSVC`, `ImControllerService`) and `\Lenovo\` scheduled tasks.

---

## PC Resource Usage (RAM, CPU & GPU)

Most laptop control centers embed Chromium/WebView2 or .NET WPF runtimes that consume **300–700 MB of RAM** and periodically wake the discrete GPU for telemetry polling. Kestrel is engineered from the ground up as a tiny native Win32 + DX12 executable.

Measured on a **Lenovo LOQ (16-thread CPU, NVIDIA RTX dGPU, Windows 11 x64)**:

| App State / Workload | Working Set RAM (Task Manager) | CPU Usage | Discrete GPU (`dGPU`) | Runtime Behavior |
| :--- | :---: | :---: | :---: | :--- |
| **Hidden in System Tray (Idle / Static / Hardware Native)** | **10 – 15 MB** | **< 0.1%** | **Asleep (`D3cold`)** | UI repaints paused (`0 Hz`); telemetry throttled to `3s`; Win32 `SetProcessWorkingSetSize` releases swapchain memory. |
| **Window Open — Mission Control (Live 1s Telemetry)** | **15 – 22 MB** | **~0.4 – 1.0%** | **Asleep (`D3cold`)** | DX12 `LowPower` integrated GPU path; settled working-set trim; single-pass COM WMI sweep; zero NVML wake-ups. |
| **Lighting Studio — Static / Idle Reactive / Thermal** | **14 – 22 MB** | **~0.3 – 0.8%** | **Asleep (`D3cold`)** | Lighting compositor blocks on channel wait (`0.0%` CPU) when output is static; wakes in `< 0.5 ms` on keypress. |
| **Lighting Studio — Active 60 Hz Wave / Music / Screen Sync** | **22 – 38 MB** | **~1.2 – 3.0%** | **Asleep (`D3cold`)** | Deadline-paced **60 Hz** USB HID + preview (`Auto-Pace` scales 15–60 Hz dynamically based on visual delta). |
| **Hardware Native Lighting Mode** | **10 – 15 MB** | **0.0% (Lighting)** | **Asleep (`D3cold`)** | Sends a single ITE firmware HID packet and suspends the software lighting thread completely. |

### Why Kestrel Uses Only ~10–15 MB of RAM
1. **Pure Native Rust Binary (Zero WebView / Runtime):** Compiled directly with LTO and symbol stripping into a single native binary — no browser engine, garbage collector, or managed runtime DLLs loaded into memory.
2. **DX12-Only `LowPower` iGPU Backend:** Strips Vulkan and OpenGL ICDs from `wgpu`, binds explicitly to the integrated GPU with `MemoryHints::MemoryUsage` and a 1-frame swapchain latency, and quantizes all typography to a 6-size glyph atlas.
3. **Single-Worker 512 KB Async Runtime & Unified WMI Sweep:** Runs Tokio on 1 worker thread (`512 KB` thread stack) and shares one COM WMI sensor read across both the UI dashboard and the custom fan controller instead of running duplicate background polling loops.
4. **D3cold-Safe NVIDIA Telemetry:** Checks PCIe power state before querying NVML so monitoring never wakes a sleeping discrete GPU on battery.
5. **Automatic Working-Set Trimming:** Reclaims DXGI and startup staging pages automatically via `SetProcessWorkingSetSize` once the window settles or minimizes to the system tray.

### Binary & Installer Size
- **Windows Setup Installer (`Kestrel-0.1.2-Setup.exe`)**: **`6.16 MB`** (LZMA2-compressed installer with Start Menu & optional Desktop shortcuts, clean uninstaller, and automatic in-place upgrades).
- **Standalone Portable (`Kestrel.exe`)**: **`12.40 MB`** (single self-contained `.exe` — zero external files or dependencies).

---

## Architecture Overview

```mermaid
flowchart LR
    UI["Sculpted Matte Bento UI\n(Pure Rust · egui + DX12 LowPower)"]
    BE["Async Hardware Backend\n(1-Worker 512KB Tokio · Adaptive 1s/3s Poll)"]
    FAN["Unified Fan & Safety Engine\n(10-Step Firmware Table + Hysteresis)"]
    ACT["60 Hz Lighting Actor\n(Deadline-Paced HID · 0% Idle CPU)"]
    WMI["Lenovo ACPI / WMI\n(GameZone · ITS · ThinkPad BIOS)"]
    DRV["EnergyDrv & Win32 Power\n(AcpiVpc · PWRMGRV · AC/DC Events)"]
    HID["USB HID RGB\n(Per-Key 960B · 4-Zone 0x048D · LampArray)"]
    EC["PawnIO EC\n(Signed Driver · Optional)"]

    UI <--> BE
    BE --> FAN
    FAN --> WMI
    BE --> WMI
    BE --> DRV
    BE --> EC
    BE <--> ACT
    ACT --> HID
```

---

## Universal Support for All Lenovo Laptops

Kestrel probes every ACPI WMI namespace (`LENOVO_GAMEZONE_DATA`, `LENOVO_OTHER_METHOD`, `LENOVO_FAN_METHOD`, `LENOVO_LIGHTING_METHOD`, ThinkPad `Lenovo_BiosSetting`), `EnergyDrv` (`\\.\EnergyDrv`), ThinkPad Power Manager (`PWRMGRV` / `IBMPmDrv`), USB HID lighting interface, and Win32 battery/display endpoint **independently at startup**. Controls adapt cleanly to what your exact laptop supports — never displaying broken buttons or fake sensor readings.

| Lenovo Lineup | Thermal Modes | Fan Control | Battery & Charge Limits | Keyboard Lighting | Hardware & BIOS Controls |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Legion** (5 / 5 Pro / 7 / 7i / Slim / 9i) | GameZone WMI (`Quiet / Balanced / Performance / Custom`, `Fn + Q` synced) | 10-Point WMI Firmware Curve + Full Fan Speed | EnergyDrv + GameZone WMI (Conservation & Rapid Charge) | Per-Key Spectrum (`960B`), 4-Zone (`0x048D`), 24-Zone LampArray | Refresh Rate, GPU MUX / G-Sync, Overdrive, Win/Touchpad/Fn Lock |
| **LOQ** (15 / 16 / Essential) | GameZone WMI (`Quiet / Balanced / Performance / Custom`, `Fn + Q` synced) | 10-Point WMI Firmware Curve + Full Fan Speed | EnergyDrv + GameZone WMI (Conservation & Rapid Charge) | 4-Zone (`0x048D`) + White Backlight | Refresh Rate, GPU MUX / G-Sync, Overdrive, Win/Touchpad/Fn Lock |
| **IdeaPad Gaming** | GameZone WMI (`Fn + Q` synced) | WMI / EnergyDrv Fan Control | EnergyDrv + GameZone WMI | 4-Zone (`0x048D`) / White Backlight | Refresh Rate, Always-On USB, Fn/Win/Touchpad Lock |
| **IdeaPad / Slim / Yoga / ThinkBook** | Lenovo ITS (`Battery Saver / Intelligent Cooling / Extreme Performance`) + Power Overlay | EnergyDrv / Live RPM & Temp Readout | EnergyDrv (Conservation & Rapid Charge) + Win32 SetupAPI | 4-Zone / LampArray / EnergyDrv & WMI White Backlight | Refresh Rate, Always-On USB, Flip to Boot, Fn Lock |
| **ThinkPad** (X1 / T / P / E / L / Z) | Windows Power Overlay + Native Modes | Optional Signed PawnIO EC / Read-Only Telemetry | ThinkPad `PWRMGRV` / `IBMPmDrv` Custom Start–Stop % Thresholds | White Backlight / HID LampArray | ThinkPad BIOS `Fn Lock`, `Fn/Ctrl Swap`, `Always-On USB`, `Flip to Boot`, Refresh Rate |
| **V-Series & Other Lenovo Models** | Windows Power Overlay | Read-Only Thermal Telemetry | Win32 SetupAPI Health, Wear, Voltage, Wattage & Cycles | Auto-detected if present | Refresh Rate, Silent Admin Autostart, Conflict Guard, Built-in Updater |

---

## Feature Guide

### 1. Mission Control & Sculpted Matte Bento UI
- **Floating Left Icon Rail** with an animated active indicator orb, live battery percentage badge at the bottom, and zero visual clutter.
- **Persistent Right Bento Deck**: Switch Thermal Profiles (`Quiet`, `Balanced`, `Performance`, `Custom`) from anywhere in the app — or switch RGB Quick Slots (`Slot 1–4 / Off`) instantly while inside Lighting Studio.
- **Live Telemetry Dials**: Real-time CPU & GPU temperatures, fan RPM gauges, battery charge/discharge wattage, and active hardware mode indicators.

### 2. Thermal Modes & Custom 10-Point Fan Curves
- **Bidirectional `Fn + Q` Sync**: Hardware `Fn + Q` presses update Kestrel immediately without polling lag or unwanted profile resets.
- **Hardware-Safe 10-Point Custom Curve Editor**:
  - Maps curve points cleanly onto Lenovo's discrete 10-step EC firmware fan table (`LENOVO_FAN_METHOD::Fan_Set_Table`) with automatic sensor sanitization (ignoring disabled `127°C` firmware sentinel rows so fans never unexpectedly jump to 100%).
  - Includes one-click **`Quiet`**, **`Balanced`**, and **`Aggressive`** curve presets, configurable **Hysteresis (`2–8°C`)**, ramp-rate smoothing, and manual **Full Fan Speed** toggle.
  - **Hard Safety Floor & Automatic BIOS Recovery**: Enforces safe fan floors at high temperatures (`≥92°C` CPU / `≥84°C` GPU in Custom Curve mode) and automatically restores BIOS fan control when exiting, sleeping, or handling crashes/Ctrl+C.

### 3. Lighting Studio (True 60 Hz Engine, 12 Effects, Music & Screen Sync)
- **Complete 12-Effect Suite** arranged in two clean rows:
  1. **Static** — All Zones, clickable Per-Zone (`Zone 1–4`), or Per-Key Spectrum with quick group chips (`WASD`, `Arrows`, `F-Row`, `Numpad`, `Modifiers`), full 16.7M HSV/HEX color picker, and saved favorite swatches.
  2. **Breathe** — Smooth sine-squared breathing (`Theme Cycle` or `1 Custom Color`), `Speed`, and `Min Brightness Floor`.
  3. **Wave** — High-contrast `85°` phase-spread wave across zones with `Left`, `Right`, `Center-Out`, and `Bounce` directions.
  4. **Screen Sync** — Low-overhead Win32 GDI `StretchBlt` screen Ambilight with `Vibrance`, `Smoothness`, `Brightness Floor`, `Ignore Black Bars`, and `Full Screen / Bottom Edge / Cinema Crop` regions (sleeps at 0% CPU whenever inactive).
  5. **Music Sync** — WASAPI Loopback capture with proper 32-bit IEEE Float (`WAVEFORMATEXTENSIBLE`) decoding, zero-lag packet drain loop, automatic headphone/Bluetooth output switching (`IMMNotificationClient`) + manual **`Audio Source`** selector, live 4-band UI frequency meter (`Sub-Bass | Bass | Vocals | Treble`), fast adaptive peak gain + `1.65` power contrast curve, and **5 visualizers**:
     - `4-Band EQ` · `Center Bass Shockwave` · `Beat Color Jump` · `Bass Flash` · `Audio Wave`
  6. **Reactive** — Zero-latency coordinate-only `WH_KEYBOARD_LL` hook (**never logs characters or text**) with `Zone Ripple`, `Key Flash`, and `Typing Speed Heat` (WPM-driven thermal glow).
  7. **Aurora** · 8. **Comet** · 9. **Fire / Ember** · 10. **Starlight** · 11. **Thermal** (live CPU/GPU/Max temperature gradient with `≥88°C` alert pulse) · 12. **Hardware Native (0% CPU)** (direct ITE firmware modes).
- **10 One-Click Color Themes**: `Rainbow`, `Obsidian Ice`, `Cyber Neon`, `Crimson Ember`, `Midnight Violet`, `Emerald Aurora`, `Sunset Gold`, `Ocean`, `Pure White`, and `Custom (2 Colors)` interpolated in vivid OKLCH / shortest-arc HSV space.
- **Stackable Typing Ripple Overlay**: Layer responsive keypress flashes on top of any ambient effect (`Static`, `Wave`, `Aurora`, `Music`, or `Screen Sync`).
- **10 Built-In Presets + Unlimited JSON Presets**: Load curated looks (`Cinema Ambilight`, `Bass Reactor`, `Obsidian Aurora`, `Ice Studio`, `Cyber Wave`, `Crimson Typing`, `Ember Hearth`, `Stealth Night`, `Thermal Guard`, `Battery Saver`), save custom presets, or import/export JSON.
- **Events & Automations Drawer**:
  - **Hardware Event Waves** (with inline `Test` buttons): **AC Charger Plug-In Wave**, **AC Charger Unplug Wave**, **`Fn + Q` Thermal Mode Pulse**, and **Volume / Brightness Level Bar**.
  - **Smart Automations**: `Auto-Dim After Idle` (`1m / 3m / 5m / 10m` with instant wake bloom), `Switch Slot on Battery`, `Sync Lighting with Fn + Q`, `Warm-White LED Calibration`, and `60 Hz HID Refresh Rate` (`Auto-Pace / 30 / 45 / 60 Hz`) with live commit latency readout.

### 4. Power, Battery Health & AC/Battery Automation
- **Deep Win32 SetupAPI Battery Diagnostics**: Real-time Battery Health %, Wear %, Cycle Count, Design vs Full Charge Capacity (`Wh`), Voltage (`V`), Cell Temperature (`°C`), and a live Charge/Discharge Wattage sparkline.
- **Charge Protection**: **Conservation Mode** (`60–80%` lifespan cap), **Rapid Charge**, and ThinkPad custom **Start / Stop %** thresholds.
- **Instant AC / Battery Power Source Automation**: Listens to real-time Win32 `GUID_ACDC_POWER_SOURCE` broadcasts so plugging in or unplugging your charger immediately applies your chosen AC or Battery thermal profile (including `Custom`), panel refresh rate (`60 Hz` on battery / max `Hz` on AC), and keyboard brightness/slot.

### 5. Display, Input, Silent Autostart & Built-in Software Update
- **Display & GPU**: Instant internal display refresh rate switching (`60 Hz / 120 Hz / 144 Hz / 165 Hz / 240 Hz` via `ChangeDisplaySettingsExW`), GPU MUX mode (`Hybrid / dGPU / iGPU / Auto`), Panel Overdrive, and G-Sync status.
- **Input & Boot**: Windows Key Lock, Touchpad Lock, Fn Lock, ThinkPad `Fn / Ctrl` BIOS swap, Always-On USB, Flip to Boot, `Fn + F9` Smart Key remapping, and **Launch at Windows Startup (Admin)** (registers a clean `KestrelAutostart` scheduled task that starts minimized in the system tray with **zero UAC prompts**).
- **Built-in Software Update** (*Hardware & Display → Software Update*):
  - Toggle **Automatically Check for Updates** or click **Check for Updates** anytime.
  - When a new version is available, click **Update & Restart** — Kestrel downloads the verified executable, swaps the binary atomically in place, and restarts into the new version automatically.

### 6. Diagnostics & Conflict Guard
- **Live Raw Sensor & WMI Inspector**: View every probed WMI class, raw EC/WMI fan table entry, HID endpoint, and 1s hardware telemetry reading, or export a clean JSON diagnostic report.
- **1-Click Conflict Guard**: Disable Windows Dynamic Lighting, pause or restore Lenovo background services (`LenovoVantageService`, `LITSSVC`, `ImControllerService`), and toggle `\Lenovo\` scheduled tasks without touching PowerShell.

---

## Installation

### Option 1: Windows Setup Installer *(Recommended)*
1. Download **`Kestrel-0.1.2-Setup.exe`** (`6.16 MB`) from the [**Latest Release**](https://github.com/kunal-has/Kestrel/releases/latest).
2. Run the installer (Administrator privileges are requested so Kestrel can talk directly to Lenovo ACPI WMI, EnergyDrv, and USB HID interfaces).
3. Launch **Kestrel** from the Start Menu or Desktop shortcut.

### Option 2: Standalone Portable Executable
1. Download **`Kestrel.exe`** (`12.40 MB`) from the [**Latest Release**](https://github.com/kunal-has/Kestrel/releases/latest).
2. Place it in any folder and run it — no installation or extra files needed.

---

## Building From Source

### Prerequisites
- Windows 10 or Windows 11 (x64)
- [Rust](https://rustup.rs/) (`stable-x86_64-pc-windows-msvc`)
- Visual Studio 2022 Build Tools (*Desktop development with C++*)
- *(Optional)* [Inno Setup 6](https://jrsoftware.org/isinfo.php) to build `installer/Kestrel.iss`

### Compile & Run Tests
```powershell
cargo clippy --workspace --all-targets
cargo test --release -p hw-core -p hw-wmi -p hw-keyboard -p hw-power -p hw-ec
cargo build --release --bin kestrel
```

The release binary is output to `target\release\kestrel.exe`. To package the Windows Setup installer:
```powershell
Copy-Item target\release\kestrel.exe Kestrel.exe -Force
ISCC.exe installer\Kestrel.iss
```

---

## Author

Made by **Kunal** — [github.com/kunal-has](https://github.com/kunal-has)

---

## License

Dual-licensed under **MIT** or **Apache-2.0**. Copyright © 2026 [Kunal](https://github.com/kunal-has).
