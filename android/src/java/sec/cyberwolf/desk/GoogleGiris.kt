package sec.cyberwolf.desk

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import org.json.JSONObject
import java.io.BufferedReader
import java.io.InputStreamReader
import java.net.HttpURLConnection
import java.net.ServerSocket
import java.net.URL
import java.net.URLEncoder
import android.util.Base64

/**
 * CYBERWOLF DESK — Android Google girisi.
 *
 * Masaustundeki akisin aynisi: 127.0.0.1:8765 uzerinde tek seferlik
 * yerel HTTP dinleyici acilir, Chrome Custom Tabs ile Google yetkilendirme
 * sayfasi gosterilir, donen code token'a cevrilir.
 *
 * Token ve e-posta SharedPreferences("cwdesk") icinde tutulur.
 */
object GoogleGiris {

    const val PORT = 8765
    private const val CLIENT_ID = "__CLIENT_ID__"
    private const val CLIENT_SECRET = "__CLIENT_SECRET__"
    private const val KAPSAM = "openid email profile"

    private const val TERCIH = "cwdesk"
    private const val ANAHTAR_EPOSTA = "google_eposta"
    private const val ANAHTAR_TOKEN = "google_token"
    private const val ANAHTAR_ID = "google_id_token"

    /** Kayitli oturum var mi. */
    fun girisVar(ctx: Context): Boolean =
        !tercih(ctx).getString(ANAHTAR_EPOSTA, null).isNullOrBlank()

    /** Kayitli e-posta (yoksa bos). */
    fun eposta(ctx: Context): String =
        tercih(ctx).getString(ANAHTAR_EPOSTA, "") ?: ""

    /** Oturumu kapat: token + e-posta silinir. */
    fun oturumKapat(ctx: Context) {
        tercih(ctx).edit()
            .remove(ANAHTAR_TOKEN)
            .remove(ANAHTAR_ID)
            .remove(ANAHTAR_EPOSTA)
            .apply()
    }

    private fun tercih(ctx: Context) =
        ctx.getSharedPreferences(TERCIH, Context.MODE_PRIVATE)

    /**
     * Girisi baslatir.
     * @param bitti (eposta, hataMesaji) — basarida hata null.
     */
    fun baslat(aktivite: Activity, bitti: (String?, String?) -> Unit) {
        Thread {
            var sunucu: ServerSocket? = null
            try {
                sunucu = ServerSocket(PORT)
                sunucu.soTimeout = 180_000

                val yetki = yetkiAdresi()
                val niyet = Intent(Intent.ACTION_VIEW, Uri.parse(yetki))
                niyet.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                aktivite.startActivity(niyet)

                val code = koduBekle(sunucu) ?: run {
                    aktivite.runOnUiThread { bitti(null, "zaman asimi ya da iptal") }
                    return@Thread
                }

                val sonuc = kodDegistir(code)
                aktivite.runOnUiThread {
                    if (sonuc != null) {
                        tercih(aktivite).edit()
                            .putString(ANAHTAR_TOKEN, sonuc.first)
                            .putString(ANAHTAR_ID, sonuc.second)
                            .putString(ANAHTAR_EPOSTA, sonuc.third)
                            .apply()
                        bitti(sonuc.third, null)
                    } else {
                        bitti(null, "token alinamadi")
                    }
                }
            } catch (e: Throwable) {
                aktivite.runOnUiThread { bitti(null, e.message ?: "bilinmeyen hata") }
            } finally {
                try { sunucu?.close() } catch (_: Throwable) {}
            }
        }.start()
    }

    private fun yetkiAdresi(): String {
        val p = mutableListOf(
            "client_id=" + URLEncoder.encode(CLIENT_ID),
            "redirect_uri=" + URLEncoder.encode("http://127.0.0.1:$PORT"),
            "response_type=code",
            "scope=" + URLEncoder.encode(KAPSAM),
            "access_type=offline",
            "prompt=" + URLEncoder.encode("select_account consent"),
            "max_age=0"
        )
        return "https://accounts.google.com/o/oauth2/v2/auth?" + p.joinToString("&")
    }

