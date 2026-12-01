use std::process::Command;

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = std::env::var("OUT_DIR").expect("OUT_DIR yok");
    let obj = format!("{out}/cwdesk_kaynak.o");
    let durum = Command::new("x86_64-w64-mingw32-windres")
        .args(["res/cwdesk.rc", "-O", "coff", "-o", &obj])
        .status();
    match durum {
        Ok(s) if s.success() => {
            println!("cargo:rustc-link-arg={obj}");
            println!("cargo:rerun-if-changed=res/cwdesk.rc");
            println!("cargo:rerun-if-changed=res/cwdesk.ico");
        }
        _ => println!("cargo:warning=windres bulunamadi, exe ikonu atlandi"),
    }
}
