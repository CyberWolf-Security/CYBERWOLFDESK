fn main() {
    println!("cargo:rerun-if-changed=res/cwdesk.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winres::WindowsResource::new();
    res.set_icon("res/cwdesk.ico");
    res.set("CompanyName", "CYBERWOLF SECURITY");
    res.set("ProductName", "CYBERWOLF DESK");
    res.set("FileDescription", "CYBERWOLF DESK - Secure Remote Desktop");
    res.set("LegalCopyright", "CyberWolf Security - cyberwolfsec.com");
    res.set("OriginalFilename", "cwdesk.exe");
    res.set("FileVersion", "1.0.0.0");
    res.set("ProductVersion", "1.0.0.0");
    match res.compile() {
        Ok(_) => println!("cargo:warning=CYBERWOLF ikonu ve surum bilgisi gomuldu"),
        Err(e) => println!("cargo:warning=ikon gomulemedi: {e}"),
    }
}
