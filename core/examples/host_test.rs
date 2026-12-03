fn main() {
    println!("--- HOST TESTI ---");
    match cwdesk_core::host::Host::yeni() {
        Ok(mut h) => {
            println!("Host olustu");
            match h.boyut() {
                Ok((w, hh)) => println!("Ekran boyutu: {w}x{hh}"),
                Err(e) => println!("boyut HATA: {e}"),
            }
            match h.ekran_jpeg() {
                Ok(j) => {
                    println!("JPEG uretildi: {} bayt", j.len());
                    std::fs::write("/tmp/host_ekran.jpg", &j).ok();
                }
                Err(e) => println!("ekran HATA: {e}"),
            }
            // fare komutu uygula (sol ust koseye gider, zararsiz)
            h.uygula(&cwdesk_core::Komut::hareket(0.5, 0.5));
            println!("Fare komutu uygulandi");
        }
        Err(e) => println!("HOST KURULAMADI: {e}"),
    }
}
