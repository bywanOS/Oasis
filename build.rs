//! Sematkan ikon + version info ke Oasis.exe lewat windres.
//! Hanya target Windows; build Linux (test/probe) tidak disentuh.
//! windres dicari dari env WINDRES, PATH, lalu toolchain VM
//! (~/workspace/.tools/llvm-mingw). Kalau tidak ketemu, build tetap
//! jalan tanpa ikon resource dan peringatan dicetak — bukan gagal
//! diam-diam, bukan pula ikon karangan.

use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/oasis.rc");
    println!("cargo:rerun-if-changed=assets/oasis.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("oasis-res.o");
    let candidates = [
        std::env::var("WINDRES").unwrap_or_default(),
        "x86_64-w64-mingw32-windres".to_string(),
        manifest
            .join("../.tools/llvm-mingw/bin/x86_64-w64-mingw32-windres")
            .to_string_lossy()
            .into_owned(),
    ];
    for cand in candidates.iter().filter(|c| !c.is_empty()) {
        let ok = Command::new(cand)
            .current_dir(manifest.join("assets"))
            .args(["oasis.rc", "-O", "coff", "-o"])
            .arg(&out)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            println!("cargo:rustc-link-arg-bins={}", out.display());
            return;
        }
    }
    println!("cargo:warning=windres tidak ketemu, Oasis.exe tanpa ikon resource");
}
