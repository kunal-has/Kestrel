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

fn probe_resilient_wgpu_setup() -> eframe::egui_wgpu::WgpuSetup {
    use eframe::egui_wgpu::{WgpuSetup, WgpuSetupCreateNew, WgpuSetupExisting};
    use eframe::wgpu;

    let rt = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            system::log_event("gpu", &format!("Pre-probe runtime failed ({e}); using default wgpu setup"));
            return WgpuSetup::CreateNew(WgpuSetupCreateNew::without_display_handle());
        }
    };

    // Try DX12 first (avoids loading Vulkan/OpenGL ICDs and keeps dGPU in D3cold on hybrid laptops),
    // then fall back to Vulkan if DX12 fails on this laptop's GPU driver.
    for (label, backends) in [
        ("DX12", wgpu::Backends::DX12),
        ("Vulkan", wgpu::Backends::VULKAN),
    ] {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            flags: wgpu::InstanceFlags::empty(),
            // Never set aggressive artificial memory_budget_thresholds: DXGI budget can briefly
            // report 0 or >50% during sleep/wake or busy VRAM, causing false OOM / device-loss crashes!
            memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });

        let mut adapters = rt.block_on(instance.enumerate_adapters(backends));
        // Preference order: Integrated GPU (keeps dGPU asleep) -> Discrete GPU (dGPU-only MUX)
        // -> Virtual/Other -> CPU / WARP software fallback (guaranteed to render on any Windows PC).
        adapters.sort_by_key(|a| match a.get_info().device_type {
            wgpu::DeviceType::IntegratedGpu => 0u8,
            wgpu::DeviceType::DiscreteGpu => 1u8,
            wgpu::DeviceType::VirtualGpu => 2u8,
            wgpu::DeviceType::Other => 3u8,
            wgpu::DeviceType::Cpu => 4u8,
        });

        for adapter in adapters {
            let info = adapter.get_info();
            let limits =
                wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits());
            let desc = wgpu::DeviceDescriptor {
                label: Some("kestrel-lean-gpu"),
                required_limits: limits,
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                ..Default::default()
            };
            match rt.block_on(adapter.request_device(&desc)) {
                Ok((device, queue)) => {
                    // Never allow transient sleep/resume/TDR GPU errors to panic & kill Kestrel.
                    device.on_uncaptured_error(Arc::new(|err| {
                        system::log_event("wgpu", &format!("Uncaptured GPU error (kept alive): {err}"));
                    }));
                    device.set_device_lost_callback(|reason, msg| {
                        system::log_event(
                            "wgpu",
                            &format!("GPU device lost callback ({reason:?}): {msg}"),
                        );
                    });
                    system::log_event(
                        "gpu",
                        &format!(
                            "Selected {label} adapter: '{}' ({:?}, vendor={:#06X}, device={:#06X})",
                            info.name, info.device_type, info.vendor, info.device
                        ),
                    );
                    return WgpuSetup::Existing(WgpuSetupExisting {
                        instance,
                        adapter,
                        device,
                        queue,
                    });
                }
                Err(err) => {
                    system::log_event(
                        "gpu",
                        &format!(
                            "Adapter '{}' ({label}, {:?}) request_device failed: {err}",
                            info.name, info.device_type
                        ),
                    );
                }
            }
        }
        system::log_event("gpu", &format!("No usable {label} adapter succeeded; trying next backend"));
    }

    // Final fallback: let eframe/wgpu create an OpenGL/GLES setup bound to the native display handle.
    system::log_event("gpu", "Falling back to OpenGL/GLES wgpu backend");
    let mut create_new = WgpuSetupCreateNew::without_display_handle();
    create_new.instance_descriptor.backends = wgpu::Backends::GL | wgpu::Backends::DX12;
    create_new.instance_descriptor.flags = wgpu::InstanceFlags::empty();
    create_new.instance_descriptor.memory_budget_thresholds =
        wgpu::MemoryBudgetThresholds::default();
    create_new.power_preference = wgpu::PowerPreference::LowPower;
    create_new.device_descriptor = Arc::new(|adapter| wgpu::DeviceDescriptor {
        label: Some("kestrel-gl-fallback"),
        required_limits: wgpu::Limits::downlevel_webgl2_defaults()
            .using_resolution(adapter.limits()),
        memory_hints: wgpu::MemoryHints::MemoryUsage,
        ..Default::default()
    });
    WgpuSetup::CreateNew(create_new)
}

