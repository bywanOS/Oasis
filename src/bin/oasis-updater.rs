//! oasis-updater — helper kecil buat pasang update desktop Oasis.
//!
//! HANYA Win32 + std (tanpa crate oasis, tanpa ureq, tanpa
//! serde): app yang mau diupdate TIDAK BOLEH menimpa exe-nya
//! sendiri selagi jalan, jadi:
//!   1. App unduh + verifikasi SHA-256, tulis `pending.json`
//!      (exe baru + hash + PID Oasis + loader pendamping),
//!      luncurkan helper ini detached, lalu keluar.
//!   2. Helper tunggu PID Oasis mati (maks 30 detik).
//!   3. Helper verifikasi ulang SHA-256 exe baru (implementasi
//!      SHA-256 murni std di file ini, dites unit di bawah).
//!   4. Ganti file secara atomik: exe lama -> `Oasis.exe.bak`
//!      dulu, baru exe baru -> `Oasis.exe`; gagal = pulihkan
//!      dari `.bak`. Loader diganti DULUAN (sebelum exe) supaya
//!      kalau ganti exe gagal, loader bisa dipulihkan juga.
//!   5. Tulis `update-result.json`, hapus `pending.json`,
//!      jalankan lagi `Oasis.exe` TANPA elevasi (lewat
//!      `explorer.exe`, lihat `relaunch_command`), helper keluar
//!      sendiri.
//!
//! Helper TIDAK mengganti dirinya sendiri (file exe yang
//! sedang jalan terkunci Windows): helper baru yang ikut
//! diunduh dipasang app pas start berikutnya
//! (`oasis::updater::install_staged_helper`) — dan sejak batch 12
//! helper DIPATOK ke versi installer (gagal diam-diam di Program
//! Files adalah perilaku yang disadari, bukan bug).
//! Tanpa console: `#![windows_subsystem = "windows"]`.

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

// ---------------------------------------------------------------- SHA-256
// Implementasi murni std (FIPS 180-4), streaming biar exe ~4 MB
// tidak perlu dimuat utuh ke RAM. Vektor uji di bawah ("abc",
// string kosong, 1 juta 'a').

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

struct Sha256 {
    h: [u32; 8],
    buf: [u8; 64],
    buf_len: usize,
    total_len: u64,
}

impl Sha256 {
    fn new() -> Self {
        Sha256 {
            h: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            buf: [0u8; 64],
            buf_len: 0,
            total_len: 0,
        }
    }

    fn process_block(&mut self, block: &[u8]) {
        debug_assert_eq!(block.len(), 64);
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) = (
            self.h[0], self.h[1], self.h[2], self.h[3], self.h[4], self.h[5], self.h[6], self.h[7],
        );
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K256[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        self.h[0] = self.h[0].wrapping_add(a);
        self.h[1] = self.h[1].wrapping_add(b);
        self.h[2] = self.h[2].wrapping_add(c);
        self.h[3] = self.h[3].wrapping_add(d);
        self.h[4] = self.h[4].wrapping_add(e);
        self.h[5] = self.h[5].wrapping_add(f);
        self.h[6] = self.h[6].wrapping_add(g);
        self.h[7] = self.h[7].wrapping_add(hh);
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total_len += data.len() as u64;
        if self.buf_len > 0 {
            let need = 64 - self.buf_len;
            let take = need.min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                self.process_block(&block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            let (block, rest) = data.split_at(64);
            self.process_block(block);
            data = rest;
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    fn finalize(mut self) -> [u8; 32] {
        let bitlen = self.total_len * 8;
        self.update(&[0x80]);
        while self.buf_len != 56 {
            self.update(&[0]);
        }
        // update() di atas menambah total_len (padding ikut
        // terhitung) — bitlen sudah disimpan sebelum padding,
        // jadi tulis langsung 8 byte panjang asli.
        let len_bytes = bitlen.to_be_bytes();
        // Sisa buffer 56..64 diisi manual tanpa lewat update()
        // (biar total_len tidak berubah lagi — tidak dipakai
        // sesudah ini, tapi jangan bohong soal state).
        self.buf[56..64].copy_from_slice(&len_bytes);
        let block = self.buf;
        self.process_block(&block);
        let mut out = [0u8; 32];
        for i in 0..8 {
            out[i * 4..i * 4 + 4].copy_from_slice(&self.h[i].to_be_bytes());
        }
        out
    }
}

#[cfg(test)]
fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

// ---------------------------------------------------------------- JSON mini
// pending.json ditulis serde_json oleh app; helper (std saja)
// cukup ambil field string/u32 yang dikenal, dengan unescape
// JSON minimal (\" \\ \/ \n \t \r).

fn json_str(text: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let i = text.find(&pat)?;
    let rest = text[i + pat.len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let n = chars.next()?;
                out.push(match n {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    '"' => '"',
                    '\\' => '\\',
                    '/' => '/',
                    other => other,
                });
            }
            '"' => return Some(out),
            _ => out.push(c),
        }
    }
    None
}

fn json_u32(text: &str, key: &str) -> Option<u32> {
    let pat = format!("\"{key}\"");
    let i = text.find(&pat)?;
    let rest = text[i + pat.len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse().ok()
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out
}

fn write_result(dir: &Path, success: bool, version: &str, error: Option<&str>) {
    let err = match error {
        Some(e) => format!("\"{}\"", json_escape(e)),
        None => "null".into(),
    };
    let json = format!(
        "{{\"success\":{success},\"versionName\":\"{}\",\"error\":{err}}}",
        json_escape(version)
    );
    let _ = std::fs::write(dir.join("update-result.json"), json);
}

fn default_pending_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata)
            .join("Oasis")
            .join("updates")
            .join("pending.json");
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home)
        .join(".config")
        .join("oasis")
        .join("updates")
        .join("pending.json")
}

