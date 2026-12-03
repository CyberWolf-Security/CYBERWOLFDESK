//! Relay istemcisi: oda (=cihaz kodu) uzerinden karsiya baglanir.
//!
//! Akis:
//!   1. `baglan(relay, port, oda, rol)` -> TCP + el sikisma
//!   2. `komut(&Komut)` -> ChaCha20 AEAD ile sifreli cerceve yazar
//!   3. `al()` -> karsidan gelen sifreli cerceveyi cozer
//!
//! Rol: `viewer` (kontrol eden) veya `host` (kontrol edilen).

use std::io::Write;
use std::net::TcpStream;

use crate::kripto::Sifre;
use crate::komut::Komut;
use crate::relay::{el_sikisma_gonder, oda_dogrula};

/// Bagli istemci kanali.
pub struct Istemci {
    akis: TcpStream,
    sifre: Sifre,
    oda: String,
    rol: String,
}

impl Istemci {
    /// Relay'e baglanir ve el sikismasini gonderir.
    pub fn baglan(relay: &str, port: u16, oda: &str, rol: &str) -> std::io::Result<Self> {
        let kod = oda_dogrula(oda).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "gecersiz oda kodu")
        })?;
        let mut akis = TcpStream::connect((relay, port))?;
        let _ = akis.set_nodelay(true);
        el_sikisma_gonder(&mut akis, &kod, rol)?;
        akis.flush()?;
        let sifre = Sifre::pin(&kod);
        Ok(Self {
            akis,
            sifre,
            oda: kod,
            rol: rol.to_string(),
        })
    }

    pub fn oda(&self) -> &str {
        &self.oda
    }

    pub fn rol(&self) -> &str {
        &self.rol
    }

    /// Karsi tarafa komut gonderir (sifreli cerceve).
    pub fn komut(&mut self, k: &Komut) -> std::io::Result<()> {
        self.sifre.yaz(&mut self.akis, k.json().as_bytes())
    }

    /// Karsidan gelen cerceveyi cozer (bloklar).
    pub fn al(&mut self) -> std::io::Result<Vec<u8>> {
        self.sifre.oku(&mut self.akis)
    }

    /// Karsidan gelen komutu cozer.
    pub fn komut_al(&mut self) -> std::io::Result<Option<Komut>> {
        let ham = self.al()?;
        Ok(Komut::json_coz(&ham))
    }

    /// Soketi bloklamasiz yapar (tek thread'de oku+yaz icin).
    pub fn bloklama(&mut self, acik: bool) -> std::io::Result<()> {
        self.akis.set_nonblocking(acik)
    }

    /// Ham veri gonderir (ekran karesi, dosya parcasi, pano metni).
    pub fn veri(&mut self, govde: &[u8]) -> std::io::Result<()> {
        self.sifre.yaz(&mut self.akis, govde)
    }
}
