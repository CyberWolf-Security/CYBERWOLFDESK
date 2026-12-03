fn main() {
    let mut h = cwdesk_core::Host::yeni().expect("host");
    for i in 0..5 {
        let t = std::time::Instant::now();
        let j = h.ekran_jpeg().expect("jpeg");
        let ms = t.elapsed().as_millis();
        println!("kare {} : {} ms · {} bayt · {:.1} fps", i + 1, ms, j.len(), 1000.0 / ms as f64);
    }
}
