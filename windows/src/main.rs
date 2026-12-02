// Windows: uygulama acilirken konsol penceresi gorunmesin
#![windows_subsystem = "windows"]

// CYBERWOLFDESK - Rust uzak masaustu (Windows, P2P, dusuk gecikme)
//
// Kullanim:
//   cwdesk server [--port 7777] [--fps 30] [--quality 70] [--scale 1.0]
//   cwdesk client <host> [--port 7777] [--auto]
//
// Protokol (iki yon de ayni cerceve):
//   [4 bayt: u32 BE uzunluk][govde]
//   govde = JPEG (sunucu -> istemci) | UTF-8 JSON komut (istemci -> sunucu)

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

mod ana;
mod google;

use cwdesk_core as kripto;
use cwdesk_core::{kare_oku as kare_oku_core, paketle as paketle_core};

const TAVAN: usize = 32 * 1024 * 1024;


// ---------------------------------------------------------------- girdi

#[derive(serde::Deserialize)]
#[serde(tag = "t")]
enum Komut {
    #[serde(rename = "m")]
    Hareket { x: f64, y: f64 },
    #[serde(rename = "c")]
    Tik { b: String, down: bool },
    #[serde(rename = "s")]
    Kaydir { dx: i32, dy: i32 },
    #[serde(rename = "k")]
    Tus { k: String, down: bool },
    #[serde(rename = "y")]
    Yaz { s: String },
}

struct Girdi {
    enigo: enigo::Enigo,
    gw: i32,
    gh: i32,
}

impl Girdi {
    fn yeni(gw: u32, gh: u32) -> Option<Self> {
        let enigo = enigo::Enigo::new(&enigo::Settings::default()).ok()?;
        Some(Self {
            enigo,
            gw: gw as i32,
            gh: gh as i32,
        })
    }

    fn uygula(&mut self, k: Komut) {
        use enigo::{Axis, Button, Coordinate, Direction, Keyboard, Mouse};
        match k {
            Komut::Hareket { x, y } => {
                let px = (x * self.gw as f64).round() as i32;
                let py = (y * self.gh as f64).round() as i32;
                let _ = self.enigo.move_mouse(px, py, Coordinate::Abs);
            }
            Komut::Tik { b, down } => {
                let btn = match b.as_str() {
                    "r" => Button::Right,
                    "m" => Button::Middle,
                    _ => Button::Left,
                };
                let yon = if down { Direction::Press } else { Direction::Release };
                let _ = self.enigo.button(btn, yon);
            }
            Komut::Kaydir { dx, dy } => {
                if dy != 0 {
                    let _ = self.enigo.scroll(dy, Axis::Vertical);
                }
                if dx != 0 {
                    let _ = self.enigo.scroll(dx, Axis::Horizontal);
                }
            }
            Komut::Tus { k, down } => {
                use enigo::Key;
                let ozel = match k.as_str() {
                    "enter" => Some(Key::Return),
                    "backspace" => Some(Key::Backspace),
                    "tab" => Some(Key::Tab),
                    "space" => Some(Key::Space),
                    "esc" => Some(Key::Escape),
                    "up" => Some(Key::UpArrow),
                    "down" => Some(Key::DownArrow),
                    "left" => Some(Key::LeftArrow),
                    "right" => Some(Key::RightArrow),
                    "delete" => Some(Key::Delete),
                    "home" => Some(Key::Home),
                    "end" => Some(Key::End),
                    "page_up" => Some(Key::PageUp),
                    "page_down" => Some(Key::PageDown),
                    "shift" => Some(Key::Shift),
                    "ctrl" => Some(Key::Control),
                    "alt" => Some(Key::Alt),
                    "cmd" => Some(Key::Meta),
                    _ => None,
                };
                let yon = if down { Direction::Press } else { Direction::Release };
                match ozel {
                    Some(t) => {
                        let _ = self.enigo.key(t, yon);
                    }
                    None => {
                        if let Some(c) = k.chars().next() {
                            let _ = self.enigo.key(Key::Unicode(c), yon);
                        }
                    }
                }
            }
            Komut::Yaz { s } => {
                let _ = self.enigo.text(&s);
            }
        }
    }
}

// ---------------------------------------------------------------- yazici
// Bir istemciye cerceve gonderen taraf. PIN/anahtar verilmisse her cerceve
// AEAD ile sifrelenir; relay uzerinden gecse bile icerik okunamaz.

struct Yazici {
    akis: TcpStream,
    sifre: Option<kripto::Sifre>,
}

