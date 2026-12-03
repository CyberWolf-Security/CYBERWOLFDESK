//! CYBERWOLFDESK — ana arayüz
//!
//! Ekranlar:
//!   1. Giris     : Google ile giris (veya hesapsiz devam)
//!   2. My Device : bu cihaz + kayitli cihazlar, kod ile baglan, QR
//!   3. Uzak      : ayri pencerede canli ekran (main.rs icindeki Uzak)

use crate::google::{self, GoogleAyar};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

// ---------------------------------------------------------------- tema

pub const ALTIN: egui::Color32 = egui::Color32::from_rgb(212, 175, 55);
pub const ZEMIN: egui::Color32 = egui::Color32::from_rgb(11, 12, 14);
pub const YUZEY: egui::Color32 = egui::Color32::from_rgb(18, 19, 23);
pub const KART: egui::Color32 = egui::Color32::from_rgb(23, 25, 30);
pub const METIN: egui::Color32 = egui::Color32::from_rgb(228, 230, 236);
pub const SOLUK: egui::Color32 = egui::Color32::from_rgb(156, 161, 174);
pub const YESIL: egui::Color32 = egui::Color32::from_rgb(92, 200, 132);
pub const KIRMIZI: egui::Color32 = egui::Color32::from_rgb(216, 92, 92);

/// Dikey gradyan zemin cizer (ust koyu lacivert -> alt siyah).
pub fn gradyan_zemin(p: &egui::Painter, r: egui::Rect) {
    let ust = egui::Color32::from_rgb(15, 17, 23);
    let alt = egui::Color32::from_rgb(7, 8, 10);
    let ad = 48;
    for i in 0..ad {
        let t = i as f32 / (ad - 1) as f32;
        let c = egui::Color32::from_rgb(
            (ust.r() as f32 * (1.0 - t) + alt.r() as f32 * t) as u8,
            (ust.g() as f32 * (1.0 - t) + alt.g() as f32 * t) as u8,
            (ust.b() as f32 * (1.0 - t) + alt.b() as f32 * t) as u8,
        );
        let y0 = r.top() + r.height() * i as f32 / ad as f32;
        let y1 = r.top() + r.height() * (i + 1) as f32 / ad as f32;
        p.rect_filled(
            egui::Rect::from_min_max(egui::pos2(r.left(), y0), egui::pos2(r.right(), y1 + 1.0)),
            0.0,
            c,
        );
    }
}

/// Radyal vinyet + ust-altin isik efekti.
pub fn vinyet(p: &egui::Painter, r: egui::Rect) {
    // ust-altin hale
    let merkez = egui::pos2(r.center().x, r.top() + r.height() * 0.10);
    let ad = 14;
    for i in (0..ad).rev() {
        let t = i as f32 / ad as f32;
        let yar = r.width() * 0.50 * t + 10.0;
        let a = (2.0 * (1.0 - t)) as u8;
        if a == 0 { continue; }
        p.circle_filled(merkez, yar, egui::Color32::from_rgba_unmultiplied(212, 175, 55, a));
    }
    // kenar vinyet
    for i in 0..8 {
        let t = i as f32 / 8.0;
        let ic = r.shrink(t * 80.0);
        let a = (5.0 * (1.0 - t)) as u8;
        if a == 0 { continue; }
        p.rect_stroke(ic, 0.0, egui::Stroke::new(16.0, egui::Color32::from_rgba_unmultiplied(0, 0, 0, a)));
    }
}

/// Kose aksanlari (4 kose L sekli).
pub fn kose_aksani(p: &egui::Painter, r: egui::Rect, uz: f32, renk: egui::Color32) {
    let s = egui::Stroke::new(1.4, renk);
    for (c, dx, dy) in [
        (r.left_top(), 1.0, 1.0),
        (r.right_top(), -1.0, 1.0),
        (r.left_bottom(), 1.0, -1.0),
        (r.right_bottom(), -1.0, -1.0),
    ] {
        p.line_segment([c, egui::pos2(c.x + uz * dx, c.y)], s);
        p.line_segment([c, egui::pos2(c.x, c.y + uz * dy)], s);
    }
}

/// Nabiz noktasi (cevrimici/cevrimdisi).
pub fn nabiz(p: &egui::Painter, merkez: egui::Pos2, canli: bool, t: f32) {
    let (renk, taban) = if canli { (YESIL, 3.2) } else { (KIRMIZI, 2.4) };
    if canli {
        let r = taban + 3.0 + (t * 6.0) % 4.0;
        p.circle_filled(merkez, r, egui::Color32::from_rgba_unmultiplied(renk.r(), renk.g(), renk.b(), 26));
    }
    p.circle_filled(merkez, taban, renk);
}

/// Yumusak golge (kartlarin altina).
pub fn golge(p: &egui::Painter, r: egui::Rect, yaricap: f32) {
    for i in 0..7 {
        let g = 0.055 - i as f32 * 0.007;
        if g <= 0.0 {
            break;
        }
        let d = i as f32 * 1.6;
        p.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(r.left() - d, r.top() - d + 3.0),
                egui::pos2(r.right() + d, r.bottom() + d + 3.0),
            ),
            yaricap + d,
            egui::Color32::from_rgba_unmultiplied(0, 0, 0, (g * 255.0) as u8),
        );
    }
}

/// Hover'da parlayan, seciliyken altin cerceveli menu ogesi.
pub fn menu_oge(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    ad: &str,
    ikon: &str,
    sec: bool,
) -> egui::Response {
    let yuk = 40.0;
    let (rect, r) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), yuk),
        egui::Sense::click(),
    );
    let h = ctx.animate_bool(r.id.with("h"), r.hovered() || sec);
    let p = ui.painter();
    let bg = if sec {
        egui::Color32::from_rgb(30, 32, 38)
    } else {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, (h * 10.0) as u8)
    };
    p.rect_filled(rect, 9.0, bg);
    if sec {
        p.rect_stroke(rect, 9.0, egui::Stroke::new(1.2, ALTIN));
        // sol altin serit
        p.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(rect.left() + 1.0, rect.top() + 9.0),
                egui::pos2(rect.left() + 3.5, rect.bottom() - 9.0),
            ),
            2.0,
            ALTIN,
        );
    }
    let yazi = if sec { ALTIN } else { METIN };
    p.text(
        egui::pos2(rect.left() + 16.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        ikon,
        egui::FontId::proportional(15.5),
        if sec { ALTIN } else { SOLUK },
    );
    p.text(
        egui::pos2(rect.left() + 40.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        ad,
        egui::FontId::proportional(15.0),
        yazi,
    );
    if sec {
        p.circle_filled(
            egui::pos2(rect.right() - 16.0, rect.center().y),
            3.0,
            ALTIN,
        );
    }
    r
}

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
    egui::Button::new(egui::RichText::new(metin.to_string()).color(renk).size(14.0))
        .fill(egui::Color32::from_rgb(26, 28, 33))
        .rounding(6.0)
        .min_size(egui::vec2(gen, 28.0))
}

/// Altin dolgulu birincil buton.
fn ana_buton(metin: &str, genislik: f32) -> impl egui::Widget + '_ {
    move |ui: &mut egui::Ui| -> egui::Response {
        let yuk = 40.0;
        let (r, mut resp) = ui.allocate_exact_size(
            egui::vec2(genislik, yuk),
            egui::Sense::click(),
        );
        let h = ui.ctx().animate_bool(resp.id.with("h"), resp.hovered());
        let p = ui.painter();
        // golge
        golge(p, r, 9.0);
        // gradyanli altin (ust parlak, alt koyu)
        let ust = egui::Color32::from_rgb(
            (212.0 + h * 22.0) as u8,
            (175.0 + h * 22.0) as u8,
            (55.0 + h * 26.0) as u8,
        );
        let alt = egui::Color32::from_rgb(
            (168.0 + h * 18.0) as u8,
            (136.0 + h * 18.0) as u8,
            (34.0 + h * 20.0) as u8,
        );
        let ad = 14;
        for i in 0..ad {
            let t = i as f32 / (ad - 1) as f32;
            let c = egui::Color32::from_rgb(
                (ust.r() as f32 * (1.0 - t) + alt.r() as f32 * t) as u8,
                (ust.g() as f32 * (1.0 - t) + alt.g() as f32 * t) as u8,
                (ust.b() as f32 * (1.0 - t) + alt.b() as f32 * t) as u8,
            );
            let y0 = r.top() + r.height() * i as f32 / ad as f32;
            let y1 = r.top() + r.height() * (i + 1) as f32 / ad as f32;
            p.rect_filled(
                egui::Rect::from_min_max(egui::pos2(r.left(), y0), egui::pos2(r.right(), y1 + 1.0)),
                0.0, c,
            );
        }
        // ust parlak cizgi
        p.line_segment(
            [egui::pos2(r.left() + 10.0, r.top() + 0.8), egui::pos2(r.right() - 10.0, r.top() + 0.8)],
            egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 90)),
        );
        p.text(r.center(), egui::Align2::CENTER_CENTER, metin,
            egui::FontId::proportional(14.0), egui::Color32::from_rgb(18, 16, 10));
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp
    }
}

// ---------------------------------------------------------------- veri

