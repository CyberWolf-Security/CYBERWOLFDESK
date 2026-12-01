#!/usr/bin/env python3
"""
CYBERWOLFDESK - Sinyal Sunucusu (Google hesap + QR eslestirme)
================================================================
Akis 1 (Google hesabi):
  Ayni Google hesabiyla giris yapan cihazlar birbirini listede gorur.

Akis 2 (QR ile cihaz ekleme):
  Cihaz A : POST /qr/olustur -> tek kullanimlik kod + QR PNG (base64)
  Cihaz B : QR'i okur/yapistirir -> POST /qr/esles {kod}
  Cihaz A : GET /qr/bekleyen/{kod} -> eslesti mi diye sorar

Akis 3 (baglanti):
  GET /esles/{cihaz_id} -> hedef cihazin ip:port'u
  Cihazlar dogrudan P2P TCP ile baglanir (ekran akisi sunucudan GECMEZ)

Kurulum : pip install --break-system-packages fastapi uvicorn google-auth qrcode pillow
Calistir: python3 cwdesk_signal.py --port 8777 --client-id <GOOGLE_CLIENT_ID>
"""
import argparse
import base64
import io
import os
import secrets
import sqlite3
import time
import uuid

from fastapi import FastAPI, Header, HTTPException
from pydantic import BaseModel

DB = os.path.join(os.path.dirname(os.path.abspath(__file__)), "signal.db")
CLIENT_ID = os.environ.get("CW_GOOGLE_CLIENT_ID", "")
CIHAZ_OMUR = 90        # saniye: bu sure gormezse cihaz cevrimdisi
QR_OMUR = 180          # saniye: QR kodun gecerliligi
QR_ON_EK = "CWDSK1:"   # QR metin oneki

app = FastAPI(title="CYBERWOLFDESK Signal", version="1.1")


def db():
    c = sqlite3.connect(DB)
    c.row_factory = sqlite3.Row
    return c


def kur():
    with db() as c:
        c.executescript(
            """
            CREATE TABLE IF NOT EXISTS cihazlar (
                cihaz_id   TEXT PRIMARY KEY,
                eposta     TEXT NOT NULL,
                ad         TEXT NOT NULL,
                ip         TEXT NOT NULL,
                port       INTEGER NOT NULL,
                son_gorulme INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS ix_cihaz_eposta ON cihazlar(eposta);

            CREATE TABLE IF NOT EXISTS eslesmeler (
                kod          TEXT PRIMARY KEY,
                eposta       TEXT NOT NULL,
                cihaz_id     TEXT NOT NULL,
                son_kullanma INTEGER NOT NULL,
                kullanildi   INTEGER NOT NULL DEFAULT 0,
                karsa_cihaz  TEXT DEFAULT ''
            );
            """
        )


def token_dogrula(id_token: str) -> dict:
    """Google ID token'i dogrular."""
    if not CLIENT_ID:
        raise HTTPException(500, "sunucuda CW_GOOGLE_CLIENT_ID tanimli degil")
    try:
        from google.auth.transport import requests as g_req
        from google.oauth2 import id_token as g_id
    except ImportError:
        raise HTTPException(500, "pip install google-auth eksik")
    try:
        bilgi = g_id.verify_oauth2_token(id_token, g_req.Request(), CLIENT_ID)
    except Exception as e:
        raise HTTPException(401, f"token gecersiz: {e}")
    if not bilgi.get("email_verified"):
        raise HTTPException(401, "e-posta dogrulanmamis")
    return {
        "eposta": bilgi["email"],
        "sub": bilgi["sub"],
        "ad": bilgi.get("name", bilgi["email"].split("@")[0]),
    }


def kimlik(authorization: str) -> dict:
    if not authorization.lower().startswith("bearer "):
        raise HTTPException(401, "Bearer token gerekli")
    return token_dogrula(authorization.split(None, 1)[1])


