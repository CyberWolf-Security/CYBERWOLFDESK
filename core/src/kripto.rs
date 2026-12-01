//! Sifreleme: ChaCha20-Poly1305 (AEAD) + PIN'den anahtar turetme
//!
//! Cerceve bicimi: `[12 bayt nonce][sifreli govde + 16 bayt etiket]`
//! Nonce her yonde bagimsiz sayacla uretilir; boylece tek sokette
//! okuma ve yazma ayni anahtari guvenle kullanabilir.

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use sha2::{Digest, Sha256};

pub const NONCE_UZUNLUK: usize = 12;
pub const ETIKET_UZUNLUK: usize = 16;
/// Anahtar turetmede kullanilan tur sayisi
pub const TUR: usize = 200_000;

/// PIN'den 32 baytlik anahtar turetir (SHA-256 zinciri, yavaslatilmis).
pub fn pin_anahtar(pin: &str) -> [u8; 32] {
    let tuz = b"CYBERWOLFDESK-v1";
    let mut ozet = Sha256::new();
    ozet.update(tuz);
    ozet.update(pin.as_bytes());
    let mut cikti: [u8; 32] = ozet.finalize().into();
    for _ in 0..TUR {
        let mut o = Sha256::new();
        o.update(cikti);
        o.update(tuz);
        o.update(pin.as_bytes());
        cikti = o.finalize().into();
    }
    cikti
}

/// 64 karakter hex -> 32 bayt
pub fn hex_anahtar(hex: &str) -> Option<[u8; 32]> {
    let h = hex.trim();
    if h.len() != 64 {
        return None;
    }
    let mut c = [0u8; 32];
    for i in 0..32 {
        c[i] = u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(c)
}

/// 32 bayt -> 64 karakter hex
pub fn anahtar_hex(a: &[u8; 32]) -> String {
    a.iter().map(|b| format!("{b:02x}")).collect()
}

/// Rastgele anahtar (PIN'siz modda QR ile paylasmak icin).
pub fn rastgele_anahtar() -> [u8; 32] {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut c = [0u8; 32];
    for parca in c.chunks_mut(8) {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(parca.as_ptr() as usize as u64);
        h.write_u64(parca.len() as u64);
        parca.copy_from_slice(&h.finish().to_be_bytes());
    }
    c
}

/// Cerceve sifreleyici/cozucu.
pub struct Sifre {
    sifre: ChaCha20Poly1305,
    sayac: u64,
}

impl Sifre {
    pub fn yeni(anahtar: &[u8; 32]) -> Self {
        Self {
            sifre: ChaCha20Poly1305::new(Key::from_slice(anahtar)),
            sayac: 0,
        }
    }

    pub fn pin(pin: &str) -> Self {
        Self::yeni(&pin_anahtar(pin))
    }

    fn nonce(&mut self) -> [u8; NONCE_UZUNLUK] {
        let mut n = [0u8; NONCE_UZUNLUK];
        n[..8].copy_from_slice(&self.sayac.to_be_bytes());
        self.sayac = self.sayac.wrapping_add(1);
        n
    }

    pub fn sifrele(&mut self, govde: &[u8]) -> Vec<u8> {
        let n = self.nonce();
        match self.sifre.encrypt(Nonce::from_slice(&n), govde) {
            Ok(s) => {
                let mut v = Vec::with_capacity(NONCE_UZUNLUK + s.len());
                v.extend_from_slice(&n);
                v.extend_from_slice(&s);
                v
            }
            Err(_) => Vec::new(),
        }
    }

    pub fn coz(&mut self, paket: &[u8]) -> Option<Vec<u8>> {
        if paket.len() < NONCE_UZUNLUK + ETIKET_UZUNLUK {
            return None;
        }
        let n = &paket[..NONCE_UZUNLUK];
        let g = &paket[NONCE_UZUNLUK..];
        self.sifre.decrypt(Nonce::from_slice(n), g).ok()
    }

    /// Sifreli cerceveyi yazar: [4 bayt uzunluk][nonce+govde+etiket]
    pub fn yaz<W: std::io::Write>(&mut self, s: &mut W, govde: &[u8]) -> std::io::Result<()> {
        let paket = self.sifrele(govde);
        if paket.is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                "sifreleme basarisiz",
            ));
        }
        s.write_all(&crate::protokol::paketle(&paket))
    }

    /// Sifreli cerceveyi okur ve cozer.
    pub fn oku<R: std::io::Read>(&mut self, s: &mut R) -> std::io::Result<Vec<u8>> {
        let paket = crate::protokol::kare_oku(s)?;
        self.coz(&paket).ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "cozme basarisiz - yanlis PIN/anahtar",
            )
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn pin_ayni_anahtar() {
        assert_eq!(pin_anahtar("482913"), pin_anahtar("482913"));
        assert_ne!(pin_anahtar("482913"), pin_anahtar("999999"));
    }

    #[test]
    fn sifrele_coz() {
        let a = pin_anahtar("123456");
        let mut yazan = Sifre::yeni(&a);
        let mut okuyan = Sifre::yeni(&a);
        let paket = yazan.sifrele(b"gizli veri");
        assert_eq!(okuyan.coz(&paket).unwrap(), b"gizli veri");
    }

    #[test]
    fn yanlis_pin_cozmez() {
        let mut yazan = Sifre::pin("111111");
        let mut okuyan = Sifre::pin("222222");
        let paket = yazan.sifrele(b"gizli");
        assert!(okuyan.coz(&paket).is_none());
    }

    #[test]
    fn hex_tur() {
        let a = rastgele_anahtar();
        assert_eq!(hex_anahtar(&anahtar_hex(&a)).unwrap(), a);
    }
}
