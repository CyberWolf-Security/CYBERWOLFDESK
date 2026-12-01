//! CYBERWOLFDESK — iOS çekirdek
//!
//! Statik kütüphane olarak derlenir (`libcwdesk_ios.a`) ve SwiftUI
//! uygulamasına bağlanır. iOS'ta ekran yakalama (ReplayKit) ve dokunma
//! (sadece kendi uygulama penceresi) Apple kısıtlarına tabidir: başka
//! uygulamanın ekranını izlemek ReplayKit yayını ile mümkündür.
//!
//! Swift tarafından çağrılan C fonksiyonları Android ile aynıdır:
//!   cwdesk_surum()
//!   cwdesk_pin_anahtar(pin)
//!   cwdesk_sifrele(...)
//!   cwdesk_coz(...)
//!   cwdesk_metin_bosalt / cwdesk_veri_bosalt

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};

#[no_mangle]
pub extern "C" fn cwdesk_surum() -> *const c_char {
    static SURUM: &[u8] = b"1.1.0-ios\0";
    SURUM.as_ptr() as *const c_char
}

#[no_mangle]
pub extern "C" fn cwdesk_pin_anahtar(pin: *const c_char) -> *mut c_char {
    if pin.is_null() {
        return std::ptr::null_mut();
    }
    let Ok(pin) = (unsafe { CStr::from_ptr(pin) }).to_str() else {
        return std::ptr::null_mut();
    };
    let hex = cwdesk_core::anahtar_hex(&cwdesk_core::pin_anahtar(pin));
    match CString::new(hex) {
        Ok(c) => c.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn cwdesk_metin_bosalt(p: *mut c_char) {
    if !p.is_null() {
        unsafe {
            let _ = CString::from_raw(p);
        }
    }
}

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
    let Ok(hex) = (unsafe { CStr::from_ptr(anahtar_hex) }).to_str() else {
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
    unsafe { *cikti_uzunluk = n as c_int };
    p
}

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
    let Ok(hex) = (unsafe { CStr::from_ptr(anahtar_hex) }).to_str() else {
        return std::ptr::null_mut();
    };
    let Some(anahtar) = cwdesk_core::hex_anahtar(hex) else {
        return std::ptr::null_mut();
    };
    if uzunluk < 5 {
        return std::ptr::null_mut();
    }
    let paket = unsafe { std::slice::from_raw_parts(veri, uzunluk as usize) };
    let mut sifre = cwdesk_core::Sifre::yeni(&anahtar);
    let Some(govde) = sifre.coz(&paket[4..]) else {
        return std::ptr::null_mut();
    };
    let n = govde.len();
    let mut kutu = govde.into_boxed_slice();
    let p = kutu.as_mut_ptr();
    std::mem::forget(kutu);
    unsafe { *cikti_uzunluk = n as c_int };
    p
}

#[no_mangle]
pub extern "C" fn cwdesk_veri_bosalt(p: *mut u8, uzunluk: c_int) {
    if !p.is_null() && uzunluk > 0 {
        unsafe {
            let _ = Vec::from_raw_parts(p, uzunluk as usize, uzunluk as usize);
        }
    }
}
