<div align="center">

<a href="https://kunal-has.github.io/Kestrel/">
  <img src=".github/assets/hero-banner.svg" alt="Kestrel — Hardware Control for Lenovo Laptops" width="100%" />
</a>

<br /><br />

<a href="https://github.com/kunal-has/Kestrel/releases/download/v0.1.7/Kestrel-0.1.7-Setup.exe">
  <img src="https://img.shields.io/badge/DOWNLOAD_SETUP-7.03_MB-E5DFD3?style=for-the-badge&labelColor=171715" alt="Download Setup" />
</a>
<a href="https://github.com/kunal-has/Kestrel/releases/download/v0.1.7/Kestrel.exe">
  <img src="https://img.shields.io/badge/PORTABLE_.EXE-17.23_MB-171715?style=for-the-badge&labelColor=121211" alt="Download Portable" />
</a>
<a href="https://kunal-has.github.io/Kestrel/">
  <img src="https://img.shields.io/badge/WEBSITE-LIVE_DEMO-171715?style=for-the-badge&labelColor=121211" alt="Website" />
</a>
<a href="https://github.com/kunal-has/Kestrel/releases/latest">
  <img src="https://img.shields.io/github/v/release/kunal-has/Kestrel?style=for-the-badge&label=RELEASE&color=34D374&labelColor=171715" alt="Latest Release" />
</a>

<br />