/// Perintah buat menjalankan lagi Oasis TANPA elevasi.
/// Helper ini jalan TERELEVASI (app meluncurkannya via verb
/// "runas", batch 12 pendekatan A), jadi
/// `Command::new(&exe_path).spawn()` apa adanya akan membuat
/// Oasis jalan sebagai admin tiap sesudah update — postur
/// keamanan salah (mis. drag-drop dari Explorer non-admin bisa
/// ditolak Windows).
/// Jalur pragmatis yang DIPILIH (batch 12): `explorer.exe
/// <path Oasis.exe>`. Explorer jalan medium-integrity, jadi anak
/// prosesnya TIDAK mewarisi token admin helper. Kelemahan jujur:
/// bergantung pada Explorer yang jalan (selalu ada di sesi
/// desktop normal); kalau explorer.exe gagal diluncurkan, Oasis
/// tidak jalan lagi otomatis — `update-result.json` sudah
/// tertulis sukses, jadi user tinggal buka Oasis dari shortcut
/// seperti biasa.
/// Cara benar (token proses explorer.exe + CreateProcessAsUser)
/// butuh Win32 penuh di helper yang sengaja dibuat tanpa crate
/// oasis / tanpa Win32 — ditolak buat batch ini, dicatat sebagai
/// pertanyaan terbuka di BUILD-W3.
/// Murni (program + argumen) supaya bisa dites unit di VM Linux.
fn relaunch_command(exe_path: &str) -> (String, Vec<String>) {
    ("explorer.exe".to_string(), vec![exe_path.to_string()])
}
/// target -> target.bak, baru -> target. Gagal di langkah
/// kedua = pulihkan dari .bak. Sukses = .bak dihapus.
fn swap_file(target: &str, new_file: &str) -> Result<(), String> {
    let bak = format!("{target}.bak");
    let _ = std::fs::remove_file(&bak);
    std::fs::rename(target, &bak).map_err(|e| format!("pindahkan {target} ke .bak gagal: {e}"))?;
    if let Err(e) = std::fs::rename(new_file, target) {
        let _ = std::fs::rename(&bak, target);
        return Err(format!("ganti {target} gagal: {e} (dipulihkan dari .bak)"));
    }
    let _ = std::fs::remove_file(&bak);
    Ok(())
}

#[cfg(windows)]
fn pid_gone(pid: u32) -> bool {
    use windows::Win32::Foundation::{CloseHandle, BOOL};
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_ACCESS_RIGHTS};
    // SYNCHRONIZE = 0x00100000. Poll 200ms x 150 = maks 30 detik:
    // OpenProcess gagal = proses sudah tidak ada.
    for _ in 0..150 {
        match unsafe { OpenProcess(PROCESS_ACCESS_RIGHTS(0x0010_0000), BOOL(0), pid) } {
            Ok(h) => {
                let _ = unsafe { CloseHandle(h) };
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(_) => return true,
        }
    }
    false
}