def qr_kod_uret(n: int = 6) -> str:
    """Karisan harf yok (0/O, 1/I yok) - elle de yazilabilir."""
    alfabe = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789"
    return "".join(secrets.choice(alfabe) for _ in range(n))


def qr_png_base64(metin: str) -> str:
    try:
        import qrcode
    except ImportError:
        return ""
    q = qrcode.QRCode(version=None, box_size=8, border=2,
                      error_correction=qrcode.constants.ERROR_CORRECT_M)
    q.add_data(metin)
    q.make(fit=True)
    img = q.make_image(fill_color="black", back_color="white")
    bio = io.BytesIO()
    img.save(bio, format="PNG")
    return base64.b64encode(bio.getvalue()).decode("ascii")


class KayitIstek(BaseModel):
    id_token: str
    cihaz_id: str = ""
    cihaz_adi: str = ""
    port: int = 7777


class KayitCevap(BaseModel):
    cihaz_id: str
    eposta: str


class QrOlusturIstek(BaseModel):
    id_token: str
    cihaz_id: str
    port: int = 7777


class QrEslesIstek(BaseModel):
    id_token: str
    kod: str
    cihaz_id: str = ""
    cihaz_adi: str = ""
    port: int = 7777


@app.get("/")
def kok():
    return {
        "servis": "CYBERWOLFDESK Signal",
        "surum": "1.1",
        "client_id_ayarli": bool(CLIENT_ID),
        "uclar": [
            "POST /kayit", "GET /cihazlar", "GET /esles/{cihaz_id}",
            "POST /qr/olustur", "POST /qr/esles", "GET /qr/bekleyen/{kod}",
            "GET /saglik",
        ],
    }


@app.get("/saglik")
def saglik():
    simdi = int(time.time())
    with db() as c:
        n = c.execute(
            "SELECT COUNT(*) n FROM cihazlar WHERE son_gorulme > ?",
            (simdi - CIHAZ_OMUR,),
        ).fetchone()["n"]
        q = c.execute(
            "SELECT COUNT(*) n FROM eslesmeler WHERE son_kullanma > ? AND kullanildi=0",
            (simdi,),
        ).fetchone()["n"]
    return {"durum": "ok", "cevrimici_cihaz": n, "bekleyen_qr": q}


@app.post("/kayit", response_model=KayitCevap)
def kayit(istek: KayitIstek, x_forwarded_for: str = Header(default="")):
    bilgi = token_dogrula(istek.id_token)
    cihaz_id = istek.cihaz_id or uuid.uuid4().hex[:16]
    ip = (x_forwarded_for.split(",")[0].strip() if x_forwarded_for else "127.0.0.1")
    ad = istek.cihaz_adi or f"{bilgi['ad']} cihazi"
    with db() as c:
        c.execute(
            """INSERT INTO cihazlar(cihaz_id, eposta, ad, ip, port, son_gorulme)
               VALUES(?,?,?,?,?,?)
               ON CONFLICT(cihaz_id) DO UPDATE SET
                 eposta=excluded.eposta, ad=excluded.ad, ip=excluded.ip,
                 port=excluded.port, son_gorulme=excluded.son_gorulme""",
            (cihaz_id, bilgi["eposta"], ad, ip, istek.port, int(time.time())),
        )
    return KayitCevap(cihaz_id=cihaz_id, eposta=bilgi["eposta"])


@app.get("/cihazlar")
def cihazlar(authorization: str = Header(default="")):
    bilgi = kimlik(authorization)
    simdi = int(time.time())
    with db() as c:
        satirlar = c.execute(
            "SELECT cihaz_id, ad, ip, port, son_gorulme FROM cihazlar "
            "WHERE eposta=? ORDER BY son_gorulme DESC",
            (bilgi["eposta"],),
        ).fetchall()
    return {
        "eposta": bilgi["eposta"],
        "cihazlar": [
            {
                "cihaz_id": s["cihaz_id"],
                "ad": s["ad"],
                "cevrimici": (simdi - s["son_gorulme"]) < CIHAZ_OMUR,
                "ip": s["ip"],
                "port": s["port"],
                "son_gorulme": s["son_gorulme"],
            }
            for s in satirlar
        ],
    }


