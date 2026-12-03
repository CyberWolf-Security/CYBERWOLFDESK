//! CYBERWOLFDESK ortak cekirdek
//!
//! Tum platformlar (linux, windows, android, macos, ios) bu kutuphaneyi kullanir.
//!
//! - `protokol` : cerceve okuma/yazma ([4 bayt uzunluk][govde])
//! - `kripto`   : ChaCha20-Poly1305 AEAD + PIN'den anahtar turetme
//! - `komut`    : fare/klavye komut modeli (JSON)
//! - `relay`    : NAT koprusu (oda eslestirme)
//! - `istemci`  : relay istemcisi (oda=kod, sifreli komut kanali)
//! - `host`     : gelen komutlari uygular (fare/klavye) + ekran JPEG
//! - `upnp`     : modemde otomatik port acma
//! - `pano`     : iki cihaz arasinda kopyala-yapistir koprusu
//! - `wol`      : Wake-on-LAN (kapali cihazi acma)

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub mod host;
pub mod istemci;
pub mod pano;
pub mod kripto;
pub mod komut;
pub mod protokol;
pub mod relay;
pub mod upnp;
pub mod wol;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub use host::Host;
pub use istemci::Istemci;
pub use pano::Pano;
pub use kripto::{anahtar_hex, hex_anahtar, pin_anahtar, Sifre};
pub use komut::Komut;
pub use protokol::{kare_oku, oku_tam, paketle, TAVAN};

/// Kutuphane surumu
pub const SURUM: &str = "1.1.0";

/// Protokol surumu (istemci/sunucu uyumu icin)
pub const PROTOKOL: u8 = 1;