/// FAZ 3: TR/EN ceviri tablosu. Anahtar -> (TR, EN)
pub fn tr_en(anahtar: &str, dil: &str) -> &'static str {
    let en = dil == "en";
    match anahtar {
        "my_device" => if en { "My Device" } else { "Cihazim" },
        "all_devices" => if en { "All Devices" } else { "Tum Cihazlar" },
        "files" => if en { "Files" } else { "Dosyalar" },
        "settings" => if en { "Settings" } else { "Ayarlar" },
        "devices" => if en { "Devices" } else { "Cihazlar" },
        "add_device" => if en { "+ Device" } else { "+ Cihaz" },
        "close" => if en { "Close" } else { "Kapat" },
        "remove" => if en { "remove" } else { "kaldir" },
        "connect_hint" => if en { "click to connect" } else { "tikla ve baglan" },
        "this_device" => if en { "this device" } else { "bu cihaz" },
        "online" => if en { "online" } else { "cevrimici" },
        "session_active" => if en { "● session active" } else { "● oturum aktif" },
        "frames" => if en { "frames" } else { "kare" },
        "language" => if en { "Language" } else { "Dil" },
        "no_devices" => if en { "no other device - connect with code below or + Device" }
                        else { "baska cihaz yok - asagidan kod ile baglan veya + Cihaz" },
        "code" => if en { "code" } else { "kod" },
        "terminal" => if en { "Terminal" } else { "Terminal" },
        "term_hint" => if en { "type command and Enter" } else { "komut yaz ve Enter" },
        "term_send" => if en { "Run" } else { "Calistir" },
        "term_clear" => if en { "Clear" } else { "Temizle" },
        "term_need_conn" => if en { "connect to a device first" } else { "once bir cihaza baglan" },
        "term_output" => if en { "Output" } else { "Cikti" },
        _ => "",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cihaz {
    pub ad: String,
    pub host: String,
    pub port: u16,
    #[serde(default)]
    pub pin: String,
    #[serde(default)]
    pub cevrimici: bool,
    /// Grup adi (StarDesk'teki "PC 1 / Phone/Tablet 1" gibi). Bos ise "Cihazlar".
    #[serde(default)]
    pub grup: String,
    /// Favori: listede en uste cikar, yildizla isaretlenir.
    #[serde(default)]
    pub favori: bool,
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

/// Tam ekran ust seridi: solda marka, sagda kucult/kapat. Her zaman gorunur.
fn tam_ekran_seridi_tik(ctx: &egui::Context, tam: bool) -> Option<bool> {
    if !tam {
        return None;
    }
    // fare ust kenara yaklasinca ac (gizli tab)
    let imlec = ctx.input(|i| i.pointer.hover_pos());
    let ekran = ctx.screen_rect();
    let zorla = std::env::var("CW_UST").is_ok();
    let ustte = zorla || imlec.map(|p| p.y - ekran.top() < 14.0).unwrap_or(false);
    let acik = ctx.animate_bool(egui::Id::new("ust-serit-acik"), ustte);
    if acik < 0.02 {
        return None;
    }
    let mut sonuc = None;
    let h = 34.0 * acik;
    egui::TopBottomPanel::top("tam-serit")
        .exact_height(h)
        .frame(
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_unmultiplied(13, 14, 18, (250.0 * acik) as u8))
                .inner_margin(egui::Margin::symmetric(14.0, 5.0)),
        )
        .show(ctx, |ui| {
            ui.set_clip_rect(egui::Rect::from_min_size(
                ui.min_rect().min,
                egui::vec2(ui.min_rect().width(), h),
            ));
            ui.horizontal_centered(|ui| {
                ui.label(
                    egui::RichText::new("CYBERWOLFDESK")
                        .color(egui::Color32::from_rgba_unmultiplied(212, 175, 55, (255.0 * acik) as u8))
                        .size(13.0)
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("KAPAT").color(egui::Color32::WHITE).size(12.0),
                            )
                            .fill(egui::Color32::from_rgb(160, 52, 52))
                            .rounding(egui::Rounding::same(6.0))
                            .min_size(egui::vec2(78.0, 22.0)),
                        )
                        .clicked()
                    {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    ui.add_space(6.0);
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("KUCULT").color(METIN).size(12.0),
                            )
                            .fill(egui::Color32::from_rgb(26, 28, 34))
                            .rounding(egui::Rounding::same(6.0))
                            .min_size(egui::vec2(84.0, 22.0)),
                        )
                        .clicked()
                    {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                        sonuc = Some(true);
                    }
                });
            });
        });
    sonuc
}

fn eg_t_id() -> egui::Id {
    egui::Id::new("uzak-ekran")
}

fn eg_t_id2(i: u8) -> egui::Id {
    egui::Id::new(("uzak-arac", i))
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
    Dosyalar,
    Pano,
    Terminal,
    Ayarlar,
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
    // --- dosya transferi ---
    dosyalar: Vec<DosyaGirdi>,
    // --- pano paylasimi ---
    pano_metni: String,
    pano_gelen: String,
    logo: Option<egui::TextureHandle>,
    bagli: bool,
    kontrol_acik: bool,
    kalite: String,
    tray: crate::tray::TrayDurum,
    tam_ekran_bekle: bool,
    kanal: Arc<Mutex<Option<cwdesk_core::Istemci>>>,
    son_kare: Arc<Mutex<Option<Vec<u8>>>>,
    /// host'tan gelen terminal ciktisi (thread -> UI)
    term_gelen: Arc<Mutex<String>>,
    kare_doku: Option<egui::TextureHandle>,
    host_basladi: bool,
    fare_konum: egui::Pos2,
    klavye_acik: bool,
    klavye_metin: String,
    /// FAZ 3: arayuz dili ("tr" | "en")
    pub dil: String,
    /// FAZ 4: mobil terminal — girilen komut ve birikmis cikti
    pub term_giris: String,
    pub term_cikti: String,
    oturum_bas: Option<std::time::Instant>,
    kare_sayaci: u32,
    fps_olcum: f32,
    test_bekle: f64,
    fps_bas: Option<std::time::Instant>,
    tam_mod: bool,
}

/// Aktarim kuyrugundaki tek dosya.
#[derive(Clone)]
pub struct DosyaGirdi {
    pub ad: String,
    pub boyut: u64,
    pub yon: bool,   // true = gonderiyor, false = aliyor
    pub yuzde: f32,
    pub bitti: bool,
}

fn boyut_yazi(b: u64) -> String {
    const KB: f64 = 1024.0;
    let f = b as f64;
    if f < KB {
        format!("{b} B")
    } else if f < KB * KB {
        format!("{:.1} KB", f / KB)
    } else if f < KB * KB * KB {
        format!("{:.1} MB", f / (KB * KB))
    } else {
        format!("{:.2} GB", f / (KB * KB * KB))
    }
}

/// Gomulu kurt logosu (96x96 RGBA, assets/kurt96.rgba).
static LOGO_RGBA: &[u8] = include_bytes!("../assets/kurt96.rgba");

fn logo_yukle(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    if LOGO_RGBA.len() != 96 * 96 * 4 {
        return None;
    }
    let renk: Vec<egui::Color32> = LOGO_RGBA
        .chunks_exact(4)
        .map(|c| egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]))
        .collect();
    let gorsel = egui::ColorImage {
        size: [96, 96],
        pixels: renk,
    };
    Some(ctx.load_texture("kurt", gorsel, egui::TextureOptions::LINEAR))
}