@app.get("/esles/{cihaz_id}")
def esles(cihaz_id: str, authorization: str = Header(default="")):
    bilgi = kimlik(authorization)
    simdi = int(time.time())
    with db() as c:
        s = c.execute(
            "SELECT cihaz_id, ad, ip, port, son_gorulme FROM cihazlar "
            "WHERE cihaz_id=? AND eposta=?",
            (cihaz_id, bilgi["eposta"]),
        ).fetchone()
    if not s:
        raise HTTPException(404, "cihaz bulunamadi (baska hesap olabilir)")
    if (simdi - s["son_gorulme"]) >= CIHAZ_OMUR:
        raise HTTPException(409, "cihaz cevrimdisi")
    return {"cihaz_id": s["cihaz_id"], "ad": s["ad"], "ip": s["ip"], "port": s["port"]}


@app.post("/qr/olustur")
def qr_olustur(istek: QrOlusturIstek, x_forwarded_for: str = Header(default="")):
    """Cihaz A: tek kullanimlik QR kodu uretir."""
    bilgi = token_dogrula(istek.id_token)
    ip = (x_forwarded_for.split(",")[0].strip() if x_forwarded_for else "")
    simdi = int(time.time())
    with db() as c:
        if ip:
            c.execute(
                "UPDATE cihazlar SET son_gorulme=?, ip=?, port=? WHERE cihaz_id=?",
                (simdi, ip, istek.port, istek.cihaz_id),
            )
        c.execute("DELETE FROM eslesmeler WHERE son_kullanma < ?", (simdi - 600,))
        kod = ""
        for _ in range(8):
            aday = qr_kod_uret()
            try:
                c.execute(
                    "INSERT INTO eslesmeler(kod, eposta, cihaz_id, son_kullanma) "
                    "VALUES(?,?,?,?)",
                    (aday, bilgi["eposta"], istek.cihaz_id, simdi + QR_OMUR),
                )
                kod = aday
                break
            except sqlite3.IntegrityError:
                continue
        if not kod:
            raise HTTPException(500, "kod uretilemedi, tekrar dene")
    metin = f"{QR_ON_EK}{kod}"
    return {
        "kod": kod,
        "qr_metin": metin,
        "qr_png_base64": qr_png_base64(metin),
        "gecerlilik_sn": QR_OMUR,
        "eslesme_url": f"cyberwolfdesk://esles?kod={kod}",
    }


@app.post("/qr/esles")
def qr_esles(istek: QrEslesIstek, x_forwarded_for: str = Header(default="")):
    """Cihaz B: QR'dan gelen kodu kullanir, iki cihaz eslesir."""
    bilgi = token_dogrula(istek.id_token)
    kod = istek.kod.strip().upper().replace(QR_ON_EK.upper(), "").replace(" ", "")
    ip = (x_forwarded_for.split(",")[0].strip() if x_forwarded_for else "")
    simdi = int(time.time())
    cihaz_id = istek.cihaz_id or uuid.uuid4().hex[:16]
    ad = istek.cihaz_adi or f"{bilgi['ad']} cihazi"

    with db() as c:
        c.execute(
            """INSERT INTO cihazlar(cihaz_id, eposta, ad, ip, port, son_gorulme)
               VALUES(?,?,?,?,?,?)
               ON CONFLICT(cihaz_id) DO UPDATE SET
                 eposta=excluded.eposta, ad=excluded.ad, ip=excluded.ip,
                 port=excluded.port, son_gorulme=excluded.son_gorulme""",
            (cihaz_id, bilgi["eposta"], ad, ip, istek.port, simdi),
        )
        e = c.execute(
            "SELECT kod, eposta, cihaz_id, son_kullanma, kullanildi "
            "FROM eslesmeler WHERE kod=?",
            (kod,),
        ).fetchone()
        if not e:
            raise HTTPException(404, "kod bulunamadi")
        if e["kullanildi"]:
            raise HTTPException(409, "kod daha once kullanilmis")
        if e["son_kullanma"] < simdi:
            raise HTTPException(410, "kodun suresi dolmus")
        c.execute(
            "UPDATE eslesmeler SET kullanildi=1, karsa_cihaz=? WHERE kod=?",
            (cihaz_id, kod),
        )
        sahibi = c.execute(
            "SELECT cihaz_id, ad, ip, port, son_gorulme FROM cihazlar WHERE cihaz_id=?",
            (e["cihaz_id"],),
        ).fetchone()
    if not sahibi:
        raise HTTPException(404, "QR sahibi cihaz kayitli degil")
    return {
        "eslesti": True,
        "cihaz_id": cihaz_id,
        "karsi": {
            "cihaz_id": sahibi["cihaz_id"],
            "ad": sahibi["ad"],
            "ip": sahibi["ip"],
            "port": sahibi["port"],
            "cevrimici": (simdi - sahibi["son_gorulme"]) < CIHAZ_OMUR,
        },
        "ayni_hesap": e["eposta"] == bilgi["eposta"],
    }