impl Yazici {
    fn gonder(&mut self, govde: &[u8]) -> std::io::Result<()> {
        match self.sifre.as_mut() {
            Some(s) => s.yaz(&mut self.akis, govde),
            None => self.akis.write_all(&paketle_core(govde)),
        }
    }
}

// ---------------------------------------------------------------- relay
// Iki cihazi bulusturan kopru. NAT arkasindaki cihazlar dogrudan
// baglanamadiginda trafik buradan gecer (uclar arasi zaten JPEG/JSON).
//
// Protokol: baglanan her istemci once tek satir yazar:
//   RELAY <oda> host      -> yayinci (ekrani paylasan)
//   RELAY <oda> view      -> izleyici
// Relay odaya ikisi de gelince cift yonlu aktarim baslar.

fn relay(port: u16) {
    use std::collections::HashMap;
    use std::io::{BufRead, BufReader};

    println!("==============================================");
    println!(" CYBERWOLFDESK RELAY (Rust)");
    println!(" dinle : 0.0.0.0:{port}");
    println!("==============================================");

    let listener = match TcpListener::bind(("0.0.0.0", port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("HATA: relay portu acilamadi: {e}");
            return;
        }
    };

    // oda -> (host, view)
    let odalar: Arc<Mutex<HashMap<String, (Option<TcpStream>, Option<TcpStream>)>>> =
        Arc::new(Mutex::new(HashMap::new()));

    for akis in listener.incoming() {
        let Ok(akis) = akis else { continue };
        let _ = akis.set_nodelay(true);
        let odalar = Arc::clone(&odalar);
        thread::spawn(move || {
            // ilk satiri oku: RELAY <oda> <rol>
            let mut oku = match akis.try_clone() {
                Ok(a) => BufReader::new(a),
                Err(_) => return,
            };
            let mut satir = String::new();
            if oku.read_line(&mut satir).is_err() || satir.is_empty() {
                return;
            }
            let parcalar: Vec<&str> = satir.split_whitespace().collect();
            if parcalar.len() < 3 || parcalar[0] != "RELAY" {
                eprintln!("[!] gecersiz relay el sikismasi: {satir:?}");
                return;
            }
            let oda = parcalar[1].to_string();
            let rol = parcalar[2].to_string();
            println!("[+] {rol} baglandi · oda={oda}");

            let (h, v) = {
                let mut m = odalar.lock().unwrap();
                let giris = m.entry(oda.clone()).or_insert((None, None));
                if rol == "host" {
                    giris.0 = Some(akis.try_clone().expect("klon"));
                } else {
                    giris.1 = Some(akis.try_clone().expect("klon"));
                }
                (giris.0.as_ref().and_then(|s| s.try_clone().ok()),
                 giris.1.as_ref().and_then(|s| s.try_clone().ok()))
            };

            if let (Some(mut host), Some(mut view)) = (h, v) {
                println!("[=] oda eslesti, aktarim basliyor: {oda}");
                let mut h2 = host.try_clone().expect("klon");
                let mut v2 = view.try_clone().expect("klon");
                // host -> view
                let t1 = thread::spawn(move || {
                    let _ = std::io::copy(&mut host, &mut v2);
                });
                // view -> host
                let t2 = thread::spawn(move || {
                    let _ = std::io::copy(&mut view, &mut h2);
                });
                let _ = t1.join();
                let _ = t2.join();
                odalar.lock().unwrap().remove(&oda);
                println!("[-] oda kapandi: {oda}");
            }
        });
    }
}

// ---------------------------------------------------------------- sunucu

// xcap::Monitor bazi platformlarda (Windows) Send isaretli degil ama
// iceride tutulan tanitici thread'ler arasi kullanilabilir; sarmalayici ile
// isaretliyoruz. Kare uretimi tek thread'de sirayla yapiliyor.
struct MonSend(xcap::Monitor);
unsafe impl Send for MonSend {}
unsafe impl Sync for MonSend {}

