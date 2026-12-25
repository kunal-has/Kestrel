# PawnIO EC Register Profiles

This directory holds external, user-auditable JSON EC register maps for **Tier 3** fan control via **PawnIO** (`\\.\PawnIO` + signed bytecode modules such as `LpcACPIEC.bin`).

## Strict Safety Policy
- **NO WinRing0**, no unsigned kernel drivers, and no hardcoded model-name branches in Rust code.
- Profiles with `"verified": false` or `"write_enabled": false` are **read-only** and will never perform EC register writes.
- Every profile is matched at runtime against SMBIOS strings read from `ROOT\CIMV2` (`Win32_ComputerSystem.SystemFamily`, `Win32_ComputerSystemProduct.Name`, `Win32_BIOS.SMBIOSBIOSVersion`).
- Un-overridable thermal guardrails (`cpu_force_max_c <= 92°C`, `gpu_force_max_c <= 84°C`) are clamped in Rust even if a profile attempts higher values.
