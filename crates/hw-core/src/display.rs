use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::error::HwResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum GpuWorkingMode {
    #[default]
    Hybrid,
    DgpuOnly,
    IgpuOnly,
    Auto,
}

impl GpuWorkingMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Hybrid => "Hybrid",
            Self::DgpuOnly => "dGPU Mode",
            Self::IgpuOnly => "iGPU Only",
            Self::Auto => "Hybrid Auto",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DisplayConfig {
    pub gpu_mode: GpuWorkingMode,
    pub gpu_mode_supported: bool,
    pub igpu_mode_supported: bool,
    pub current_refresh_hz: Option<u32>,
    pub available_refresh_rates_hz: Vec<u32>,
    pub overdrive_enabled: Option<bool>,
    pub overdrive_supported: bool,
    pub gsync_enabled: Option<bool>,
    pub gsync_supported: bool,
    pub fn_lock_enabled: Option<bool>,
    pub fn_lock_supported: bool,
    pub fn_ctrl_swap_enabled: Option<bool>,
    pub fn_ctrl_swap_supported: bool,
    pub win_key_locked: Option<bool>,
    pub win_key_lock_supported: bool,
    pub touchpad_locked: Option<bool>,
    pub touchpad_lock_supported: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceStatus {
    pub service_name: String,
    pub display_name: String,
    pub state: String,
    pub installed: bool,
    pub paused_by_app: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledTaskStatus {
    pub task_path: String,
    pub task_name: String,
    pub state: String,
}

#[async_trait]
pub trait DisplayHardwareProvider: Send + Sync {
    async fn get_display_config(&self) -> HwResult<DisplayConfig>;
    async fn set_gpu_mode(&self, mode: GpuWorkingMode) -> HwResult<GpuWorkingMode>;
    async fn set_overdrive(&self, enabled: bool) -> HwResult<bool>;
    async fn set_gsync(&self, enabled: bool) -> HwResult<bool>;
    async fn set_win_key_lock(&self, locked: bool) -> HwResult<bool>;
    async fn set_touchpad_lock(&self, locked: bool) -> HwResult<bool>;
}
