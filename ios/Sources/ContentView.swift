import SwiftUI

// CYBERWOLFDESK — iOS arayuz (koyu + altin, kurt amblemi, imza)
// Cekirdek: libcwdesk_ios.a (Rust, C ABI)

private let zem = Color(red: 0.043, green: 0.047, blue: 0.055)
private let yuz = Color(red: 0.090, green: 0.098, blue: 0.118)
private let yuz2 = Color(red: 0.118, green: 0.125, blue: 0.145)
private let alt = Color(red: 0.831, green: 0.686, blue: 0.216)
private let met = Color(red: 0.894, green: 0.902, blue: 0.925)
private let sol = Color(red: 0.502, green: 0.518, blue: 0.565)
private let yes = Color(red: 0.361, green: 0.784, blue: 0.518)
private let kir = Color(red: 0.847, green: 0.361, blue: 0.361)

@main
struct CwDeskApp: App {
    var body: some Scene {
        WindowGroup { ContentView() }
    }
}

struct ContentView: View {
    @State private var kod = ""
    @State private var adres = ""
    @State private var durum = "hazir"
    @State private var iyi = true
    @AppStorage("kendiKod") private var kendiKod = ""
    @StateObject private var google = GoogleGiris.paylasilan
    @State private var googleHata = ""

    var body: some View {
        ZStack {
            zem.ignoresSafeArea()
            VStack(spacing: 0) {
                ustBar
                Rectangle().fill(alt.opacity(0.35)).frame(height: 1)
                ScrollView {
                    VStack(spacing: 16) {
                        kodKarti
                        girisKarti
                        durumSatiri
                    }
                    .padding(20)
                }
                Rectangle().fill(alt.opacity(0.35)).frame(height: 1)
                altBar
            }
        }
        .preferredColorScheme(.dark)
        .onAppear {
            if kendiKod.isEmpty {
                kendiKod = (0..<6).map { _ in
                    "ABCDEFGHJKLMNPQRSTUVWXYZ23456789".randomElement()!
                }.map(String.init).joined()
            }
        }
    }

    // ---- ust bar ----
    private var ustBar: some View {
        HStack(spacing: 11) {
            if let logo = UIImage(named: "Logo") {
                Image(uiImage: logo)
                    .resizable()
                    .frame(width: 34, height: 34)
                    .clipShape(RoundedRectangle(cornerRadius: 8))
            }
            VStack(alignment: .leading, spacing: 1) {
                HStack(spacing: 0) {
                    Text("CYBERWOLF").font(.system(size: 16, weight: .bold)).foregroundColor(alt)
                    Text(" DESK").font(.system(size: 16)).foregroundColor(met)
                }
                Text("SECURE REMOTE DESKTOP")
                    .font(.system(size: 8.5)).foregroundColor(sol).tracking(0.8)
            }
            Spacer()
            Circle().fill(iyi ? yes : kir).frame(width: 8, height: 8)
            Text(durum).font(.system(size: 11)).foregroundColor(iyi ? yes : kir)
                .lineLimit(1)
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 11)
        .background(yuz)
    }

