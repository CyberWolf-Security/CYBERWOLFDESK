//! UPnP (IGD): modemde otomatik port acma.
//!
//! Basarisizlik olu degil — kullanici portu elle yonlendirebilir veya
//! relay uzerinden baglanir.

#[cfg(feature = "upnp")]
mod ic {
    /// Modemde TCP portu acmayi dener. Basarili olursa true.
    pub fn port_ac(port: u16, aciklama: &str) -> bool {
        match igd::search_gateway(Default::default()) {
            Ok(gw) => {
                let yerel = std::net::UdpSocket::bind("0.0.0.0:0").and_then(|s| {
                    s.connect("8.8.8.8:80")?;
                    s.local_addr()
                });
                let ip = match yerel {
                    Ok(a) => match a.ip() {
                        std::net::IpAddr::V4(v4) => v4,
                        _ => return false,
                    },
                    Err(_) => return false,
                };
                match gw.add_port(
                    igd::PortMappingProtocol::TCP,
                    port,
                    std::net::SocketAddrV4::new(ip, port),
                    3600,
                    aciklama,
                ) {
                    Ok(_) => {
                        println!("[+] UPnP: modemde {port}/TCP acildi ({ip})");
                        true
                    }
                    Err(e) => {
                        eprintln!("[!] UPnP port acilamadi: {e}");
                        false
                    }
                }
            }
            Err(e) => {
                eprintln!("[!] UPnP gateway yok: {e}");
                false
            }
        }
    }

    /// Acilan portu kapatir.
    pub fn port_kapat(port: u16) {
        if let Ok(gw) = igd::search_gateway(Default::default()) {
            let _ = gw.remove_port(igd::PortMappingProtocol::TCP, port);
        }
    }
}

#[cfg(feature = "upnp")]
pub use ic::{port_ac, port_kapat};

/// upnp ozelligi kapali oldugunda cagrilar guvenle false doner.
#[cfg(not(feature = "upnp"))]
pub fn port_ac(_port: u16, _aciklama: &str) -> bool {
    eprintln!("[i] UPnP destegi bu derlemede kapali (feature = \"upnp\")");
    false
}

#[cfg(not(feature = "upnp"))]
pub fn port_kapat(_port: u16) {}
