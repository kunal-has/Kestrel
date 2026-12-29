use thiserror::Error;

pub type HwResult<T> = Result<T, HwError>;

#[derive(Debug, Error, Clone)]
pub enum HwError {
    #[error("feature not supported on this hardware: {feature}")]
    Unsupported { feature: &'static str },

    #[error("administrator privileges required for {operation}")]
    AccessDenied { operation: String },

    #[error("hardware backend unavailable ({backend}): {reason}")]
    BackendUnavailable {
        backend: &'static str,
        reason: String,
    },

    #[error("WMI error in {context}: {message}")]
    Wmi { context: String, message: String },

    #[error("IOCTL {code:#010X} on {device} failed (Win32 error {win32_error}): {message}")]
    Ioctl {
        device: &'static str,
        code: u32,
        win32_error: u32,
        message: String,
    },

    #[error("HID error: {0}")]
    Hid(String),

    #[error("EC profile error: {0}")]
    Profile(String),

    #[error("invalid argument: {0}")]
    InvalidArgument(String),

    #[error("safety policy violation: {0}")]
    SafetyViolation(String),

    #[error("read-back verification failed for {target}: expected {expected}, got {actual}")]
    VerificationFailed {
        target: String,
        expected: String,
        actual: String,
    },

    #[error("OS error: {0}")]
    Os(String),
}