impl Ana {
    pub fn yeni() -> Self {
        let google = GoogleAyar::yukle();
        let mut ekran = if google.giris_var() {
            Ekran::Cihazlar
        } else {
            Ekran::Giris
        };
        // test/otomasyon: CW_EKRAN=dosya|pano|ayarlar|cikis
        if let Ok(e) = std::env::var("CW_EKRAN") {
            ekran = match e.as_str() {
                "dosya" => Ekran::Dosyalar,
                "pano" => Ekran::Pano,
                "ayarlar" => Ekran::Ayarlar,
                "cihaz" => Ekran::Cihazlar,
                _ => Ekran::Giris,
            };
        }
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
            dosyalar: Vec::new(),
            pano_metni: String::new(),
            pano_gelen: String::new(),
            logo: None,
            bagli: false,
            kontrol_acik: false,
            kalite: "orta".into(),
            tam_ekran_bekle: false,
            kanal: Arc::new(Mutex::new(None)),
            son_kare: Arc::new(Mutex::new(None)),
            term_gelen: Arc::new(Mutex::new(String::new())),
            kare_doku: None,
            host_basladi: false,
            fare_konum: egui::pos2(0.5, 0.5),
            klavye_acik: false,
            klavye_metin: String::new(),
            dil: std::env::var("CW_DIL").unwrap_or_else(|_| "tr".into()),
            term_giris: String::new(),
            term_cikti: String::new(),
            oturum_bas: None,
            kare_sayaci: 0,
            fps_olcum: 0.0,
            test_bekle: 0.0,
            fps_bas: None,
            tam_mod: std::env::var("CW_EKRAN").map(|e| e == "pano" || e == "oturum").unwrap_or(false) || std::env::var("CW_TAM").is_ok(),
            tray: {
                let t = crate::tray::TrayDurum::yeni();
                crate::tray::baslat(t.clone());
                t
            },
        }
    }

    /// Kendi cihaz kodunu host olarak yayina acar (program acilinca bir kez).
    fn host_baslat(&mut self) {
        if self.host_basladi {
            return;
        }
        self.host_basladi = true;
        let oda = self.kayit.kendi_kod.clone();
        let relay = std::env::var("CW_RELAY").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port: u16 = 7777;
        let son_kare = Arc::clone(&self.son_kare);
        let term_gelen = Arc::clone(&self.term_gelen);
        std::thread::spawn(move || {
            // host olarak relay'e baglan (karsi taraf viewer olarak gelene kadar bekler)
            let mut pano = cwdesk_core::Pano::yeni();
            let mut h = match cwdesk_core::Host::yeni() {
                Ok(h) => h,
                Err(_) => return,
            };
            loop {
                match cwdesk_core::Istemci::baglan(&relay, port, &oda, "host") {
                    Ok(mut c) => {
                        // bloklamasiz: ayni thread'de hem oku hem yaz
                        let _ = c.bloklama(true);
                        let mut son = std::time::Instant::now();
                        loop {
                            // 1) karsidan gelen komutlari uygula
                            match c.al_tipli() {
                                Ok((tip, govde)) => {
                                    if tip == cwdesk_core::istemci::TIP_PANO {
                                        if let Ok(m) = String::from_utf8(govde) {
                                            let _ = pano.yaz(&m);
                                        }
                                        continue;
                                    }
                                    if tip == cwdesk_core::istemci::TIP_KOMUT {
                                        if let Some(k) = cwdesk_core::Komut::json_coz(&govde) {
                                            if let cwdesk_core::Komut::TerminalCikti { s: cikti } = &k {
                                                if let Ok(mut g) = term_gelen.lock() {
                                                    g.push_str(cikti);
                                                    if g.len() > 65536 {
                                                        let kes = g.len() - 65536;
                                                        g.drain(..kes);
                                                    }
                                                }
                                            } else {
                                                h.uygula(&k);
                                            }
                                        }
                                    }
                                    continue;
                                }
                                Err(ref e)
                                    if e.kind() == std::io::ErrorKind::WouldBlock =>
                                {}
                                Err(_) => break,
                            }
                            // 1b) pano degistiyse karsi tarafa yolla
                            if let Some(m) = pano.oku_degisen() {
                                let _ = c.veri(cwdesk_core::istemci::TIP_PANO, m.as_bytes());
                            }
                            // 2) 60 msde bir ekran karesi gonder
                            if son.elapsed().as_millis() >= 60 {
                                son = std::time::Instant::now();
                                if let Ok(j) = h.ekran_jpeg() {
                                    match c.veri(cwdesk_core::istemci::TIP_KARE, &j) {
                                        Ok(()) => {}
                                        // non-blocking soket: tampon dolu, sonraki turda tekrar
                                        Err(ref e)
                                            if e.kind() == std::io::ErrorKind::WouldBlock =>
                                        {}
                                        Err(_) => break,
                                    }
                                    if let Ok(mut g) = son_kare.lock() {
                                        *g = Some(j);
                                    }
                                }
                            }
                            std::thread::sleep(std::time::Duration::from_millis(8));
                        }
                    }
                    Err(_) => std::thread::sleep(std::time::Duration::from_secs(3)),
                }
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
        });
    }

    fn baglan_ayri(&mut self, host: &str, port: u16, pin: &str) {
        let relay = std::env::var("CW_RELAY").unwrap_or_else(|_| host.to_string());
        let oda = pin.trim().to_uppercase();
        self.durum = format!("baglaniyor: {oda}");
        self.durum_iyi = true;
        let kanal = Arc::clone(&self.kanal);
        let son_kare = Arc::clone(&self.son_kare);
        let oda2 = oda.clone();
        std::thread::spawn(move || {
            let c = match cwdesk_core::Istemci::baglan(&relay, port, &oda2, "viewer") {
                Ok(c) => c,
                Err(_) => {
                    if let Ok(mut g) = kanal.lock() {
                        *g = None;
                    }
                    return;
                }
            };
            {
                let mut c = c;
                let _ = c.komut(&cwdesk_core::Komut::Ping { ts: 1 });
                let _ = c.bloklama(true);
                if let Ok(mut g) = kanal.lock() {
                    *g = Some(c);
                }
            }
            // gelen kareleri topla (viewer)
            loop {
                let sonuc = {
                    let mut g = match kanal.lock() {
                        Ok(g) => g,
                        Err(_) => break,
                    };
                    match g.as_mut() {
                        Some(c) => Some(c.al_tipli()),
                        None => None,
                    }
                };
                match sonuc {
                    Some(Ok((tip, govde))) => {
                        if tip == cwdesk_core::istemci::TIP_PANO {
                            if let Ok(m) = String::from_utf8(govde) {
                                let mut p = cwdesk_core::Pano::yeni();
                                let _ = p.yaz(&m);
                            }
                            continue;
                        }
                        if tip == cwdesk_core::istemci::TIP_DOSYA {
                            if let Some((ad, veri)) = cwdesk_core::Istemci::dosya_coz(&govde) {
                                let guvenli: String = ad
                                    .chars()
                                    .map(|c| if c.is_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
                                    .collect();
                                let hedef = dirs::download_dir()
                                    .unwrap_or_else(|| std::path::PathBuf::from("."))
                                    .join(if guvenli.is_empty() { "dosya".to_string() } else { guvenli });
                                let _ = std::fs::write(&hedef, &veri);
                            }
                            continue;
                        }
                        if tip == cwdesk_core::istemci::TIP_KARE {
                            if let Ok(mut k) = son_kare.lock() {
                                *k = Some(govde);
                            }
                        }
                    }
                    Some(Err(ref e)) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                    Some(Err(_)) => break,
                    None => break,
                }
            }
        });
        self.kontrol_acik = true;
        self.bagli = true;
        self.ekran = Ekran::Pano;
        self.oturum_bas = Some(std::time::Instant::now());
        self.kare_sayaci = 0;
        self.tam_ekran_bekle = true;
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
        // host'tan gelen terminal ciktisini arayuze tasi
        if let Ok(mut g) = self.term_gelen.lock() {
            if !g.is_empty() {
                self.term_cikti.push_str(&g);
                g.clear();
            }
        }
        // tam ekran ust seridi (kucult / kapat)
        let tam_mi = self.tam_mod;
        if tam_ekran_seridi_tik(ctx, tam_mi) == Some(true) {
            self.tam_mod = false;
        }
        // Esc -> tam ekrandan cik
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }

        // fps olcumu (saniyede kare)
        {
            self.kare_sayaci = self.kare_sayaci.saturating_add(1);
            if self.fps_bas.is_none() {
                self.fps_bas = Some(std::time::Instant::now());
            }
            let gecen = self
                .fps_bas
                .map(|b| b.elapsed().as_secs_f32())
                .unwrap_or(0.0);
            if gecen >= 1.0 {
                self.fps_olcum = self.kare_sayaci as f32 / gecen;
                self.kare_sayaci = 0;
                self.fps_bas = Some(std::time::Instant::now());
            }
        }
        // CW_ODA=<kod> : acilista otomatik baglan (test/gelistirme)
        if !self.bagli {
            if let Ok(k) = std::env::var("CW_ODA") {
                if k.trim().len() >= 4 {
                    self.baglan_ayri(&k, 7777, &k);
                }
            }
        }
        // CW_TEST=masaustu : baglandiktan sonra masaustu kisayolunu gonder (test)
        if self.bagli && std::env::var("CW_TEST").is_ok() {
            let an = ctx.input(|i| i.time);
            if self.test_bekle == 0.0 {
                self.test_bekle = an + 3.0;
            } else if an > self.test_bekle && an < self.test_bekle + 1.0 {
                self.test_bekle = an + 999.0;
                self.tus_gonder("meta+d");
                self.durum = "test: meta+d gonderildi".into();
                self.durum_iyi = true;
            }
        }
        if !self.host_basladi && std::env::var("CW_ODA").is_err() {
            self.host_baslat();
        }
        if self.tam_ekran_bekle {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
            self.tam_ekran_bekle = false;
        }
        // tepsi komutlari
        if self.tray.goster_istedi() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        if self.tray.cikis_istedi() {
            std::process::exit(0);
        }
        // X'e basinca kapanma: tepsiye kucul
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
        if self.logo.is_none() {
            self.logo = logo_yukle(ctx);
        }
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
        if !self.tam_mod {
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
                            ui.label(egui::RichText::new("●").color(YESIL).size(11.5));
                        } else {
                            ui.label(
                                egui::RichText::new(&self.kayit.kendi_kod)
                                    .color(ALTIN)
                                    .size(16.0)
                                    .strong(),
                            );
                            ui.label(
                                egui::RichText::new("bu cihazin kodu")
                                    .color(SOLUK)
                                    .size(12.5),
                            );
                        }
                    });
                });
            });
        }

        // ---- alt bar ---- (tam ekranda gizlenir)
        if !self.tam_mod {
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
                            .size(12.5),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("AEAD sifreli · v{}", cwdesk_core::SURUM))
                                .color(SOLUK)
                                .size(12.0),
                        );
                    });
                });
            });
        }

        // ---------------- menu cubugu ---------------- (tam ekranda gizlenir)
        let tam_ekran = self.tam_mod;
        if !self.bagli && !tam_ekran {
        egui::TopBottomPanel::top("cyberwolf-menu")
            .frame(egui::Frame::none().fill(YUZEY).inner_margin(egui::Margin::symmetric(10.0, 5.0)))
            .show(ctx, |ui| self.menu_ekle(ui));
        }

        // ---------------- sol dikey menu ----------------
        if self.ekran != Ekran::Giris && !self.bagli {
            egui::SidePanel::left("cyberwolf-yan")
                .exact_width(198.0)
                .resizable(false)
                .frame(
                    egui::Frame::none()
                        .fill(YUZEY)
                        .inner_margin(egui::Margin::symmetric(14.0, 18.0)),
                )
                .show(ctx, |ui| self.yen_menu(ui));
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(ZEMIN)
                    .inner_margin(egui::Margin::symmetric(24.0, 22.0)),
            )
            .show(ctx, |ui| {
                gradyan_zemin(ui.painter(), ui.max_rect());
                vinyet(ui.painter(), ui.max_rect());
                match self.ekran {
                Ekran::Giris => self.giris_ekrani(ui),
                Ekran::Cihazlar => self.cihaz_ekrani(ui, ctx),
                Ekran::Dosyalar => self.dosya_ekrani(ui),
                Ekran::Pano => self.pano_ekrani(ui),
                Ekran::Terminal => self.terminal_ekrani(ui),
                Ekran::Ayarlar => self.ayar_ekrani(ui),
                }
            });
    }
}

