export const REPO_URL = 'https://github.com/kunal-has/Kestrel';
export const VERSION = '0.1.7';
export const RELEASE_URL = 'https://github.com/kunal-has/Kestrel/releases/tag/v0.1.7';
export const SETUP_DOWNLOAD_URL =
  'https://github.com/kunal-has/Kestrel/releases/download/v0.1.7/Kestrel-0.1.7-Setup.exe';
export const PORTABLE_DOWNLOAD_URL =
  'https://github.com/kunal-has/Kestrel/releases/download/v0.1.7/Kestrel.exe';
export const SETUP_SIZE = '7.03 MB';
export const PORTABLE_SIZE = '17.23 MB';
export const SETUP_SHA256 =
  '0b6bdc2c988cc3c6283020ee387ea1dff589f2cb4f5da1ad087998de285f7fe5';
export const PORTABLE_SHA256 =
  '3dff27537bef2e58263f02a962e4cedb1d37c8dc5fb57910622de0ea91bab67b';
export const AUTHOR_URL = 'https://github.com/kunal-has';

export const CHANGELOG_V017 = [
  {
    tag: 'Screen Sync',
    text: 'Added LED Gamma, Black Cutoff, Color Temp, R/G/B gain sliders & 1-click presets — black scenes now turn keyboard LEDs completely off.',
  },
  {
    tag: 'White Backlight',
    text: 'Fixed single-lit white keyboard Music Sync using verified EnergyDrv KBLC (0x83102144) + WMI fallback and crisp beat-and-trough pacing.',
  },
  {
    tag: 'Sleep Safety',
    text: 'Fixed Kestrel quitting after laptop sleep by removing false DX12 OOM thresholds, pausing UI repaints during suspend, and guarding GPU errors.',
  },
  {
    tag: 'Universal Launch',
    text: 'Statically linked MSVC CRT (zero VCRUNTIME140.dll), fixed installer post-install launch, and added DX12 → WARP → Vulkan → GL adapter fallback.',
  },
];

export interface AppTabItem {
  id: string;
  label: string;
  kicker: string;
  title: string;
  summary: string;
  image: string;
  accent: string;
  highlights: string[];
  usageTip: string;
}

