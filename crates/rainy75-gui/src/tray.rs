use tokio::sync::mpsc::UnboundedSender;
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    ShowWindow,
    Refresh,
    SwitchProfile(u8),
    Quit,
}

pub struct TrayController {
    tray: TrayIcon,
}

/// Generate a crisp 32x32 RGBA keyboard icon embedded directly in the binary.
pub fn generate_app_icon_rgba() -> (Vec<u8>, u32, u32) {
    let size = 32u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    let set_px = |buf: &mut [u8], x: u32, y: u32, c: [u8; 4]| {
        if x < size && y < size {
            let idx = ((y * size + x) * 4) as usize;
            buf[idx..idx + 4].copy_from_slice(&c);
        }
    };

    for y in 2..30 {
        for x in 2..30 {
            let corner = !(5..27).contains(&x) && !(5..27).contains(&y);
            if corner {
                continue;
            }
            let is_border = x == 2 || x == 29 || y == 2 || y == 29;
            let color = if is_border {
                [56, 189, 248, 255]
            } else {
                [22, 27, 40, 255]
            };
            set_px(&mut rgba, x, y, color);
        }
    }

    for row in 0..3u32 {
        let y0 = 8 + row * 6;
        for col in 0..4u32 {
            let x0 = 6 + col * 5;
            let w = if row == 2 && col == 1 { 9 } else { 4 };
            if row == 2 && col == 2 {
                continue;
            }
            let key_col = if row == 0 && col == 0 {
                [56, 189, 248, 255]
            } else {
                [224, 232, 245, 255]
            };
            for dy in 0..4 {
                for dx in 0..w {
                    set_px(&mut rgba, x0 + dx, y0 + dy, key_col);
                }
            }
        }
    }

    (rgba, size, size)
}

impl TrayController {
    /// Build native Windows system tray and wire event-driven callbacks directly
    /// into `action_tx` (zero polling / zero idle redraws!).
    pub fn new(action_tx: UnboundedSender<TrayAction>) -> Result<Self, String> {
        let menu = Menu::new();
        let item_show = MenuItem::new("显示 Rainy75-RS 主界面", true, None);
        let item_refresh = MenuItem::new("刷新设备状态", true, None);
        let p1 = MenuItem::new("切换至配置 1", true, None);
        let p2 = MenuItem::new("切换至配置 2", true, None);
        let p3 = MenuItem::new("切换至配置 3", true, None);
        let p4 = MenuItem::new("切换至配置 4", true, None);
        let item_quit = MenuItem::new("退出驱动", true, None);

        let id_show: MenuId = item_show.id().clone();
        let id_refresh: MenuId = item_refresh.id().clone();
        let id_profiles: [MenuId; 4] = [
            p1.id().clone(),
            p2.id().clone(),
            p3.id().clone(),
            p4.id().clone(),
        ];
        let id_quit: MenuId = item_quit.id().clone();

        menu.append(&item_show).map_err(|e| e.to_string())?;
        menu.append(&item_refresh).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        menu.append(&p1).map_err(|e| e.to_string())?;
        menu.append(&p2).map_err(|e| e.to_string())?;
        menu.append(&p3).map_err(|e| e.to_string())?;
        menu.append(&p4).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        menu.append(&item_quit).map_err(|e| e.to_string())?;

        let tx_icon = action_tx.clone();
        TrayIconEvent::set_event_handler(Some(move |ev: TrayIconEvent| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = ev
            {
                let _ = tx_icon.send(TrayAction::ShowWindow);
            }
        }));

        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |ev: MenuEvent| {
            if ev.id == id_show {
                let _ = action_tx.send(TrayAction::ShowWindow);
            } else if ev.id == id_refresh {
                let _ = action_tx.send(TrayAction::Refresh);
            } else if ev.id == id_quit {
                let _ = action_tx.send(TrayAction::Quit);
            } else {
                for (i, pid) in id_profiles.iter().enumerate() {
                    if ev.id == *pid {
                        let _ = action_tx.send(TrayAction::SwitchProfile(i as u8));
                    }
                }
            }
        })));

        let (rgba, w, h) = generate_app_icon_rgba();
        let icon = Icon::from_rgba(rgba, w, h).map_err(|e| e.to_string())?;

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Rainy75-RS 驱动（正在连接...）")
            .with_icon(icon)
            .build()
            .map_err(|e| e.to_string())?;

        Ok(Self { tray })
    }

    pub fn set_tooltip(&self, tip: &str) {
        let _ = self.tray.set_tooltip(Some(tip));
    }
}