impl Ana {
    // ---------------- 1. giris ekrani ----------------
    fn giris_ekrani(&mut self, ui: &mut egui::Ui) {
        let tam = ui.available_rect_before_wrap();
        let sol_w = (tam.width() * 0.42).clamp(260.0, 420.0);

        // ------- SOL: marka paneli (sadece arka plan + amblem) -------
        let sol = egui::Rect::from_min_size(tam.min, egui::vec2(sol_w, tam.height()));
        let p = ui.painter();
        p.rect_filled(sol, 0.0, egui::Color32::from_rgb(13, 14, 18));
        p.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(sol.right() - 1.0, sol.top()),
                egui::pos2(sol.right(), sol.bottom()),
            ),
            0.0,
            egui::Color32::from_rgba_unmultiplied(212, 175, 55, 90),
        );
        let am = egui::Rect::from_center_size(
            egui::pos2(sol.center().x, sol.top() + 130.0),
            egui::vec2(88.0, 88.0),
        );
        p.rect_filled(am, 22.0, egui::Color32::from_rgba_unmultiplied(212, 175, 55, 20));
        p.rect_stroke(am, 22.0, egui::Stroke::new(1.5, ALTIN));
        if let Some(t) = &self.logo {
            let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            p.image(t.id(), am.shrink(13.0), uv, egui::Color32::WHITE);
        }
        p.text(egui::pos2(sol.center().x, am.bottom() + 28.0),
            egui::Align2::CENTER_CENTER, "CYBERWOLF",
            egui::FontId::proportional(16.0), METIN);
        p.text(egui::pos2(sol.center().x, am.bottom() + 52.0),
            egui::Align2::CENTER_CENTER, "D  E  S  K",
            egui::FontId::proportional(12.5), ALTIN);
        p.text(egui::pos2(sol.center().x, am.bottom() + 78.0),
            egui::Align2::CENTER_CENTER, "cihazlarina her yerden baglan",
            egui::FontId::proportional(12.0), SOLUK);
        p.text(egui::pos2(sol.center().x, sol.bottom() - 24.0),
            egui::Align2::CENTER_CENTER, "CYBERWOLF SECURITY",
            egui::FontId::proportional(11.0), SOLUK);

        // ------- SAG: giris karti (otomatik yukseklik, tasma yok) -------
        let sag = egui::Rect::from_min_max(
            egui::pos2(sol.right() + 1.0, tam.top()),
            egui::pos2(tam.right(), tam.bottom()),
        );
        let mut alan = ui.child_ui(
            egui::Rect::from_center_size(
                sag.center(),
                egui::vec2((sag.width() - 64.0).clamp(300.0, 372.0), sag.height() - 40.0),
            ),
            egui::Layout::top_down(egui::Align::Min),
            None,
        );
        let ui = &mut alan;

        egui::Frame::none()
            .fill(KART)
            .rounding(egui::Rounding::same(14.0))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 22)))
            .inner_margin(egui::Margin::same(26.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new("OTURUM AC").color(SOLUK).size(11.5));
                ui.add_space(3.0);
                ui.label(egui::RichText::new("Hos geldin").color(METIN).size(16.0).strong());
                ui.add_space(2.0);
                ui.label(egui::RichText::new("devam etmek icin bir yontem sec")
                    .color(SOLUK).size(11.5));
                ui.add_space(18.0);

                if ui.add(ana_buton("Google ile giris yap", ui.available_width())).clicked() {
                    self.google_giris();
                }
                if self.giris_bekliyor {
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new("tarayicida onay bekleniyor...")
                        .color(ALTIN).size(11.5));
                }

                ui.add_space(14.0);
                ui.separator();
                ui.add_space(14.0);

                if ui.add(duz_buton("Kod ile devam et", METIN, ui.available_width())).clicked() {
                    self.ekran = Ekran::Cihazlar;
                }

                ui.add_space(20.0);
                ui.label(egui::RichText::new("BU CIHAZIN KODU").color(SOLUK).size(11.0));
                ui.add_space(5.0);
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(14, 15, 19))
                    .rounding(egui::Rounding::same(9.0))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(212, 175, 55, 80)))
                    .inner_margin(egui::Margin::symmetric(10.0, 10.0))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new(&self.kayit.kendi_kod)
                                .color(ALTIN).size(16.0).monospace());
                        });
                    });

                if self.google.client_id.trim().is_empty() {
                    ui.add_space(12.0);
                    ui.label(egui::RichText::new("Google client_id").color(SOLUK).size(11.0));
                    ui.add(egui::TextEdit::singleline(&mut self.google.client_id)
                        .hint_text("xxxxx.apps.googleusercontent.com")
                        .desired_width(ui.available_width()));
                }
            });
    }

    // ---------------- 2. cihaz listesi ----------------
    /// Google hesap karti (cihaz ekraninin altinda).
    fn hesap_karti(&mut self, ui: &mut egui::Ui) {
        // Kod ile baglan kartiyla birebir ayni yapi
        let bagli = self.google.giris_var();
        egui::Frame::none()
            .fill(egui::Color32::from_rgb(20, 22, 27))
            .rounding(egui::Rounding::same(12.0))
            .inner_margin(egui::Margin::symmetric(16.0, 14.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new("Google hesabi").color(METIN).size(15.0).strong());
                ui.label(
                    egui::RichText::new(if bagli {
                        "cihazlarin bu hesaba bagli"
                    } else {
                        "cihazlarini gormek icin giris yap"
                    })
                    .color(SOLUK)
                    .size(11.0),
                );
                ui.add_space(9.0);
                ui.horizontal(|ui| {
                    let c = ui.cursor();
                    nabiz(
                        ui.painter(),
                        egui::pos2(c.left() + 5.0, c.center().y),
                        bagli,
                        ui.input(|i| i.time) as f32,
                    );
                    ui.add_space(16.0);
                    ui.label(
                        egui::RichText::new(if bagli {
                            if self.google.email.is_empty() {
                                "bagli"
                            } else {
                                self.google.email.as_str()
                            }
                        } else {
                            "bagli degil"
                        })
                        .color(if bagli { YESIL } else { SOLUK })
                        .size(13.0)
                        .monospace(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if bagli {
                            if ui.add(duz_buton("cikis", SOLUK, 84.0)).clicked() {
                                self.google.cikis();
                                self.durum = "hesaptan cikildi".into();
                                self.durum_iyi = true;
                            }
                        } else if ui.add(ana_buton("Giris yap", 110.0)).clicked() {
                            self.google_giris();
                        }
                        if self.giris_bekliyor {
                            ui.label(
                                egui::RichText::new("onay bekleniyor")
                                    .color(ALTIN)
                                    .size(11.0),
                            );
                        }
                    });
                });
            });
    }

    fn cihaz_ekrani(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        // FAZ 2: canli oturum sayaci (StarDesk'teki 00:00:48 gibi)
        if let Some(bas) = self.oturum_bas {
            let sn = bas.elapsed().as_secs();
            let sure = format!("{:02}:{:02}:{:02}", sn / 3600, (sn % 3600) / 60, sn % 60);
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_unmultiplied(212, 175, 55, 22))
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::symmetric(14.0, 8.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(tr_en("session_active", &self.dil))
                                .color(YESIL)
                                .size(12.5)
                                .strong(),
                        );
                        ui.add_space(10.0);
                        ui.label(
                            egui::RichText::new(&sure)
                                .color(ALTIN)
                                .size(15.0)
                                .strong()
                                .monospace(),
                        );
                        ui.add_space(10.0);
                        ui.label(
                            egui::RichText::new(format!("{} {}", self.kare_sayaci, tr_en("frames", &self.dil)))
                                .color(SOLUK)
                                .size(11.5),
                        );
                    });
                });
            ui.add_space(10.0);
            // sayaci canli tut
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }

        ui.horizontal(|ui| {
            let b = self.sekme == Sekme::Benim;
            if ui
                .add(duz_buton(
                    tr_en("my_device", &self.dil),
                    if b { ALTIN } else { SOLUK },
                    100.0,
                ))
                .clicked()
            {
                self.sekme = Sekme::Benim;
            }
            if ui
                .add(duz_buton(
                    tr_en("all_devices", &self.dil),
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
                .size(12.5),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let e = if self.ekle_acik { tr_en("close", &self.dil) } else { tr_en("add_device", &self.dil) };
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
                            egui::RichText::new(format!("{} ({})", self.kayit.kendi_ad, tr_en("this_device", &self.dil)))
                                .color(METIN)
                                .size(15.0)
                                .strong(),
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "{} {} · {}",
                                tr_en("code", &self.dil),
                                self.kayit.kendi_kod,
                                tr_en("online", &self.dil)
                            ))
                            .color(SOLUK)
                            .size(12.5),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new("●").color(YESIL).size(12.5));
                    });
                });
            });
        }
        ui.add_space(10.0);

        let mut sil: Option<usize> = None;
        let mut bagla: Option<(String, u16, String)> = None;
        let mut favori_degis: Option<usize> = None;

        if self.kayit.cihazlar.is_empty() {
            ui.label(
                egui::RichText::new("baska cihaz yok - asagidan kod ile baglan veya + Cihaz")
                    .color(SOLUK)
                    .size(12.5),
            );
        }

        egui::ScrollArea::vertical()
            .id_source("liste")
            .max_height(190.0)
            .show(ui, |ui| {
                // FAZ 2: once favoriler, sonra gruplara gore sirala
                let mut sirali: Vec<usize> = (0..self.kayit.cihazlar.len()).collect();
                sirali.sort_by(|&a, &b| {
                    let (ca, cb) = (&self.kayit.cihazlar[a], &self.kayit.cihazlar[b]);
                    cb.favori.cmp(&ca.favori)
                        .then_with(|| ca.grup.cmp(&cb.grup))
                        .then_with(|| ca.ad.cmp(&cb.ad))
                });
                let mut son_grup: Option<String> = None;
                for &i in &sirali {
                    let c = &self.kayit.cihazlar[i];
                    // grup basligi
                    let g = if c.grup.trim().is_empty() { "Cihazlar".to_string() } else { c.grup.clone() };
                    if son_grup.as_deref() != Some(g.as_str()) {
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(format!("▾ {g}"))
                                .color(ALTIN)
                                .size(11.5)
                                .strong(),
                        );
                        ui.add_space(4.0);
                        son_grup = Some(g);
                    }
                    let c = c.clone();
                    // cihazin kendisi tiklanabilir: tiklayinca baglanir
                    let (kr, kr_t) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 58.0),
                        egui::Sense::click(),
                    );
                    let h = ui.ctx().animate_bool(kr_t.id.with("h"), kr_t.hovered());
                    let pp = ui.painter();
                    pp.rect_filled(
                        kr,
                        10.0,
                        egui::Color32::from_rgb(
                            (23.0 + h * 8.0) as u8,
                            (25.0 + h * 8.0) as u8,
                            (30.0 + h * 9.0) as u8,
                        ),
                    );
                    if h > 0.01 {
                        pp.rect_stroke(
                            kr,
                            10.0,
                            egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(212, 175, 55, (h * 170.0) as u8)),
                        );
                    }
                    nabiz(
                        pp,
                        egui::pos2(kr.left() + 20.0, kr.center().y),
                        c.cevrimici,
                        ui.input(|i| i.time) as f32,
                    );
                    pp.text(
                        egui::pos2(kr.left() + 40.0, kr.center().y - 9.0),
                        egui::Align2::LEFT_CENTER,
                        &c.ad,
                        egui::FontId::proportional(14.5),
                        METIN,
                    );
                    pp.text(
                        egui::pos2(kr.left() + 40.0, kr.center().y + 10.0),
                        egui::Align2::LEFT_CENTER,
                        format!("{} · {}", c.host, tr_en("connect_hint", &self.dil)),
                        egui::FontId::proportional(11.5),
                        if kr_t.hovered() { ALTIN } else { SOLUK },
                    );
                    // FAVORI yildizi (kaldir'in solunda)
                    let yildiz = egui::Rect::from_center_size(
                        egui::pos2(kr.right() - 78.0, kr.center().y),
                        egui::vec2(24.0, 26.0),
                    );
                    let y_t = ui.interact(yildiz, kr_t.id.with("yildiz"), egui::Sense::click());
                    pp.text(
                        yildiz.center(),
                        egui::Align2::CENTER_CENTER,
                        if c.favori { "★" } else { "☆" },
                        egui::FontId::proportional(if c.favori { 16.0 } else { 14.0 }),
                        if c.favori { ALTIN } else if y_t.hovered() { METIN } else { SOLUK },
                    );
                    if y_t.clicked() {
                        favori_degis = Some(i);
                    }
                    if y_t.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    // sagda kaldir (kucuk)
                    let kaldir = egui::Rect::from_center_size(
                        egui::pos2(kr.right() - 34.0, kr.center().y),
                        egui::vec2(56.0, 26.0),
                    );
                    let k_t = ui.interact(kaldir, kr_t.id.with("kaldir"), egui::Sense::click());
                    pp.text(
                        kaldir.center(),
                        egui::Align2::CENTER_CENTER,
                        tr_en("remove", &self.dil),
                        egui::FontId::proportional(10.5),
                        if k_t.hovered() { KIRMIZI } else { SOLUK },
                    );
                    if k_t.clicked() {
                        sil = Some(i);
                    } else if kr_t.clicked() {
                        bagla = Some((c.host.clone(), c.port, c.pin.clone()));
                    }
                    if kr_t.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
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
        if let Some(i) = favori_degis {
            if let Some(c) = self.kayit.cihazlar.get_mut(i) {
                c.favori = !c.favori;
            }
            self.kayit.kaydet();
        }

        if self.ekle_acik {
            ui.add_space(4.0);
            egui::Frame::none()
                .fill(KART)
                .rounding(egui::Rounding::same(10.0))
                .inner_margin(egui::Margin::same(16.0))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new("KARSI CIHAZIN KODU").color(SOLUK).size(11.0));
                    ui.add_space(5.0);
                    ui.horizontal(|ui| {
                        let y = ui.add(
                            egui::TextEdit::singleline(&mut self.yeni_adres)
                                .hint_text("ornek: KGL2X7")
                                .desired_width(190.0)
                                .font(egui::TextStyle::Monospace),
                        );
                        let gir = y.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if ui.add(ana_buton("Ekle", 92.0)).clicked() || gir {
                            let kod = self.yeni_adres.trim().to_uppercase();
                            if kod.len() >= 4 {
                                self.kayit.cihazlar.push(Cihaz {
                                    ad: format!("Cihaz {kod}"),
                                    host: kod.clone(),
                                    port: 7777,
                                    pin: kod.clone(),
                                    grup: String::new(),
                            favori: false,
                            cevrimici: false,
                                });
                                self.kayit.kaydet();
                                self.yeni_adres.clear();
                                self.ekle_acik = false;
                                self.durum = "cihaz eklendi".into();
                                self.durum_iyi = true;
                            } else {
                                self.durum = "kod en az 4 karakter".into();
                                self.durum_iyi = false;
                            }
                        }
                        ui.label(egui::RichText::new("adres/port gerekmez").color(SOLUK).size(11.5));
                    });
                });
        }

        ui.add_space(18.0);

        // ================= 1) GOOGLE HESABI =================
        self.hesap_karti(ui);

        ui.add_space(16.0);

        // ================= 2) KOD ILE BAGLAN =================
        egui::Frame::none()
            .fill(egui::Color32::from_rgb(20, 22, 27))
            .rounding(egui::Rounding::same(12.0))
            .inner_margin(egui::Margin::symmetric(16.0, 14.0))
            .show(ui, |ui| {
                ui.label(egui::RichText::new("Kod ile baglan").color(METIN).size(15.0).strong());
                ui.label(egui::RichText::new("karsi cihazin kodunu yaz").color(SOLUK).size(11.0));
                ui.add_space(9.0);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.kod)
                            .hint_text("ORNEK: KGL2X7")
                            .desired_width(200.0)
                            .char_limit(12)
                            .font(egui::TextStyle::Monospace),
                    );
                    if ui.add(ana_buton("Baglan", 96.0)).clicked() {
                        let k = self.kod.trim().to_uppercase();
                        self.kod = k.clone();
                        if k.len() >= 4 {
                            self.baglan_ayri(&k, 7777, &k);
                        } else {
                            self.durum = "kod en az 4 karakter".into();
                            self.durum_iyi = false;
                        }
                    }
                });
            });

        ui.add_space(12.0);

        // ================= 3) QR ILE BAGLAN =================
        ui.add_space(8.0);
        egui::Frame::none()
            .fill(egui::Color32::from_rgb(20, 22, 27))
            .rounding(egui::Rounding::same(12.0))
            .inner_margin(egui::Margin::symmetric(16.0, 14.0))
            .show(ui, |ui| {
                ui.label(egui::RichText::new("QR ile baglan").color(METIN).size(15.0).strong());
                ui.label(
                    egui::RichText::new("telefonla okut, uygulama bu cihaza baglanir")
                        .color(SOLUK)
                        .size(11.0),
                );
                ui.add_space(10.0);
                if self.qr_doku.is_none() {
                    let icerik = qr_icerik(&self.kayit.kendi_kod, "", 7777);
                    self.qr_doku = qr_doku(ctx, &icerik, "qr_kendi");
                }
                ui.horizontal(|ui| {
                    if let Some(d) = &self.qr_doku {
                        egui::Frame::none()
                            .fill(egui::Color32::from_rgb(245, 246, 248))
                            .rounding(egui::Rounding::same(8.0))
                            .inner_margin(egui::Margin::same(7.0))
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Image::new(d).fit_to_exact_size(egui::vec2(132.0, 132.0)),
                                );
                            });
                    }
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("bu cihazin kodu").color(SOLUK).size(10.5));
                        ui.label(
                            egui::RichText::new(&self.kayit.kendi_kod)
                                .color(ALTIN)
                                .size(24.0)
                                .monospace()
                                .strong(),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new("telefondaki uygulama bu kodu okur,\ncihaz listede gorunur")
                                .color(SOLUK)
                                .size(10.5),
                        );
                    });
                });
            });

        ui.add_space(10.0);
    }
}