export const APP_TABS: AppTabItem[] = [
  {
    id: 'overview',
    label: 'Overview',
    kicker: '01 · Overview',
    title: 'Live stats at a glance.',
    summary:
      'Real-time CPU/GPU temps, fan RPM, battery draw, and 1-click thermal switching in Kestrel UI.',
    image: './screenshots/overview.png',
    accent: '#E2E5EC',
    highlights: [
      'Clean top tab bar with Ctrl+1..7 shortcuts',
      '1-click thermal mode switching',
      'Tucks into the tray at 10–15 MB RAM',
    ],
    usageTip: 'Close the window to keep Kestrel running quietly in the tray.',
  },
  {
    id: 'thermal',
    label: 'Thermal & Fans',
    kicker: '02 · Thermal & Fans',
    title: '10-point EC fan curves.',
    summary:
      'Syncs with Fn + Q and writes directly to Lenovo’s EC fan table with hysteresis smoothing and BIOS recovery.',
    image: './screenshots/thermal.png',
    accent: '#F5A828',
    highlights: [
      'Quiet, Balanced, Performance, Custom & Full Speed',
      'Hysteresis (2–8°C) stops fan hunting',
      'Restores BIOS fan control on exit or sleep',
    ],
    usageTip: 'Safety floor forces fans to 100% at ≥92°C CPU or ≥84°C GPU.',
  },
  {
    id: 'lighting',
    label: 'Lighting',
    kicker: '03 · Lighting',
    title: '12 effects, Music FFT & Screen Sync.',
    summary:
      '60 Hz USB HID lighting for Per-Key, 4-Zone, LampArray, and White keyboards. Drops to 0% CPU when static.',
    image: './screenshots/lighting.png',
    accent: '#38D9F0',
    highlights: [
      'WASAPI Music Sync for RGB & single-lit white keyboards',
      'Screen Sync Ambilight with LED color correction & true black off',
      'Fn + Space cycles 4 quick slots',
    ],
    usageTip: 'Stack Typing Ripple on top of any effect.',
  },
  {
    id: 'power',
    label: 'Power & Battery',
    kicker: '04 · Power & Battery',
    title: 'Battery health and AC rules.',
    summary:
      'Cell health, wear, cycles, voltage, and instant AC/battery automation for thermal mode, Hz, and lighting.',
    image: './screenshots/power.png',
    accent: '#34D374',
    highlights: [
      'Conservation Mode & Rapid Charge',
      'ThinkPad Start / Stop % thresholds',
      'Auto-switch profile and Hz on unplug',
    ],
    usageTip: 'Optional charger wave animates when plugging or unplugging.',
  },
  {
    id: 'tuning',
    label: 'GPU Tuning',
    kicker: '05 · GPU Tuning',
    title: 'Clocks, limits & 3 profile slots.',
    summary:
      'Native NVAPI + NVML monitoring and tuning with presets, 3 save slots, and D3cold checks on battery.',
    image: './screenshots/tuning.png',
    accent: '#38D9F0',
    highlights: [
      'Core & VRAM offsets, Power/Temp limits & Clock Lock',
      'Draft changes with explicit Apply / Reset',
      '3 save slots with optional Apply on Launch',
    ],
    usageTip: 'Never wakes a sleeping dGPU on battery.',
  },
  {
    id: 'hardware',
    label: 'Hardware',
    kicker: '06 · Hardware',
    title: 'Display Hz, MUX & self-updater.',
    summary:
      'Switch refresh rates, GPU MUX, Panel Overdrive, key locks, silent admin autostart, and in-app updates.',
    image: './screenshots/hardware.png',
    accent: '#5294FF',
    highlights: [
      'Silent admin autostart (no UAC popup)',
      '1-click SHA-256 verified self-updater',
      'Fn + F9 remapping & Flip to Boot',
    ],
    usageTip: 'Updates verify SHA-256 and swap in-place cleanly.',
  },
  {
    id: 'diagnostics',
    label: 'Diagnostics',
    kicker: '07 · Diagnostics',
    title: 'Hardware probes & Conflict Guard.',
    summary:
      'Inspect WMI classes, fan tables, and HID latency. Pause Vantage services and Windows Dynamic Lighting in 1 click.',
    image: './screenshots/diagnostics.png',
    accent: '#F25757',
    highlights: [
      '1-click Windows Dynamic Lighting toggle',
      'Pause / restore Vantage background services',
      'Export clean JSON diagnostics',
    ],
    usageTip: 'Use Conflict Guard if Vantage fights your keyboard RGB.',
  },
];

export interface ResourceRow {
  state: string;
  ram: string;
  ramNumeric: number;
  cpu: string;
  dgpu: string;
  behavior: string;
}

export const RESOURCE_ROWS: ResourceRow[] = [
  {
    state: 'Hidden in System Tray (Idle / Static)',
    ram: '10 – 15 MB',
    ramNumeric: 12,
    cpu: '< 0.1%',
    dgpu: 'Asleep (D3cold)',
    behavior: 'UI paused (0 Hz); 3s poll cadence; Win32 working-set trimmed.',
  },
  {
    state: 'Window Open — Overview (1s Live)',
    ram: '15 – 22 MB',
    ramNumeric: 19,
    cpu: '~0.4 – 1.0%',
    dgpu: 'Asleep (D3cold)',
    behavior: 'DX12 LowPower iGPU; single-pass WMI sweep; zero NVML wake-ups.',
  },
  {
    state: 'Lighting Studio — Static / Idle Reactive',
    ram: '14 – 22 MB',
    ramNumeric: 18,
    cpu: '~0.3 – 0.8%',
    dgpu: 'Asleep (D3cold)',
    behavior: 'Compositor sleeps at 0.0% CPU; wakes in < 0.5 ms on keypress.',
  },
  {
    state: 'Lighting Studio — Active 60 Hz Wave / Music / Screen',
    ram: '22 – 38 MB',
    ramNumeric: 30,
    cpu: '~1.2 – 3.0%',
    dgpu: 'Asleep (D3cold)',
    behavior: 'Deadline-paced 60 Hz HID + preview (Auto-Pace scales 15–60 Hz).',
  },
  {
    state: 'Hardware Native Lighting Mode',
    ram: '10 – 15 MB',
    ramNumeric: 11,
    cpu: '0.0% Lighting',
    dgpu: 'Asleep (D3cold)',
    behavior: 'Sends one ITE firmware packet and suspends the compositor thread.',
  },
];

