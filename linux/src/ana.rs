//! CYBERWOLFDESK — ana arayüz (StarDesk düzeni)
//!
//! Ekranlar:
//!   1. Giris     : Google ile giris (veya hesapsiz devam)
//!   2. My Device : bu cihaz + kayitli cihazlar, kod ile baglan, QR
//!   3. Uzak      : ayri pencerede canli ekran (main.rs icindeki Uzak)

use crate::google::{self, GoogleAyar};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// ---------------------------------------------------------------- tema

pub const ALTIN: egui::Color32 = egui::Color32::from_rgb(212, 175, 55);
pub const ZEMIN: egui::Color32 = egui::Color32::from_rgb(11, 12, 14);
pub const YUZEY: egui::Color32 = egui::Color32::from_rgb(18, 19, 23);
pub const KART: egui::Color32 = egui::Color32::from_rgb(23, 25, 30);
pub const METIN: egui::Color32 = egui::Color32::from_rgb(228, 230, 236);
pub const SOLUK: egui::Color32 = egui::Color32::from_rgb(128, 132, 144);
pub const YESIL: egui::Color32 = egui::Color32::from_rgb(92, 200, 132);
pub const KIRMIZI: egui::Color32 = egui::Color32::from_rgb(216, 92, 92);

pub fn tema(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = ZEMIN;
    v.window_fill = YUZEY;
    v.extreme_bg_color = egui::Color32::from_rgb(8, 9, 11);
    v.faint_bg_color = KART;
    v.widgets.noninteractive.bg_fill = YUZEY;
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, METIN);
    v.widgets.inactive.bg_fill = egui::Color32::from_rgb(26, 28, 33);
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, SOLUK);
    v.widgets.hovered.bg_fill = egui::Color32::from_rgb(34, 36, 42);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.2, ALTIN);
    v.widgets.active.bg_fill = egui::Color32::from_rgb(42, 44, 50);
    v.widgets.active.fg_stroke = egui::Stroke::new(1.4, ALTIN);
    v.selection.bg_fill = egui::Color32::from_rgba_unmultiplied(212, 175, 55, 55);
    v.selection.stroke = egui::Stroke::new(1.0, ALTIN);
    v.window_rounding = egui::Rounding::same(8.0);
    v.menu_rounding = egui::Rounding::same(6.0);
    ctx.set_visuals(v);
}

fn duz_buton(metin: &str, renk: egui::Color32, gen: f32) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(metin.to_string()).color(renk).size(12.5))
        .fill(egui::Color32::from_rgb(26, 28, 33))
        .rounding(6.0)
        .min_size(egui::vec2(gen, 28.0))
}

/// Altin dolgulu birincil buton.
fn ana_buton(metin: &str, gen: f32) -> egui::Button<'static> {
    egui::Button::new(
        egui::RichText::new(metin.to_string())
            .color(egui::Color32::from_rgb(16, 16, 18))
            .size(12.5)
            .strong(),
    )
    .fill(ALTIN)
    .rounding(6.0)
    .min_size(egui::vec2(gen, 30.0))
}

// ---------------------------------------------------------------- veri

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cihaz {
    pub ad: String,
    pub host: String,
    pub port: u16,
    #[serde(default)]
    pub pin: String,
    #[serde(default)]
    pub cevrimici: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Kayit {
    #[serde(default)]
    pub cihazlar: Vec<Cihaz>,
    #[serde(default)]
    pub kendi_kod: String,
    #[serde(default)]
    pub kendi_ad: String,
}

fn veri_yolu() -> PathBuf {
    let ev = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    let d = PathBuf::from(ev).join(".cwdesk");
    let _ = std::fs::create_dir_all(&d);
    d.join("cihazlar.json")
}

fn kod_uret() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    const HARF: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut h = RandomState::new().build_hasher();
    h.write_u64(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0),
    );
    let mut t = h.finish();
    let mut kod = String::with_capacity(6);
    for _ in 0..6 {
        kod.push(HARF[(t % HARF.len() as u64) as usize] as char);
        t /= HARF.len() as u64;
        if t == 0 {
            let mut h2 = RandomState::new().build_hasher();
            h2.write_u64(std::process::id() as u64);
            t = h2.finish();
        }
    }
    kod
}

