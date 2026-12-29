//! Native Windows System Tray (`tray-icon` + re-exported `menu`) with dynamic
//! family-accurate Thermal Modes and Lighting Quick Slots.

use hw_core::{LightingStore, ThermalControlTier, ThermalMode};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::icon::render_kestrel_rgba;

pub enum TrayAction {
    ShowHide,
    SetThermalMode(ThermalMode),
    SetLightingProfile(String),
    Quit,
}

pub struct TrayHandle {
    _tray: TrayIcon,
    id_map: Vec<(tray_icon::menu::MenuId, TrayActionKind)>,
}

#[derive(Clone)]
enum TrayActionKind {
    ShowHide,
    Thermal(ThermalMode),
    Lighting(String),
    Quit,
}

impl TrayHandle {
    pub fn build(
        thermal_tier: ThermalControlTier,
        lighting_store: &LightingStore,
        show_lighting: bool,
    ) -> Result<Self, String> {
        let menu = Menu::new();
        let mut id_map = Vec::new();

        let show_item = MenuItem::new("Show / Hide Kestrel", true, None);
        id_map.push((show_item.id().clone(), TrayActionKind::ShowHide));
        menu.append(&show_item).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;

        // Dynamic thermal modes matching this laptop family.
        for (mode, label) in thermal_tier.mode_options() {
            let item = MenuItem::new(format!("Mode: {label}"), true, None);
            id_map.push((item.id().clone(), TrayActionKind::Thermal(mode)));
            menu.append(&item).map_err(|e| e.to_string())?;
        }

        if show_lighting {
            menu.append(&PredefinedMenuItem::separator())
                .map_err(|e| e.to_string())?;
            let sub = Submenu::new("Lighting Quick Slots", true);
            let off_item = MenuItem::new("Off", true, None);
            id_map.push((off_item.id().clone(), TrayActionKind::Lighting("off".to_string())));
            let _ = sub.append(&off_item);
            for (idx, slot_id) in lighting_store.quick_slots.iter().enumerate() {
                let name = lighting_store
                    .profiles
                    .iter()
                    .find(|p| p.id == *slot_id)
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| slot_id.clone());
                let item = MenuItem::new(format!("{}. {name}", idx + 1), true, None);
                id_map.push((item.id().clone(), TrayActionKind::Lighting(slot_id.clone())));
                let _ = sub.append(&item);
            }
            let _ = menu.append(&sub);
        }

        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        let quit_item = MenuItem::new("Quit Kestrel", true, None);
        id_map.push((quit_item.id().clone(), TrayActionKind::Quit));
        menu.append(&quit_item).map_err(|e| e.to_string())?;

        let rgba = render_kestrel_rgba(32);
        let icon = Icon::from_rgba(rgba, 32, 32).map_err(|e| e.to_string())?;
        let tray = TrayIconBuilder::new()
            .with_tooltip("Kestrel — Hardware Control")
            .with_menu(Box::new(menu))
            .with_icon(icon)
            .with_menu_on_left_click(false)
            .build()
            .map_err(|e| e.to_string())?;

        Ok(Self { _tray: tray, id_map })
    }

    pub fn poll_actions(&self) -> Vec<TrayAction> {
        let mut actions = Vec::new();

        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = ev
            {
                actions.push(TrayAction::ShowHide);
            }
        }

        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if let Some((_, kind)) = self.id_map.iter().find(|(id, _)| *id == ev.id) {
                match kind {
                    TrayActionKind::ShowHide => actions.push(TrayAction::ShowHide),
                    TrayActionKind::Thermal(m) => actions.push(TrayAction::SetThermalMode(*m)),
                    TrayActionKind::Lighting(id) => actions.push(TrayAction::SetLightingProfile(id.clone())),
                    TrayActionKind::Quit => actions.push(TrayAction::Quit),
                }
            }
        }

        actions
    }
}
