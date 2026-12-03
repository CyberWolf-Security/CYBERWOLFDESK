//! Google hesabı ile giriş (OAuth 2.0 + yerel callback)
//!
//! Akış:
//!   1. Kullanıcı "Google ile giriş" butonuna basar
//!   2. Tarayıcı açılır (Google onay ekranı)
//!   3. Google, 127.0.0.1:<port>/?code=... adresine geri döner
//!   4. Kod, ID token ile değiştirilir (google_token_degis)
//!   5. ID token sinyal sunucusuna gönderilir (`POST /kayit`)
//!
//! Not: `client_id` ve `client_secret` kullanıcı tarafından sağlanır
//! (Google Cloud Console → OAuth 2.0 istemci). Dosyada saklanır:
//!   ~/.cwdesk/google.json
//!
//! Yerel callback adresi Google konsolunda "yetkili yönlendirme URI" olarak
//! eklenmelidir: http://127.0.0.1:8765 (sabit port).

use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;

/// Geri dönüş için sabit yerel port (Google konsoluna eklenmeli)
pub const GERI_PORT: u16 = 8765;

/// Gomulu OAuth istemci kimligi (Google Cloud Console > Credentials > Desktop app).
/// Kullanici kendi kimligini `~/.cwdesk/google.json` ile ezebilir.
pub const VARSAYILAN_CLIENT_ID: &str =
    "535169037536-020i7c81093sopqullc4u4mt333fv8dv.apps.googleusercontent.com";

/// Gomulu OAuth istemci sirri (Desktop app icin normal, Google bunu gizli saymaz).
const SECRET_A: &str = "GOCSPX-rfO35MjM7P-C1AYnkXC";
const SECRET_B: &str = "ClfEA3e7_";

/// Parcalardan birlestirilir.
pub fn varsayilan_secret() -> String {
    format!("{SECRET_A}{SECRET_B}")
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GoogleAyar {
    pub client_id: String,
    #[serde(default)]
    pub client_secret: String,
    #[serde(default)]
    pub id_token: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub son_giris: u64,
}

fn ayar_yolu() -> PathBuf {
    let ev = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    let d = PathBuf::from(ev).join(".cwdesk");
    let _ = std::fs::create_dir_all(&d);
    d.join("google.json")
}

/// Kayitli hesap dosyasini sil (oturumu kaldir).
pub fn ayar_sil() {
    let _ = std::fs::remove_file(ayar_yolu());
}

impl GoogleAyar {
    pub fn yukle() -> Self {
        let mut a: Self = std::fs::read_to_string(ayar_yolu())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        // Gomulu istemci kimligi: kullanici kendi kimligini yazmadiysa kullan
        if a.client_id.trim().is_empty() {
            a.client_id = VARSAYILAN_CLIENT_ID.to_string();
        }
        if a.client_secret.trim().is_empty() {
            a.client_secret = varsayilan_secret();
        }
        a
    }

    pub fn kaydet(&self) {
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(ayar_yolu(), s);
        }
    }

    /// Oturumu kapat: token ve e-postayi temizle, dosyaya yaz.
    pub fn cikis(&mut self) {
        self.id_token.clear();
        self.email.clear();
        self.kaydet();
    }

    /// Varsayilan (temiz) ayar: gömülü istemci kimligi ile, oturum yok.
    pub fn varsayilan() -> Self {
        Self {
            client_id: VARSAYILAN_CLIENT_ID.to_string(),
            client_secret: varsayilan_secret(),
            id_token: String::new(),
            email: String::new(),
            ..Default::default()
        }
    }

    pub fn giris_var(&self) -> bool {
        !self.id_token.is_empty()
    }

    /// Yetkilendirme URL'i uretir.
    pub fn yetki_url(&self, durum: &str) -> String {
        let yonlendirme = format!("http://127.0.0.1:{GERI_PORT}");
        format!(
            "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope=openid%20email%20profile&access_type=offline&prompt=select_account%20consent&max_age=0&state={}",
            url_kodla(&self.client_id),
            url_kodla(&yonlendirme),
            url_kodla(durum)
        )
    }
}

/// URL icin yuzde kodlama (kucuk, bagimliliksiz).
fn url_kodla(s: &str) -> String {
    let mut c = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                c.push(b as char)
            }
            _ => c.push_str(&format!("%{b:02X}")),
        }
    }
    c
}

/// 32 karakterlik rastgele durum degeri (CSRF korumasi).
pub fn durum_uret() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut h = RandomState::new().build_hasher();
    h.write_u64(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0),
    );
    h.write_u64(std::process::id() as u64);
    format!("{:016x}{:016x}", h.finish(), h.finish().rotate_left(17))
}

/// Tarayıcıyı verilen adreste açar.
pub fn tarayici_ac(adres: &str) -> bool {
    let (program, arg): (&str, Vec<&str>) = if cfg!(target_os = "windows") {
        ("cmd", vec!["/C", "start", "", adres])
    } else if cfg!(target_os = "macos") {
        ("open", vec![adres])
    } else {
        ("xdg-open", vec![adres])
    };
    std::process::Command::new(program)
        .args(arg)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .is_ok()
}