pub fn calistir() {
    // CW_EKRAN=pano -> oturum modu: dogrudan tam ekran basla
    let tam = std::env::var("CW_EKRAN")
        .map(|e| e == "pano" || e == "oturum")
        .unwrap_or(false)
        || std::env::var("CW_TAM").is_ok();
    let secenek = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(if tam {
                [1900.0, 860.0]
            } else {
                [780.0, 660.0]
            })
            .with_min_inner_size([700.0, 580.0])
            .with_fullscreen(tam)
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


// ============================================================ yeni arayuz
impl Ana {
    /// Sol dikey menu.
    fn yen_menu(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();

        // amblem: altin cerceveli kare + W
        let (r, _) = ui.allocate_exact_size(egui::vec2(46.0, 46.0), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(r, 12.0, egui::Color32::from_rgba_unmultiplied(212, 175, 55, 26));
        p.rect_stroke(r, 12.0, egui::Stroke::new(1.4, ALTIN));
        if let Some(t) = &self.logo {
            let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            p.image(t.id(), r.shrink(7.0), uv, egui::Color32::WHITE);
        } else {
            p.text(r.center(), egui::Align2::CENTER_CENTER, "W",
                egui::FontId::proportional(16.0), ALTIN);
        }

        ui.add_space(12.0);
        ui.label(egui::RichText::new("CYBERWOLF").color(METIN).size(16.0).strong());
        ui.label(egui::RichText::new("D E S K").color(ALTIN).size(11.5));
        ui.add_space(6.0);
        ui.label(egui::RichText::new("secure remote").color(SOLUK).size(11.0));
        ui.add_space(18.0);

        // ince altin ayirici
        let (cizgi, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
        ui.painter().rect_filled(cizgi, 0.0,
            egui::Color32::from_rgba_unmultiplied(212, 175, 55, 70));
        ui.add_space(16.0);

        let ogeler = [
            ("", "Cihazlar", Ekran::Cihazlar),
            ("", tr_en("files", &self.dil), Ekran::Dosyalar),
            ("", tr_en("terminal", &self.dil), Ekran::Terminal),
            ("", tr_en("settings", &self.dil), Ekran::Ayarlar),
        ];
        for (ikon, ad, hedef) in ogeler {
            let sec = self.ekran == hedef;
            if menu_oge(ui, &ctx, ad, ikon, sec).clicked() {
                self.ekran = hedef;
            }
            ui.add_space(6.0);
        }

        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.label(egui::RichText::new(format!("v{} · AEAD", cwdesk_core::SURUM))
                .color(SOLUK).size(11.0));
            ui.add_space(3.0);
            let eposta = if self.google.giris_var() {
                if self.google.email.is_empty() { "bagli hesap".to_string() }
                else { self.google.email.clone() }
            } else { "hesapsiz".to_string() };
            ui.label(egui::RichText::new(eposta).color(METIN).size(11.5));
            ui.add_space(3.0);
            let (n, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0),
                egui::Sense::hover());
            ui.painter().rect_filled(n, 0.0,
                egui::Color32::from_rgba_unmultiplied(255, 255, 255, 16));
        });
    }

    /// Dosya transferi ekrani.
    fn dosya_ekrani(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("DOSYA TRANSFERI").color(ALTIN).size(16.0).strong());
        ui.label(egui::RichText::new("dosyalari bu alana surukleyip birak").color(SOLUK).size(12.0));
        ui.add_space(14.0);

        let yuk = ui.available_height() * 0.34;
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), yuk.max(90.0)),
            egui::Sense::hover(),
        );
        let d = ui.painter();
        d.rect_filled(rect, 9.0, YUZEY);
        d.rect_stroke(rect, 9.0, egui::Stroke::new(1.2, SOLUK));
        d.text(
            rect.center() - egui::vec2(0.0, 8.0),
            egui::Align2::CENTER_CENTER,
            "dosyalari birak",
            egui::FontId::proportional(14.5),
            SOLUK,
        );
        d.text(
            rect.center() + egui::vec2(0.0, 12.0),
            egui::Align2::CENTER_CENTER,
            "iki yonlu · uctan uca sifreli",
            egui::FontId::proportional(11.5),
            SOLUK,
        );

        ui.add_space(10.0);
        // telefon ve tablette surukle-birak yok: secici butonlar
        ui.horizontal(|ui| {
            if ui.add(ana_buton("Dosya sec", 132.0)).clicked() {
                if let Some(yollar) = rfd::FileDialog::new().pick_files() {
                    for yol in yollar {
                        let ad = yol
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| "dosya".into());
                        let boyut = std::fs::metadata(&yol).map(|m| m.len()).unwrap_or(0);
                        self.dosyalar.push(DosyaGirdi {
                            ad,
                            boyut,
                            yon: true,
                            yuzde: 0.0,
                            bitti: false,
                        });
                    }
                }
            }
            if ui.add(duz_buton("Klasor sec", METIN, 132.0)).clicked() {
                if let Some(d) = rfd::FileDialog::new().pick_folder() {
                    let mut sayi = 0;
                    if let Ok(gez) = std::fs::read_dir(&d) {
                        for g in gez.flatten().take(200) {
                            let yol = g.path();
                            if yol.is_file() {
                                let ad = yol
                                    .file_name()
                                    .map(|s| s.to_string_lossy().to_string())
                                    .unwrap_or_default();
                                let boyut = std::fs::metadata(&yol).map(|m| m.len()).unwrap_or(0);
                                self.dosyalar.push(DosyaGirdi {
                                    ad,
                                    boyut,
                                    yon: true,
                                    yuzde: 0.0,
                                    bitti: false,
                                });
                                sayi += 1;
                            }
                        }
                    }
                    self.durum = format!("{sayi} dosya eklendi");
                    self.durum_iyi = sayi > 0;
                }
            }
            ui.label(egui::RichText::new("surukle-birak (bilgisayar) veya sec (telefon)")
                .color(SOLUK).size(11.5));
        });

        // suruklenen dosyalari kuyruga al
        let birakilan: Vec<String> = ui.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.as_ref().map(|p| p.display().to_string()))
                .collect()
        });
        for yol in birakilan {
            let ad = yol.rsplit('/').next().unwrap_or(&yol).to_string();
            let boyut = std::fs::metadata(&yol).map(|m| m.len()).unwrap_or(0);
            self.dosyalar.push(DosyaGirdi { ad, boyut, yon: true, yuzde: 0.0, bitti: false });
        }

        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("KUYRUK").color(METIN).size(12.5).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !self.dosyalar.is_empty()
                    && ui.add(duz_buton("temizle", SOLUK, 74.0)).clicked()
                {
                    self.dosyalar.clear();
                }
                ui.label(
                    egui::RichText::new(format!("{} dosya", self.dosyalar.len()))
                        .color(SOLUK)
                        .size(11.5),
                );
            });
        });
        ui.add_space(6.0);

        if self.dosyalar.is_empty() {
            ui.label(egui::RichText::new("henuz dosya yok").color(SOLUK).size(12.0));
            return;
        }
        let mut sil: Option<usize> = None;
        for (i, f) in self.dosyalar.iter().enumerate() {
            egui::Frame::none()
                .fill(KART)
                .rounding(7.0)
                .inner_margin(egui::Margin::symmetric(12.0, 9.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(if f.yon { "↑" } else { "↓" })
                                .color(if f.yon { ALTIN } else { YESIL })
                                .size(14.5),
                        );
                        ui.label(egui::RichText::new(&f.ad).color(METIN).size(13.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(duz_buton("x", KIRMIZI, 26.0)).clicked() {
                                sil = Some(i);
                            }
                            ui.label(
                                egui::RichText::new(if f.bitti {
                                    "tamamlandi".to_string()
                                } else {
                                    format!("{:.0}%", f.yuzde)
                                })
                                .color(if f.bitti { YESIL } else { SOLUK })
                                .size(11.5),
                            );
                            ui.label(egui::RichText::new(boyut_yazi(f.boyut)).color(SOLUK).size(11.5));
                        });
                    });
                    ui.add_space(4.0);
                    let oran = if f.bitti { 1.0 } else { f.yuzde / 100.0 };
                    ui.add(
                        egui::ProgressBar::new(oran)
                            .desired_height(4.0)
                            .fill(if f.bitti { YESIL } else { ALTIN }),
                    );
                });
            ui.add_space(5.0);
        }
        if let Some(i) = sil {
            self.dosyalar.remove(i);
        }
    }

    /// Pano paylasimi ekrani.
    fn pano_ekrani(&mut self, ui: &mut egui::Ui) {
        let tam = ui.available_rect_before_wrap();
        let serit = 46.0;
        let ekran = egui::Rect::from_min_max(
            tam.min,
            egui::pos2(tam.right() - serit, tam.bottom()),
        );
        let p = ui.painter().clone();
        p.rect_filled(tam, 0.0, egui::Color32::BLACK);

        // --- karsi ekran karesi ---
        if self.kare_doku.is_none() {
            let kare = self.son_kare.lock().ok().and_then(|g| g.clone());
            if let Some(j) = kare {
                if let Ok(img) = image::load_from_memory(&j) {
                    let rgba = img.to_rgba8();
                    let boyut = [rgba.width() as usize, rgba.height() as usize];
                    let renk = egui::ColorImage::from_rgba_unmultiplied(boyut, rgba.as_raw());
                    self.kare_doku = Some(ui.ctx().load_texture(
                        "uzak",
                        renk,
                        egui::TextureOptions::LINEAR,
                    ));
                }
            }
        } else if let Ok(mut g) = self.son_kare.lock() {
            if let Some(j) = g.take() {
                if let Ok(img) = image::load_from_memory(&j) {
                    let rgba = img.to_rgba8();
                    let boyut = [rgba.width() as usize, rgba.height() as usize];
                    let renk = egui::ColorImage::from_rgba_unmultiplied(boyut, rgba.as_raw());
                    if let Some(t) = self.kare_doku.as_mut() {
                        t.set(renk, egui::TextureOptions::LINEAR);
                    }
                }
            }
        }

        // kareyi ekrana sigdir (oran korunur)
        if let Some(t) = &self.kare_doku {
            let ts = t.size_vec2();
            let oran = (ekran.width() / ts.x).min(ekran.height() / ts.y);
            let ciz = egui::Rect::from_center_size(ekran.center(), ts * oran);
            let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            p.image(t.id(), ciz, uv, egui::Color32::WHITE);
        } else {
            p.text(
                ekran.center(),
                egui::Align2::CENTER_CENTER,
                if self.bagli { "goruntu bekleniyor" } else { "baglanti yok" },
                egui::FontId::proportional(14.0),
                SOLUK,
            );
        }

        // --- dokunma / fare ---
        let (_, ek_t) = ui.allocate_exact_size(ekran.size(), egui::Sense::click_and_drag());
        let olay = ui.interact(ekran, eg_t_id(), egui::Sense::click_and_drag());
        if olay.clicked() || olay.dragged() || olay.drag_started() {
            if let Some(pos) = olay.interact_pointer_pos() {
                let nx = ((pos.x - ekran.left()) / ekran.width()).clamp(0.0, 1.0);
                let ny = ((pos.y - ekran.top()) / ekran.height()).clamp(0.0, 1.0);
                self.fare_konum = egui::pos2(nx, ny);
                self.fare_olayi(
                    nx,
                    ny,
                    if olay.drag_started() { 1 } else if olay.dragged() { 2 } else { 3 },
                );
            }
        }
        let _ = ek_t;

        // --- beyaz fare imleci ---
        let im = egui::pos2(
            ekran.left() + self.fare_konum.x * ekran.width(),
            ekran.top() + self.fare_konum.y * ekran.height(),
        );
        p.add(egui::Shape::convex_polygon(
            vec![
                im,
                egui::pos2(im.x + 9.0, im.y + 9.0),
                egui::pos2(im.x + 3.5, im.y + 9.5),
                egui::pos2(im.x + 6.0, im.y + 15.0),
                egui::pos2(im.x + 3.5, im.y + 16.0),
                egui::pos2(im.x + 1.0, im.y + 10.5),
            ],
            egui::Color32::WHITE,
            egui::Stroke::new(1.2, egui::Color32::BLACK),
        ));

        // --- sag arac seridi ---
        let sv = egui::Rect::from_min_max(
            egui::pos2(tam.right() - serit, tam.top()),
            tam.max,
        );
        p.rect_filled(sv, 0.0, egui::Color32::from_rgb(13, 14, 18));
        p.rect_filled(
            egui::Rect::from_min_max(sv.min, egui::pos2(sv.left() + 1.0, sv.bottom())),
            0.0,
            egui::Color32::from_rgba_unmultiplied(212, 175, 55, 70),
        );
        // oturum suresi + fps
        let sure = self
            .oturum_bas
            .map(|b| b.elapsed().as_secs())
            .unwrap_or(0);
        let saat = format!("{:02}:{:02}:{:02}", sure / 3600, (sure % 3600) / 60, sure % 60);
        p.text(
            egui::pos2(sv.center().x, sv.top() + 12.0),
            egui::Align2::CENTER_CENTER,
            &saat,
            egui::FontId::monospace(15.0),
            ALTIN,
        );
        p.text(
            egui::pos2(sv.center().x, sv.top() + 27.0),
            egui::Align2::CENTER_CENTER,
            format!("{:.0}fps", self.fps_olcum),
            egui::FontId::proportional(8.5),
            SOLUK,
        );

        let arac: [(&str, &str); 4] = [
            ("panel", "Panel"),
            ("klavye", "Klavye"),
            ("masaustu", "Masaustu"),
            ("genislet", "Genislet"),
        ];
        let mut tik: Option<&str> = None;
        for (i, (anahtar, etiket)) in arac.iter().enumerate() {
            let d = egui::Rect::from_center_size(
                egui::pos2(sv.center().x, sv.top() + 56.0 + i as f32 * 58.0),
                egui::vec2(38.0, 46.0),
            );
            let dt = ui.interact(d, eg_t_id2(i as u8), egui::Sense::click());
            let h = dt.hovered();
            p.rect_filled(
                d,
                8.0,
                if h {
                    egui::Color32::from_rgba_unmultiplied(212, 175, 55, 45)
                } else {
                    egui::Color32::from_rgb(20, 22, 27)
                },
            );
            p.text(
                d.center(),
                egui::Align2::CENTER_CENTER,
                *etiket,
                egui::FontId::proportional(9.0),
                if h { ALTIN } else { SOLUK },
            );
            if dt.clicked() {
                tik = Some(*anahtar);
            }
        }
        // Ayir (en altta)
        let ayir = egui::Rect::from_center_size(
            egui::pos2(sv.center().x, sv.bottom() - 34.0),
            egui::vec2(38.0, 46.0),
        );
        let at = ui.interact(ayir, eg_t_id2(9), egui::Sense::click());
        p.rect_filled(
            ayir,
            8.0,
            if at.hovered() {
                egui::Color32::from_rgba_unmultiplied(216, 92, 92, 60)
            } else {
                egui::Color32::from_rgb(20, 22, 27)
            },
        );
        p.text(
            ayir.center(),
            egui::Align2::CENTER_CENTER,
            "Ayir",
            egui::FontId::proportional(9.0),
            if at.hovered() { KIRMIZI } else { SOLUK },
        );
        if at.clicked() {
            tik = Some("ayir");
        }

        // --- secilen arac ---
        match tik {
            Some("panel") => self.ekran = Ekran::Cihazlar,
            Some("klavye") => self.klavye_acik = !self.klavye_acik,
            Some("masaustu") => self.tus_gonder("meta+d"),
            Some("genislet") => self.tus_gonder("meta+up"),
            Some("ayir") => {
                self.bagli = false;
                self.kare_doku = None;
                self.ekran = Ekran::Cihazlar;
            }
            _ => {}
        }

        // --- klavye ---
        if self.klavye_acik {
            let alan = egui::Rect::from_min_size(
                egui::pos2(tam.left() + 8.0, tam.bottom() - 46.0),
                egui::vec2(tam.width() - serit - 16.0, 38.0),
            );
            ui.painter()
                .rect_filled(alan, 8.0, egui::Color32::from_rgb(18, 19, 23));
            ui.put(
                alan.shrink(4.0),
                egui::TextEdit::singleline(&mut self.klavye_metin)
                    .hint_text("yaz ve Enter")
                    .desired_width(f32::INFINITY),
            );
            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            if enter && !self.klavye_metin.is_empty() {
                let metin = self.klavye_metin.clone();
                self.klavye_metin.clear();
                if let Ok(mut g) = self.kanal.lock() {
                    if let Some(c) = g.as_mut() {
                        let _ = c.komut(&cwdesk_core::Komut::Yaz { s: metin });
                    }
                }
            }
        }
    }

    /// Kisayol tusu gonderir ("meta+d" gibi).
    fn tus_gonder(&mut self, kisayol: &str) {
        let parcalar: Vec<&str> = kisayol.split('+').collect();
        if let Ok(mut g) = self.kanal.lock() {
            if let Some(c) = g.as_mut() {
                for p in &parcalar {
                    let _ = c.komut(&cwdesk_core::Komut::Tus {
                        k: p.to_string(),
                        down: true,
                    });
                }
                for p in parcalar.iter().rev() {
                    let _ = c.komut(&cwdesk_core::Komut::Tus {
                        k: p.to_string(),
                        down: false,
                    });
                }
            }
        }
    }

    /// Ayarlar ekrani.
    // ---------------- FAZ 4: mobil terminal ----------------
    fn terminal_ekrani(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(tr_en("terminal", &self.dil))
                    .color(ALTIN)
                    .size(16.0)
                    .strong(),
            );
            ui.add_space(10.0);
            if !self.bagli {
                ui.label(
                    egui::RichText::new(tr_en("term_need_conn", &self.dil))
                        .color(KIRMIZI)
                        .size(12.0),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(duz_buton(tr_en("term_clear", &self.dil), SOLUK, 78.0)).clicked() {
                    self.term_cikti.clear();
                }
            });
        });
        ui.add_space(10.0);

        // komut girisi
        let gonder = {
            let mut g = false;
            ui.horizontal(|ui| {
                let alan = egui::Rect::from_min_size(
                    ui.cursor().min,
                    egui::vec2(ui.available_width() - 96.0, 32.0),
                );
                ui.allocate_rect(alan, egui::Sense::hover());
                ui.painter().rect_filled(alan, 8.0, egui::Color32::from_rgb(18, 19, 23));
                ui.painter().rect_stroke(
                    alan,
                    8.0,
                    egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(212, 175, 55, 90)),
                );
                ui.put(
                    alan.shrink(6.0),
                    egui::TextEdit::singleline(&mut self.term_giris)
                        .hint_text(tr_en("term_hint", &self.dil))
                        .desired_width(f32::INFINITY)
                        .font(egui::TextStyle::Monospace),
                );
                ui.add_space(8.0);
                if ui.add(duz_buton(tr_en("term_send", &self.dil), ALTIN, 82.0)).clicked() {
                    g = true;
                }
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.term_giris.is_empty() {
                    g = true;
                }
            });
            g
        };

        if gonder && !self.term_giris.is_empty() {
            let komut = self.term_giris.clone();
            self.term_giris.clear();
            self.term_cikti.push_str(&format!("$ {komut}\n"));
            if let Ok(mut g) = self.kanal.lock() {
                if let Some(c) = g.as_mut() {
                    let _ = c.komut(&cwdesk_core::Komut::terminal(&komut));
                }
            }
        }

        ui.add_space(10.0);
        ui.label(
            egui::RichText::new(tr_en("term_output", &self.dil))
                .color(SOLUK)
                .size(11.5),
        );
        ui.add_space(4.0);

        egui::Frame::none()
            .fill(egui::Color32::from_rgb(13, 14, 18))
            .rounding(egui::Rounding::same(8.0))
            .inner_margin(egui::Margin::same(12.0))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_source("term_cikti")
                    .stick_to_bottom(true)
                    .max_height(360.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(if self.term_cikti.is_empty() {
                                    "—"
                                } else {
                                    self.term_cikti.as_str()
                                })
                                .color(METIN)
                                .size(12.5)
                                .monospace(),
                            )
                            .wrap(),
                        );
                    });
            });
    }

    fn ayar_ekrani(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new(tr_en("settings", &self.dil).to_uppercase()).color(ALTIN).size(16.0).strong());
        ui.add_space(14.0);

        // FAZ 3: dil secimi TR / EN
        egui::Frame::none()
            .fill(KART)
            .rounding(8.0)
            .inner_margin(egui::Margin::same(16.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(tr_en("language", &self.dil)).color(SOLUK).size(13.0));
                    ui.add_space(12.0);
                    for (kod, ad) in [("tr", "TR"), ("en", "EN")] {
                        let secili = self.dil == kod;
                        if ui.add(duz_buton(ad, if secili { ALTIN } else { SOLUK }, 52.0)).clicked() {
                            self.dil = kod.to_string();
                        }
                    }
                });
            });
        ui.add_space(10.0);
        egui::Frame::none()
            .fill(KART)
            .rounding(8.0)
            .inner_margin(egui::Margin::same(16.0))
            .show(ui, |ui| {
                satir(ui, "Hesap", if self.google.giris_var() {
                    if self.google.email.is_empty() {
                        "bagli".into()
                    } else {
                        self.google.email.clone()
                    }
                } else {
                    "hesapsiz kullanim".into()
                });
                satir(ui, "Cihaz kodu", self.kayit.kendi_kod.clone());
                satir(ui, "Guvenlik", "AEAD ChaCha20-Poly1305".into());
                satir(ui, "Surum", format!("v{}", cwdesk_core::SURUM));
            });

        ui.add_space(14.0);
        ui.horizontal(|ui| {
            if self.google.giris_var() {
                // OTURUMU KAPAT: token + mail silinir, giris ekranina doner
                if ui.add(duz_buton("oturumu kapat", KIRMIZI, 140.0)).clicked() {
                    self.google.id_token.clear();
                    self.google.email.clear();
                    self.google.kaydet();
                    self.durum = "oturum kapatildi".into();
                    self.ekran = Ekran::Giris;
                }
                // OTURUMU KALDIR: kayitli hesap dosyasi tamamen silinir
                if ui.add(duz_buton("oturumu kaldir", egui::Color32::from_rgb(150, 40, 40), 140.0)).clicked() {
                    self.google = GoogleAyar::varsayilan();
                    google::ayar_sil();
                    self.durum = "oturum kaldirildi (kayitli hesap silindi)".into();
                    self.ekran = Ekran::Giris;
                }
            } else if ui.add(ana_buton("Google ile giris", 170.0)).clicked() {
                self.google_giris();
            }
            if ui.add(duz_buton("cihazlara don", SOLUK, 130.0)).clicked() {
                self.ekran = Ekran::Cihazlar;
            }
        });
    }
}