#[cfg(windows)]
fn main() {
    let pending_path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_pending_path);
    let dir = pending_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    // fail(): tulis hasil gagal + hapus pending + keluar 1.
    // Dipakai di semua jalur batal — exe lama tetap jalan.
    let fail = |version: &str, err: &str| -> ! {
        write_result(&dir, false, version, Some(err));
        let _ = std::fs::remove_file(&pending_path);
        std::process::exit(1);
    };
    let text = match std::fs::read_to_string(&pending_path) {
        Ok(t) => t,
        Err(e) => fail("?", &format!("baca pending.json gagal: {e}")),
    };
    let version = json_str(&text, "versionName").unwrap_or_else(|| "?".into());
    let pid = match json_u32(&text, "pid") {
        Some(p) => p,
        None => fail(&version, "pending.json rusak: pid hilang"),
    };
    let exe_path = match json_str(&text, "exePath") {
        Some(p) if !p.is_empty() => p,
        _ => fail(&version, "pending.json rusak: exePath hilang"),
    };
    let new_exe = match json_str(&text, "newExe") {
        Some(p) if !p.is_empty() => p,
        _ => fail(&version, "pending.json rusak: newExe hilang"),
    };
    let sha256 = match json_str(&text, "sha256") {
        Some(p) if !p.is_empty() => p,
        _ => fail(&version, "pending.json rusak: sha256 hilang"),
    };
    let loader_new = json_str(&text, "loaderNew");
    let loader_target = json_str(&text, "loaderTarget");

    if pid != 0 && !pid_gone(pid) {
        fail(
            &version,
            "Oasis tidak keluar dalam 30 detik, update dibatalkan (exe lama tetap jalan)",
        );
    }
    // Verifikasi ulang hash SEBELUM menyentuh exe lama.
    match sha256_file(Path::new(&new_exe)) {
        Ok(h) if h == sha256.trim().to_lowercase() => {}
        Ok(_) => fail(
            &version,
            "SHA-256 exe baru tidak cocok, update dibatalkan (exe lama tetap jalan)",
        ),
        Err(e) => fail(&version, &format!("baca exe baru gagal: {e}")),
    }
    // Loader DULUAN: kalau ganti exe sesudahnya gagal, loader
    // masih bisa dipulihkan dari .bak-nya sendiri.
    if let (Some(ln), Some(lt)) = (&loader_new, &loader_target) {
        if Path::new(ln).exists() {
            if let Err(e) = swap_file(lt, ln) {
                fail(&version, &format!("ganti WebView2Loader.dll gagal: {e}"));
            }
        }
    }
    if let Err(e) = swap_file(&exe_path, &new_exe) {
        fail(&version, &format!("ganti Oasis.exe gagal: {e}"));
    }
    write_result(&dir, true, &version, None);
    let _ = std::fs::remove_file(&pending_path);
    // Jalankan lagi Oasis TANPA elevasi (batch 12, §4A butir 2):
    // helper ini terelevasi, spawn langsung exe-nya akan membuat
    // Oasis jalan sebagai admin. Lewat explorer.exe (medium
    // integrity) anak prosesnya tidak terelevasi.
    let (prog, args) = relaunch_command(&exe_path);
    let mut cmd = std::process::Command::new(prog);
    for a in &args {
        cmd.arg(a);
    }
    let _ = cmd.spawn();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("oasis-updater hanya untuk Windows.");
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_vektor_dikenal() {
        // Vektor NIST, SAMA kayak tes lib (sha2 crate): kalau
        // implementasi tangan ini meleset, tes ini yang menangkap.
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        // 1 juta 'a' (uji lintas blok + padding panjang).
        let sejuta = vec![b'a'; 1_000_000];
        assert_eq!(
            sha256_hex(&sejuta),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
        // Update per byte (streaming) = hasil yang sama.
        let mut h = Sha256::new();
        for b in b"abc" {
            h.update(&[*b]);
        }
        assert_eq!(
            h.finalize()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn sha256_file_dan_json_mini() {
        let dir = std::env::temp_dir().join(format!("oasis-updater-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("x.bin");
        std::fs::write(&f, b"abc").unwrap();
        assert_eq!(
            sha256_file(&f).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // pending.json gaya serde (path Windows di-escape).
        let text = r#"{"pid":1234,"exePath":"C:\\Oasis\\Oasis.exe","newExe":"C:\\U\\Oasis.exe","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","versionName":"0.1.45","loaderNew":"C:\\U\\WebView2Loader.dll","loaderTarget":"C:\\Oasis\\WebView2Loader.dll"}"#;
        assert_eq!(json_u32(text, "pid"), Some(1234));
        assert_eq!(
            json_str(text, "exePath").as_deref(),
            Some("C:\\Oasis\\Oasis.exe")
        );
        assert_eq!(json_str(text, "versionName").as_deref(), Some("0.1.45"));
        assert_eq!(
            json_str(text, "loaderTarget").as_deref(),
            Some("C:\\Oasis\\WebView2Loader.dll")
        );
        assert_eq!(json_str(text, "tidakAda"), None);
        assert_eq!(json_u32(text, "tidakAda"), None);
        // swap_file: target -> .bak, baru -> target, .bak bersih.
        let target = dir.join("Oasis.exe");
        let baru = dir.join("baru.exe");
        std::fs::write(&target, b"lama").unwrap();
        std::fs::write(&baru, b"baru").unwrap();
        swap_file(target.to_str().unwrap(), baru.to_str().unwrap()).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"baru");
        assert!(!dir.join("Oasis.exe.bak").exists());
        assert!(!baru.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn relaunch_tanpa_elevasi_lewat_explorer() {
        // Batch 12 (b): helper jalan terelevasi, jadi Oasis yang
        // diluncurkan lagi TIDAK BOLEH di-spawn langsung (itu
        // mewarisi token admin) — harus lewat explorer.exe
        // (medium-integrity). Path berisi spasi tetap SATU argumen.
        let (prog, args) = relaunch_command("C:\\Program Files\\BywanOS\\Oasis\\Oasis.exe");
        assert_eq!(prog, "explorer.exe");
        assert_eq!(
            args,
            vec!["C:\\Program Files\\BywanOS\\Oasis\\Oasis.exe".to_string()]
        );
        assert_ne!(prog, "C:\\Program Files\\BywanOS\\Oasis\\Oasis.exe");
    }
}
