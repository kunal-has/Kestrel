//! Consumer Lenovo Intelligent Thermal Solution (ITS) WMI provider
//! (`LENOVO_INTELLIGENT_OP_MODE` used on IdeaPad / Yoga / Slim / ThinkBook).

use async_trait::async_trait;
use hw_core::{HwError, HwResult, ThermalMode, ThermalProvider};

pub struct WmiItsThermalProvider {
    supported: bool,
}

impl WmiItsThermalProvider {
    pub fn new(supported: bool) -> Self {
        Self { supported }
    }
}

#[async_trait]
impl ThermalProvider for WmiItsThermalProvider {
    fn backend_name(&self) -> &'static str {
        "ITS WMI (LENOVO_INTELLIGENT_OP_MODE)"
    }

    fn is_supported(&self) -> bool {
        self.supported
    }

    async fn get_mode(&self) -> HwResult<ThermalMode> {
        if !self.supported {
            return Err(HwError::Unsupported {
                feature: "LENOVO_INTELLIGENT_OP_MODE",
            });
        }
        #[cfg(windows)]
        {
            tokio::task::spawn_blocking(|| {
                let session = crate::methods::connect_com_lenovo()?;
                let (_, raw) = session.exec_out_u32(
                    "LENOVO_INTELLIGENT_OP_MODE",
                    "GetIntelligentOpMode",
                    "Data",
                )?;
                Ok(match raw {
                    2 => ThermalMode::Quiet,       // Battery Saving
                    3 => ThermalMode::Performance, // Extreme Performance
                    _ => ThermalMode::Balanced,    // Intelligent Cooling (0/1)
                })
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "ITS get_mode join".to_string(),
                message: e.to_string(),
            })?
        }
        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }

    async fn set_mode(&self, mode: ThermalMode) -> HwResult<ThermalMode> {
        if !self.supported {
            return Err(HwError::Unsupported {
                feature: "LENOVO_INTELLIGENT_OP_MODE",
            });
        }
        #[cfg(windows)]
        {
            let target_code = match mode {
                ThermalMode::Quiet => 2,
                ThermalMode::Balanced => 1,
                ThermalMode::Performance | ThermalMode::Custom => 3,
            };
            tokio::task::spawn_blocking(move || {
                let session = crate::methods::connect_com_lenovo()?;
                session.exec_in_u32(
                    "LENOVO_INTELLIGENT_OP_MODE",
                    "SetIntelligentOpMode",
                    "Data",
                    target_code,
                )?;
                Ok(match target_code {
                    2 => ThermalMode::Quiet,
                    3 => ThermalMode::Performance,
                    _ => ThermalMode::Balanced,
                })
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "ITS set_mode join".to_string(),
                message: e.to_string(),
            })?
        }
        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }
}