    /** Yerel sunucuda tek istek bekler, query icinden code cikarir. */
    private fun koduBekle(sunucu: ServerSocket): String? {
        val soket = sunucu.accept()
        try {
            val giris = BufferedReader(InputStreamReader(soket.getInputStream()))
            val istek = giris.readLine() ?: return null
            // "GET /?code=... HTTP/1.1"
            val yol = istek.split(" ").getOrNull(1) ?: return null
            val code = Uri.parse("http://127.0.0.1$yol").getQueryParameter("code")

            val govde =
                "<!doctype html><meta charset=utf-8>" +
                "<body style='background:#0b0c0e;color:#e4e6ec;font-family:sans-serif;" +
                "display:flex;align-items:center;justify-content:center;height:100vh'>" +
                "<div style='text-align:center'><h2 style='color:#d4af37'>CYBERWOLF DESK</h2>" +
                "<p>" + (if (code != null) "giris tamamlandi, uygulamaya donebilirsin" else "giris iptal edildi") +
                "</p></div></body>"
            val yanit = "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n" +
                "Content-Length: ${govde.toByteArray().size}\r\nConnection: close\r\n\r\n$govde"
            soket.getOutputStream().write(yanit.toByteArray())
            soket.getOutputStream().flush()
            return code
        } finally {
            try { soket.close() } catch (_: Throwable) {}
        }
    }

    /** code → (access_token, id_token, eposta) */
    private fun kodDegistir(code: String): Triple<String, String, String>? {
        val govde = listOf(
            "code=" + URLEncoder.encode(code),
            "client_id=" + URLEncoder.encode(CLIENT_ID),
            "client_secret=" + URLEncoder.encode(CLIENT_SECRET),
            "redirect_uri=" + URLEncoder.encode("http://127.0.0.1:$PORT"),
            "grant_type=authorization_code"
        ).joinToString("&")

        val bag = URL("https://oauth2.googleapis.com/token")
            .openConnection() as HttpURLConnection
        bag.requestMethod = "POST"
        bag.doOutput = true
        bag.setRequestProperty("Content-Type", "application/x-www-form-urlencoded")
        bag.connectTimeout = 20_000
        bag.readTimeout = 20_000
        bag.outputStream.write(govde.toByteArray())

        if (bag.responseCode != 200) return null

        val metin = bag.inputStream.bufferedReader().readText()
        val j = JSONObject(metin)
        val erisim = j.optString("access_token", "")
        val kimlik = j.optString("id_token", "")
        if (erisim.isEmpty()) return null

        val eposta = idTokenEposta(kimlik) ?: epostaSor(erisim) ?: return null
        return Triple(erisim, kimlik, eposta)
    }

    /** id_token icindeki "email" alanini cozer (imza dogrulamasi gerekmiyor, sadece gosterim). */
    private fun idTokenEposta(idToken: String): String? = try {
        val parca = idToken.split(".").getOrNull(1) ?: return null
        val ham = Base64.decode(parca, Base64.URL_SAFE or Base64.NO_WRAP or Base64.NO_PADDING)
        JSONObject(String(ham, Charsets.UTF_8)).optString("email").ifBlank { null }
    } catch (_: Throwable) {
        null
    }

    /** id_token yoksa userinfo ucundan e-posta alir. */
    private fun epostaSor(erisim: String): String? = try {
        val bag = URL("https://www.googleapis.com/oauth2/v2/userinfo")
            .openConnection() as HttpURLConnection
        bag.setRequestProperty("Authorization", "Bearer $erisim")
        bag.connectTimeout = 20_000
        bag.readTimeout = 20_000
        if (bag.responseCode != 200) null
        else JSONObject(bag.inputStream.bufferedReader().readText())
            .optString("email").ifBlank { null }
    } catch (_: Throwable) {
        null
    }
}
