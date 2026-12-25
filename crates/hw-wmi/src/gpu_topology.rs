//! DXGI GPU adapter enumeration (`IDXGIFactory1`) — never hardcodes GPU vendors or MUX presence.

use hw_core::{GpuAdapterInfo, GpuTopology};

#[cfg(windows)]
pub fn probe_gpu_topology() -> GpuTopology {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
    };

    let mut adapters = Vec::new();
    let mut has_intel_igpu = false;

    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else {
        return GpuTopology {
            has_nvidia_nvml: crate::nvml::has_nvml(),
            ..Default::default()
        };
    };

    let mut idx = 0u32;
    loop {
        let Ok(adapter) = (unsafe { factory.EnumAdapters1(idx) }) else {
            break;
        };
        idx += 1;

        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
            continue;
        };
        if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
            continue;
        }
        let len = desc
            .Description
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(desc.Description.len());
        let name = String::from_utf16_lossy(&desc.Description[..len])
            .trim()
            .to_string();
        let vram_mb = (desc.DedicatedVideoMemory as u64) / (1024 * 1024);

        if desc.VendorId == 0x8086 && vram_mb < 1536 {
            has_intel_igpu = true;
        }

        adapters.push(GpuAdapterInfo {
            name,
            vendor_id: desc.VendorId,
            device_id: desc.DeviceId,
            dedicated_vram_mb: vram_mb,
            is_discrete: false,
        });
    }

    // Deduplicate identical adapters reported across hybrid displays (even if non-adjacent).
    let mut seen = std::collections::HashSet::new();
    adapters.retain(|a| seen.insert((a.vendor_id, a.device_id, a.name.clone())));

    let mut discrete_gpu_name = None;
    let mut integrated_gpu_name = None;

    for a in &mut adapters {
        let up = a.name.to_ascii_uppercase();
        let is_dgpu = match a.vendor_id {
            0x10DE => true, // NVIDIA
            0x1002 => {
                // Distinguish AMD discrete RX GPUs from APU Radeon Graphics.
                a.dedicated_vram_mb >= 1536 || up.contains("RX ") || up.contains("RADEON PRO")
            }
            0x8086 => {
                // Intel Arc discrete GPUs when paired with another Intel/AMD iGPU or >=2 GiB VRAM.
                a.dedicated_vram_mb >= 2048 && (has_intel_igpu || up.contains("ARC"))
            }
            _ => false,
        };
        a.is_discrete = is_dgpu;
        if is_dgpu && discrete_gpu_name.is_none() {
            discrete_gpu_name = Some(a.name.clone());
        } else if !is_dgpu && integrated_gpu_name.is_none() {
            integrated_gpu_name = Some(a.name.clone());
        }
    }

    GpuTopology {
        has_discrete_gpu: discrete_gpu_name.is_some(),
        discrete_gpu_name,
        integrated_gpu_name,
        adapters,
        has_nvidia_nvml: crate::nvml::has_nvml(),
    }
}

#[cfg(not(windows))]
pub fn probe_gpu_topology() -> GpuTopology {
    GpuTopology::default()
}
