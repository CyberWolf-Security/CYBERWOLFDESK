//! Fare/klavye komut modeli (istemci -> sunucu, UTF-8 JSON).
//!
//! Oransal koordinat kullanilir (0.0..1.0): istemci penceresi ile
//! uzak ekran cozunurlugu farkli olsa da dogru noktaya gider.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t")]
pub enum Komut {
    /// Fare hareketi (oransal)
    #[serde(rename = "m")]
    Hareket { x: f64, y: f64 },

    /// Tik: b = "l" | "r" | "m"
    #[serde(rename = "c")]
    Tik { b: String, down: bool },

    /// Kaydirma
    #[serde(rename = "s")]
    Kaydir { dx: i32, dy: i32 },

    /// Gizlilik modu: karsi ekran karartilir (kullanici ekrani gormez)
    #[serde(rename = "p")]
    Gizlilik { acik: bool },

    /// Ekran secimi (coklu monitor): 0, 1, 2...
    #[serde(rename = "e")]
    EkranSec { no: usize },

    /// Tus: tek karakter veya "enter"/"ctrl"/"shift"/...
    #[serde(rename = "k")]
    Tus { k: String, down: bool },

    /// Metin yaz
    #[serde(rename = "y")]
    Yaz { s: String },

    /// Baglanti kontrolu (tag "g": "p" Gizlilik ile cakisiyordu)
    #[serde(rename = "g")]
    Ping { ts: u64 },

    /// Ekran boyutu bildirimi (sunucu -> istemci yonunde kullanilir)
    #[serde(rename = "b")]
    Boyut { w: u32, h: u32 },

    /// Mobil terminal: uzak kabukta komut calistir (RCE — PIN + AEAD sart)
    #[serde(rename = "x")]
    Terminal { komut: String },

    /// Mobil terminal CIKTISI (host -> istemci geri kanali)
    #[serde(rename = "z")]
    TerminalCikti { s: String },

    /// Oyun kontrolcusu: analog eksenler (sol x/y, sag x/y), dugme maskesi, titresim
    #[serde(rename = "o")]
    Kol {
        /// sol_x, sol_y, sag_x, sag_y — her biri -1.0..1.0
        eksen: [f32; 4],
        /// basili dugmelerin bit maskesi
        dugme: u32,
        /// titresim siddeti 0..65535
        titre: u16,
    },
}

impl Komut {
    pub fn hareket(x: f64, y: f64) -> Self {
        Komut::Hareket {
            x: x.clamp(0.0, 1.0),
            y: y.clamp(0.0, 1.0),
        }
    }

    /// Mobil terminal komutu
    pub fn terminal(komut: impl Into<String>) -> Self {
        Komut::Terminal { komut: komut.into() }
    }

    /// Oyun kolu durumu
    pub fn kol(eksen: [f32; 4], dugme: u32, titre: u16) -> Self {
        Komut::Kol {
            eksen: [
                eksen[0].clamp(-1.0, 1.0),
                eksen[1].clamp(-1.0, 1.0),
                eksen[2].clamp(-1.0, 1.0),
                eksen[3].clamp(-1.0, 1.0),
            ],
            dugme,
            titre,
        }
    }

    pub fn sol_tik(down: bool) -> Self {
        Komut::Tik {
            b: "l".into(),
            down,
        }
    }

    pub fn json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn json_coz(s: &[u8]) -> Option<Self> {
        serde_json::from_slice(s).ok()
    }
}

/// Klavye tus adlarini platformdan bagimsiz ada cevirir.
pub fn tus_adi(ad: &str) -> String {
    match ad {
        "Return" | "Enter" | "KP_Enter" => "enter".into(),
        "BackSpace" => "backspace".into(),
        "Tab" | "ISO_Left_Tab" => "tab".into(),
        "space" => "space".into(),
        "Escape" | "Esc" => "esc".into(),
        "Up" => "up".into(),
        "Down" => "down".into(),
        "Left" => "left".into(),
        "Right" => "right".into(),
        "Delete" => "delete".into(),
        "Home" => "home".into(),
        "End" => "end".into(),
        "Prior" | "Page_Up" => "page_up".into(),
        "Next" | "Page_Down" => "page_down".into(),
        "Shift_L" | "Shift_R" => "shift".into(),
        "Control_L" | "Control_R" => "ctrl".into(),
        "Alt_L" | "Alt_R" => "alt".into(),
        "Super_L" | "Super_R" | "Meta_L" => "cmd".into(),
        diger => diger.to_string(),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn json_tur() {
        let k = Komut::hareket(0.25, 0.75);
        let j = k.json();
        assert_eq!(Komut::json_coz(j.as_bytes()).unwrap(), k);
    }

    #[test]
    fn koordinat_sinirlanir() {
        let k = Komut::hareket(-1.0, 2.0);
        match k {
            Komut::Hareket { x, y } => {
                assert_eq!(x, 0.0);
                assert_eq!(y, 1.0);
            }
            _ => panic!("beklenmeyen varyant"),
        }
    }

    #[test]
    fn tus_esleme() {
        assert_eq!(tus_adi("Return"), "enter");
        assert_eq!(tus_adi("Control_L"), "ctrl");
        assert_eq!(tus_adi("a"), "a");
    }

    #[test]
    fn gecersiz_json() {
        assert!(Komut::json_coz(b"bozuk").is_none());
    }
}