fn kare_uret(mon: &xcap::Monitor, kalite: u8, olcek: f64) -> Option<(Vec<u8>, u32, u32)> {
    let img = mon.capture_image().ok()?;
    let (gw, gh) = (img.width(), img.height());
    let (hw, hh) = if olcek < 1.0 {
        (
            ((gw as f64 * olcek) as u32).max(16),
            ((gh as f64 * olcek) as u32).max(16),
        )
    } else {
        (gw, gh)
    };
    let rgba = if olcek < 1.0 {
        image::imageops::resize(&img, hw, hh, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    let rgb: Vec<u8> = rgba.pixels().flat_map(|p| [p[0], p[1], p[2]]).collect();
    let mut jpeg = Vec::new();
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, kalite);
    enc.encode(&rgb, hw, hh, image::ExtendedColorType::Rgb8).ok()?;
    Some((jpeg, hw, hh))
}

fn sunucu(
    port: u16,
    fps: u32,
    kalite: u8,
    olcek: f64,
    relay_adr: Option<String>,
    oda: String,
    anahtar: Option<[u8; 32]>,
) {
    let monitorler = match xcap::Monitor::all() {
        Ok(m) if !m.is_empty() => m,
        _ => {
            eprintln!("HATA: ekran bulunamadi (X11/Wayland?)");
            return;
        }
    };
    let mon = Arc::new(MonSend(monitorler.into_iter().next().unwrap()));
    let (gw, gh) = (mon.0.width(), mon.0.height());
    println!("==============================================");
    println!(" CYBERWOLFDESK SUNUCU (Rust)");
    println!(" ekran  : {gw}x{gh}  fps={fps}  kalite={kalite}  olcek={olcek}");
    println!(" dinle  : 0.0.0.0:{port}");
    println!("==============================================");

    let istemciler: Arc<Mutex<Vec<Yazici>>> = Arc::new(Mutex::new(Vec::new()));
    let dur = Arc::new(AtomicBool::new(false));
    let anahtar_yayin = anahtar;
    println!(
        " sifre  : {}",
        if anahtar_yayin.is_some() {
            "AEAD (ChaCha20-Poly1305) - PIN/anahtar aktif"
        } else {
            "YOK (duz metin)"
        }
    );

    // yayin thread'i
    {
        let istemciler = Arc::clone(&istemciler);
        let dur = Arc::clone(&dur);
        let mon = Arc::clone(&mon);
        thread::spawn(move || {
            let aralik = Duration::from_secs_f64(1.0 / fps.max(1) as f64);
            let mut sonraki = Instant::now();
            let mut sayac: u64 = 0;
            while !dur.load(Ordering::Relaxed) {
                if let Some((jpeg, _, _)) = kare_uret(&mon.0, kalite, olcek) {
                    let mut liste = istemciler.lock().unwrap();
                    liste.retain_mut(|c| c.gonder(&jpeg).is_ok());
                    sayac += 1;
                    if sayac % 150 == 0 {
                        println!(
                            "[i] {sayac} kare gonderildi · {} istemci · {} KB/kare",
                            liste.len(),
                            jpeg.len() / 1024
                        );
                    }
                }
                sonraki += aralik;
                let simdi = Instant::now();
                if sonraki > simdi {
                    thread::sleep(sonraki - simdi);
                } else {
                    sonraki = simdi;
                }
            }
        });
    }

    // kabul dongusu
    let listener = match TcpListener::bind(("0.0.0.0", port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("HATA: port {port} acilamadi: {e}");
            return;
        }
    };
    println!(" dinle  : 0.0.0.0:{port}");

    // --- RELAY: varsa host olarak baglan (NAT arkasindan cikis) ---
    if let Some(r) = relay_adr.clone() {
        let istemciler = Arc::clone(&istemciler);
        let dur_r = Arc::clone(&dur);
        let oda_r = if oda.is_empty() {
            format!("oda{}", std::process::id())
        } else {
            oda.clone()
        };
        let (gw_r, gh_r) = (gw, gh);
        thread::spawn(move || {
            while !dur_r.load(Ordering::Relaxed) {
                match TcpStream::connect(&r) {
                    Ok(s) => {
                        let _ = s.set_nodelay(true);
                        let mut yaz = match s.try_clone() {
                            Ok(y) => y,
                            Err(_) => break,
                        };
                        if yaz
                            .write_all(format!("RELAY {oda_r} host\n").as_bytes())
                            .is_err()
                        {
                            thread::sleep(Duration::from_secs(3));
                            continue;
                        }
                        println!("[+] relay'e baglandi: {r} · oda={oda_r}");
                        istemciler.lock().unwrap().push(Yazici {
                            akis: yaz,
                            sifre: anahtar.map(|a| kripto::Sifre::yeni(&a)),
                        });

                        // relay uzerinden gelen komutlari uygula
                        let mut oku = s;
                        let mut girdi = Girdi::yeni(gw_r, gh_r);
                        let mut cozucu = anahtar.map(|a| kripto::Sifre::yeni(&a));
                        loop {
                            match kare_oku_core(&mut oku) {
                                Ok(v) => {
                                    let govde = match cozucu.as_mut() {
                                        Some(c) => match c.coz(&v) {
                                            Some(g) => g,
                                            None => break,
                                        },
                                        None => v,
                                    };
                                    if let Ok(k) = serde_json::from_slice::<Komut>(&govde) {
                                        if let Some(g) = girdi.as_mut() {
                                            g.uygula(k);
                                        }
                                    }
                                }
                                Err(_) => break,
                            }
                        }
                        println!("[-] relay baglantisi koptu, 3 sn sonra tekrar");
                    }
                    Err(e) => eprintln!("[!] relay baglanti hatasi: {e} · 3 sn sonra tekrar"),
                }
                thread::sleep(Duration::from_secs(3));
            }
        });
    }
    for akis in listener.incoming() {
        let Ok(akis) = akis else { continue };
        let _ = akis.set_nodelay(true);
        println!("[+] istemci baglandi: {}", akis.peer_addr().map(|a| a.to_string()).unwrap_or_default());
        let yaz = akis.try_clone().expect("klon");
        istemciler.lock().unwrap().push(Yazici {
            akis: yaz,
            sifre: anahtar.map(|a| kripto::Sifre::yeni(&a)),
        });

        let mut oku = akis;
        let (gw2, gh2) = (gw, gh);
        thread::spawn(move || {
            let mut girdi = Girdi::yeni(gw2, gh2);
            if girdi.is_none() {
                eprintln!("[!] girdi enjeksiyonu yok (sadece izleme)");
            }
            let mut cozucu = anahtar.map(|a| kripto::Sifre::yeni(&a));
            loop {
                let veri = match kare_oku_core(&mut oku) {
                    Ok(v) => v,
                    Err(_) => break,
                };
                let govde = match cozucu.as_mut() {
                    Some(c) => match c.coz(&veri) {
                        Some(g) => g,
                        None => {
                            eprintln!("[!] cozme basarisiz - yanlis PIN/anahtar olabilir");
                            break;
                        }
                    },
                    None => veri,
                };
                if let Ok(k) = serde_json::from_slice::<Komut>(&govde) {
                    if let Some(g) = girdi.as_mut() {
                        g.uygula(k);
                    }
                }
            }
            println!("[-] istemci ayrildi");
        });
    }
}

// ---------------------------------------------------------------- istemci

struct Uzak {
    son_kare: Arc<Mutex<Option<(Vec<u8>, u32, u32)>>>,
    durum: Arc<Mutex<String>>,
    gonder: Option<TcpStream>,
    dur: Arc<AtomicBool>,
    bagli: bool,
    doku: Option<egui::TextureHandle>,
    logo: Option<egui::TextureHandle>,
    doku_no: u64,
    relay: Option<String>,
    oda: String,
    anahtar: Option<[u8; 32]>,
    gonder_sifre: Option<kripto::Sifre>,
    hedef: String,
    port: u16,
}


impl Uzak {
    fn yeni(hedef: String, port: u16, auto: bool) -> Self {
        let _ = (&hedef, port, auto);
        Self {
            son_kare: Arc::new(Mutex::new(None)),
            durum: Arc::new(Mutex::new("bagli degil".into())),
            gonder: None,
            dur: Arc::new(AtomicBool::new(false)),
            bagli: false,
            doku: None,
            logo: None,
            doku_no: 0,
            relay: None,
            oda: String::new(),
            anahtar: None,
            gonder_sifre: None,
            hedef: hedef.clone(),
            port,
        }
    }

    fn baglan(&mut self, hedef: &str, port: u16) {
        // relay varsa: relay'e view olarak baglan (NAT arkasindan)
        if let Some(r) = self.relay.clone() {
            let oda = if self.oda.is_empty() {
                "oda1".to_string()
            } else {
                self.oda.clone()
            };
            *self.durum.lock().unwrap() = format!("relay'e baglaniyor: {r} · oda={oda}");
            let mut akis = match TcpStream::connect(&r) {
                Ok(a) => a,
                Err(e) => {
                    *self.durum.lock().unwrap() = format!("relay hatasi: {e}");
                    return;
                }
            };
            let _ = akis.set_nodelay(true);
            if let Err(e) = akis.write_all(format!("RELAY {oda} view\n").as_bytes()) {
                *self.durum.lock().unwrap() = format!("relay el sikismasi hatasi: {e}");
                return;
            }
            self.gonder = akis.try_clone().ok();
            self.gonder_sifre = self.anahtar.map(|a| kripto::Sifre::yeni(&a));
            self.bagli = true;
            *self.durum.lock().unwrap() = format!("relay: {r} · oda {oda}");
            let son = Arc::clone(&self.son_kare);
            let anahtar_c = self.anahtar;
            thread::spawn(move || {
                let mut oku = akis;
                let mut cozucu = anahtar_c.map(|a| kripto::Sifre::yeni(&a));
                loop {
                    match kare_oku_core(&mut oku) {
                        Ok(v) => {
                            let ham = match cozucu.as_mut() {
                                Some(c) => match c.coz(&v) {
                                    Some(g) => g,
                                    None => break,
                                },
                                None => v,
                            };
                            if let Ok(img) = image::load_from_memory(&ham) {
                                let rgba = img.to_rgba8();
                                let (w, h) = (rgba.width(), rgba.height());
                                *son.lock().unwrap() = Some((rgba.into_raw(), w, h));
                            }
                        }
                        Err(_) => break,
                    }
                }
                *son.lock().unwrap() = None;
            });
            return;
        }

        *self.durum.lock().unwrap() = format!("baglaniyor: {hedef}:{port}");
        let adres = format!("{hedef}:{port}");
        let akis = match TcpStream::connect(&adres) {
            Ok(a) => a,
            Err(e) => {
                *self.durum.lock().unwrap() = format!("hata: {e}");
                return;
            }
        };
        let _ = akis.set_nodelay(true);
        self.gonder = akis.try_clone().ok();
        self.gonder_sifre = self.anahtar.map(|a| kripto::Sifre::yeni(&a));
        self.bagli = true;
        *self.durum.lock().unwrap() = format!("bagli: {adres}");
        let son = Arc::clone(&self.son_kare);
        let anahtar_c = self.anahtar;
        thread::spawn(move || {
            let mut oku = akis;
            let mut cozucu = anahtar_c.map(|a| kripto::Sifre::yeni(&a));
            loop {
                match kare_oku_core(&mut oku) {
                    Ok(v) => {
                        let ham = match cozucu.as_mut() {
                            Some(c) => match c.coz(&v) {
                                Some(g) => g,
                                None => break,
                            },
                            None => v,
                        };
                        if let Ok(img) = image::load_from_memory(&ham) {
                            let rgba = img.to_rgba8();
                            let (w, h) = (rgba.width(), rgba.height());
                            *son.lock().unwrap() = Some((rgba.into_raw(), w, h));
                        }
                    }
                    Err(_) => break,
                }
            }
            *son.lock().unwrap() = None;
        });
    }

    fn kes(&mut self) {
        self.dur.store(true, Ordering::Relaxed);
        self.gonder = None;
        self.gonder_sifre = None;
        self.bagli = false;
        *self.durum.lock().unwrap() = "baglanti kesildi".into();
    }

    fn komut(&mut self, json: String) {
        let govde = json.as_bytes().to_vec();
        if let Some(s) = self.gonder.as_mut() {
            let sonuc = match self.gonder_sifre.as_mut() {
                Some(ş) => ş.yaz(s, &govde),
                None => s.write_all(&paketle_core(&govde)),
            };
            if sonuc.is_err() {
                self.bagli = false;
            }
        }
    }
}

// ---------------------------------------------------------------- tema
// Sade, profesyonel: koyu zemin (#0B0C0E) + altin vurgu (#D4AF37)

const ALTIN: egui::Color32 = egui::Color32::from_rgb(212, 175, 55);
const ZEMIN: egui::Color32 = egui::Color32::from_rgb(11, 12, 14);
const YUZEY: egui::Color32 = egui::Color32::from_rgb(18, 19, 23);
const METIN: egui::Color32 = egui::Color32::from_rgb(228, 230, 236);
const SOLUK: egui::Color32 = egui::Color32::from_rgb(128, 132, 144);
const YESIL: egui::Color32 = egui::Color32::from_rgb(92, 200, 132);
const KIRMIZI: egui::Color32 = egui::Color32::from_rgb(216, 92, 92);

fn tema(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = ZEMIN;
    v.window_fill = YUZEY;
    v.extreme_bg_color = egui::Color32::from_rgb(8, 9, 11);
    v.faint_bg_color = egui::Color32::from_rgb(22, 23, 27);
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
    v.window_rounding = egui::Rounding::same(10.0);
    v.menu_rounding = egui::Rounding::same(8.0);
    v.window_shadow = egui::epaint::Shadow {
        extrusion: 18.0,
        color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 120),
    };
    v.popup_shadow = v.window_shadow;
    ctx.set_visuals(v);

    let mut st = (*ctx.style()).clone();
    st.spacing.item_spacing = egui::vec2(9.0, 7.0);
    st.spacing.button_padding = egui::vec2(14.0, 6.0);
    st.spacing.window_margin = egui::Margin::same(14.0);
    st.spacing.interact_size.y = 26.0;
    ctx.set_style(st);
}