@app.get("/qr/bekleyen/{kod}")
def qr_bekleyen(kod: str, authorization: str = Header(default="")):
    """Cihaz A: QR'i gosterdikten sonra eslesme oldu mu diye sorar."""
    bilgi = kimlik(authorization)
    kod = kod.strip().upper()
    with db() as c:
        e = c.execute(
            "SELECT kullanildi, karsa_cihaz, eposta FROM eslesmeler WHERE kod=?",
            (kod,),
        ).fetchone()
        if not e or e["eposta"] != bilgi["eposta"]:
            raise HTTPException(404, "kod yok")
        if not e["kullanildi"]:
            return {"eslesti": False}
        k = c.execute(
            "SELECT cihaz_id, ad, ip, port FROM cihazlar WHERE cihaz_id=?",
            (e["karsa_cihaz"],),
        ).fetchone()
    return {
        "eslesti": True,
        "karsi": {
            "cihaz_id": k["cihaz_id"] if k else "",
            "ad": k["ad"] if k else "",
            "ip": k["ip"] if k else "",
            "port": k["port"] if k else 0,
        },
    }


@app.delete("/cihaz/{cihaz_id}")
def sil(cihaz_id: str, authorization: str = Header(default="")):
    bilgi = kimlik(authorization)
    with db() as c:
        r = c.execute(
            "DELETE FROM cihazlar WHERE cihaz_id=? AND eposta=?",
            (cihaz_id, bilgi["eposta"]),
        )
    if r.rowcount == 0:
        raise HTTPException(404, "cihaz yok")
    return {"silindi": cihaz_id}


# =====================================================================
#  /api/v1  — StarDesk ile ayni uç adlari (kendi semamiz)
# =====================================================================
import hashlib
import hmac
import json as _json

OTURUM_OMUR = 7 * 24 * 3600  # 7 gun


def _imza(govde: str) -> str:
    anahtar = (CLIENT_ID or "cwdesk-gizli").encode()
    return hmac.new(anahtar, govde.encode(), hashlib.sha256).hexdigest()[:40]


def oturum_uret(eposta: str) -> str:
    son = int(time.time()) + OTURUM_OMUR
    ham = _json.dumps({"e": eposta, "s": son}).encode()
    govde = base64.urlsafe_b64encode(ham).decode().rstrip("=")
    return f"{govde}.{_imza(govde)}"