fn makine_adi() -> String {
    std::fs::read_to_string("/etc/hostname")
        .map(|s| s.trim().to_string())
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| std::env::var("COMPUTERNAME").ok())
        .unwrap_or_else(|| "bu cihaz".into())
}

impl Kayit {
    pub fn yukle() -> Self {
        let mut k: Kayit = std::fs::read_to_string(veri_yolu())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let mut degisti = false;
        if k.kendi_kod.is_empty() {
            k.kendi_kod = kod_uret();
            degisti = true;
        }
        if k.kendi_ad.is_empty() {
            k.kendi_ad = makine_adi();
            degisti = true;
        }
        if degisti {
            k.kaydet();
        }
        k
    }

    pub fn kaydet(&self) {
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(veri_yolu(), s);
        }
    }
}

// ---------------------------------------------------------------- QR

fn qr_doku(ctx: &egui::Context, icerik: &str, ad: &str) -> Option<egui::TextureHandle> {
    let kod = qrcode::QrCode::new(icerik.as_bytes()).ok()?;
    let resim = kod
        .render::<image::Luma<u8>>()
        .min_dimensions(240, 240)
        .quiet_zone(true)
        .build();
    let (w, h) = (resim.width() as usize, resim.height() as usize);
    let mut pikseller = Vec::with_capacity(w * h);
    for p in resim.pixels() {
        let v = p.0[0];
        pikseller.push(egui::Color32::from_rgb(v, v, v));
    }
    Some(ctx.load_texture(
        ad.to_string(),
        egui::ColorImage {
            size: [w, h],
            pixels: pikseller,
        },
        egui::TextureOptions::NEAREST,
    ))
}

fn qr_icerik(kod: &str, host: &str, port: u16) -> String {
    if host.trim().is_empty() {
        format!("cwdesk://{kod}")
    } else {
        format!("cwdesk://{kod}@{host}:{port}")
    }
}

fn qr_coz(metin: &str) -> Option<(String, String, u16)> {
    let t = metin.trim().strip_prefix("cwdesk://")?;
    let (kod, geri) = match t.split_once('@') {
        Some((k, g)) => (k.to_string(), g.to_string()),
        None => (t.to_string(), String::new()),
    };
    if kod.is_empty() {
        return None;
    }
    if geri.is_empty() {
        return Some((kod, String::new(), 7777));
    }
    let (host, port) = match geri.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse().unwrap_or(7777)),
        None => (geri, 7777),
    };
    Some((kod, host, port))
}

// ---------------------------------------------------------------- ekranlar

#[derive(PartialEq)]
enum Ekran {
    Giris,
    Cihazlar,
}

#[derive(PartialEq, Clone, Copy)]
enum Sekme {
    Benim,
    Tumu,
}

pub struct Ana {
    ekran: Ekran,
    sekme: Sekme,
    hesap_acik: bool,
    kayit: Kayit,
    google: GoogleAyar,
    giris_bekliyor: bool,
    durum: String,
    durum_iyi: bool,
    kod: String,
    adres: String,
    qr_acik: bool,
    qr_doku: Option<egui::TextureHandle>,
    ekle_acik: bool,
    yeni_ad: String,
    yeni_adres: String,
    yeni_port: String,
    yeni_pin: String,
}

impl Ana {
    pub fn yeni() -> Self {
        let google = GoogleAyar::yukle();
        let ekran = if google.giris_var() {
            Ekran::Cihazlar
        } else {
            Ekran::Giris
        };
        Self {
            ekran,
            sekme: Sekme::Benim,
            hesap_acik: false,
            kayit: Kayit::yukle(),
            google,
            giris_bekliyor: false,
            durum: "hazir".into(),
            durum_iyi: true,
            kod: String::new(),
            adres: String::new(),
            qr_acik: false,
            qr_doku: None,
            ekle_acik: false,
            yeni_ad: String::new(),
            yeni_adres: String::new(),
            yeni_port: "7777".into(),
            yeni_pin: String::new(),
        }
    }

