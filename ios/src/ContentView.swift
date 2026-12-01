import SwiftUI

// CYBERWOLFDESK — iOS ana ekran (StarDesk duzeni, sade)
// Cekirdek: libcwdesk_ios.a (Rust, C ABI)

private let zem = Color(red: 0.043, green: 0.047, blue: 0.055)
private let yuz = Color(red: 0.090, green: 0.098, blue: 0.118)
private let alt = Color(red: 0.831, green: 0.686, blue: 0.216)
private let met = Color(red: 0.894, green: 0.902, blue: 0.925)
private let sol = Color(red: 0.502, green: 0.518, blue: 0.565)
private let yes = Color(red: 0.361, green: 0.784, blue: 0.518)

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

    var body: some View {
        ZStack {
            zem.ignoresSafeArea()
            ScrollView {
                VStack(spacing: 18) {
                    Text("CYBERWOLF DESK")
                        .font(.system(size: 22, weight: .bold))
                        .foregroundColor(alt)
                    Text("cihazlarina her yerden baglan")
                        .font(.system(size: 12))
                        .foregroundColor(sol)

                    VStack(alignment: .leading, spacing: 4) {
                        Text("bu cihazin kodu")
                            .font(.system(size: 11))
                            .foregroundColor(sol)
                        Text(kendiKod)
                            .font(.system(size: 28, weight: .bold))
                            .foregroundColor(alt)
                            .tracking(3)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(16)
                    .background(yuz)
                    .cornerRadius(10)

                    TextField("KOD", text: $kod)
                        .textInputAutocapitalization(.characters)
                        .autocorrectionDisabled()
                        .padding(12)
                        .background(yuz)
                        .cornerRadius(8)
                        .foregroundColor(met)

                    TextField("adres (ip veya relay)", text: $adres)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                        .padding(12)
                        .background(yuz)
                        .cornerRadius(8)
                        .foregroundColor(met)

                    Button(action: baglan) {
                        Text("BAGLAN")
                            .font(.system(size: 15, weight: .bold))
                            .foregroundColor(zem)
                            .frame(maxWidth: .infinity)
                            .padding(.vertical, 13)
                            .background(alt)
                            .cornerRadius(8)
                    }

                    Text(durum)
                        .font(.system(size: 12))
                        .foregroundColor(iyi ? yes : .red)
                }
                .padding(22)
            }
        }
        .onAppear {
            if kendiKod.isEmpty {
                kendiKod = (0..<6).map { _ in
                    "ABCDEFGHJKLMNPQRSTUVWXYZ23456789".randomElement()!
                }.map(String.init).joined()
            }
        }
    }

    func baglan() {
        let k = kod.trimmingCharacters(in: .whitespaces).uppercased()
        let a = adres.trimmingCharacters(in: .whitespaces)
        guard !k.isEmpty else { durum = "kod bos"; iyi = false; return }
        guard !a.isEmpty else { durum = "adres bos"; iyi = false; return }
        durum = "baglaniyor: \(a) · kod \(k)"
        iyi = true
    }
}