def oturum_coz(token: str) -> dict:
    try:
        govde, imza = token.rsplit(".", 1)
    except ValueError:
        raise HTTPException(401, "token bozuk")
    if not hmac.compare_digest(imza, _imza(govde)):
        raise HTTPException(401, "imza gecersiz")
    try:
        ham = base64.urlsafe_b64decode(govde + "=" * (-len(govde) % 4))
        d = _json.loads(ham)
    except Exception:
        raise HTTPException(401, "token okunamadi")
    if int(d.get("s", 0)) < int(time.time()):
        raise HTTPException(401, "oturum suresi doldu")
    eposta = d["e"]
    return {"eposta": eposta, "ad": eposta.split("@")[0], "sub": eposta}


class GoogleGirisIstek(BaseModel):
    id_token: str = ""


class CihazKayitIstek(BaseModel):
    id_token: str = ""
    cihaz_id: str = ""
    cihaz_adi: str = ""
    port: int = 7777
    platform: str = "linux"


def oturumlu(authorization: str) -> dict:
    """Authorization: Bearer <oturum> veya <google id_token> kabul eder."""
    if not authorization.lower().startswith("bearer "):
        raise HTTPException(401, "Bearer token gerekli")
    ham = authorization.split(None, 1)[1].strip()
    if "." in ham and len(ham) > 60:
        return oturum_coz(ham)
    return token_dogrula(ham)


@app.post("/api/v1/login/by_google_auth")
def v1_google_giris(istek: GoogleGirisIstek):
    """Google ID token -> kendi oturum tokenimiz."""
    if not istek.id_token:
        raise HTTPException(400, "id_token bos")
    bilgi = token_dogrula(istek.id_token)
    return {
        "token": oturum_uret(bilgi["eposta"]),
        "email": bilgi["eposta"],
        "name": bilgi["ad"],
        "expires_in": OTURUM_OMUR,
    }


@app.post("/api/v1/device")
def v1_cihaz_kayit(istek: CihazKayitIstek, x_forwarded_for: str = Header(default="")):
    bilgi = token_dogrula(istek.id_token) if istek.id_token else None
    if not bilgi:
        raise HTTPException(401, "id_token gerekli")
    cihaz_id = istek.cihaz_id or uuid.uuid4().hex[:16]
    ip = x_forwarded_for.split(",")[0].strip() if x_forwarded_for else "127.0.0.1"
    ad = istek.cihaz_adi or f"{bilgi['ad']} cihazi"
    simdi = int(time.time())
    with db() as c:
        c.execute(
            """INSERT INTO cihazlar(cihaz_id, eposta, ad, ip, port, son_gorulme)
               VALUES(?,?,?,?,?,?)
               ON CONFLICT(cihaz_id) DO UPDATE SET
                 eposta=excluded.eposta, ad=excluded.ad, ip=excluded.ip,
                 port=excluded.port, son_gorulme=excluded.son_gorulme""",
            (cihaz_id, bilgi["eposta"], ad, ip, istek.port, simdi),
        )
    return {
        "device_id": cihaz_id,
        "email": bilgi["eposta"],
        "name": ad,
        "platform": istek.platform,
    }


@app.get("/api/v1/device/list")
def v1_cihaz_listesi(authorization: str = Header(default="")):
    bilgi = oturumlu(authorization)
    simdi = int(time.time())
    with db() as c:
        satirlar = c.execute(
            "SELECT cihaz_id, ad, ip, port, son_gorulme FROM cihazlar "
            "WHERE eposta=? ORDER BY son_gorulme DESC",
            (bilgi["eposta"],),
        ).fetchall()
    return {
        "email": bilgi["eposta"],
        "total": len(satirlar),
        "devices": [
            {
                "device_id": s["cihaz_id"],
                "name": s["ad"],
                "online": (simdi - s["son_gorulme"]) < CIHAZ_OMUR,
                "ip": s["ip"],
                "port": s["port"],
                "last_seen": s["son_gorulme"],
            }
            for s in satirlar
        ],
    }