/// CYBERWOLF kurt logosu — windows/assets/kurt.png'den gomulu (96x96 RGBA).
fn kurt_doku(ctx: &egui::Context, mevcut: &mut Option<egui::TextureHandle>) -> egui::TextureId {
    if mevcut.is_none() {
        const HAM: &[u8] = include_bytes!("../assets/kurt96.rgba");
        let ci = egui::ColorImage::from_rgba_unmultiplied([96, 96], HAM);
        *mevcut = Some(ctx.load_texture("kurt_logo", ci, egui::TextureOptions::LINEAR));
    }
    mevcut.as_ref().unwrap().id()
}

/// Baslikta kullanilan ince altin ayirici.
fn altin_cizgi(ui: &mut egui::Ui, kalinlik: f32) {
    let g = ui.available_width();
    let (r, p) = ui.allocate_painter(egui::vec2(g, kalinlik), egui::Sense::hover());
    p.rect_filled(r.rect, 0.0, egui::Color32::from_rgba_unmultiplied(212, 175, 55, 90));
}

/// Etiket + deger cifti (bilgi kartlari icin).
fn bilgi(ui: &mut egui::Ui, etiket: &str, deger: &str, renk: egui::Color32) {
    ui.vertical(|ui| {
        ui.label(egui::RichText::new(etiket).color(SOLUK).size(9.5));
        ui.label(egui::RichText::new(deger).color(renk).size(12.0).strong());
    });
}

