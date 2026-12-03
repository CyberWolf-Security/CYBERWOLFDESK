import Foundation
import Network
import UIKit

// CYBERWOLF DESK — iOS Google girisi
//
// Masaustu/Android ile ayni akis: 127.0.0.1:8765 uzerinde tek seferlik
// yerel HTTP dinleyici acilir, Safari ile Google yetkilendirme sayfasi
// gosterilir, donen code token'a cevrilir.
//
// Not: ASWebAuthenticationSession yalnizca ozel sema kabul ettigi icin
// (http://127.0.0.1 reddedilir) NWListener ile yerel dinleyici kullanilir.
// Boylece Desktop OAuth istemcisi oldugu gibi calisir.

final class GoogleGiris: ObservableObject {

    static let paylasilan = GoogleGiris()

    // GitHub Actions "OAuth kimlik bilgilerini yaz" adiminda doldurulur.
    // Repoya gercek deger yazilmaz (secret scanning engeller).
    private static let CLIENT_ID = "__CLIENT_ID__"
    private static let CLIENT_SECRET = "__CLIENT_SECRET__"
    private static let PORT: UInt16 = 8765
    private static let KAPSAM = "openid email profile"

    private static let EPOSTA_ANAHTAR = "google_eposta"
    private static let TOKEN_ANAHTAR = "google_token"
    private static let ID_ANAHTAR = "google_id_token"

    @Published private(set) var eposta: String = ""
    @Published private(set) var calisiyor = false

    private var dinleyici: NWListener?
    private var baglanti: NWConnection?

    private init() {
        eposta = UserDefaults.standard.string(forKey: Self.EPOSTA_ANAHTAR) ?? ""
    }

    var girisVar: Bool { !eposta.isEmpty }

    // MARK: - Oturum

    func oturumKapat() {
        let d = UserDefaults.standard
        d.removeObject(forKey: Self.EPOSTA_ANAHTAR)
        d.removeObject(forKey: Self.TOKEN_ANAHTAR)
        d.removeObject(forKey: Self.ID_ANAHTAR)
        eposta = ""
    }

    // MARK: - Giris akisi

    /// Girisi baslatir. `bitti` basarida e-posta, hatada nil + mesaj doner.
    func baslat(bitti: @escaping (String?, String?) -> Void) {
        guard !calisiyor else { return }
        calisiyor = true

        do {
            try dinleyiciBaslat()
        } catch {
            calisiyor = false
            bitti(nil, "dinleyici acilamadi: \(error.localizedDescription)")
            return
        }

        guard let adres = yetkiAdresi(), let url = URL(string: adres) else {
            dinleyiciDurdur()
            calisiyor = false
            bitti(nil, "yetki adresi olusturulamadi")
            return
        }

        UIApplication.shared.open(url, options: [:]) { [weak self] ok in
            if !ok {
                DispatchQueue.main.async {
                    self?.dinleyiciDurdur()
                    self?.calisiyor = false
                    bitti(nil, "tarayici acilamadi")
                }
            }
        }

        // 3 dakika sonra zaman asimi
        DispatchQueue.main.asyncAfter(deadline: .now() + 180) { [weak self] in
            guard let self, self.calisiyor else { return }
            self.dinleyiciDurdur()
            self.calisiyor = false
            bitti(nil, "zaman asimi")
        }
    }

    // MARK: - Yerel dinleyici

    private func dinleyiciBaslat() throws {
        let p = NWParameters.tcp
        p.allowLocalEndpointReuse = true
        let l = try NWListener(using: p, on: NWEndpoint.Port(rawValue: Self.PORT)!)
        dinleyici = l

        l.newConnectionHandler = { [weak self] conn in
            self?.baglanti = conn
            conn.start(queue: .main)
            self?.istekOku(conn)
        }
        l.start(queue: .main)
    }

    private func dinleyiciDurdur() {
        baglanti?.cancel()
        baglanti = nil
        dinleyici?.cancel()
        dinleyici = nil
    }

