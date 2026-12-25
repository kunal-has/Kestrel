//! Tier-3 Embedded Controller interface targeting **PawnIO ONLY** (`\\.\PawnIO`).
//! Strictly NEVER loads or invokes `WinRing0` or unsigned kernel drivers.
//! Register addresses are loaded strictly from external JSON profiles under `/profiles/`.

pub mod fan;
pub mod pawnio;
pub mod profile;

pub use fan::{PawnIoEcFanController, THINKPAD_EC_FAN_REG, THINKPAD_FAN_AUTO, THINKPAD_FAN_DISENGAGED};
pub use pawnio::{
    probe_pawnio, PawnIoDevice, IOCTL_PIO_EXECUTE_FN, IOCTL_PIO_GET_REFCOUNT,
    IOCTL_PIO_LOAD_BINARY, IOCTL_PIO_VERSION, PAWNIO_DEVICE_PATH,
};
pub use profile::{
    load_profiles_from_dir, match_profile, EcFanProtocol, EcProfile, EcRegisters, EcSafetyConfig,
};
