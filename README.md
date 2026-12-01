# CYBERWOLFDESK — çok platformlu uzak masaüstü

Kendi sinyal sunucunla çalışan, uçtan uca şifreli (AEAD), P2P + relay yedekli
uzak masaüstü. StarDesk'e denk özellik seti hedefiyle geliştiriliyor.

## Klasör yapısı

```
core/       ortak çekirdek (protokol, AEAD kripto, komut modeli, relay, UPnP)
linux/      Linux istemci + sunucu  (xcap + egui)            → derlenebilir
windows/    Windows istemci + sunucu (mingw cross-compile)   → derlenebilir
android/    Android (NDK + JNI + NativeActivity)             → iskelet
macos/      macOS (egui; GitHub Actions macOS runner)        → iskelet
ios/        iOS (Xcode + SwiftUI kabuk, Rust statik kütüphane)→ iskelet
signal/     sinyal sunucusu (FastAPI + Google ID token + QR)
build/      derleme betikleri
```

## Platform durumu

| platform | durum | nasıl derlenir |
|---|---|---|
| Linux | çalışıyor, test edildi | `./build/linux.sh` |
| Windows | çalışıyor (`cwdesk.exe` 5.1 MB) | `./build/windows.sh` |
| Android | iskelet (NDK gerekir) | `./build/android.sh` |
| macOS | kaynak hazır, Mac'te derlenir | `./build/macos.sh` (GitHub Actions) |
| iOS | kaynak + Xcode iskeleti | Xcode (Mac zorunlu) |

## Özellikler (core)

- `[4 bayt uzunluk][gövde]` çerçeve protokolü, 32 MB üst sınır
- ChaCha20-Poly1305 AEAD — her çerçeve ayrı nonce, yön başına bağımsız sayaç
- PIN'den anahtar türetme (SHA-256, 200.000 tur) veya hazır hex anahtar
- Oransal fare koordinatı (0.0–1.0) — çözünürlük farkı sorun değil
- Relay: `RELAY <oda> host|view` el sıkışması, oda dolunca çift yönlü aktarım
- UPnP: modemde otomatik TCP port açma
- Sinyal sunucusu: Google ID token doğrulama, cihaz listesi, QR eşleştirme

## Hızlı kullanım (Linux/Windows)

```bash
# ekranı paylaş
cwdesk server --port 7777 --pin 482913 --upnp

# bağlan
cwdesk client 1.2.3.4 --port 7777 --pin 482913 --auto

# ikisi de modem arkasındaysa
cwdesk relay --port 7900
cwdesk server --relay <relay-ip>:7900 --oda CYBER1 --pin 482913
cwdesk client --relay <relay-ip>:7900 --oda CYBER1 --pin 482913 --auto
```

## Güvenlik notu

Relay trafiği uçtan uca şifreli olduğu için relay sunucusu içeriği göremez.
PIN paylaşımı güvenli bir kanaldan yapılmalı; PIN'i bilen bağlanabilir.

## Test

```bash
cd core && cargo test          # protokol, kripto, komut, relay birim testleri
```
