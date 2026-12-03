//! Pano (clipboard) koprusu.
//!
//! Iki cihaz arasinda kopyala-yapistir. Masaustunde `arboard`, mobilde
//! platform katmani kullanilir. Pano metni degistiginde `oku()` farkli
//! deger dondurur; cagiran taraf TIP_PANO ile karsi tarafa yollar.

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod ic {
    use arboard::Clipboard;

    /// Pano erisimi. Ayni anda tek sahip olabilir, bu yuzden her
    /// islemde yeni bir tutamac acilir (X11'de baglanti ucuz degil ama
    /// guvenli; onbellek tutmak panoyu kilitler).
    pub struct Pano {
        son: Option<String>,
    }

    impl Pano {
        pub fn yeni() -> Self {
            Self { son: None }
        }

        /// Panodaki metni okur. Bos veya degismemisse `None`.
        pub fn oku_degisen(&mut self) -> Option<String> {
            let metin = match Clipboard::new() {
                Ok(mut c) => c.get_text().ok(),
                Err(_) => None,
            };
            match metin {
                Some(m) if !m.is_empty() && self.son.as_deref() != Some(m.as_str()) => {
                    self.son = Some(m.clone());
                    Some(m)
                }
                _ => None,
            }
        }

        /// Panoya metin yazar ve son degeri gunceller.
        pub fn yaz(&mut self, metin: &str) -> bool {
            if self.son.as_deref() == Some(metin) {
                return true;
            }
            match Clipboard::new() {
                Ok(mut c) => {
                    if c.set_text(metin.to_string()).is_ok() {
                        self.son = Some(metin.to_string());
                        true
                    } else {
                        false
                    }
                }
                Err(_) => false,
            }
        }
    }
}

#[cfg(any(target_os = "android", target_os = "ios"))]
mod ic {
    /// Mobilde pano platform katmanindan gelir; cekirdek bos tutar.
    pub struct Pano {
        son: Option<String>,
    }

    impl Pano {
        pub fn yeni() -> Self {
            Self { son: None }
        }
        pub fn oku_degisen(&mut self) -> Option<String> {
            None
        }
        pub fn yaz(&mut self, _metin: &str) -> bool {
            false
        }
    }
}

pub use ic::Pano;
