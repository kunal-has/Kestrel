//! Helper for spawning Windows subprocesses without flashing a console window,
//! with System32-pinned resolution to prevent CWD / Downloads binary hijacking.

use std::path::PathBuf;
use std::process::Command;

/// Win32 `CREATE_NO_WINDOW` process creation flag.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Returns the true Windows `System32` directory via `GetSystemDirectoryW`
/// (immune to spoofed `WINDIR` / `PATH` environment variables).
#[cfg(windows)]
pub fn system32_dir() -> PathBuf {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemDirectoryW(lp_buffer: *mut u16, u_size: u32) -> u32;
    }
    let mut buf = [0u16; 260];
    let len = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if len > 0 && len < buf.len() {
        let s = String::from_utf16_lossy(&buf[..len]);
        return PathBuf::from(s);
    }
    PathBuf::from(r"C:\Windows\System32")
}

#[cfg(not(windows))]
pub fn system32_dir() -> PathBuf {
    PathBuf::from("/usr/bin")
}

/// Constructs a `std::process::Command` configured to never show a console window on Windows.
pub fn silent_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Constructs a `Command` pinned to `<System32>\<exe_name>` with `CREATE_NO_WINDOW`.
/// Prevents elevated subprocess hijacking when `Kestrel.exe` is launched from user-writable folders.
pub fn silent_system_command(exe_name: &str) -> Command {
    debug_assert!(
        !exe_name.contains(['\\', '/', ':']),
        "exe_name must be a bare System32 binary name"
    );
    let full = system32_dir().join(exe_name);
    let mut cmd = Command::new(full);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}
