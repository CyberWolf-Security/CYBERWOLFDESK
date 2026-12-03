//! CYBERWOLFDESK — Android çekirdek (JNI)
//!
//! Android'de ekran yakalama ve dokunma enjeksiyonu Kotlin tarafında
//! (MediaProjection + AccessibilityService) yapılır. Bu kütüphane ağ
//! katmanını sağlar: relay bağlantısı, AEAD şifreleme, çerçeve protokolü.
//!
//! Kotlin tarafından çağrılan C ABI fonksiyonları:
//!   cwdesk_surum()            -> sürüm metni
//!   cwdesk_pin_anahtar(pin)   -> 64 karakter hex anahtar (bellek ayırır)
//!   cwdesk_metin_bosalt(p)    -> ayrılan belleği serbest bırakır
//!
//! Akış (Kotlin):
//!   1. MediaProjection ile kare al → JPEG
//!   2. `cwdesk_sifrele(anahtar_hex, jpeg, uzunluk)` → sifreli paket
//!   3. TCP ile relay/sunucuya yaz

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};

/// Sürüm metnini döndürür (statik, serbest bırakma gerekmez).
#[no_mangle]
pub extern "C" fn cwdesk_surum() -> *const c_char {
    static SURUM: &[u8] = b"1.1.0\0";
    SURUM.as_ptr() as *const c_char
}