    fn baglan_ayri(&mut self, host: &str, port: u16, pin: &str) {
        if host.trim().is_empty() {
            self.durum = "adres bos".into();
            self.durum_iyi = false;
            return;
        }
        let exe = match std::env::current_exe() {
            Ok(e) => e,
            Err(e) => {
                self.durum = format!("hata: {e}");
                self.durum_iyi = false;
                return;
            }
        };
        let mut c = std::process::Command::new(exe);
        c.arg("client")
            .arg(host)
            .arg("--port")
            .arg(port.to_string())
            .arg("--auto");
        if !pin.trim().is_empty() {
            c.arg("--pin").arg(pin.trim());
        }
        match c.spawn() {
            Ok(_) => {
                self.durum = format!("pencere acildi: {host}:{port}");
                self.durum_iyi = true;
            }
            Err(e) => {
                self.durum = format!("hata: {e}");
                self.durum_iyi = false;
            }
        }
    }

    /// Google girişini başlatır (tarayıcı + yerel callback).
    fn google_giris(&mut self) {
        if self.google.client_id.trim().is_empty() {
            self.durum = "once Google client_id gir".into();
            self.durum_iyi = false;
            return;
        }
        let durum = google::durum_uret();
        let url = self.google.yetki_url(&durum);
        if !google::tarayici_ac(&url) {
            self.durum = "tarayici acilamadi".into();
            self.durum_iyi = false;
            return;
        }
        self.giris_bekliyor = true;
        self.durum = "tarayicida onay ver".into();
        self.durum_iyi = true;
    }
}

impl eframe::App for Ana {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        // callback geldi mi (yoklama, bloklamaz)
        if self.giris_bekliyor {
            if let Some(kod) = google::kod_bekle(0) {
                self.google.id_token = kod.clone();
                self.google.email = google::token_email(&kod).unwrap_or_default();
                self.google.kaydet();
                self.giris_bekliyor = false;
                self.ekran = Ekran::Cihazlar;
                self.durum = "giris yapildi".into();
                self.durum_iyi = true;
            }
        }

        // ---- ust bar ----
        egui::TopBottomPanel::top("ust")
            .exact_height(60.0)
            .frame(
                egui::Frame::none()
                    .fill(YUZEY)
                    .inner_margin(egui::Margin::symmetric(20.0, 12.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(
                        egui::RichText::new("CYBERWOLF")
                            .color(ALTIN)
                            .size(16.0)
                            .strong(),
                    );
                    ui.label(egui::RichText::new("DESK").color(METIN).size(16.0));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.google.giris_var() {
                            let ad = if self.google.email.is_empty() {
                                "hesap".to_string()
                            } else {
                                self.google.email.clone()
                            };
                            let etiket = format!("{ad}  ▾");
                            if ui
                                .add(duz_buton(&etiket, METIN, 150.0))
                                .clicked()
                            {
                                self.hesap_acik = !self.hesap_acik;
                            }
                            if self.hesap_acik {
                                egui::Frame::popup(ui.style())
                                    .fill(KART)
                                    .show(ui, |ui| {
                                        ui.set_min_width(190.0);
                                        if ui.button("Hesap bilgisi").clicked() {
                                            self.hesap_acik = false;
                                        }
                                        if ui.button("Cikis yap").clicked() {
                                            self.google.id_token.clear();
                                            self.google.email.clear();
                                            self.google.kaydet();
                                            self.hesap_acik = false;
                                            self.ekran = Ekran::Giris;
                                            self.durum = "cikis yapildi".into();
                                            self.durum_iyi = true;
                                        }
                                    });
                            }
                            ui.label(egui::RichText::new("●").color(YESIL).size(10.0));
                        } else {
                            ui.label(
                                egui::RichText::new(&self.kayit.kendi_kod)
                                    .color(ALTIN)
                                    .size(17.0)
                                    .strong(),
                            );
                            ui.label(
                                egui::RichText::new("bu cihazin kodu")
                                    .color(SOLUK)
                                    .size(11.0),
                            );
                        }
                    });
                });
            });

        // ---- alt bar ----
        egui::TopBottomPanel::bottom("alt")
            .exact_height(30.0)
            .frame(
                egui::Frame::none()
                    .fill(YUZEY)
                    .inner_margin(egui::Margin::symmetric(20.0, 4.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(
                        egui::RichText::new(&self.durum)
                            .color(if self.durum_iyi { YESIL } else { KIRMIZI })
                            .size(11.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("AEAD sifreli · v{}", cwdesk_core::SURUM))
                                .color(SOLUK)
                                .size(10.5),
                        );
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(ZEMIN)
                    .inner_margin(egui::Margin::symmetric(24.0, 22.0)),
            )
            .show(ctx, |ui| match self.ekran {
                Ekran::Giris => self.giris_ekrani(ui),
                Ekran::Cihazlar => self.cihaz_ekrani(ui, ctx),
            });
    }
}