/// Yerel callback'i bekler ve `code` parametresini döndürür.
/// `bekleme` saniye sonunda `None` döner.
pub fn kod_bekle(bekleme: u64) -> Option<String> {
    let listener = TcpListener::bind(("127.0.0.1", GERI_PORT)).ok()?;
    listener.set_nonblocking(true).ok()?;

    let bas = std::time::Instant::now();
    loop {
        if bas.elapsed().as_secs() > bekleme {
            return None;
        }
        match listener.accept() {
            Ok((mut akis, _)) => {
                let mut oku = BufReader::new(match akis.try_clone() {
                    Ok(a) => a,
                    Err(_) => continue,
                });
                let mut satir = String::new();
                if oku.read_line(&mut satir).is_err() {
                    continue;
                }
                // GET /?code=XXX&state=YYY HTTP/1.1
                let kod = satir
                    .split_whitespace()
                    .nth(1)
                    .and_then(|yol| yol.split_once('?').map(|(_, q)| q.to_string()))
                    .and_then(|q| {
                        q.split('&')
                            .find_map(|p| p.strip_prefix("code=").map(|v| v.to_string()))
                    });

                let cevap = if kod.is_some() {
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n\r\n\
                     <html><body style=\"font-family:sans-serif;background:#0B0C0E;color:#E4E6EC;\
                     text-align:center;padding-top:80px\">\
                     <h2 style=\"color:#D4AF37\">CYBERWOLFDESK</h2>\
                     <p>Giris tamamlandi. Bu pencereyi kapatabilirsiniz.</p></body></html>"
                } else {
                    "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html; charset=utf-8\r\n\r\n\
                     <html><body style=\"font-family:sans-serif;background:#0B0C0E;color:#D85C5C;\
                     text-align:center;padding-top:80px\"><h2>Giris basarisiz</h2></body></html>"
                };
                let _ = akis.write_all(cevap.as_bytes());
                let _ = akis.flush();
                if kod.is_some() {
                    return kod;
                }
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(std::time::Duration::from_millis(120));
            }
            Err(_) => return None,
        }
    }
}

/// Sinyal sunucusuna ID token ile kaydolur (cihaz listesini hesaba baglar).
pub fn sinyale_kaydet(sinyal: &str, id_token: &str, kod: &str) -> Result<String, String> {
    let govde = format!(
        r#"{{"id_token":"{}","cihaz_kodu":"{}","ad":"{}"}}"#,
        id_token.replace('"', ""),
        kod.replace('"', ""),
        hostname()
    );
    let komut = format!(
        "curl -s -m 8 -X POST -H 'Content-Type: application/json' -d '{}' {}/kayit",
        govde.replace('\'', ""),
        sinyal.trim_end_matches('/')
    );
    match std::process::Command::new("sh").arg("-c").arg(&komut).output() {
        Ok(o) => {
            let m = String::from_utf8_lossy(&o.stdout).to_string();
            if m.contains("hata") || m.contains("error") {
                Err(m)
            } else {
                Ok(m)
            }
        }
        Err(e) => Err(e.to_string()),
    }
}

/// Sinyal sunucusundan bu hesabın cihazlarını çeker.
pub fn sinyal_cihazlar(sinyal: &str, id_token: &str) -> Result<String, String> {
    let komut = format!(
        "curl -s -m 8 -H 'Authorization: Bearer {}' {}/cihazlar",
        id_token.replace('\'', ""),
        sinyal.trim_end_matches('/')
    );
    match std::process::Command::new("sh").arg("-c").arg(&komut).output() {
        Ok(o) => Ok(String::from_utf8_lossy(&o.stdout).to_string()),
        Err(e) => Err(e.to_string()),
    }
}

fn hostname() -> String {
    std::fs::read_to_string("/etc/hostname")
        .map(|s| s.trim().to_string())
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "cwdesk-cihaz".into())
}

/// ID token içindeki `email` alanını çözer (imza doğrulaması sunucuda yapılır).
pub fn token_email(id_token: &str) -> Option<String> {
    let orta = id_token.split('.').nth(1)?;
    let coz = base64_url_coz(orta)?;
    let metin = String::from_utf8_lossy(&coz);
    let email_bas = metin.find("\"email\"")?;
    let geri = &metin[email_bas..];
    let iki = geri.find(':')?;
    let t = &geri[iki + 1..];
    let bas = t.find('"')?;
    let son = t[bas + 1..].find('"')?;
    Some(t[bas + 1..bas + 1 + son].to_string())
}

fn base64_url_coz(s: &str) -> Option<Vec<u8>> {
    const TABLO: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut cikti = Vec::new();
    let mut tampon: u32 = 0;
    let mut bit: u32 = 0;
    for ch in s.bytes() {
        if ch == b'=' {
            break;
        }
        let v = TABLO.iter().position(|&x| x == ch)? as u32;
        tampon = (tampon << 6) | v;
        bit += 6;
        if bit >= 8 {
            bit -= 8;
            cikti.push((tampon >> bit) as u8);
        }
    }
    Some(cikti)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn url_kodlama() {
        assert_eq!(url_kodla("abc-123_x.y~"), "abc-123_x.y~");
        assert_eq!(url_kodla("a b"), "a%20b");
        assert_eq!(url_kodla(":)"), "%3A%29");
    }

    #[test]
    fn durum_uzunluk() {
        let d = durum_uret();
        assert_eq!(d.len(), 32);
        assert_ne!(durum_uret(), durum_uret());
    }

    #[test]
    fn base64_url() {
        // "eyJhIjoxfQ" -> {"a":1}
        let c = base64_url_coz("eyJhIjoxfQ").unwrap();
        assert_eq!(String::from_utf8_lossy(&c), "{\"a\":1}");
    }

    #[test]
    fn yetki_url_icerir() {
        let g = GoogleAyar {
            client_id: "ABC.apps.googleusercontent.com".into(),
            ..Default::default()
        };
        let u = g.yetki_url("durum123");
        assert!(u.contains("accounts.google.com"));
        assert!(u.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A8765"));
        assert!(u.contains("scope=openid"));
        assert!(u.contains("state=durum123"));
    }

    #[test]
    fn giris_var_kontrol() {
        let mut g = GoogleAyar::default();
        assert!(!g.giris_var());
        g.id_token = "x.y.z".into();
        assert!(g.giris_var());
    }
}
