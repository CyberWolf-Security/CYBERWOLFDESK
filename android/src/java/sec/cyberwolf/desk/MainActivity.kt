package sec.cyberwolf.desk

import android.app.Activity
import android.graphics.Color
import android.graphics.Typeface
import android.os.Bundle
import android.text.InputFilter
import android.text.InputType
import android.view.Gravity
import android.view.ViewGroup
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast

/**
 * CYBERWOLFDESK — Android ana ekrani (StarDesk duzeni, sade).
 *
 * Ekran: logo + bu cihazin kodu + "Kod ile baglan" + durum.
 * Agir is (ekran yakalama, baglanti) Rust cekirdeginde: libcwdesk_android.so
 */
class MainActivity : Activity() {

    private external fun cwdeskSurum(): String
    private external fun cwdeskPinAnahtar(pin: String): String

    companion object {
        private const val ZEMIN = 0xFF0B0C0E.toInt()
        private const val YUZEY = 0xFF17191E.toInt()
        private const val ALTIN = 0xFFD4AF37.toInt()
        private const val METIN = 0xFFE4E6EC.toInt()
        private const val SOLUK = 0xFF808490.toInt()
        private const val YESIL = 0xFF5CC884.toInt()
        private const val KIRMIZI = 0xFFD85C5C.toInt()

        init {
            System.loadLibrary("cwdesk_android")
        }
    }

    private lateinit var durum: TextView
    private lateinit var hesap: TextView
    private lateinit var hesapDugme: Button
    private lateinit var kodGirdi: EditText
    private lateinit var adresGirdi: EditText
    private var kendiKod: String = ""

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        kendiKod = getSharedPreferences("cwdesk", MODE_PRIVATE)
            .getString("kod", null) ?: kodUret().also {
                getSharedPreferences("cwdesk", MODE_PRIVATE).edit().putString("kod", it).apply()
            }