/// Sade buton: ince cerceve, altin hover.
fn duz_buton(metin: &str, renk: egui::Color32) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(metin.to_string()).color(renk).size(12.5))
        .fill(egui::Color32::from_rgb(26, 28, 33))
        .rounding(6.0)
        .min_size(egui::vec2(72.0, 26.0))
}

/// Durum metnine gore renk secimi.
fn durum_rengi(durum: &str) -> egui::Color32 {
    if durum.starts_with("bagli") || durum.starts_with("relay") {
        YESIL
    } else if durum.starts_with("hata") || durum.contains("basarisiz") {
        KIRMIZI
    } else {
        SOLUK
    }
}

impl eframe::App for Uzak {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        // kare geldi mi
        let gelen = self.son_kare.lock().unwrap().take();
        if let Some((ham, w, h)) = gelen {
            let ci = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &ham);
            match self.doku.as_mut() {
                Some(d) => d.set(ci, egui::TextureOptions::LINEAR),
                None => {
                    self.doku = Some(ctx.load_texture("uzak", ci, egui::TextureOptions::LINEAR));
                }
            }
            self.doku_no += 1;
            ctx.request_repaint();
        }

        // ---- ust bar ----
        let logo_id = kurt_doku(ctx, &mut self.logo);
        egui::TopBottomPanel::top("bar")
            .exact_height(58.0)
            .frame(
                egui::Frame::none()
                    .fill(YUZEY)
                    .inner_margin(egui::Margin::symmetric(16.0, 9.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    // kurt amblemi (kendi logomuz)
                    ui.add(
                        egui::Image::new((logo_id, egui::vec2(34.0, 34.0)))
                            .rounding(8.0),
                    );
                    ui.add_space(2.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("CYBERWOLF")
                                    .color(ALTIN)
                                    .size(16.0)
                                    .strong(),
                            );
                            ui.label(egui::RichText::new("DESK").color(METIN).size(16.0));
                        });
                        ui.label(
                            egui::RichText::new("SECURE REMOTE DESKTOP")
                                .color(SOLUK)
                                .size(8.5),
                        );
                    });

                    ui.add_space(22.0);
                    let durum = self.durum.lock().unwrap().clone();
                    let renk = durum_rengi(&durum);
                    ui.label(egui::RichText::new("●").color(renk).size(12.0));
                    ui.label(egui::RichText::new(&durum).color(renk).size(12.5));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(duz_buton("KES", KIRMIZI)).clicked() {
                            self.kes();
                        }
                        ui.add_space(12.0);
                        if let Some(d) = &self.doku {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{}x{}",
                                                d.size()[0],
                                                d.size()[1]
                                            ))
                                            .color(METIN)
                                            .size(11.5),
                                        );
                                    },
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} kare",
                                                self.doku_no
                                            ))
                                            .color(SOLUK)
                                            .size(9.5),
                                        );
                                    },
                                );
                            });
                        }
                    });
                });
            });
        // ince altin ayirici
        egui::TopBottomPanel::top("bar_cizgi")
            .exact_height(1.5)
            .frame(egui::Frame::none().fill(egui::Color32::from_rgba_unmultiplied(212, 175, 55, 90)))
            .show(ctx, |_ui| {});

        // ---- alt bar ----
        egui::TopBottomPanel::bottom("alt")
            .exact_height(34.0)
            .frame(
                egui::Frame::none()
                    .fill(YUZEY)
                    .inner_margin(egui::Margin::symmetric(14.0, 5.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(egui::RichText::new("AEAD").color(ALTIN).size(10.5).strong());
                    ui.label(
                        egui::RichText::new("ChaCha20-Poly1305")
                            .color(SOLUK)
                            .size(10.5),
                    );
                    ui.add_space(14.0);
                    ui.label(egui::RichText::new("|").color(SOLUK).size(10.5));
                    ui.add_space(14.0);
                    ui.label(
                        egui::RichText::new("CYBERWOLF SECURITY")
                            .color(ALTIN)
                            .size(10.0),
                    );
                    ui.label(
                        egui::RichText::new("cyberwolfsec.com  ·  EKSELANSS MAXTEAM")
                            .color(SOLUK)
                            .size(10.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("v{}", cwdesk_core::SURUM))
                                .color(SOLUK)
                                .size(10.5),
                        );
                    });
                });
            });

        // ---- orta: uzak ekran ----
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(ZEMIN).inner_margin(egui::Margin::same(6.0)))
            .show(ctx, |ui| {
                if let Some(d) = &self.doku {
                    let boyut = ui.available_size();
                    let cevap = ui.add(
                        egui::Image::new(d)
                            .fit_to_exact_size(boyut)
                            .sense(egui::Sense::click_and_drag()),
                    );
                    if cevap.hovered() || cevap.dragged() {
                        let (gw, gh) = (d.size()[0] as f32, d.size()[1] as f32);
                        if let Some(p) = cevap.hover_pos().or(cevap.interact_pointer_pos()) {
                            let x = (p.x / gw) as f64;
                            let y = (p.y / gh) as f64;
                            self.komut(format!(r#"{{"t":"m","x":{x:.4},"y":{y:.4}}}"#));
                        }
                        if ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary)) {
                            self.komut(r#"{"t":"c","b":"l","down":true}"#.into());
                        }
                        if ctx.input(|i| i.pointer.button_released(egui::PointerButton::Primary)) {
                            self.komut(r#"{"t":"c","b":"l","down":false}"#.into());
                        }
                        if ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Secondary)) {
                            self.komut(r#"{"t":"c","b":"r","down":true}"#.into());
                        }
                        if ctx.input(|i| i.pointer.button_released(egui::PointerButton::Secondary)) {
                            self.komut(r#"{"t":"c","b":"r","down":false}"#.into());
                        }
                        let (sx, sy) = ctx.input(|i| {
                            let mut sx = 0.0;
                            let mut sy = 0.0;
                            for e in &i.raw.events {
                                if let egui::Event::MouseWheel { delta, .. } = e {
                                    sx += delta.x;
                                    sy += delta.y;
                                }
                            }
                            (sx, sy)
                        });
                        if sx.abs() > 0.1 || sy.abs() > 0.1 {
                            self.komut(format!(
                                r#"{{"t":"s","dx":{},"dy":{}}}"#,
                                sx as i32, sy as i32
                            ));
                        }
                    }
                } else {
                    // bos durum: sade, ortalanmis
                    ui.vertical_centered(|ui| {
                        ui.add_space((ui.available_height() * 0.36).max(0.0));
                        ui.label(
                            egui::RichText::new("Goruntu yok")
                                .color(METIN)
                                .size(15.0),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(format!("{}:{}", self.hedef, self.port))
                                .color(SOLUK)
                                .size(12.0),
                        );
                        ui.add_space(16.0);
                        if ui.add(duz_buton("BAGLAN", ALTIN)).clicked() {
                            let (h, p) = (self.hedef.clone(), self.port);
                            self.baglan(&h, p);
                        }
                    });
                }
            });
    }
}