    /// Tek HTTP istegi okur, query icinden code cikarir, tarayiciya cevap yazar.
    private func istekOku(_ conn: NWConnection) {
        conn.receive(minimumIncompleteLength: 1, maximumLength: 8192) { [weak self] veri, _, _, _ in
            guard let self else { return }
            let istek = veri.flatMap { String(data: $0, encoding: .utf8) } ?? ""
            let ilkSatir = istek.components(separatedBy: "\r\n").first ?? ""
            let parcalar = ilkSatir.components(separatedBy: " ")
            let yol = parcalar.count > 1 ? parcalar[1] : ""

            var code: String?
            if let bilesenler = URLComponents(string: "http://127.0.0.1\(yol)") {
                code = bilesenler.queryItems?.first { $0.name == "code" }?.value
            }

            let mesaj = code != nil
                ? "giris tamamlandi, uygulamaya donebilirsin"
                : "giris iptal edildi"
            let govde = """
            <!doctype html><meta charset=utf-8>
            <body style="background:#0b0c0e;color:#e4e6ec;font-family:-apple-system,sans-serif;
            display:flex;align-items:center;justify-content:center;height:100vh;margin:0">
            <div style="text-align:center">
            <h2 style="color:#d4af37;letter-spacing:1px">CYBERWOLF DESK</h2>
            <p>\(mesaj)</p></div></body>
            """
            let yanit = "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n"
                + "Content-Length: \(govde.utf8.count)\r\nConnection: close\r\n\r\n" + govde
            conn.send(content: Data(yanit.utf8), completion: .contentProcessed { _ in
                conn.cancel()
            })

            self.dinleyiciDurdur()

            guard let kod = code else {
                self.calisiyor = false
                return
            }
            self.koduDegistir(kod)
        }
    }

    // MARK: - Google uclari

    private func yetkiAdresi() -> String? {
        var b = URLComponents(string: "https://accounts.google.com/o/oauth2/v2/auth")
        b?.queryItems = [
            URLQueryItem(name: "client_id", value: Self.CLIENT_ID),
            URLQueryItem(name: "redirect_uri", value: "http://127.0.0.1:\(Self.PORT)"),
            URLQueryItem(name: "response_type", value: "code"),
            URLQueryItem(name: "scope", value: Self.KAPSAM),
            URLQueryItem(name: "access_type", value: "offline"),
            URLQueryItem(name: "prompt", value: "select_account consent"),
            URLQueryItem(name: "max_age", value: "0"),
        ]
        return b?.url?.absoluteString
    }

    private func koduDegistir(_ code: String) {
        guard let url = URL(string: "https://oauth2.googleapis.com/token") else { return }
        var istek = URLRequest(url: url)
        istek.httpMethod = "POST"
        istek.setValue("application/x-www-form-urlencoded", forHTTPHeaderField: "Content-Type")
        istek.timeoutInterval = 20

        var govde = "code=\(Self.kodla(code))"
        govde += "&client_id=\(Self.kodla(Self.CLIENT_ID))"
        govde += "&client_secret=\(Self.kodla(Self.CLIENT_SECRET))"
        govde += "&redirect_uri=\(Self.kodla("http://127.0.0.1:\(Self.PORT)"))"
        govde += "&grant_type=authorization_code"
        istek.httpBody = Data(govde.utf8)

        URLSession.shared.dataTask(with: istek) { [weak self] veri, _, hata in
            DispatchQueue.main.async {
                guard let self else { return }
                self.calisiyor = false

                guard hata == nil, let veri,
                      let j = try? JSONSerialization.jsonObject(with: veri) as? [String: Any],
                      let erisim = j["access_token"] as? String else {
                    return
                }
                let kimlik = j["id_token"] as? String ?? ""
                let adres = Self.idTokenEposta(kimlik)
                    ?? "giris-\(abs(erisim.hashValue) % 100000)@google"

                let d = UserDefaults.standard
                d.set(erisim, forKey: Self.TOKEN_ANAHTAR)
                d.set(kimlik, forKey: Self.ID_ANAHTAR)
                d.set(adres, forKey: Self.EPOSTA_ANAHTAR)
                self.eposta = adres
            }
        }.resume()
    }

    // MARK: - Yardimcilar

    private static func kodla(_ s: String) -> String {
        var izinli = CharacterSet.alphanumerics
        izinli.insert(charactersIn: "-._~")
        return s.addingPercentEncoding(withAllowedCharacters: izinli) ?? s
    }

    /// id_token govdesinden "email" alanini cozer (sadece gosterim amacli).
    private static func idTokenEposta(_ idToken: String) -> String? {
        let parcalar = idToken.components(separatedBy: ".")
        guard parcalar.count > 1 else { return nil }
        var b64 = parcalar[1]
            .replacingOccurrences(of: "-", with: "+")
            .replacingOccurrences(of: "_", with: "/")
        while b64.count % 4 != 0 { b64 += "=" }
        guard let veri = Data(base64Encoded: b64),
              let j = try? JSONSerialization.jsonObject(with: veri) as? [String: Any],
              let e = j["email"] as? String, !e.isEmpty else { return nil }
        return e
    }
}