[![Windows](https://img.shields.io/badge/WINDOWS-10_%2F_11_X64-171715?style=flat-square&labelColor=121211)](https://github.com/kunal-has/Kestrel/releases/latest)
[![Rust](https://img.shields.io/badge/BUILT_WITH-RUST_%2B_DX12-171715?style=flat-square&labelColor=121211)](https://www.rust-lang.org/)
[![RAM](https://img.shields.io/badge/IDLE_RAM-10--15_MB-34D374?style=flat-square&labelColor=121211)](#resource-usage)
[![License](https://img.shields.io/badge/LICENSE-MIT_%2F_APACHE--2.0-171715?style=flat-square&labelColor=121211)](Cargo.toml)

</div>

<br />

**Kestrel** is a lightweight native hardware control center for Lenovo laptops, written in Rust + DirectX 12. It replaces Lenovo Vantage and MSI Afterburner with a single standalone executable that uses **10–15 MB of RAM** in the tray and keeps your dGPU asleep (`D3cold`).

No `.NET`, no `WebView2`, no Electron, and no background telemetry.

---

## Screenshots

<p align="center">
  <img src="website/public/screenshots/overview.png" alt="Overview" width="100%" />
  <br />
  <sub><b>Overview</b> — Live CPU/GPU temps, fan RPM, battery draw, and thermal mode switching</sub>
</p>

<table>
  <tr>
    <td width="50%" align="center">
      <img src="website/public/screenshots/tuning.png" alt="GPU Tuning" width="100%" />
      <br />
      <sub><b>GPU Tuning</b> — Core/VRAM offsets, power &amp; temp limits, 3 profile slots</sub>
    </td>
    <td width="50%" align="center">
      <img src="website/public/screenshots/thermal.png" alt="Thermal and Fans" width="100%" />
      <br />
      <sub><b>Thermal &amp; Fans</b> — 10-point EC fan curve, Fn+Q sync, BIOS recovery</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="website/public/screenshots/lighting.png" alt="Lighting" width="100%" />
      <br />
      <sub><b>Lighting</b> — 12 RGB/White effects, Music FFT, Screen Ambilight</sub>
    </td>
    <td width="50%" align="center">
      <img src="website/public/screenshots/power.png" alt="Power and Battery" width="100%" />
      <br />
      <sub><b>Power &amp; Battery</b> — Battery health, charge caps, AC/DC rules</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="website/public/screenshots/hardware.png" alt="Hardware" width="100%" />
      <br />
      <sub><b>Hardware</b> — Refresh rate, GPU MUX, autostart, built-in updater</sub>
    </td>
    <td width="50%" align="center">
      <img src="website/public/screenshots/diagnostics.png" alt="Diagnostics" width="100%" />
      <br />
      <sub><b>Diagnostics</b> — Hardware probes and 1-click Vantage service pause</sub>
    </td>
  </tr>
</table>

---

## First-Time Setup

To avoid keyboard lighting conflicts:

1. **Turn off lighting in Lenovo Vantage** (or uninstall Vantage).
2. **Press `Fn + Space`** to turn off the built-in firmware lighting before using Kestrel's slots.
3. **Disable Windows Dynamic Lighting** in Windows Settings (or in 1 click inside **Diagnostics → Conflict Guard**).

---

## Resource Usage

<p align="center">
  <img src=".github/assets/ram-comparison.svg" alt="RAM Comparison" width="100%" />
</p>

Measured on a Lenovo LOQ (Windows 11 x64):

| State | RAM | CPU | dGPU |
| :--- | :---: | :---: | :---: |
| **Tray Idle** | `10–15 MB` | `< 0.1%` | Asleep (`D3cold`) |
| **Window Open (1s Live)** | `15–22 MB` | `0.4–1.0%` | Asleep (`D3cold`) |
| **Lighting (Static / Idle)** | `14–22 MB` | `0.3–0.8%` | Asleep (`D3cold`) |
| **Lighting (60 Hz Effects)** | `22–38 MB` | `1.2–3.0%` | Asleep (`D3cold`) |

---

## Architecture

<p align="center">
  <img src=".github/assets/architecture.svg" alt="Kestrel Architecture" width="100%" />
</p>

---

## Supported Laptops

Controls adapt automatically to whatever your laptop supports.

| Series | Thermal &amp; Fans | Battery | Lighting | Hardware |
| :--- | :--- | :--- | :--- | :--- |
| **Legion** | GameZone WMI + 10-pt curve | Conservation &amp; Rapid | Per-Key, 4-Zone, LampArray | Hz, MUX, Overdrive, GPU Tuning |
| **LOQ** | GameZone WMI + 10-pt curve | Conservation &amp; Rapid | 4-Zone RGB, White | Hz, MUX, Overdrive, GPU Tuning |
| **IdeaPad Gaming** | GameZone WMI / EnergyDrv | Conservation &amp; Rapid | 4-Zone RGB, White | Hz, GPU Tuning, Locks, USB |
| **IdeaPad / Yoga / Slim** | Lenovo ITS + Power Overlay | Conservation &amp; Rapid | 4-Zone, LampArray, White | Hz, Always-On USB, Flip to Boot |
| **ThinkPad** | Power Overlay + PawnIO EC | Start/Stop % (`PWRMGRV`) | White, LampArray | BIOS Fn Lock, Fn/Ctrl Swap, Hz |
| **V-Series &amp; Other** | Power Overlay + Telemetry | Health, Wear &amp; Cycles | Auto-detected | Hz, Autostart, Conflict Guard |

---

## Features

- **Kestrel UI:** Fast native DX12 interface with `Ctrl+1`..`Ctrl+7` tab shortcuts and system tray mode.
- **Thermal &amp; Fans:** `Fn + Q` sync, 10-point EC fan curves, hysteresis smoothing, safety floor, and automatic BIOS fan recovery.
- **GPU Tuning:** NVAPI/NVML core &amp; VRAM offsets, power/temp limits, presets, and 3 save slots (D3cold-safe).
- **Lighting:** 12 effects (`Static`, `Breathe`, `Wave`, `Screen Sync` with LED color correction & true black off, `Music Sync` for RGB & single-lit white keyboards, `Reactive`, `Aurora`, `Comet`, `Fire`, `Starlight`, `Thermal`, `Hardware Native`) at up to 60 Hz, plus `Fn + Space` slot switching.
- **Power &amp; Battery:** Health/wear/cycle diagnostics, Conservation/Rapid Charge, ThinkPad thresholds, and instant AC/battery rules.
- **Hardware &amp; Updates:** Refresh rate switching, GPU MUX, key locks, silent admin autostart, and SHA-256 verified self-updater.
- **Diagnostics:** Raw WMI/HID probes, JSON export, and 1-click pause for conflicting Lenovo services.

---

## Download

| File | Size | SHA-256 (`v0.1.7`) |
| :--- | :---: | :--- |
| [**`Kestrel-0.1.7-Setup.exe`**](https://github.com/kunal-has/Kestrel/releases/download/v0.1.7/Kestrel-0.1.7-Setup.exe) | `7.03 MB` | `0b6bdc2c988cc3c6283020ee387ea1dff589f2cb4f5da1ad087998de285f7fe5` |
| [**`Kestrel.exe`**](https://github.com/kunal-has/Kestrel/releases/download/v0.1.7/Kestrel.exe) *(Portable)* | `17.23 MB` | `3dff27537bef2e58263f02a962e4cedb1d37c8dc5fb57910622de0ea91bab67b` |

See [CHANGELOG.md](CHANGELOG.md) for full release notes.

---

## Build from Source

Requires Windows 10/11 (x64), Rust (`stable-x86_64-pc-windows-msvc`), and VS 2022 C++ Build Tools.

```powershell
cargo test --release -p hw-core -p hw-wmi -p hw-keyboard -p hw-power -p hw-ec
cargo build --release --bin kestrel
```

To build the installer with [Inno Setup 6](https://jrsoftware.org/isinfo.php):

```powershell
Copy-Item target\release\kestrel.exe Kestrel.exe -Force
ISCC.exe installer\Kestrel.iss
```

---

<div align="center">
  <sub>
    Made by <a href="https://github.com/kunal-has"><b>Kunal</b></a> ·
    MIT / Apache-2.0 ·
    <a href="https://kunal-has.github.io/Kestrel/">Website</a> ·
    <a href="https://github.com/kunal-has/Kestrel/releases/latest">Releases</a>
  </sub>
</div>
