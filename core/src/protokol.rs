//! Cerceve protokolu: [4 bayt: u32 BE uzunluk][govde]
//!
//! Iki yonde de aynidir:
//!   sunucu -> istemci : JPEG karesi (veya sifreli hali)
//!   istemci -> sunucu : UTF-8 JSON komut (veya sifreli hali)

use std::io::{Read, Write};

/// Tek cerceve icin ust sinir (32 MB)
pub const TAVAN: usize = 32 * 1024 * 1024;

/// Govdeyi uzunluk onegiyle paketler.
pub fn paketle(veri: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(4 + veri.len());
    v.extend_from_slice(&(veri.len() as u32).to_be_bytes());
    v.extend_from_slice(veri);
    v
}

/// Tam `n` bayt okuyana kadar bekler; baglanti kapanirsa hata.
pub fn oku_tam<R: Read>(s: &mut R, n: usize) -> std::io::Result<Vec<u8>> {
    let mut buf = vec![0u8; n];
    let mut alinan = 0;
    while alinan < n {
        let r = s.read(&mut buf[alinan..])?;
        if r == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "baglanti kapandi",
            ));
        }
        alinan += r;
    }
    Ok(buf)
}

/// Bir cerceve okur (uzunluk onegi + govde).
pub fn kare_oku<R: Read>(s: &mut R) -> std::io::Result<Vec<u8>> {
    let bas = oku_tam(s, 4)?;
    let n = u32::from_be_bytes([bas[0], bas[1], bas[2], bas[3]]) as usize;
    if n == 0 || n > TAVAN {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "gecersiz uzunluk",
        ));
    }
    oku_tam(s, n)
}

/// Bir cerceve yazar.
pub fn kare_yaz<W: Write>(s: &mut W, govde: &[u8]) -> std::io::Result<()> {
    s.write_all(&paketle(govde))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn paket_oku_tur() {
        let govde = b"merhaba dunya";
        let paket = paketle(govde);
        let mut imlec = std::io::Cursor::new(paket);
        let geri = kare_oku(&mut imlec).unwrap();
        assert_eq!(geri, govde);
    }

    #[test]
    fn sifir_uzunluk_reddedilir() {
        let mut imlec = std::io::Cursor::new(vec![0u8, 0, 0, 0]);
        assert!(kare_oku(&mut imlec).is_err());
    }

    #[test]
    fn tavan_uzerinde_reddedilir() {
        let n = (TAVAN as u32 + 1).to_be_bytes();
        let mut imlec = std::io::Cursor::new(n.to_vec());
        assert!(kare_oku(&mut imlec).is_err());
    }
}