fn satir(ui: &mut egui::Ui, ad: &str, deger: String) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(ad).color(SOLUK).size(12.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(deger).color(METIN).size(12.5).strong());
        });
    });
    ui.add_space(7.0);
}


impl Ana {
    /// Ust menu cubugu (Dosya / Cihaz / Gorunum / Yardim).
    fn menu_ekle(&mut self, ui: &mut egui::Ui) {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("Dosya", |ui| {
                if ui.button("Yeni baglanti").clicked() {
                    self.ekran = Ekran::Cihazlar;
                    ui.close_menu();
                }
                if ui.button("Dosya gonder").clicked() {
                    self.ekran = Ekran::Dosyalar;
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Cikis").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button("Cihaz", |ui| {
                if ui.button("Cihazlarim").clicked() {
                    self.ekran = Ekran::Cihazlar;
                    ui.close_menu();
                }
                if ui.button("Cihaz ekle").clicked() {
                    self.ekran = Ekran::Cihazlar;
                    self.ekle_acik = true;
                    ui.close_menu();
                }
                if ui.button("Kendi kodumu goster").clicked() {
                    self.ekran = Ekran::Cihazlar;
                    self.qr_acik = true;
                    ui.close_menu();
                }
            });
            ui.menu_button("Gorunum", |ui| {
                if ui.button("Cihazlar").clicked() {
                    self.ekran = Ekran::Cihazlar;
                    ui.close_menu();
                }
                if ui.button("Dosyalar").clicked() {
                    self.ekran = Ekran::Dosyalar;
                    ui.close_menu();
                }
                if ui.button("Ayarlar").clicked() {
                    self.ekran = Ekran::Ayarlar;
                    ui.close_menu();
                }
            });
            ui.menu_button("Yardim", |ui| {
                ui.label(egui::RichText::new("CYBERWOLF DESK").color(ALTIN).size(12.5));
                ui.label(egui::RichText::new(format!("surum {}", cwdesk_core::SURUM)).color(SOLUK).size(11.5));
                ui.separator();
                ui.hyperlink_to("cyberwolfsec.com", "https://cyberwolfsec.com");
                ui.label(egui::RichText::new("EKSELANSS MAXTEAM").color(SOLUK).size(11.5));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new(if self.google.giris_var() {
                    if self.google.email.is_empty() { "bagli".to_string() } else { self.google.email.clone() }
                } else { "hesapsiz".to_string() }).color(SOLUK).size(11.5));
            });
        });
    }
}

impl Ana {
    /// Karsi cihaza fare olayi gonderir: 1=bas, 2=surdur, 3=birak (0..1 oransal).
    fn fare_olayi(&mut self, nx: f32, ny: f32, tur: u8) {
        // sifreli kanaldan karsi cihaza fare komutu
        if let Ok(mut g) = self.kanal.lock() {
            if let Some(c) = g.as_mut() {
                let k = match tur {
                    1 | 2 => cwdesk_core::Komut::hareket(nx as f64, ny as f64),
                    _ => cwdesk_core::Komut::sol_tik(true),
                };
                let _ = c.komut(&k);
            }
        }
        self.durum = format!("fare {:.0}% {:.0}%", nx * 100.0, ny * 100.0);
        self.durum_iyi = true;
    }
}
