export const REPO_URL = 'https://github.com/kunal-has/Kestrel';
export const RELEASE_URL = 'https://github.com/kunal-has/Kestrel/releases/tag/v0.1.6';
export const SETUP_DOWNLOAD_URL =
  'https://github.com/kunal-has/Kestrel/releases/download/v0.1.6/Kestrel-0.1.6-Setup.exe';
export const PORTABLE_DOWNLOAD_URL =
  'https://github.com/kunal-has/Kestrel/releases/download/v0.1.6/Kestrel.exe';
export const SETUP_SHA256 =
  '1dd2ed17e050bdcb1f5af65fcbd416234716f40cf48224717cf25cfe788d99d8';
export const PORTABLE_SHA256 =
  '209b808b16c5cdad779b99bb1581dc6806688bfc6a6c2cedc5949f2b29b25ceb';
export const AUTHOR_URL = 'https://github.com/kunal-has';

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
    kicker: '01 · Mission Control',
    title: 'Every live metric at a single glance.',
    summary:
      'Sculpted Matte Bento dashboard showing real-time CPU & GPU temperatures, fan RPM gauges, battery charge wattage, and instant profile switching from the persistent right stacked deck.',
    image: './screenshots/overview.png',
    accent: '#E2E5EC',
    highlights: [
      'Floating icon rail with gliding chalk-white active orb',
      'Right-hand stacked deck switches Thermal Modes from any tab',
      'Bottom battery orb shows live % and opens Power in one click',
    ],
    usageTip: 'Close the window to tuck Kestrel into the system tray at ~10–15 MB RAM.',
  },
  {
    id: 'thermal',
    label: 'Thermal & Fans',
    kicker: '02 · Acoustic Precision',
    title: 'Hardware-safe 10-point custom fan curves.',
    summary:
      'Syncs bidirectionally with Fn + Q and writes directly to Lenovo’s discrete 10-step EC firmware fan table (LENOVO_FAN_METHOD::Fan_Set_Table) — sanitizing disabled 127°C sensor rows so fans never spike to 100% by surprise.',
    image: './screenshots/thermal.png',
    accent: '#F5A828',
    highlights: [
      'Quiet, Balanced, Performance, Custom & Full Fan Speed',
      'Hysteresis (2–8°C) and ramp smoothing stop fan hunting',
      'Automatic BIOS fan recovery on exit, sleep, or Ctrl+C',
    ],
    usageTip: 'Hard safety floor locks fans to 100% at ≥92°C CPU or ≥84°C GPU in Custom mode.',
  },
  {
    id: 'lighting',
    label: 'Lighting Studio',
    kicker: '03 · True 60 Hz RGB Engine',
    title: '12 effects, Music FFT & Screen Ambilight.',
    summary:
      'Deadline-paced 60 Hz USB HID engine for Per-Key Spectrum (960B), 4-Zone (0x048D), 24-Zone LampArray, and White Backlight. Drops smoothly to 0.0% lighting CPU whenever static or in Hardware Native mode.',
    image: './screenshots/lighting.png',
    accent: '#38D9F0',
    highlights: [
      '32-bit float WASAPI Music Sync with 4-band FFT & 5 visualizers',
      'Native Win32 StretchBlt Screen Sync Ambilight (cinema crop)',
      'Fn + Space cycles Kestrel’s 4 Quick Slots with 350 ms crossfade',
    ],
    usageTip: 'Layer Typing Ripple Overlay on top of Static, Wave, Aurora, Music, or Screen Sync.',
  },
  {
    id: 'power',
    label: 'Power & Battery',
    kicker: '04 · Lifespan & Automation',
    title: 'Deep battery diagnostics and instant AC rules.',
    summary:
      'Reads Win32 SetupAPI cell health, wear, cycle count, voltage, temperature, and live charge/discharge wattage. Real-time GUID_ACDC_POWER_SOURCE events switch profiles, refresh rate, and RGB the instant you unplug.',
    image: './screenshots/power.png',
    accent: '#34D374',
    highlights: [
      'Conservation Mode (60–80%) & Rapid Charge toggles',
      'ThinkPad PWRMGRV custom Start / Stop % thresholds',
      'AC / Battery automation triggers thermal, Hz & lighting slot',
    ],
    usageTip: 'Unplugging or plugging in triggers optional left/right keyboard charger waves.',
  },
  {
    id: 'hardware',
    label: 'Hardware & Update',
    kicker: '05 · Display, Input & Updates',
    title: 'One-click Hz switching and built-in self-update.',
    summary:
      'Switch internal panel refresh rates (60–240 Hz), control GPU MUX, Panel Overdrive, Win/Touchpad/Fn Locks, ThinkPad Fn/Ctrl swap, Always-On USB, silent admin autostart, and in-place Software Updates.',
    image: './screenshots/hardware.png',
    accent: '#5294FF',
    highlights: [
      'Silent KestrelAutostart scheduled task (zero UAC popup on boot)',
      'Check for Updates & 1-click Update & Restart (atomic swap)',
      'Fn + F9 Smart Key remapping & Flip to Boot toggles',
    ],
    usageTip: 'Software Update verifies PE headers and restarts cleanly into the new version.',
  },
  {
    id: 'diagnostics',
    label: 'Diagnostics',
    kicker: '06 · Conflict Guard & Probes',
    title: 'Transparent hardware probes and 1-click cleanup.',
    summary:
      'Inspect every detected Lenovo ACPI WMI class, raw fan table row, HID endpoint, and 1s telemetry reading. Pause conflicting Lenovo background services, scheduled tasks, and Windows Dynamic Lighting without PowerShell.',
    image: './screenshots/diagnostics.png',
    accent: '#F25757',
    highlights: [
      'Disable Windows Dynamic Lighting in 1 click',
      'Pause / restore LenovoVantageService, LITSSVC & ImControllerService',
      'Manage \\Lenovo\\ scheduled tasks & export clean JSON reports',
    ],
    usageTip: 'If Vantage fights your keyboard RGB, pause its service right inside Conflict Guard.',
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
    state: 'Window Open — Mission Control (1s Live)',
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
    unit: 'WebViews',
    title: 'Pure Native Rust Binary',
    desc: 'Compiled with LTO and symbol stripping into one 12.24 MB executable. No Electron, WebView2, .NET CLR, or VC++ Redistributable.',
  },
  {
    stat: 'DX12',
    unit: 'LowPower',
    title: 'iGPU-Only Renderer',
    desc: 'Strips Vulkan and OpenGL ICDs from wgpu, hints MemoryUsage allocation, uses a 1-frame swapchain, and quantizes typography to 6 glyph sizes.',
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