@app.get("/api/v1/device/{cihaz_id}/detail")
def v1_cihaz_detay(cihaz_id: str, authorization: str = Header(default="")):
    bilgi = oturumlu(authorization)
    simdi = int(time.time())
    with db() as c:
        s = c.execute(
            "SELECT cihaz_id, ad, ip, port, son_gorulme FROM cihazlar "
            "WHERE cihaz_id=? AND eposta=?",
            (cihaz_id, bilgi["eposta"]),
        ).fetchone()
    if not s:
        raise HTTPException(404, "cihaz yok")
    return {
        "device_id": s["cihaz_id"],
        "name": s["ad"],
        "ip": s["ip"],
        "port": s["port"],
        "online": (simdi - s["son_gorulme"]) < CIHAZ_OMUR,
        "last_seen": s["son_gorulme"],
    }


@app.delete("/api/v1/device/{cihaz_id}/unbind")
def v1_cihaz_coz(cihaz_id: str, authorization: str = Header(default="")):
    bilgi = oturumlu(authorization)
    with db() as c:
        r = c.execute(
            "DELETE FROM cihazlar WHERE cihaz_id=? AND eposta=?",
            (cihaz_id, bilgi["eposta"]),
        )
    if r.rowcount == 0:
        raise HTTPException(404, "cihaz yok")
    return {"unbound": cihaz_id}


@app.get("/api/v1/app/pin/of/device")
def v1_cihaz_pin(cihaz_id: str, authorization: str = Header(default="")):
    """Cihazin guncel PIN'i (istemci hatirlamiyorsa sunucudan ister)."""
    bilgi = oturumlu(authorization)
    with db() as c:
        s = c.execute(
            "SELECT cihaz_id, ad FROM cihazlar WHERE cihaz_id=? AND eposta=?",
            (cihaz_id, bilgi["eposta"]),
        ).fetchone()
    if not s:
        raise HTTPException(404, "cihaz yok")
    return {"device_id": s["cihaz_id"], "name": s["ad"], "pin_available": False}


@app.post("/api/v1/qrcode/abstract")
def v1_qr_ozet(authorization: str = Header(default="")):
    """Kisa omurlu QR kod (giris yapmis cihaz icin)."""
    bilgi = oturumlu(authorization)
    simdi = int(time.time())
    with db() as c:
        c.execute("DELETE FROM eslesmeler WHERE son_kullanma < ?", (simdi - 600,))
        kod = ""
        for _ in range(8):
            aday = qr_kod_uret()
            try:
                c.execute(
                    "INSERT INTO eslesmeler(kod, eposta, cihaz_id, son_kullanma) "
                    "VALUES(?,?,?,?)",
                    (aday, bilgi["eposta"], "", simdi + QR_OMUR),
                )
                kod = aday
                break
            except sqlite3.IntegrityError:
                continue
    if not kod:
        raise HTTPException(500, "kod uretilemedi")
    metin = f"{QR_ON_EK}{kod}"
    return {
        "code": kod,
        "qr_text": metin,
        "qr_png_base64": qr_png_base64(metin),
        "ttl": QR_OMUR,
    }


@app.get("/api/v1/saglik")
def v1_saglik():
    return saglik()


def main():
    global CLIENT_ID
    p = argparse.ArgumentParser(description="CYBERWOLFDESK sinyal sunucusu")
    p.add_argument("--port", type=int, default=8777)
    p.add_argument("--host", default="0.0.0.0")
    p.add_argument("--client-id", default="", help="Google OAuth Client ID")
    a = p.parse_args()
    if a.client_id:
        CLIENT_ID = a.client_id
    kur()
    print("=" * 54)
    print(" CYBERWOLFDESK SINYAL SUNUCUSU")
    print(f" dinle      : {a.host}:{a.port}")
    print(f" client_id  : {'AYARLI' if CLIENT_ID else 'EKSIK - --client-id ver'}")
    print(f" veritabani : {DB}")
    print(" QR         : POST /qr/olustur , POST /qr/esles")
    print("=" * 54)
    import uvicorn

    uvicorn.run(app, host=a.host, port=a.port, log_level="info")


if __name__ == "__main__":
    main()