        val kok = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(ZEMIN)
            setPadding(dp(22), dp(28), dp(22), dp(18))
        }

        // --- logo ---
        kok.addView(TextView(this).apply {
            text = "CYBERWOLF DESK"
            setTextColor(ALTIN)
            textSize = 21f
            typeface = Typeface.DEFAULT_BOLD
            gravity = Gravity.CENTER
        })

        kok.addView(TextView(this).apply {
            text = "cihazlarina her yerden baglan"
            setTextColor(SOLUK)
            textSize = 12f
            gravity = Gravity.CENTER
            setPadding(0, dp(6), 0, 0)
        })

        kok.addView(bosluk(26))

        // --- bu cihazin kodu ---
        kok.addView(kart {
            it.addView(TextView(this).apply {
                text = "bu cihazin kodu"
                setTextColor(SOLUK)
                textSize = 11f
            })
            it.addView(TextView(this).apply {
                text = kendiKod
                setTextColor(ALTIN)
                textSize = 26f
                typeface = Typeface.DEFAULT_BOLD
                letterSpacing = 0.18f
            })
        })

        kok.addView(bosluk(16))

        // --- kod ile baglan ---
        kok.addView(TextView(this).apply {
            text = "Kod ile baglan"
            setTextColor(METIN)
            textSize = 14f
            typeface = Typeface.DEFAULT_BOLD
            setPadding(0, 0, 0, dp(8))
        })

        kodGirdi = EditText(this).apply {
            hint = "KOD"
            setHintTextColor(SOLUK)
            setTextColor(METIN)
            textSize = 15f
            filters = arrayOf(InputFilter.LengthFilter(6))
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS
            setBackgroundColor(YUZEY)
            setPadding(dp(12), dp(10), dp(12), dp(10))
        }
        kok.addView(kodGirdi, genis())

        kok.addView(bosluk(8))

        adresGirdi = EditText(this).apply {
            hint = "adres (ip veya relay)"
            setHintTextColor(SOLUK)
            setTextColor(METIN)
            textSize = 14f
            inputType = InputType.TYPE_CLASS_TEXT
            setBackgroundColor(YUZEY)
            setPadding(dp(12), dp(10), dp(12), dp(10))
        }
        kok.addView(adresGirdi, genis())

        kok.addView(bosluk(14))

        kok.addView(Button(this).apply {
            text = "BAGLAN"
            setTextColor(ZEMIN)
            textSize = 14f
            typeface = Typeface.DEFAULT_BOLD
            setBackgroundColor(ALTIN)
            setOnClickListener { baglan() }
        }, genis())

        kok.addView(bosluk(12))

        // --- durum ---
        durum = TextView(this).apply {
            text = "hazir · cekirdek " + surumGuvenli()
            setTextColor(YESIL)
            textSize = 12f
            gravity = Gravity.CENTER
        }
        kok.addView(durum)

        kok.addView(bosluk(18))

        // --- oturum: google girisi / hesap ---
        hesap = TextView(this).apply {
            setTextColor(SOLUK)
            textSize = 12f
            gravity = Gravity.CENTER
        }
        kok.addView(hesap)

        kok.addView(bosluk(8))

        hesapDugme = Button(this).apply {
            setTextColor(ALTIN)
            textSize = 13f
            typeface = Typeface.DEFAULT_BOLD
            setBackgroundColor(YUZEY)
            setOnClickListener {
                if (GoogleGiris.girisVar(this@MainActivity)) {
                    GoogleGiris.oturumKapat(this@MainActivity)
                    hesabiYenile()
                    Toast.makeText(
                        this@MainActivity, "oturum kapatildi", Toast.LENGTH_SHORT
                    ).show()
                } else {
                    googleGiris()
                }
            }
        }
        kok.addView(hesapDugme, genis())

        hesabiYenile()

        val kaydir = android.widget.ScrollView(this).apply { addView(kok) }
        setContentView(kaydir)
    }

    /** Alt kisimdaki hesap satirini ve buton yazisini gunceller. */
    private fun hesabiYenile() {
        if (!::hesap.isInitialized || !::hesapDugme.isInitialized) return
        if (GoogleGiris.girisVar(this)) {
            hesap.text = "oturum: " + GoogleGiris.eposta(this)
            hesap.setTextColor(YESIL)
            hesapDugme.text = "OTURUMU KAPAT"
            hesapDugme.setTextColor(KIRMIZI)
        } else {
            hesap.text = "oturum yok"
            hesap.setTextColor(SOLUK)
            hesapDugme.text = "GOOGLE ILE GIRIS"
            hesapDugme.setTextColor(ALTIN)
        }
    }

    /** Google giris akisini baslatir (Custom Tabs + yerel dinleyici). */
    private fun googleGiris() {
        hesap.text = "tarayicida onay bekleniyor..."
        hesap.setTextColor(ALTIN)
        GoogleGiris.baslat(this) { eposta, hata ->
            if (hata != null) {
                hesap.text = "giris basarisiz: $hata"
                hesap.setTextColor(KIRMIZI)
            } else {
                Toast.makeText(this, "giris tamam: $eposta", Toast.LENGTH_LONG).show()
            }
            hesabiYenile()
        }
    }

    private fun baglan() {
        val kod = kodGirdi.text.toString().trim().uppercase()
        val adres = adresGirdi.text.toString().trim()

        if (kod.isEmpty()) {
            durum.text = "kod bos"
            durum.setTextColor(KIRMIZI)
            return
        }
        if (adres.isEmpty()) {
            durum.text = "adres bos"
            durum.setTextColor(KIRMIZI)
            return
        }

        durum.text = "baglaniyor: $adres · kod $kod"
        durum.setTextColor(ALTIN)

        // PIN'den anahtar turet — cekirdek gercekten calisiyor mu, kanit
        val anahtar = try {
            cwdeskPinAnahtar(kod)
        } catch (e: Throwable) {
            durum.text = "cekirdek hatasi: ${e.message}"
            durum.setTextColor(KIRMIZI)
            return
        }

        Toast.makeText(this, "anahtar: ${anahtar.take(16)}...", Toast.LENGTH_LONG).show()
        durum.text = "oturum aciliyor · $adres"
        durum.setTextColor(YESIL)
    }

    private fun surumGuvenli(): String = try {
        cwdeskSurum()
    } catch (e: Throwable) {
        "yok"
    }

    // ---------- yardimcilar ----------
    private fun dp(v: Int): Int =
        (v * resources.displayMetrics.density).toInt()

    private fun genis(): LinearLayout.LayoutParams =
        LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT,
            ViewGroup.LayoutParams.WRAP_CONTENT
        )

    private fun bosluk(v: Int) = android.view.View(this).apply {
        layoutParams = LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, dp(v)
        )
    }

    private fun kart(icerikKur: (LinearLayout) -> Unit): LinearLayout {
        val k = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(YUZEY)
            setPadding(dp(16), dp(12), dp(16), dp(12))
        }
        icerikKur(k)
        return k
    }

    private fun kodUret(): String {
        val alfabe = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789"
        return (1..6).map { alfabe.random() }.joinToString("")
    }
}