impl Ana {
    // ---------------- 1. giris ekrani ----------------
    fn giris_ekrani(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.12).max(0.0));
            ui.label(
                egui::RichText::new("CYBERWOLF DESK")
                    .color(ALTIN)
                    .size(24.0)
                    .strong(),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("cihazlarina her yerden baglan")
                    .color(SOLUK)
                    .size(12.5),
            );
            ui.add_space(30.0);

            if ui.add(ana_buton("Google ile giris yap", 230.0)).clicked() {
                self.google_giris();
            }

            if self.giris_bekliyor {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("tarayicida onay bekleniyor...")
                        .color(ALTIN)
                        .size(11.0),
                );
            }

            ui.add_space(22.0);
            ui.label(
                egui::RichText::new("veya hesap olmadan devam et")
                    .color(SOLUK)
                    .size(10.5),
            );
            ui.add_space(6.0);
            if ui.add(duz_buton("Kod ile devam et", METIN, 190.0)).clicked() {
                self.ekran = Ekran::Cihazlar;
            }

            ui.add_space(26.0);
            ui.label(
                egui::RichText::new("bu cihazin kodu")
                    .color(SOLUK)
                    .size(10.5),
            );
            ui.label(
                egui::RichText::new(&self.kayit.kendi_kod)
                    .color(ALTIN)
                    .size(24.0)
                    .strong(),
            );

            if self.google.client_id.trim().is_empty() {
                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new("Google client_id (Google Cloud Console)")
                        .color(SOLUK)
                        .size(10.0),
                );
                let y = ui.add(
                    egui::TextEdit::singleline(&mut self.google.client_id)
                        .hint_text("xxxxx.apps.googleusercontent.com")
                        .desired_width(320.0),
                );
                if y.lost_focus() && !self.google.client_id.trim().is_empty() {
                    self.google.kaydet();
                }
            }
        });
    }

    // ---------------- 2. cihaz listesi ----------------
    fn cihaz_ekrani(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            let b = self.sekme == Sekme::Benim;
            if ui
                .add(duz_buton(
                    "My Device",
                    if b { ALTIN } else { SOLUK },
                    100.0,
                ))
                .clicked()
            {
                self.sekme = Sekme::Benim;
            }
            if ui
                .add(duz_buton(
                    "All Devices",
                    if b { SOLUK } else { ALTIN },
                    104.0,
                ))
                .clicked()
            {
                self.sekme = Sekme::Tumu;
            }
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(format!(
                    "{} cihaz",
                    if self.sekme == Sekme::Benim {
                        self.kayit.cihazlar.len() + 1
                    } else {
                        self.kayit.cihazlar.len()
                    }
                ))
                .color(SOLUK)
                .size(11.0),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let e = if self.ekle_acik { "Kapat" } else { "+ Cihaz" };
                if ui.add(duz_buton(e, ALTIN, 82.0)).clicked() {
                    self.ekle_acik = !self.ekle_acik;
                }
            });
        });
        ui.add_space(12.0);

        // bu cihaz (yalniz My Device)
        if self.sekme == Sekme::Benim {
        egui::Frame::none()
            .fill(KART)
            .rounding(egui::Rounding::same(10.0))
            .inner_margin(egui::Margin::symmetric(18.0, 13.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(format!("{} (bu cihaz)", self.kayit.kendi_ad))
                                .color(METIN)
                                .size(13.5)
                                .strong(),
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "kod {} · cevrimici",
                                self.kayit.kendi_kod
                            ))
                            .color(SOLUK)
                            .size(11.0),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new("●").color(YESIL).size(11.0));
                    });
                });
            });
        }
        ui.add_space(10.0);

        let mut sil: Option<usize> = None;
        let mut bagla: Option<(String, u16, String)> = None;

        if self.kayit.cihazlar.is_empty() {
            ui.label(
                egui::RichText::new("baska cihaz yok - asagidan kod ile baglan veya + Cihaz")
                    .color(SOLUK)
                    .size(11.0),
            );
        }

        egui::ScrollArea::vertical()
            .id_source("liste")
            .max_height(190.0)
            .show(ui, |ui| {
                for (i, c) in self.kayit.cihazlar.iter().enumerate() {
                    egui::Frame::none()
                        .fill(KART)
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::symmetric(18.0, 13.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(&c.ad)
                                            .color(METIN)
                                            .size(13.5)
                                            .strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{}:{}",
                                            c.host, c.port
                                        ))
                                        .color(SOLUK)
                                        .size(11.0),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.add(duz_buton("Kaldir", KIRMIZI, 66.0)).clicked() {
                                            sil = Some(i);
                                        }
                                        ui.add_space(8.0);
                                        if ui.add(ana_buton("Baglan", 84.0)).clicked() {
                                            bagla = Some((
                                                c.host.clone(),
                                                c.port,
                                                c.pin.clone(),
                                            ));
                                        }
                                    },
                                );
                            });
                        });
                    ui.add_space(8.0);
                }
            });

        if let Some((h, p, pin)) = bagla {
            self.baglan_ayri(&h, p, &pin);
        }
        if let Some(i) = sil {
            self.kayit.cihazlar.remove(i);
            self.kayit.kaydet();
        }

        if self.ekle_acik {
            ui.add_space(4.0);
            egui::Frame::none()
                .fill(KART)
                .rounding(egui::Rounding::same(10.0))
                .inner_margin(egui::Margin::same(14.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.yeni_ad)
                                .hint_text("ad")
                                .desired_width(110.0),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.yeni_adres)
                                .hint_text("adres")
                                .desired_width(160.0),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.yeni_port)
                                .hint_text("port")
                                .desired_width(66.0),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.yeni_pin)
                                .hint_text("PIN")
                                .desired_width(96.0),
                        );
                        if ui.add(duz_buton("Ekle", ALTIN, 64.0)).clicked() {
                            let port = self.yeni_port.trim().parse().unwrap_or(7777);
                            if !self.yeni_ad.trim().is_empty()
                                && !self.yeni_adres.trim().is_empty()
                            {
                                self.kayit.cihazlar.push(Cihaz {
                                    ad: self.yeni_ad.trim().to_string(),
                                    host: self.yeni_adres.trim().to_string(),
                                    port,
                                    pin: self.yeni_pin.trim().to_string(),
                                    cevrimici: false,
                                });
                                self.kayit.kaydet();
                                self.yeni_ad.clear();
                                self.yeni_adres.clear();
                                self.yeni_pin.clear();
                                self.durum = "cihaz eklendi".into();
                                self.durum_iyi = true;
                            } else {
                                self.durum = "ad ve adres gerekli".into();
                                self.durum_iyi = false;
                            }
                        }
                    });
                });
        }

        ui.add_space(16.0);
        ui.separator();
        ui.add_space(12.0);

        ui.label(
            egui::RichText::new("Kod ile baglan")
                .color(METIN)
                .size(14.0)
                .strong(),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.kod)
                    .hint_text("KOD")
                    .desired_width(100.0)
                    .char_limit(6),
            );
            ui.add(
                egui::TextEdit::singleline(&mut self.adres)
                    .hint_text("adres (ip veya relay)")
                    .desired_width(220.0),
            );
            if ui.add(ana_buton("Baglan", 84.0)).clicked() {
                let (h, k) = (self.adres.clone(), self.kod.clone());
                if h.trim().is_empty() {
                    self.durum = "adres bos".into();
                    self.durum_iyi = false;
                } else {
                    self.baglan_ayri(&h, 7777, &k);
                }
            }
            let q = if self.qr_acik { "QR gizle" } else { "QR" };
            if ui.add(duz_buton(q, SOLUK, 74.0)).clicked() {
                self.qr_acik = !self.qr_acik;
            }
        });

        if self.qr_acik {
            ui.add_space(10.0);
            if self.qr_doku.is_none() {
                let icerik = qr_icerik(&self.kayit.kendi_kod, "", 7777);
                self.qr_doku = qr_doku(ctx, &icerik, "qr_kendi");
            }
            ui.horizontal(|ui| {
                if let Some(d) = &self.qr_doku {
                    egui::Frame::none()
                        .fill(egui::Color32::WHITE)
                        .rounding(egui::Rounding::same(6.0))
                        .inner_margin(egui::Margin::same(6.0))
                        .show(ui, |ui| {
                            ui.add(
                                egui::Image::new(d).fit_to_exact_size(egui::vec2(140.0, 140.0)),
                            );
                        });
                }
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("Telefonla okutun")
                            .color(METIN)
                            .size(11.5),
                    );
                    ui.add_space(3.0);
                    ui.label(
                        egui::RichText::new(format!("cwdesk://{}", self.kayit.kendi_kod))
                            .color(SOLUK)
                            .size(10.5),
                    );
                });
            });
        }
    }
}