// ---------------------------------------------------------------- main

fn arg_al(args: &[String], ad: &str, varsayilan: &str) -> String {
    args.iter()
        .position(|a| a == ad)
        .and_then(|i| args.get(i + 1).cloned())
        .unwrap_or_else(|| varsayilan.to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        ana::calistir();
        return;
    }
    if args.len() < 2 {
        println!("CYBERWOLFDESK (Rust)");
        println!("  cwdesk relay  [--port 7900]                                kopru sunucusu");
        println!("  cwdesk server [--port 7777] [--fps 30] [--quality 70] [--scale 1.0]");
        println!("                [--relay <ip:port>] [--oda <kod>]              ekrani paylas");
        println!("  cwdesk client <host> [--port 7777] [--auto]");
        println!("                [--relay <ip:port>] [--oda <kod>]              baglan/goster");
        return;
    }
    match args[1].as_str() {
        "relay" | "kopru" => {
            let port: u16 = arg_al(&args, "--port", "7900").parse().unwrap_or(7900);
            relay(port);
        }
        "server" | "sunucu" => {
            let port: u16 = arg_al(&args, "--port", "7777").parse().unwrap_or(7777);
            let fps: u32 = arg_al(&args, "--fps", "30").parse().unwrap_or(30);
            let kalite: u8 = arg_al(&args, "--quality", "70").parse().unwrap_or(70);
            let olcek: f64 = arg_al(&args, "--scale", "1.0").parse().unwrap_or(1.0);
            let relay_adr = args
                .iter()
                .position(|a| a == "--relay")
                .and_then(|i| args.get(i + 1).cloned());
            let oda = arg_al(&args, "--oda", "");
            let anahtar = anahtar_al(&args);
            if args.iter().any(|a| a == "--upnp") {
                println!("[*] UPnP ile modemde port aciliyor...");
                kripto::upnp::port_ac(port, "CYBERWOLFDESK");
            }
            sunucu(port, fps, kalite, olcek, relay_adr, oda, anahtar);
        }
        "client" | "istemci" => {
            let hedef = args.get(2).cloned().unwrap_or_else(|| "127.0.0.1".into());
            let port: u16 = arg_al(&args, "--port", "7777").parse().unwrap_or(7777);
            let auto = args.iter().any(|a| a == "--auto");
            let relay_adr = args
                .iter()
                .position(|a| a == "--relay")
                .and_then(|i| args.get(i + 1).cloned());
            let oda = arg_al(&args, "--oda", "");
            let anahtar = anahtar_al(&args);
            let baslik = match &relay_adr {
                Some(r) => format!("CYBERWOLFDESK - relay {r} · oda {oda}"),
                None => format!("CYBERWOLFDESK - {hedef}:{port}"),
            };
            let secenek = eframe::NativeOptions {
                viewport: egui::ViewportBuilder::default()
                    .with_inner_size([1280.0, 800.0])
                    .with_title(baslik),
                ..Default::default()
            };
            let mut app = Uzak::yeni(hedef.clone(), port, auto);
            app.relay = relay_adr;
            app.oda = oda;
            app.anahtar = anahtar;
            if auto {
                app.baglan(&hedef, port);
            }
            let _ = eframe::run_native(
                "CYBERWOLFDESK",
                secenek,
                Box::new(move |cc| {
                    tema(&cc.egui_ctx);
                    Ok(Box::new(app))
                }),
            );
        }
        _ => eprintln!("bilinmeyen mod: {}", args[1]),
    }
}

/// --pin veya --anahtar parametresinden 32 baytlik anahtar uretir.
fn anahtar_al(args: &[String]) -> Option<[u8; 32]> {
    if let Some(pin) = args
        .iter()
        .position(|a| a == "--pin")
        .and_then(|i| args.get(i + 1))
    {
        println!("[*] PIN'den anahtar turetiliyor (200k tur)...");
        return Some(kripto::pin_anahtar(pin));
    }
    if let Some(hex) = args
        .iter()
        .position(|a| a == "--anahtar")
        .and_then(|i| args.get(i + 1))
    {
        match kripto::hex_anahtar(hex) {
            Some(a) => return Some(a),
            None => eprintln!("[!] --anahtar 64 karakter hex olmali"),
        }
    }
    None
}
