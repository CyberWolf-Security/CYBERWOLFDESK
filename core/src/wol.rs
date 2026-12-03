//! Wake-on-LAN: kapali bir cihazi MAC adresine sihirli paket yollayarak acar.
//!
//! Paket: 6 bayt 0xFF + 16 kez tekrarlanan 6 baytlik MAC (toplam 102 bayt).
//! UDP 9 (veya 7) portuna broadcast gonderilir.

use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};

/// MAC adresini "AA:BB:CC:DD:EE:FF" veya "AABBCCDDEEFF" biciminden cozer.
pub fn mac_coz(metin: &str) -> Option<[u8; 6]> {
    let temiz: String = metin.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if temiz.len() != 12 {
        return None;
    }
    let mut m = [0u8; 6];
    for i in 0..6 {
        m[i] = u8::from_str_radix(&temiz[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(m)
}

/// Sihirli paketi uretir.
pub fn paket(mac: [u8; 6]) -> Vec<u8> {
    let mut p = Vec::with_capacity(102);
    p.extend_from_slice(&[0xFF; 6]);
    for _ in 0..16 {
        p.extend_from_slice(&mac);
    }
    p
}

/// Sihirli paketi yollar. `yayin` genelde "255.255.255.255:9".
pub fn gonder(mac: [u8; 6], yayin: &str) -> std::io::Result<()> {
    let hedef: SocketAddrV4 = yayin
        .parse()
        .unwrap_or_else(|_| SocketAddrV4::new(Ipv4Addr::BROADCAST, 9));
    let s = UdpSocket::bind("0.0.0.0:0")?;
    s.set_broadcast(true)?;
    s.send_to(&paket(mac), hedef)?;
    Ok(())
}
