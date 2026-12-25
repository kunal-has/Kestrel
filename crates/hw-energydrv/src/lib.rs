//! Safe Win32 wrapper for Lenovo's ACPI Energy Management driver (`\\.\EnergyDrv` / `AcpiVpc.sys`).
//! Provides Conservation Mode, Rapid Charge, Always-On USB, Fn Lock, white backlight,
//! consumer ITS thermal modes, and Tier-2 IdeaPad/Yoga fan fallback controls.

pub mod battery;
pub mod fan;
pub mod ioctl;
pub mod lighting;
pub mod thermal;

pub use battery::EnergyDrvBatteryProvider;
pub use fan::EnergyDrvFanController;
pub use ioctl::{probe_energydrv, EnergyDrvDevice, IOCTL_BATTERY_CHARGE_MODE, IOCTL_SYSTEM_SETTINGS};
pub use lighting::EnergyDrvBacklightProvider;
pub use thermal::EnergyDrvThermalProvider;
