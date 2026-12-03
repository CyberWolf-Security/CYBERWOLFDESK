fn main() {
    let mut h = cwdesk_core::host::Host::yeni().expect("host yok");
    println!("meta+d gonderiliyor (masaustunu goster)...");
    for k in ["meta", "d"] {
        h.uygula(&cwdesk_core::Komut::Tus { k: k.into(), down: true });
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    for k in ["d", "meta"] {
        h.uygula(&cwdesk_core::Komut::Tus { k: k.into(), down: false });
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    println!("gonderildi");
}
