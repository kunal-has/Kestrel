//! Keyboard lighting engine: HID packet encoders, persistent transport actor,
//! 24x6 linear canvas compositor, WASAPI FFT audio DSP, GDI screen sync,
//! coordinate-only key reactivity, and atomic schema-v3 profile persistence.

pub mod actor;
pub mod audio_dsp;
pub mod canvas;
pub mod compositor;
pub mod controller;
pub mod effects;
pub mod hid_probe;
pub mod input_reactive;
pub mod key_matrix;
pub mod level_watch;
pub mod protocol;
pub mod screen_sync;
pub mod store;
pub mod white_fx;

pub use actor::{ActorMsg, LightingActorHandle};
pub use audio_dsp::AudioFrame;
pub use canvas::{LightingCanvas, LinearRgb, CANVAS_H, CANVAS_W};
pub use compositor::{LightingCompositor, TelemetryInputs};
pub use controller::UniversalKeyboardLightController;
pub use key_matrix::{
    key_indices_for_group, wireframe_keys, KeySlot, WIREFRAME_KEY_COUNT, WIREFRAME_ROWS,
};
pub use level_watch::spawn_volume_watcher;
pub use hid_probe::{
    check_windows_dynamic_lighting_conflict, list_all_048d_interfaces,
    probe_lenovo_hid_controllers, ITE_VENDOR_ID, USAGE_FOUR_ZONE, USAGE_PAGE_FOUR_ZONE,
    USAGE_PAGE_LAMP_ARRAY,
};
pub use protocol::{
    build_four_zone_report, build_four_zone_static_rgb, build_lamparray_control_report,
    build_lamparray_multi_update_reports, build_lamparray_range_update_report,
    build_spectrum_brightness_report, build_spectrum_custom_frame, build_spectrum_effect_report,
    FOUR_ZONE_REPORT_LEN, LAMPARRAY_MULTI_MAX_LAMPS, LAMPARRAY_MULTI_REPORT_LEN,
    SPECTRUM_REPORT_LEN,
};
pub use effects::EffectState;
pub use screen_sync::{extract_vibrant_four_zones, extract_vibrant_four_zones_ex, ScreenSyncConfig};
pub use store::{load_lighting_store, save_lighting_store};
pub use white_fx::{WhiteFxHandle, WhiteFxLiveFrame};
