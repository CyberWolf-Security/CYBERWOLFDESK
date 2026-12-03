//! Sistem tepsisi (Linux: DBus StatusNotifierItem, GTK gerektirmez) (sag alt) — DBus StatusNotifierItem, GTK gerektirmez.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Clone, Default)]
pub struct TrayDurum {
    pub goster: Arc<AtomicBool>,
    pub cikis: Arc<AtomicBool>,
}

impl TrayDurum {
    pub fn yeni() -> Self {
        Self::default()
    }
    pub fn goster_istedi(&self) -> bool {
        self.goster.swap(false, Ordering::SeqCst)
    }
    pub fn cikis_istedi(&self) -> bool {
        self.cikis.load(Ordering::SeqCst)
    }
}

#[cfg(target_os = "linux")]
struct CwTray {
    d: TrayDurum,
}

#[cfg(target_os = "linux")]
impl ksni::Tray for CwTray {
    fn id(&self) -> String {
        "cyberwolfdesk".into()
    }
    fn title(&self) -> String {
        "CYBERWOLF DESK".into()
    }
    fn icon_name(&self) -> String {
        "security-high".into()
    }
    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: "CYBERWOLF DESK".into(),
            description: "cihazlar arasi guvenli baglanti".into(),
            ..Default::default()
        }
    }
    fn activate(&mut self, _x: i32, _y: i32) {
        self.d.goster.store(true, Ordering::SeqCst);
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::StandardItem;
        vec![
            StandardItem {
                label: "Goster".into(),
                activate: Box::new(|t: &mut Self| t.d.goster.store(true, Ordering::SeqCst)),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Cikis".into(),
                activate: Box::new(|t: &mut Self| t.d.cikis.store(true, Ordering::SeqCst)),
                ..Default::default()
            }
            .into(),
        ]
    }
}

/// Tepsiyi arka planda baslatir.
#[cfg(target_os = "linux")]
pub fn baslat(d: TrayDurum) {
    std::thread::spawn(move || {
        let service = ksni::TrayService::new(CwTray { d });
        service.run();
    });
}

/// Windows/macOS: tepsi su an yalniz Linux'ta; digerlerinde bos.
#[cfg(not(target_os = "linux"))]
pub fn baslat(_d: TrayDurum) {}