/// PIN'den 32 baytlık anahtar türetir, 64 karakter hex olarak döndürür.
/// Dönen belleği `cwdesk_metin_bosalt` ile serbest bırakın.
#[no_mangle]
pub extern "C" fn cwdesk_pin_anahtar(pin: *const c_char) -> *mut c_char {
    if pin.is_null() {
        return std::ptr::null_mut();
    }
    let pin = unsafe { CStr::from_ptr(pin) };
    let pin = match pin.to_str() {
        Ok(p) => p,
        Err(_) => return std::ptr::null_mut(),
    };
    let anahtar = cwdesk_core::pin_anahtar(pin);
    let hex = cwdesk_core::anahtar_hex(&anahtar);
    match CString::new(hex) {
        Ok(c) => c.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// `cwdesk_pin_anahtar`/`cwdesk_sifrele` tarafından ayrılan metni serbest bırakır.
#[no_mangle]
pub extern "C" fn cwdesk_metin_bosalt(p: *mut c_char) {
    if !p.is_null() {
        unsafe {
            let _ = CString::from_raw(p);
        }
    }
}

/// JPEG karesini AEAD ile şifreler; şifreli paketi ve uzunluğunu döndürür.
/// Dönen belleği `cwdesk_veri_bosalt` ile serbest bırakın.
#[no_mangle]
pub extern "C" fn cwdesk_sifrele(
    anahtar_hex: *const c_char,
    veri: *const u8,
    uzunluk: c_int,
    cikti_uzunluk: *mut c_int,
) -> *mut u8 {
    if anahtar_hex.is_null() || veri.is_null() || uzunluk <= 0 || cikti_uzunluk.is_null() {
        return std::ptr::null_mut();
    }
    let hex = unsafe { CStr::from_ptr(anahtar_hex) };
    let Some(hex) = hex.to_str().ok() else {
        return std::ptr::null_mut();
    };
    let Some(anahtar) = cwdesk_core::hex_anahtar(hex) else {
        return std::ptr::null_mut();
    };
    let govde = unsafe { std::slice::from_raw_parts(veri, uzunluk as usize) };
    let mut sifre = cwdesk_core::Sifre::yeni(&anahtar);
    let paket = cwdesk_core::protokol::paketle(&sifre.sifrele(govde));
    if paket.is_empty() {
        return std::ptr::null_mut();
    }
    let n = paket.len();
    let mut kutu = paket.into_boxed_slice();
    let p = kutu.as_mut_ptr();
    std::mem::forget(kutu);
    unsafe {
        *cikti_uzunluk = n as c_int;
    }
    p
}

/// Şifreli paketi çözer (sunucudan gelen kare).
#[no_mangle]
pub extern "C" fn cwdesk_coz(
    anahtar_hex: *const c_char,
    veri: *const u8,
    uzunluk: c_int,
    cikti_uzunluk: *mut c_int,
) -> *mut u8 {
    if anahtar_hex.is_null() || veri.is_null() || uzunluk <= 0 || cikti_uzunluk.is_null() {
        return std::ptr::null_mut();
    }
    let hex = unsafe { CStr::from_ptr(anahtar_hex) };
    let Some(hex) = hex.to_str().ok() else {
        return std::ptr::null_mut();
    };
    let Some(anahtar) = cwdesk_core::hex_anahtar(hex) else {
        return std::ptr::null_mut();
    };
    let paket = unsafe { std::slice::from_raw_parts(veri, uzunluk as usize) };
    let mut sifre = cwdesk_core::Sifre::yeni(&anahtar);
    let Some(govde) = sifre.coz(&paket[4..]) else {
        return std::ptr::null_mut();
    };
    let n = govde.len();
    let mut kutu = govde.into_boxed_slice();
    let p = kutu.as_mut_ptr();
    std::mem::forget(kutu);
    unsafe {
        *cikti_uzunluk = n as c_int;
    }
    p
}

/// `cwdesk_sifrele`/`cwdesk_coz` tarafından ayrılan veriyi serbest bırakır.
#[no_mangle]
pub extern "C" fn cwdesk_veri_bosalt(p: *mut u8, uzunluk: c_int) {
    if !p.is_null() && uzunluk > 0 {
        unsafe {
            let _ = Vec::from_raw_parts(p, uzunluk as usize, uzunluk as usize);
        }
    }
}

/// Android log'una yazar (Kotlin tarafından hata ayıklama için).
#[no_mangle]
pub extern "C" fn cwdesk_log(seviye: c_int, mesaj: *const c_char) {
    if mesaj.is_null() {
        return;
    }
    let m = unsafe { CStr::from_ptr(mesaj) }.to_string_lossy();
    match seviye {
        0 => log::error!("{m}"),
        1 => log::warn!("{m}"),
        2 => log::info!("{m}"),
        _ => log::debug!("{m}"),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn pin_anahtar_uretir() {
        let pin = CString::new("482913").unwrap();
        let p = cwdesk_pin_anahtar(pin.as_ptr());
        assert!(!p.is_null());
        let hex = unsafe { CStr::from_ptr(p) }.to_str().unwrap().to_string();
        assert_eq!(hex.len(), 64);
        cwdesk_metin_bosalt(p);
    }

    #[test]
    fn sifrele_coz_tur() {
        let pin = CString::new("123456").unwrap();
        let hex_p = cwdesk_pin_anahtar(pin.as_ptr());
        let veri = b"jpeg sahte veri";
        let mut n: c_int = 0;
        let sifreli = cwdesk_sifrele(hex_p, veri.as_ptr(), veri.len() as c_int, &mut n);
        assert!(!sifreli.is_null() && n > 0);
        let mut m: c_int = 0;
        let cozulen = cwdesk_coz(hex_p, sifreli, n, &mut m);
        assert!(!cozulen.is_null());
        let geri = unsafe { std::slice::from_raw_parts(cozulen, m as usize) };
        assert_eq!(geri, veri);
        cwdesk_veri_bosalt(sifreli, n);
        cwdesk_veri_bosalt(cozulen, m);
        cwdesk_metin_bosalt(hex_p);
    }
}

// ============================================================
// JNI sarmalayicilari — Kotlin `external fun` bu adlari arar.
// C ABI fonksiyonlari dogrudan JNI'den cagrilamaz; ad eslesmesi sart:
//   Java_<paket>_<Sinif>_<metot>
// ============================================================
#[cfg(target_os = "android")]
mod jni_sarmal {
    use super::*;
    use jni::objects::{JObject, JString};
    use jni::sys::jstring;
    use jni::JNIEnv;

    /// MainActivity.cwdeskSurum(): String
    #[no_mangle]
    pub extern "system" fn Java_sec_cyberwolf_desk_MainActivity_cwdeskSurum(
        env: JNIEnv,
        _nesne: JObject,
    ) -> jstring {
        match env.new_string("1.1.0") {
            Ok(s) => s.into_raw(),
            Err(_) => std::ptr::null_mut(),
        }
    }

    /// MainActivity.cwdeskPinAnahtar(pin: String): String
    #[no_mangle]
    pub extern "system" fn Java_sec_cyberwolf_desk_MainActivity_cwdeskPinAnahtar(
        mut env: JNIEnv,
        _nesne: JObject,
        pin: JString,
    ) -> jstring {
        let pin_metin: String = match env.get_string(&pin) {
            Ok(s) => s.into(),
            Err(_) => return std::ptr::null_mut(),
        };
        let anahtar = cwdesk_core::pin_anahtar(&pin_metin);
        let hex = cwdesk_core::anahtar_hex(&anahtar);
        match env.new_string(hex) {
            Ok(s) => s.into_raw(),
            Err(_) => std::ptr::null_mut(),
        }
    }
}