fn main() {
    // Remove CWD from implicit DLL search order to block Downloads/CWD DLL hijacking WITHOUT
    // stripping System/DriverStore/PATH resolution needed by GPU drivers on diverse laptops.
    #[cfg(windows)]
    unsafe {
        use windows::core::w;
        use windows::Win32::System::LibraryLoader::SetDllDirectoryW;
        let _ = SetDllDirectoryW(w!(""));
    }

    system::install_early_panic_logger();
    system::log_event(
        "startup",
        &format!(
            "Kestrel v{} starting (elevated={}, args={:?})",
            updater::CURRENT_VERSION,
            system::is_process_elevated(),
            std::env::args().skip(1).collect::<Vec<_>>()
        ),
    );

    wait_for_parent_pid_exit();
    updater::cleanup_previous_update_backup();

    // Enforce single running instance; focuses/restores existing tray/main window if already launched.
    let _single_instance = match system::SingleInstanceGuard::acquire_or_focus_existing() {
        Some(g) => g,
        None => return,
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

    // Keep GPU memory low and resilient across sleep/resume & diverse laptop GPUs:
    // - No MSAA, depth, or stencil attachments (2D UI only)
    // - AutoVsync with a 1-frame swapchain queue
    // - Automatic DX12 iGPU -> DX12 dGPU -> DX12 WARP -> Vulkan -> GL fallback
    // - Sleep-aware surface recovery (never crashes when display/GPU sleeps)
    native_options.multisampling = 0;
    native_options.depth_buffer = 0;
    native_options.stencil_buffer = 0;
    native_options.wgpu_options.surface.present_mode = eframe::wgpu::PresentMode::AutoVsync;
    native_options.wgpu_options.surface.desired_maximum_frame_latency = Some(1);
    native_options.wgpu_options.wgpu_setup = probe_resilient_wgpu_setup();
    native_options.wgpu_options.on_surface_status = Arc::new(|status| {
        use eframe::egui_wgpu::SurfaceErrorAction;
        use eframe::wgpu::CurrentSurfaceTexture;

        if system::is_system_suspended() {
            return SurfaceErrorAction::SkipFrame;
        }
        match status {
            CurrentSurfaceTexture::Outdated => SurfaceErrorAction::Reconfigure,
            CurrentSurfaceTexture::Lost => {
                system::log_event("wgpu", "Surface lost; scheduling surface recreate");
                SurfaceErrorAction::RecreateSurface
            }
            CurrentSurfaceTexture::Occluded | CurrentSurfaceTexture::Timeout => {
                SurfaceErrorAction::SkipFrame
            }
            other => {
                system::log_event("wgpu", &format!("Surface frame status: {other:?}; skipping frame"));
                SurfaceErrorAction::SkipFrame
            }
        }
    });

    if let Err(err) = eframe::run_native(
        "Kestrel",
        native_options,
        Box::new(move |cc| {
            theme::install_theme(&cc.egui_ctx);
            Ok(Box::new(app::KestrelApp::new(cc, start_minimized)))
        }),
    ) {
        let log_hint = system::log_file_path()
            .map(|p| format!("\n\nLog file: {}", p.display()))
            .unwrap_or_default();
        let msg = format!("Kestrel failed to initialize graphics or window:\n{err}{log_hint}");
        system::log_event("fatal", &msg);
        system::show_error_dialog("Kestrel — Startup Error", &msg);
    }
}
