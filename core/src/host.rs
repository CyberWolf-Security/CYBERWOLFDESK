//! Host tarafi: karşi cihazdan gelen komutlari UYGULAR ve ekrani gonderir.
//!
//! - `uygula(&Komut)` : fare hareketi / tik / kaydirma / tus / metin
//! - `ekran_jpeg()`   : birincil ekranin JPEG karesi (kalite ayarli)
//!
//! Fare/klavye icin `enigo`, ekran yakalama icin `xcap` kullanilir.

use crate::komut::Komut;

/// Host tarafi kontrolcu.
pub struct Host {
    enigo: enigo::Enigo,
    ekran: usize,
    kalite: u8,
    monitor: Option<xcap::Monitor>,
    gizli: bool,
    /// Mobil terminal: son komutun ciktisi (istemci `terminal_son_al()` ile ceker)
    terminal_son: Option<String>,
    /// Oyun kolu: bir onceki dugme maskesi (yalniz degisenler uygulanir)
    kol_dugme: u32,
}

impl Host {
    /// Yeni host olusturur (birincil ekran, JPEG kalite 60).
    pub fn yeni() -> Result<Self, String> {
        let enigo = enigo::Enigo::new(&enigo::Settings::default())
            .map_err(|e| format!("enigo baslatilamadi: {e:?}"))?;
        Ok(Self {
            enigo,
            ekran: 0,
            monitor: None,
            gizli: false,
            kalite: 45,
            terminal_son: None,
            kol_dugme: 0,
        })
    }

    /// Mobil terminal: bekleyen ciktiyi alir (bir kez).
    pub fn terminal_son_al(&mut self) -> Option<String> {
        self.terminal_son.take()
    }

    pub fn kalite_ayarla(&mut self, k: u8) {
        self.kalite = k.clamp(20, 95);
    }

    /// Karsidan gelen komutu uygular.
    pub fn uygula(&mut self, k: &Komut) {
        // MOBIL TERMINAL: uzak kabukta komut calistir.
        // Guvenlik: bu kanal yalnizca PIN + AEAD sifreli oturumda acilir;
        // komut host kullanicisinin yetkisiyle calisir (tam RCE).
        if let Komut::Terminal { komut } = k {
            const SINIR: usize = 64 * 1024;
            let cikti = match std::process::Command::new("sh")
                .arg("-c")
                .arg(komut)
                .output()
            {
                Ok(o) => {
                    let mut v = String::from_utf8_lossy(&o.stdout).to_string();
                    let hata = String::from_utf8_lossy(&o.stderr);
                    if !hata.is_empty() {
                        v.push_str("\n[stderr] ");
                        v.push_str(&hata);
                    }
                    if v.is_empty() {
                        v = format!("(cikti yok, kod {})", o.status.code().unwrap_or(-1));
                    }
                    v
                }
                Err(e) => format!("calistirilamadi: {e}"),
            };
            self.terminal_son = Some(if cikti.len() > SINIR {
                let mut c = cikti;
                c.truncate(SINIR);
                c.push_str("\n...(kirpildi)");
                c
            } else {
                cikti
            });
            return;
        }

        // OYUN KOLU: eksen[0..2]=sol x/y, eksen[2..4]=sag x/y; dugme bit maskesi
        if let Komut::Kol { eksen, dugme, titre } = k {
            let (ex, ey) = (eksen[0], eksen[1]);
            // olu bolge: titremeyi engelle
            if ex.abs() > 0.08 || ey.abs() > 0.08 {
                if let Ok((gw, gh)) = self.boyut() {
                    let adim_x = (ex as f64 * gw as f64 * 0.012) as i32;
                    let adim_y = (ey as f64 * gh as f64 * 0.012) as i32;
                    if adim_x != 0 || adim_y != 0 {
                        let _ = self.enigo.move_mouse(adim_x, adim_y, enigo::Coordinate::Rel);
                    }
                }
            }
            // dugme gecisleri (bit0 = A/sol tik, bit1 = B/sag tik)
            let degisen = self.kol_dugme ^ dugme;
            if degisen & 1 != 0 {
                let yon = if dugme & 1 != 0 { enigo::Direction::Press } else { enigo::Direction::Release };
                let _ = self.enigo.button(enigo::Button::Left, yon);
            }
            if degisen & 2 != 0 {
                let yon = if dugme & 2 != 0 { enigo::Direction::Press } else { enigo::Direction::Release };
                let _ = self.enigo.button(enigo::Button::Right, yon);
            }
            let _ = titre; // titresim: platform destegi eklenince baglanacak
            self.kol_dugme = *dugme;
            return;
        }

        // gizlilik modu ve monitor secimi fare/klavye komutu degil
        if let Komut::Gizlilik { acik } = k {
            self.gizli = *acik;
            return;
        }
        if let Komut::EkranSec { no } = k {
            self.ekran = *no;
            self.monitor = None; // yeniden secilecek
            return;
        }

        use enigo::{Button, Coordinate, Direction, Keyboard, Mouse};
        match k {
            Komut::Hareket { x, y } => {
                // oransal -> piksel (ekran boyutuna gore)
                if let Ok(boyut) = self.boyut() {
                    let px = (x.clamp(0.0, 1.0) * boyut.0 as f64) as i32;
                    let py = (y.clamp(0.0, 1.0) * boyut.1 as f64) as i32;
                    let _ = self.enigo.move_mouse(px, py, Coordinate::Abs);
                }
            }
            Komut::Tik { b, down } => {
                let btn = match b.as_str() {
                    "r" => Button::Right,
                    "m" => Button::Middle,
                    _ => Button::Left,
                };
                let yon = if *down {
                    Direction::Press
                } else {
                    Direction::Release
                };
                let _ = self.enigo.button(btn, yon);
            }
            Komut::Kaydir { dx, dy } => {
                if *dy != 0 {
                    let miktar = if *dy > 0 { -1 } else { 1 };
                    let _ = self.enigo.scroll(miktar, enigo::Axis::Vertical);
                }
                if *dx != 0 {
                    let miktar = if *dx > 0 { -1 } else { 1 };
                    let _ = self.enigo.scroll(miktar, enigo::Axis::Horizontal);
                }
            }
            Komut::Tus { k, down } => {
                if let Some(t) = tus_coz(k) {
                    let yon = if *down {
                        Direction::Press
                    } else {
                        Direction::Release
                    };
                    let _ = self.enigo.key(t, yon);
                }
            }
            Komut::Yaz { s } => {
                let _ = self.enigo.text(s);
            }
            Komut::Ping { .. } | Komut::Boyut { .. } => {}
            _ => {}
        }
    }

