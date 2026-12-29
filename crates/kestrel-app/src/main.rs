#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod backend;
mod icon;
mod system;
mod theme;
mod tray;
mod tuning_store;
mod updater;
mod views;
mod widgets;

use std::sync::Arc;

use eframe::egui;

fn wait_for_parent_pid_exit() {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--wait-pid" {
            if let Some(pid) = args.next().and_then(|s| s.parse::<u32>().ok()) {
                #[cfg(windows)]
                unsafe {
                    use windows::Win32::Foundation::CloseHandle;
                    use windows::Win32::System::Threading::{
                        OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE,
                    };
                    if let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
                        let _ = WaitForSingleObject(h, 5000);
                        let _ = CloseHandle(h);
                    }
                }
            }
            break;
        }
    }
}

fn main() -> eframe::Result {
    // Restrict implicit Win32 DLL loading to System32 only so rogue DLLs placed beside a
    // portable `Kestrel.exe` (e.g., in Downloads\) can never hijack the elevated process.
    #[cfg(windows)]
    unsafe {
        use windows::Win32::System::LibraryLoader::{
            SetDefaultDllDirectories, LOAD_LIBRARY_SEARCH_SYSTEM32,
        };
        let _ = SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
    }

    wait_for_parent_pid_exit();
    updater::cleanup_previous_update_backup();

    // Enforce single running instance; focuses existing tray/main window if already launched.
    let _single_instance = match system::SingleInstanceGuard::acquire_or_focus_existing() {
        Some(g) => g,
        None => return Ok(()),
    };

    let start_minimized = std::env::args().any(|a| a.eq_ignore_ascii_case("--minimized"));

    let icon_rgba = icon::render_kestrel_rgba(64);
    let viewport = egui::ViewportBuilder::default()
        .with_title("Kestrel")
        .with_inner_size([1180.0, 760.0])
        .with_min_inner_size([1060.0, 700.0])
        .with_decorations(false)
        .with_transparent(false)
        .with_resizable(true)
        .with_visible(!start_minimized)
        .with_icon(Arc::new(egui::IconData {
            rgba: icon_rgba,
            width: 64,
            height: 64,
        }));

    let mut native_options = eframe::NativeOptions {
        viewport,
        centered: true,
        persist_window: false,
        ..Default::default()
    };

    // Keep GPU memory low and leave the discrete GPU in D3cold:
    // - No MSAA, depth, or stencil attachments (2D UI only)
    // - DX12 backend only (avoids loading Vulkan/OpenGL ICDs)
    // - LowPower adapter preference with MemoryUsage hint and 2048px texture limit
    // - AutoVsync with a 1-frame swapchain queue
    native_options.multisampling = 0;
    native_options.depth_buffer = 0;
    native_options.stencil_buffer = 0;
    native_options.wgpu_options.surface.present_mode = eframe::wgpu::PresentMode::AutoVsync;
    native_options.wgpu_options.surface.desired_maximum_frame_latency = Some(1);
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(ref mut setup) =
        native_options.wgpu_options.wgpu_setup
    {
        setup.instance_descriptor.backends = eframe::wgpu::Backends::DX12;
        setup.instance_descriptor.flags = eframe::wgpu::InstanceFlags::empty();
        setup.instance_descriptor.memory_budget_thresholds =
            eframe::wgpu::MemoryBudgetThresholds {
                for_resource_creation: Some(50),
                for_device_loss: Some(85),
            };
        setup.power_preference = eframe::wgpu::PowerPreference::LowPower;
        setup.device_descriptor = Arc::new(|_adapter| eframe::wgpu::DeviceDescriptor {
            label: Some("kestrel-dx12-lean"),
            required_limits: eframe::wgpu::Limits::downlevel_webgl2_defaults(),
            memory_hints: eframe::wgpu::MemoryHints::MemoryUsage,
            ..Default::default()
        });
    }

    eframe::run_native(
        "Kestrel",
        native_options,
        Box::new(move |cc| {
            theme::install_theme(&cc.egui_ctx);
            Ok(Box::new(app::KestrelApp::new(cc, start_minimized)))
        }),
    )
}
