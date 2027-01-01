use async_trait::async_trait;
use hw_core::{
    HwError, HwResult, KeyboardLightProvider, KeyboardLightTier, LightingState, WhiteBacklightLevel,
};

/// White backlight fallback backed by COM `LENOVO_GAMEZONE_DATA::GetKeyboardLight` /
/// `SetKeyboardLight` and `LENOVO_LIGHTING_METHOD` when no HID RGB controller exists.
pub struct WmiWhiteBacklightProvider {
    has_gamezone_light: bool,
    has_lighting_method: bool,
}

impl WmiWhiteBacklightProvider {
    pub fn new(has_gamezone_light: bool, has_lighting_method: bool) -> Self {
        Self {
            has_gamezone_light,
            has_lighting_method,
        }
    }
}

#[async_trait]
impl KeyboardLightProvider for WmiWhiteBacklightProvider {
    fn tier(&self) -> KeyboardLightTier {
        if self.is_supported() {
            KeyboardLightTier::WhiteBacklight
        } else {
            KeyboardLightTier::Unavailable
        }
    }

    fn controller_badge(&self) -> String {
        if self.has_gamezone_light {
            "White Backlight \u{2022} WMI GameZone".to_string()
        } else if self.has_lighting_method {
            "White Backlight \u{2022} WMI Lighting".to_string()
        } else {
            "No Backlight Controller".to_string()
        }
    }

    fn is_supported(&self) -> bool {
        self.has_gamezone_light || self.has_lighting_method
    }

    async fn get_state(&self) -> HwResult<LightingState> {
        let mut state = LightingState {
            tier: self.tier(),
            controller_badge: self.controller_badge(),
            ..Default::default()
        };

        if !self.is_supported() {
            return Ok(state);
        }

        #[cfg(windows)]
        {
            if self.has_gamezone_light {
                let raw = tokio::task::spawn_blocking(|| {
                    let session = crate::methods::connect_com_lenovo()?;
                    crate::methods::gamezone_call_out_u32(&session, "GetKeyboardLight")
                })
                .await
                .map_err(|e| HwError::Wmi {
                    context: "get_keyboard_light join".to_string(),
                    message: e.to_string(),
                })??;
                state.white_level = match raw {
                    0 => WhiteBacklightLevel::Off,
                    1 => WhiteBacklightLevel::Low,
                    3 => WhiteBacklightLevel::Auto,
                    _ => WhiteBacklightLevel::High,
                };
                state.brightness = (raw.min(2) * 50) as u8;
            }
        }

        Ok(state)
    }

    async fn apply_state(&self, state: &LightingState) -> HwResult<()> {
        self.set_white_level(state.white_level).await
    }

    async fn set_white_level(&self, level: WhiteBacklightLevel) -> HwResult<()> {
        if !self.is_supported() {
            return Err(HwError::Unsupported {
                feature: "WMI keyboard white backlight",
            });
        }

        #[cfg(windows)]
        {
            let use_gz = self.has_gamezone_light;
            let use_lm = self.has_lighting_method;
            let raw = level as u8;
            tokio::task::spawn_blocking(move || {
                let session = crate::methods::connect_com_lenovo()?;
                if use_gz {
                    match crate::methods::gamezone_call_in_u32(
                        &session,
                        "SetKeyboardLight",
                        raw as u32,
                    ) {
                        Ok(_) => return Ok(()),
                        Err(gz_err) => {
                            if use_lm {
                                return crate::methods::lighting_method_set_status(
                                    &session,
                                    0,
                                    raw,
                                    u8::from(raw > 0),
                                )
                                .or(Err(gz_err));
                            }
                            return Err(gz_err);
                        }
                    }
                }
                crate::methods::lighting_method_set_status(&session, 0, raw, u8::from(raw > 0))
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "set_white_level join".to_string(),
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
