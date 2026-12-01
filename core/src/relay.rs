//! Relay (NAT koprusu)
//!
//! Iki cihaz da modem arkasindaysa dogrudan baglanamaz. Relay disaridan
//! erisilebilir tek nokta olur ve iki tarafi oda kodu ile eslestirip
//! cift yonlu aktarim yapar. Uclar AEAD ile sifreledigi icin relay
//! icerigi goremez.
//!
//! El sikismasi (baglanan taraf tek satir yazar):
//!   RELAY <oda> host
//!   RELAY <oda> view

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

/// El sikismasi oneki
pub const ONEK: &str = "RELAY";

/// Oda anahtari: bos ise hata
pub fn oda_dogrula(oda: &str) -> Option<String> {
    let t = oda.trim();
    if t.is_empty() || t.len() > 64 {
        return None;
    }
    if !t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return None;
    }
    Some(t.to_string())
}

/// El sikismasi satirini uretir.
pub fn el_sikisma(oda: &str, rol: &str) -> String {
    format!("{ONEK} {oda} {rol}\n")
}

/// Baglandiktan sonra ilk satiri yazar (host/view).
pub fn el_sikisma_gonder(s: &mut TcpStream, oda: &str, rol: &str) -> std::io::Result<()> {
    s.write_all(el_sikisma(oda, rol).as_bytes())
}

/// Relay sunucusunu calistirir (bloklar).
pub fn calistir(port: u16) {
    println!("==============================================");
    println!(" CYBERWOLFDESK RELAY");
    println!(" dinle : 0.0.0.0:{port}");
    println!("==============================================");

    let listener = match TcpListener::bind(("0.0.0.0", port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("HATA: relay portu acilamadi: {e}");
            return;
        }
    };

    type Oda = (Option<TcpStream>, Option<TcpStream>);
    let odalar: Arc<Mutex<HashMap<String, Oda>>> = Arc::new(Mutex::new(HashMap::new()));

    for akis in listener.incoming() {
        let Ok(akis) = akis else { continue };
        let _ = akis.set_nodelay(true);
        let odalar = Arc::clone(&odalar);
        thread::spawn(move || {
            let mut oku = match akis.try_clone() {
                Ok(a) => BufReader::new(a),
                Err(_) => return,
            };
            let mut satir = String::new();
            if oku.read_line(&mut satir).is_err() || satir.is_empty() {
                return;
            }
            let p: Vec<&str> = satir.split_whitespace().collect();
            if p.len() < 3 || p[0] != ONEK {
                eprintln!("[!] gecersiz el sikismasi: {satir:?}");
                return;
            }
            let Some(oda) = oda_dogrula(p[1]) else {
                eprintln!("[!] gecersiz oda adi: {}", p[1]);
                return;
            };
            let rol = p[2].to_string();
            println!("[+] {rol} baglandi · oda={oda}");

            let (h, v) = {
                let mut m = odalar.lock().unwrap();
                let g = m.entry(oda.clone()).or_insert((None, None));
                if rol == "host" {
                    g.0 = akis.try_clone().ok();
                } else {
                    g.1 = akis.try_clone().ok();
                }
                (
                    g.0.as_ref().and_then(|s| s.try_clone().ok()),
                    g.1.as_ref().and_then(|s| s.try_clone().ok()),
                )
            };

            if let (Some(mut host), Some(mut view)) = (h, v) {
                println!("[=] oda eslesti, aktarim basliyor: {oda}");
                let mut h2 = match host.try_clone() {
                    Ok(x) => x,
                    Err(_) => return,
                };
                let mut v2 = match view.try_clone() {
                    Ok(x) => x,
                    Err(_) => return,
                };
                let t1 = thread::spawn(move || {
                    let _ = std::io::copy(&mut host, &mut v2);
                });
                let t2 = thread::spawn(move || {
                    let _ = std::io::copy(&mut view, &mut h2);
                });
                let _ = t1.join();
                let _ = t2.join();
                odalar.lock().unwrap().remove(&oda);
                println!("[-] oda kapandi: {oda}");
            }
        });
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn oda_kurallari() {
        assert_eq!(oda_dogrula("CYBER1").unwrap(), "CYBER1");
        assert!(oda_dogrula("").is_none());
        assert!(oda_dogrula("boşluk var").is_none());
        assert!(oda_dogrula(&"a".repeat(65)).is_none());
    }

    #[test]
    fn el_sikisma_bicimi() {
        assert_eq!(el_sikisma("ODA1", "host"), "RELAY ODA1 host\n");
    }
}