export const RAM_COMPARISON = [
  { name: 'Kestrel (Tray Idle)', mb: 12, label: '10–15 MB', highlight: true, note: 'Pure Rust · DX12 LowPower' },
  { name: 'Kestrel (Window Open)', mb: 19, label: '15–22 MB', highlight: true, note: 'Live 1s telemetry' },
  { name: 'Typical .NET WPF Suite', mb: 260, label: '~220–320 MB', highlight: false, note: 'CLR runtime + background services' },
  { name: 'Lenovo Vantage / Web Suites', mb: 520, label: '~350–700 MB', highlight: false, note: 'WebView2 / Chromium + telemetry' },
];

export const WHY_SO_LEAN = [
  {
    stat: '0',
    unit: 'Runtime Deps',
    title: 'Pure Native Rust Binary',
    desc: 'Compiled with LTO, symbol stripping, and static CRT into a single standalone executable. No Electron, WebView2, .NET CLR, or VC++ Redistributable.',
  },
  {
    stat: 'DX12',
    unit: 'Resilient',
    title: 'LowPower iGPU + Auto Fallback',
    desc: 'Prefers DX12 iGPU to keep your dGPU in D3cold with automatic WARP/Vulkan/GL fallback and sleep-safe surface recovery on every Windows laptop.',
  },
  {
    stat: '512 KB',
    unit: 'Stack',
    title: '1-Worker Tokio & Unified Poll',
    desc: 'One background worker shares a single COM WMI sensor sweep across both the UI and fan controller — eliminating duplicate polling loops.',
  },
  {
    stat: 'D3cold',
    unit: 'Safe',
    title: 'Zero dGPU Wake-Ups',
    desc: 'Checks PCIe power state before querying NVML so monitoring never wakes your sleeping RTX/dGPU while unplugged on battery.',
  },
  {
    stat: 'Win32',
    unit: 'Trim',
    title: 'Automatic Working-Set Trim',
    desc: 'Calls SetProcessWorkingSetSize once settled or hidden to reclaim DXGI and startup staging pages down to ~10–15 MB.',
  },
];

export interface LenovoFamily {
  series: string;
  tier: 'gaming' | 'creator' | 'business';
  models: string;
  thermal: string;
  fans: string;
  battery: string;
  lighting: string;
  hardware: string;
}

export const LENOVO_FAMILIES: LenovoFamily[] = [
  {
    series: 'Legion',
    tier: 'gaming',
    models: '5 / 5 Pro / 7 / 7i / Slim / 9i',
    thermal: 'GameZone WMI (Fn + Q synced)',
    fans: '10-Point WMI Curve + Full Speed',
    battery: 'Conservation & Rapid Charge',
    lighting: 'Per-Key Spectrum (960B), 4-Zone, LampArray',
    hardware: 'Hz, GPU MUX / G-Sync, Overdrive, Locks',
  },
  {
    series: 'LOQ',
    tier: 'gaming',
    models: '15 / 16 / Essential',
    thermal: 'GameZone WMI (Fn + Q synced)',
    fans: '10-Point WMI Curve + Full Speed',
    battery: 'Conservation & Rapid Charge',
    lighting: '4-Zone (0x048D) + White Backlight',
    hardware: 'Hz, GPU MUX / G-Sync, Overdrive, Locks',
  },
  {
    series: 'IdeaPad Gaming',
    tier: 'gaming',
    models: '3 / 3i / L340 Gaming',
    thermal: 'GameZone WMI (Fn + Q synced)',
    fans: 'WMI / EnergyDrv Fan Control',
    battery: 'EnergyDrv + GameZone WMI',
    lighting: '4-Zone (0x048D) / White Backlight',
    hardware: 'Hz, Always-On USB, Fn / Win / TP Lock',
  },
  {
    series: 'IdeaPad / Yoga / ThinkBook',
    tier: 'creator',
    models: 'Slim / Pro / Flex / Yoga / ThinkBook',
    thermal: 'Lenovo ITS + Power Overlay',
    fans: 'EnergyDrv / Live RPM Readout',
    battery: 'Conservation, Rapid & SetupAPI',
    lighting: '4-Zone / LampArray / White Backlight',
    hardware: 'Hz, Always-On USB, Flip to Boot, Fn Lock',
  },
  {
    series: 'ThinkPad',
    tier: 'business',
    models: 'X1 / T / P / E / L / Z Series',
    thermal: 'Windows Power Overlay + Native',
    fans: 'Optional Signed PawnIO EC / Readout',
    battery: 'PWRMGRV Start / Stop % Thresholds',
    lighting: 'White Backlight / HID LampArray',
    hardware: 'BIOS Fn Lock, Fn/Ctrl Swap, USB, Flip Boot',
  },
  {
    series: 'V-Series & Other',
    tier: 'business',
    models: 'V14 / V15 / Older & Misc Lenovo',
    thermal: 'Windows Power Overlay',
    fans: 'Read-Only Thermal Telemetry',
    battery: 'Win32 Health, Wear, Voltage & Cycles',
    lighting: 'Auto-detected if present',
    hardware: 'Hz, Admin Autostart, Conflict Guard, Updater',
  },
];