pub fn calistir() {
    let secenek = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([780.0, 660.0])
            .with_min_inner_size([700.0, 580.0])
            .with_title("CYBERWOLFDESK"),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "CYBERWOLFDESK",
        secenek,
        Box::new(|cc| {
            tema(&cc.egui_ctx);
            Ok(Box::new(Ana::yeni()))
        }),
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn kod_uzunluk_ve_karakter() {
        let k = kod_uret();
        assert_eq!(k.chars().count(), 6);
        assert!(!k.contains('O') && !k.contains('0') && !k.contains('I') && !k.contains('1'));
    }

    #[test]
    fn qr_icerik_ve_coz() {
        let metin = qr_icerik("A7K2M9", "1.2.3.4", 7777);
        assert_eq!(metin, "cwdesk://A7K2M9@1.2.3.4:7777");
        let (kod, host, port) = qr_coz(&metin).unwrap();
        assert_eq!(kod, "A7K2M9");
        assert_eq!(host, "1.2.3.4");
        assert_eq!(port, 7777);
    }

    #[test]
    fn qr_sadece_kod() {
        let (kod, host, port) = qr_coz("cwdesk://XYZ789").unwrap();
        assert_eq!(kod, "XYZ789");
        assert_eq!(host, "");
        assert_eq!(port, 7777);
    }

    #[test]
    fn qr_gecersiz() {
        assert!(qr_coz("https://ornek.com").is_none());
        assert!(qr_coz("cwdesk://").is_none());
    }

    #[test]
    fn kayit_json_tur() {
        let r = Kayit {
            cihazlar: vec![Cihaz {
                ad: "ofis".into(),
                host: "10.0.0.5".into(),
                port: 7777,
                pin: "123456".into(),
                cevrimici: true,
            }],
            kendi_kod: "ABC234".into(),
            kendi_ad: "laptop".into(),
        };
        let j = serde_json::to_string(&r).unwrap();
        let geri: Kayit = serde_json::from_str(&j).unwrap();
        assert_eq!(geri.cihazlar.len(), 1);
        assert_eq!(geri.cihazlar[0].host, "10.0.0.5");
        assert_eq!(geri.kendi_kod, "ABC234");
    }

    #[test]
    fn makine_adi_bos_degil() {
        assert!(!makine_adi().is_empty());
    }
}