    /// Birincil ekranin piksel boyutu (genislik, yukseklik).
    pub fn boyut(&mut self) -> Result<(u32, u32), String> {
        // xcap API'si platforma gore farkli tip donduruyor; goruntuden olcelim.
        if self.monitor.is_none() {
            let ekranlar = xcap::Monitor::all().map_err(|e| format!("ekran yok: {e:?}"))?;
            self.monitor = ekranlar.into_iter().nth(self.ekran);
        }
        let m = self.monitor.as_ref().ok_or_else(|| "ekran bulunamadi".to_string())?;
        let img = m.capture_image().map_err(|e| format!("yakalama: {e:?}"))?;
        Ok((img.width(), img.height()))
    }

    /// Ekranin JPEG karesi (kalite `self.kalite`).
    /// Monitor bir kez alinip saklanir — her karede `Monitor::all()` pahaliydi.
    pub fn ekran_jpeg(&mut self) -> Result<Vec<u8>, String> {
        if self.monitor.is_none() {
            let ekranlar = xcap::Monitor::all().map_err(|e| format!("ekran yok: {e:?}"))?;
            let m = ekranlar
                .into_iter()
                .nth(self.ekran)
                .ok_or_else(|| "ekran bulunamadi".to_string())?;
            self.monitor = Some(m);
        }
        if self.gizli {
            // gizlilik modu: karsi tarafa bos/siyah kare
            let mut buf: Vec<u8> = Vec::new();
            let siyah = image::RgbImage::from_pixel(16, 16, image::Rgb([0, 0, 0]));
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(
                std::io::Cursor::new(&mut buf),
                45,
            );
            enc.encode_image(&siyah).map_err(|e| format!("jpeg: {e:?}"))?;
            return Ok(buf);
        }
        let m = self.monitor.as_ref().unwrap();
        let img = m.capture_image().map_err(|e| format!("yakalama: {e:?}"))?;

        // olcek: cok buyuk ekranlari kucult (bant tasarrufu)
        let (gw, gh) = (img.width(), img.height());
        let en_fazla = 1280u32;
        let gorsel = if gw > en_fazla {
            let oran = en_fazla as f64 / gw as f64;
            let yh = (gh as f64 * oran) as u32;
            image::imageops::resize(
                &img,
                en_fazla,
                yh.max(1),
                image::imageops::FilterType::Triangle,
            )
        } else {
            img
        };

        let mut buf: Vec<u8> = Vec::new();
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(
            std::io::Cursor::new(&mut buf),
            self.kalite,
        );
        enc.encode_image(&gorsel)
            .map_err(|e| format!("jpeg: {e:?}"))?;
        Ok(buf)
    }
}

/// Komut adini enigo tusuna cevirir.
fn tus_coz(ad: &str) -> Option<enigo::Key> {
    use enigo::Key;
    Some(match ad {
        "enter" | "Return" => Key::Return,
        "tab" => Key::Tab,
        "space" => Key::Space,
        "backspace" => Key::Backspace,
        "escape" | "Escape" => Key::Escape,
        "delete" | "Delete" => Key::Delete,
        "up" => Key::UpArrow,
        "down" => Key::DownArrow,
        "left" => Key::LeftArrow,
        "right" => Key::RightArrow,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        "ctrl" | "Control_L" => Key::Control,
        "shift" | "Shift_L" => Key::Shift,
        "alt" | "Alt_L" => Key::Alt,
        "meta" | "Super_L" => Key::Meta,
        tek if tek.chars().count() == 1 => Key::Unicode(tek.chars().next()?),
        _ => return None,
    })
}