export interface RgbTheme {
  id: string;
  name: string;
  colors: string[];
}

export const RGB_THEMES: RgbTheme[] = [
  { id: 'rainbow', name: 'Rainbow', colors: ['#F25757', '#F5A828', '#34D374', '#38D9F0', '#5294FF', '#C084FC'] },
  { id: 'obsidian-ice', name: 'Obsidian Ice', colors: ['#1E3A5F', '#5294FF', '#9EC5FF', '#E2E5EC'] },
  { id: 'cyber-neon', name: 'Cyber Neon', colors: ['#FF2E97', '#9B5DE5', '#38D9F0', '#00F5D4'] },
  { id: 'crimson-ember', name: 'Crimson Ember', colors: ['#6B0F1A', '#C81D25', '#F25757', '#F5A828'] },
  { id: 'midnight-violet', name: 'Midnight Violet', colors: ['#2B1B54', '#6D4AFF', '#A78BFA', '#38D9F0'] },
  { id: 'emerald-aurora', name: 'Emerald Aurora', colors: ['#0B3D2E', '#1F9D68', '#34D374', '#38D9F0'] },
  { id: 'sunset-gold', name: 'Sunset Gold', colors: ['#E11D48', '#F97316', '#F5A828', '#FDE047'] },
  { id: 'ocean', name: 'Ocean', colors: ['#0F2942', '#0284C7', '#38BDF8', '#67E8F9'] },
  { id: 'pure-white', name: 'Pure White', colors: ['#A8B0C2', '#DCDFE6', '#E2E5EC', '#FFFFFF'] },
];

export const LIGHTING_EFFECTS = [
  'Static',
  'Breathe',
  'Wave',
  'Screen Sync',
  'Music Sync',
  'Reactive',
  'Aurora',
  'Comet',
  'Fire / Ember',
  'Starlight',
  'Thermal',
  'Hardware Native',
];

export const SETUP_STEPS = [
  {
    step: '01',
    title: 'Disable Lighting in Lenovo Vantage — or Uninstall It',
    accent: '#F5A828',
    body: 'Lenovo Vantage, Legion Space, and Legion Zone run background services that fight over the same 0x048D USB HID keyboard controller and ACPI WMI endpoints. Turn off their Lighting / Spectrum effects — or uninstall Vantage completely, since Kestrel handles thermals, fan curves, battery caps, MUX, Hz, and RGB natively.',
  },
  {
    step: '02',
    title: 'Turn Off Prebuilt Firmware Lights with Fn + Space',
    accent: '#38D9F0',
    body: 'Press Fn + Space once to cycle Lenovo’s factory EC lighting to Off before starting Kestrel effects. While running, Kestrel intercepts Fn + Space across Lenovo WMI events and ITE 0x048D HID state so the shortcut smoothly cycles Kestrel’s own quick slots (Off → Slot 1 → 2 → 3 → 4).',
  },
  {
    step: '03',
    title: 'Disable Windows Dynamic Lighting',
    accent: '#34D374',
    body: 'Toggle Dynamic Lighting off in Windows Settings — or flip it off in 1 click inside Kestrel’s Diagnostics → Conflict Guard tab, where you can also pause conflicting Lenovo background services and \\Lenovo\\ scheduled tasks without PowerShell.',
  },
];

export const MARQUEE_ITEMS = [
  'VANTAGE ALTERNATIVE',
  'LEGION',
  'LOQ',
  'IDEAPAD GAMING',
  'YOGA',
  'SLIM',
  'THINKBOOK',
  'THINKPAD',
  'V-SERIES',
  '60 HZ RGB',
  '10–15 MB RAM',
  'ZERO TELEMETRY',
  'PURE RUST + DX12',
];
