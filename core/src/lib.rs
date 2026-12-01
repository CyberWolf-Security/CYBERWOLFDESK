//! CYBERWOLFDESK ortak cekirdek
//!
//! Tum platformlar (linux, windows, android, macos, ios) bu kutuphaneyi kullanir.
//!
//! - `protokol` : cerceve okuma/yazma ([4 bayt uzunluk][govde])
//! - `kripto`   : ChaCha20-Poly1305 AEAD + PIN'den anahtar turetme
//! - `komut`    : fare/klavye komut modeli (JSON)
//! - `relay`    : NAT koprusu (oda eslestirme)
//! - `upnp`     : modemde otomatik port acma

pub mod kripto;
pub mod komut;
pub mod protokol;
pub mod relay;
pub mod upnp;

pub use kripto::{anahtar_hex, hex_anahtar, pin_anahtar, Sifre};
pub use komut::Komut;
pub use protokol::{kare_oku, oku_tam, paketle, TAVAN};

/// Kutuphane surumu
pub const SURUM: &str = "1.1.0";

/// Protokol surumu (istemci/sunucu uyumu icin)
pub const PROTOKOL: u8 = 1;
