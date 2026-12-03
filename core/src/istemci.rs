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

/// Cerceve tipleri (ilk bayt).
pub const TIP_KOMUT: u8 = 0x01;
pub const TIP_KARE: u8 = 0x02;
pub const TIP_DOSYA: u8 = 0x03;
pub const TIP_PANO: u8 = 0x04;
pub const TIP_BOYUT: u8 = 0x05;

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

    /// Karsi tarafa komut gonderir: [TIP_KOMUT][json]
    pub fn komut(&mut self, k: &Komut) -> std::io::Result<()> {
        let mut govde = Vec::with_capacity(1 + k.json().len());
        govde.push(TIP_KOMUT);
        govde.extend_from_slice(k.json().as_bytes());
        self.sifre.yaz(&mut self.akis, &govde)
    }

    /// Karsidan gelen cerceveyi cozer (bloklar).
    pub fn al(&mut self) -> std::io::Result<Vec<u8>> {
        let govde = self.sifre.oku(&mut self.akis)?;
        if govde.len() < 2 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "bos cerceve",
            ));
        }
        Ok(govde)
    }

    /// Karsidan gelen cerceveyi tipiyle birlikte cozer.
    pub fn al_tipli(&mut self) -> std::io::Result<(u8, Vec<u8>)> {
        let govde = self.al()?;
        Ok((govde[0], govde[1..].to_vec()))
    }

    /// Karsidan geleni komut olarak dener (kare gelirse None).
    pub fn komut_al(&mut self) -> std::io::Result<Option<Komut>> {
        let (tip, govde) = self.al_tipli()?;
        if tip != TIP_KOMUT {
            return Ok(None);
        }
        Ok(Komut::json_coz(&govde))
    }

    /// Soketi bloklamasiz yapar (tek thread'de oku+yaz icin).
    pub fn bloklama(&mut self, acik: bool) -> std::io::Result<()> {
        self.akis.set_nonblocking(acik)
    }

    /// Ham veri gonderir: [tip][govde]. Tip: TIP_KARE / TIP_DOSYA / TIP_PANO.
    pub fn veri(&mut self, tip: u8, govde: &[u8]) -> std::io::Result<()> {
        let mut paket = Vec::with_capacity(1 + govde.len());
        paket.push(tip);
        paket.extend_from_slice(govde);
        self.sifre.yaz(&mut self.akis, &paket)
    }
}