    // ---- bu cihazin kodu ----
    private var kodKarti: some View {
        VStack(alignment: .leading, spacing: 5) {
            Text("BU CIHAZIN KODU")
                .font(.system(size: 9.5)).foregroundColor(sol).tracking(1.0)
            HStack {
                Text(kendiKod)
                    .font(.system(size: 30, weight: .bold, design: .monospaced))
                    .foregroundColor(alt)
                    .tracking(5)
                Spacer()
                Image(systemName: "qrcode").font(.system(size: 26)).foregroundColor(sol)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(16)
        .background(yuz)
        .overlay(
            RoundedRectangle(cornerRadius: 12)
                .stroke(alt.opacity(0.35), lineWidth: 1)
        )
        .cornerRadius(12)
    }

    // ---- giris karti ----
    private var girisKarti: some View {
        VStack(spacing: 12) {
            alan(baslik: "HEDEF ADRES", ipucu: "ip veya relay", metin: $adres, buyuk: false)
            alan(baslik: "ERISIM KODU", ipucu: "6 karakter", metin: $kod, buyuk: true)

            // --- oturum: Google girisi / hesap ---
            HStack(spacing: 8) {
                Image(systemName: google.girisVar ? "person.crop.circle.badge.checkmark" : "person.crop.circle")
                    .font(.system(size: 12))
                    .foregroundColor(google.girisVar ? yes : sol)
                Text(google.girisVar ? "oturum: \(google.eposta)" : "oturum yok")
                    .font(.system(size: 11))
                    .foregroundColor(google.girisVar ? yes : sol)
                    .lineLimit(1)
                Spacer()
            }
            .padding(.top, 2)

            if !googleHata.isEmpty {
                Text(googleHata)
                    .font(.system(size: 10))
                    .foregroundColor(kir)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }

            Button(action: googleDugme) {
                HStack(spacing: 7) {
                    Image(systemName: google.girisVar ? "rectangle.portrait.and.arrow.right" : "g.circle.fill")
                        .font(.system(size: 13))
                    Text(google.girisVar ? "OTURUMU KAPAT" : "GOOGLE ILE GIRIS")
                        .font(.system(size: 12.5, weight: .semibold))
                }
                .foregroundColor(google.girisVar ? kir : alt)
                .frame(maxWidth: .infinity)
                .padding(.vertical, 11)
                .background(yuz2)
                .cornerRadius(9)
                .overlay(
                    RoundedRectangle(cornerRadius: 9)
                        .stroke((google.girisVar ? kir : alt).opacity(0.35), lineWidth: 1)
                )
            }
            .disabled(google.calisiyor)

            Button(action: baglan) {
                Text("BAGLAN")
                    .font(.system(size: 14, weight: .bold))
                    .foregroundColor(zem)
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, 14)
                    .background(
                        LinearGradient(colors: [alt, alt.opacity(0.82)],
                                       startPoint: .top, endPoint: .bottom)
                    )
                    .cornerRadius(10)
            }
        }
        .padding(16)
        .background(yuz)
        .cornerRadius(12)
    }

    private func alan(baslik: String, ipucu: String, metin: Binding<String>, buyuk: Bool) -> some View {
        VStack(alignment: .leading, spacing: 5) {
            Text(baslik).font(.system(size: 9.5)).foregroundColor(sol).tracking(1.0)
            TextField(ipucu, text: metin)
                .font(.system(size: 14, design: buyuk ? .monospaced : .default))
                .autocapitalization(buyuk ? .allCharacters : .none)
                .disableAutocorrection(true)
                .keyboardType(buyuk ? .asciiCapable : .URL)
                .padding(12)
                .background(yuz2)
                .foregroundColor(met)
                .cornerRadius(8)
                .overlay(RoundedRectangle(cornerRadius: 8).stroke(sol.opacity(0.22), lineWidth: 1))
        }
    }

    private var durumSatiri: some View {
        HStack(spacing: 8) {
            Image(systemName: iyi ? "checkmark.shield" : "exclamationmark.triangle")
                .font(.system(size: 11))
                .foregroundColor(iyi ? sol : kir)
            Text("AEAD ChaCha20-Poly1305 · uctan uca sifreli")
                .font(.system(size: 10)).foregroundColor(sol)
            Spacer()
        }
    }

    // ---- alt bar (imza) ----
    private var altBar: some View {
        HStack(spacing: 6) {
            Text("CYBERWOLF SECURITY").font(.system(size: 9.5)).foregroundColor(alt)
            Text("cyberwolfsec.com · EKSELANSS MAXTEAM")
                .font(.system(size: 9.5)).foregroundColor(sol)
            Spacer()
            Text("v1.1.0").font(.system(size: 9.5)).foregroundColor(sol)
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 8)
        .background(yuz)
    }

    /// Google girisi baslatir veya oturumu kapatir.
    private func googleDugme() {
        googleHata = ""
        if google.girisVar {
            google.oturumKapat()
            durum = "oturum kapatildi"
            iyi = true
            return
        }
        durum = "tarayicida onay bekleniyor..."
        iyi = true
        google.baslat { eposta, hata in
            if let hata {
                googleHata = "giris basarisiz: \(hata)"
                durum = "giris basarisiz"
                iyi = false
            } else if let eposta {
                durum = "giris tamam: \(eposta)"
                iyi = true
            }
        }
    }

    func baglan() {
        let k = kod.trimmingCharacters(in: .whitespaces).uppercased()
        let a = adres.trimmingCharacters(in: .whitespaces)
        guard !k.isEmpty else { durum = "kod bos"; iyi = false; return }
        guard !a.isEmpty else { durum = "adres bos"; iyi = false; return }
        durum = "baglaniyor: \(a)"
        iyi = true
    }
}
