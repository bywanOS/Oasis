//! In-app update desktop (v0.1.45, port pola APK `Updater.java`).
//!
//! Alur: cek manifest -> popup -> unduh + verifikasi SHA-256 ->
//! tulis `pending.json` -> luncurkan helper -> app keluar ->
//! helper ganti exe secara atomik -> jalankan lagi Oasis.
//!
//! Aturan yang dijaga di sini (bukan di UI):
//! - Bandingkan `versionCode` INTEGER, jangan pernah string
//!   `versionName` ("0.1.9" vs "0.1.10" sebagai string = salah).
//! - Exe yang sedang jalan TIDAK PERNAH ditimpa langsung; yang
//!   diganti helper adalah file sesudah proses Oasis mati.
//! - Hash salah = batal, file unduhan dihapus, status jujur.
//! - Semua fungsi di sini murni / tanpa Win32, jadi dites unit
//!   di VM Linux (`cargo test --lib`, `cargo test --test core`).
//!   Yang butuh Win32 cuma helper (`src/bin/oasis-updater.rs`)
//!   dan wiring UI (`src/app/`) — KECUALI satu fungsi:
//!   `launch_elevated_helper` (batch 12, § elevasi di bawah)
//!   yang #[cfg(windows)] dan memanggil ShellExecuteExW langsung;
//!   bagian murninya (pemetaan kode + pesan) yang dites di host.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};

/// Manifest desktop, file TERPISAH dari manifest Android:
/// https://bywan.my.id/oasis/update-desktop.json
/// (Android tetap android/dist/update.json, jangan dicampur).
pub const UPDATE_MANIFEST_URL: &str = "https://bywan.my.id/oasis/update-desktop.json";

/// Kode versi terinstall: angka terakhir `versionName`
/// ("0.1.45" -> 45, sama kayak versionCode Android).
pub fn current_version_code() -> u32 {
    version_code_from_name(env!("CARGO_PKG_VERSION")).unwrap_or(0)
}

pub fn current_version_name() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Angka terakhir nama versi ("0.1.45" -> 45). None kalau
/// bentuknya bukan `x.y.<angka>`.
pub fn version_code_from_name(name: &str) -> Option<u32> {
    name.trim().rsplit('.').next()?.parse::<u32>().ok()
}

/// Banding nama versi per segmen ANGKA (bukan string).
/// Jebakan: "0.1.9" > "0.1.10" kalau dibanding string, padahal
/// 9 < 10. Dipakai cuma buat tes/jaga-jaga; keputusan update
/// tetap `is_newer` (versionCode integer).
pub fn is_version_name_newer(old: &str, new: &str) -> bool {
    let parse = |s: &str| {
        s.trim()
            .split('.')
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    let (a, b) = (parse(old), parse(new));
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (
            a.get(i).copied().unwrap_or(0),
            b.get(i).copied().unwrap_or(0),
        );
        if y != x {
            return y > x;
        }
    }
    false
}

/// Manifest desktop. Format SAMA kayak android/dist/update.json
/// (versionCode integer, versionName, sha256, size, exeUrl,
/// notes) + tiga field opsional buat file pendamping desktop:
/// loaderUrl/loaderSha256/loaderSize (WebView2Loader.dll) dan
/// helperUrl/helperSha256/helperSize (oasis-updater.exe).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DesktopManifest {
    #[serde(rename = "versionCode")]
    pub version_code: u32,
    #[serde(rename = "versionName")]
    pub version_name: String,
    #[serde(rename = "sha256")]
    pub sha256: String,
    #[serde(rename = "size")]
    pub size: u64,
    #[serde(rename = "exeUrl")]
    pub exe_url: String,
    #[serde(default, rename = "notes")]
    pub notes: String,
    #[serde(default, rename = "loaderUrl")]
    pub loader_url: Option<String>,
    #[serde(default, rename = "loaderSha256")]
    pub loader_sha256: Option<String>,
    #[serde(default, rename = "loaderSize")]
    pub loader_size: Option<u64>,
    #[serde(default, rename = "helperUrl")]
    pub helper_url: Option<String>,
    #[serde(default, rename = "helperSha256")]
    pub helper_sha256: Option<String>,
    #[serde(default, rename = "helperSize")]
    pub helper_size: Option<u64>,
}

/// Parse manifest: JSON rusak / field wajib hilang / URL bukan
/// https / sha256 bukan 64 hex = Err jujur, bukan default karangan.
pub fn parse_manifest(text: &str) -> Result<DesktopManifest, String> {
    let m: DesktopManifest =
        serde_json::from_str(text).map_err(|e| format!("manifest update rusak: {e}"))?;
    if !m.exe_url.starts_with("https://") {
        return Err("manifest update rusak: exeUrl bukan https".into());
    }
    if m.sha256.trim().len() != 64 || !m.sha256.trim().chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("manifest update rusak: sha256 bukan 64 hex".into());
    }
    if m.version_name.trim().is_empty() {
        return Err("manifest update rusak: versionName kosong".into());
    }
    Ok(m)
}

/// Keputusan update: versionCode INTEGER vs terinstall.
/// 44 vs 45 = baru, 44 vs 44 = tidak, 45 vs 44 = tidak
/// (live lebih tua dari yang terinstall).
pub fn is_newer(installed_code: u32, manifest: &DesktopManifest) -> bool {
    manifest.version_code > installed_code
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex_bytes(&h.finalize())
}

fn hex_bytes(digest: &[u8]) -> String {
    let mut s = String::with_capacity(digest.len() * 2);
    for b in digest {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Benar cuma kalau hash yang diharapkan 64 hex dan SAMA
/// persis (case-insensitive) dengan hash bytes. Hash salah
/// bentuk = false, bukan error yang bisa kepleset lolos.
pub fn verify_sha256(bytes: &[u8], expected: &str) -> bool {
    let e = expected.trim().to_lowercase();
    e.len() == 64 && e.chars().all(|c| c.is_ascii_hexdigit()) && sha256_hex(bytes) == e
}

pub fn sha256_file(path: &std::path::Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("baca {} gagal: {e}", path.display()))?;
    Ok(sha256_hex(&bytes))
}

/// Jam WIB "HH:MM WIB" dari detik epoch UTC. Tanpa chrono:
/// WIB = UTC+7, hitung hari tidak dibutuhkan buat jam tampil.
pub fn fmt_wib(unix_secs: u64) -> String {
    let s = unix_secs + 7 * 3600;
    format!("{:02}:{:02} WIB", (s / 3600) % 24, (s / 60) % 60)
}

pub fn now_wib() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    fmt_wib(secs)
}

fn unix_millis() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// Folder data Oasis (%APPDATA%\Oasis di Windows,
/// ~/.config/oasis di Linux) — satu sumber, dari settings.
pub fn app_data_dir() -> PathBuf {
    crate::settings::settings_path()
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// %APPDATA%\Oasis\updates — unduhan update + pending +
/// hasil. Exe yang jalan TIDAK PERNAH ditimpa di sini.
pub fn updates_dir() -> PathBuf {
    app_data_dir().join("updates")
}

pub fn pending_path() -> PathBuf {
    updates_dir().join("pending.json")
}

pub fn result_path() -> PathBuf {
    updates_dir().join("update-result.json")
}

/// Yang ditulis app sebelum keluar + dibaca helper:
/// exe baru + hash + PID Oasis yang harus ditunggu mati +
/// exe tujuan + loader pendamping (kalau ikut diunduh).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PendingUpdate {
    pub pid: u32,
    #[serde(rename = "exePath")]
    pub exe_path: String,
    #[serde(rename = "newExe")]
    pub new_exe: String,
    #[serde(rename = "sha256")]
    pub sha256: String,
    #[serde(rename = "versionName")]
    pub version_name: String,
    #[serde(default, rename = "loaderNew")]
    pub loader_new: Option<String>,
    #[serde(default, rename = "loaderTarget")]
    pub loader_target: Option<String>,
}

impl PendingUpdate {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("pending.json rusak: {e}"))
    }
}

pub fn write_pending_to(path: &std::path::Path, pending: &PendingUpdate) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("buat folder update gagal: {e}"))?;
    }
    std::fs::write(path, pending.to_json())
        .map_err(|e| format!("tulis {} gagal: {e}", path.display()))
}

pub fn read_pending_from(path: &std::path::Path) -> Result<PendingUpdate, String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("baca {} gagal: {e}", path.display()))?;
    PendingUpdate::from_json(&text)
}

pub fn write_pending(pending: &PendingUpdate) -> Result<(), String> {
    write_pending_to(&pending_path(), pending)
}

/// Hasil yang ditulis helper sesudah ganti exe (atau gagal):
/// dibaca app SEKALI pas start berikutnya, lalu file dihapus.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UpdateResult {
    pub success: bool,
    #[serde(rename = "versionName")]
    pub version_name: String,
    #[serde(default)]
    pub error: Option<String>,
}

impl UpdateResult {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("update-result.json rusak: {e}"))
    }
    /// Pesan satu baris buat status/Settings. Berhasil =
    /// "Diupdate ke 0.1.x"; gagal = jujur + exe lama tetap jalan.
    pub fn message(&self) -> String {
        if self.success {
            format!("Diupdate ke {}", self.version_name)
        } else {
            format!(
                "Update gagal: {} (versi lama tetap jalan)",
                self.error
                    .clone()
                    .unwrap_or_else(|| "alasan tidak diketahui".into())
            )
        }
    }
}

/// Baca hasil update sebelumnya SEKALI lalu hapus file-nya
/// (biar tidak dilaporkan dua kali). None = tidak ada update
/// yang selesai sejak start terakhir / file rusak.
pub fn take_update_result() -> Option<UpdateResult> {
    let path = result_path();
    if !path.exists() {
        return None;
    }
    let text = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    UpdateResult::from_json(&text).ok()
}

// --- Elevasi helper update via UAC (pendekatan A, batch 12) ---
// Laporan: ~/workspace/oasis-uac-investigation.md §4A.
// Masalah: update in-app PASTI gagal di Program Files kalau
// helper jalan tanpa elevasi — `swap_file` (rename Oasis.exe)
// ditolak Access denied. Solusi: helper diluncurkan terelevasi
// via ShellExecuteExW verb "runas" (satu prompt UAC per update,
// tepat sesudah user klik "Update sekarang").
// PENGECUALIAN dari aturan modul ("semua fungsi di sini murni /
// tanpa Win32"): `launch_elevated_helper` di bawah ini
// #[cfg(windows)] dan memanggil Win32 langsung; yang dites unit
// di host (VM Linux) adalah bagian murninya — pemetaan kode
// error (`classify_elevated_launch_error`) + pesan status
// (`ElevatedLaunchError::message`). Perilaku runtime Windows
// (prompt UAC muncul, tolak = 1223, helper jalan terelevasi)
// TIDAK bisa dibuktikan di VM — harus dites live di laptop.

/// `GetLastError()` sesudah user menekan "No"/"Batal" di prompt
/// UAC: ERROR_CANCELLED.
pub const UAC_CANCELLED: u32 = 1223;

/// Gagal meluncurkan helper terelevasi. `Cancelled` = user
/// menolak prompt UAC (bukan error app); `Failed(kode)` = gagal
/// lain, kode mentah Windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElevatedLaunchError {
    Cancelled,
    Failed(u32),
}

impl ElevatedLaunchError {
    /// Pesan satu baris buat status/Settings — jujur, tanpa
    /// mengarang. `Cancelled` TIDAK menyebut "gagal" sebagai
    /// kesalahan app: update memang dibatalkan user di UAC.
    pub fn message(&self) -> String {
        match self {
            ElevatedLaunchError::Cancelled => "Update dibatalkan di prompt UAC".into(),
            ElevatedLaunchError::Failed(code) => {
                format!("Update batal: helper gagal diluncurkan (kode Windows {code})")
            }
        }
    }
}

/// Pemetaan murni kode `GetLastError()` -> hasil peluncuran.
/// 1223 (ERROR_CANCELLED) = tolak UAC; kode lain = gagal.
pub fn classify_elevated_launch_error(code: u32) -> ElevatedLaunchError {
    if code == UAC_CANCELLED {
        ElevatedLaunchError::Cancelled
    } else {
        ElevatedLaunchError::Failed(code)
    }
}

/// Luncurkan `oasis-updater.exe` TERELEVASI (verb "runas",
/// `pending_path` sebagai argumen), helper tanpa console
/// (`nShow` = SW_HIDE). Ok = prompt UAC diterima + helper jalan;
/// app pemanggil BOLEH keluar sesudah ini (urutan lama dipertahankan:
/// quit hanya sesudah spawn OK). Err = helper TIDAK jalan; app
/// JANGAN keluar, status jujur dari `ElevatedLaunchError::message`.
/// Handle proses helper (SEE_MASK_NOCLOSEPROCESS) ditutup segera —
/// kita tidak menunggu helper selesai.
#[cfg(windows)]
pub fn launch_elevated_helper(
    helper: &Path,
    pending_path: &Path,
) -> Result<(), ElevatedLaunchError> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, GetLastError};
    use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    let file: Vec<u16> = helper
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let params: Vec<u16> = pending_path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let verb: Vec<u16> = "runas".encode_utf16().chain(std::iter::once(0)).collect();
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(params.as_ptr()),
        nShow: 0, // SW_HIDE (helper tanpa console, windows_subsystem = "windows")
        ..Default::default()
    };
    let launched = unsafe { ShellExecuteExW(&mut info) };
    if launched.is_err() {
        let code = unsafe { GetLastError() }.0;
        return Err(classify_elevated_launch_error(code));
    }
    if !info.hProcess.is_invalid() {
        unsafe {
            let _ = CloseHandle(info.hProcess);
        }
    }
    Ok(())
}

/// Bukan Windows (host tes VM Linux): tidak ada UAC /
// ShellExecuteExW — peluncuran terelevasi tidak bisa jalan.
#[cfg(not(windows))]
pub fn launch_elevated_helper(
    _helper: &Path,
    _pending_path: &Path,
) -> Result<(), ElevatedLaunchError> {
    Err(ElevatedLaunchError::Failed(0))
}

/// Ambil manifest live (cache-buster + no-cache kayak APK
/// v0.1.36: CDN/GitHub Pages bisa menyajikan manifest lama
/// sampai 10 menit). Jaringan gagal = Err jujur.
pub fn fetch_manifest() -> Result<DesktopManifest, String> {
    let url = format!("{}?t={}", UPDATE_MANIFEST_URL, unix_millis());
    let mut resp = crate::http_agent()
        .get(&url)
        .header("Cache-Control", "no-cache")
        .call()
        .map_err(|e| format!("jaringan: {e}"))?;
    let status = resp.status().as_u16();
    if status != 200 {
        return Err(format!("HTTP {status} dari {UPDATE_MANIFEST_URL}"));
    }
    let text = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("respons tidak terbaca: {e}"))?;
    parse_manifest(&text)
}

/// Unduh satu file + verifikasi ukuran + SHA-256 SEBELUM
/// dipakai. Hash/ukuran salah = file dihapus + Err (batal,
/// bukan lanjut dengan file rusak).
pub fn download_verified(
    url: &str,
    dest: &std::path::Path,
    expected_sha256: &str,
    expected_size: u64,
) -> Result<u64, String> {
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("buat folder update gagal: {e}"))?;
    }
    let resp = crate::http_agent()
        .get(url)
        .call()
        .map_err(|e| format!("jaringan: {e}"))?;
    let status = resp.status().as_u16();
    if status != 200 {
        return Err(format!("HTTP {status} dari {url}"));
    }
    let mut reader = resp.into_body().into_reader();
    let mut file =
        std::fs::File::create(dest).map_err(|e| format!("buat {} gagal: {e}", dest.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    let mut total: u64 = 0;
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("unduh {url} putus: {e}"))?;
        if n == 0 {
            break;
        }
        use std::io::Write;
        file.write_all(&buf[..n])
            .map_err(|e| format!("tulis {} gagal: {e}", dest.display()))?;
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    drop(file);
    let fail = |why: String| {
        let _ = std::fs::remove_file(dest);
        Err(why)
    };
    if expected_size > 0 && total != expected_size {
        return fail(format!(
            "ukuran {url} tidak cocok: dapat {total}, manifest {expected_size}"
        ));
    }
    if !expected_sha256.trim().is_empty() {
        let got = hex_bytes(&hasher.finalize());
        if got != expected_sha256.trim().to_lowercase() {
            return fail(format!(
                "SHA-256 {url} tidak cocok (file dihapus, update dibatalkan)"
            ));
        }
    }
    Ok(total)
}

/// Helper baru yang diunduh ke updates/oasis-updater.exe
/// dipasang ke samping Oasis.exe pas app buka lagi — helper
/// TIDAK jalan saat itu, jadi filenya tidak terkunci (helper
/// tidak bisa menimpa dirinya sendiri selagi jalan).
/// Kembalian: Some(pesan) kalau ada helper baru yang dipasang.
///
/// KEPUTUSAN SADAR (batch 12, pendekatan A — BUKAN bug):
/// helper DIPATOK ke versi installer. Di Program Files,
/// `fs::write` ke samping exe DITOLAK buat proses tanpa elevasi,
/// jadi fungsi ini gagal diam-diam (`Err(_) => None`) dan helper
/// baru TIDAK PERNAH terpasang lewat jalur in-app — helper baru
/// hanya masuk lewat Setup installer (yang jalan terelevasi).
/// Ini disengaja: update exe+loader tidak lewat jalur ini
/// (mereka diganti helper yang terelevasi), jadi gagal diam-diam
/// di sini tidak merusak update. JANGAN "memperbaiki" ini dengan
/// meluncurkan helper kedua yang terelevasi dari start-up —
/// prompt UAC tiap buka app bukan perilaku yang dimau.
pub fn install_staged_helper() -> Option<String> {
    let staged = updates_dir().join("oasis-updater.exe");
    let staged_bytes = std::fs::read(&staged).ok()?;
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))?;
    let target = exe_dir.join("oasis-updater.exe");
    if let Ok(cur) = std::fs::read(&target) {
        if sha256_hex(&cur) == sha256_hex(&staged_bytes) {
            let _ = std::fs::remove_file(&staged);
            return None;
        }
    }
    match std::fs::write(&target, &staged_bytes) {
        Ok(()) => {
            let _ = std::fs::remove_file(&staged);
            Some("Helper update ikut diperbarui.".into())
        }
        Err(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest_json(code: u32, name: &str) -> String {
        format!(
            r#"{{"versionCode":{code},"versionName":"{name}","sha256":"{}","size":1234,"exeUrl":"https://bywan.my.id/oasis/Oasis.exe","notes":"tes"}}"#,
            "a".repeat(64)
        )
    }

    #[test]
    fn parse_manifest_valid_format_android() {
        // Format SAMA kayak android/dist/update.json (field
        // camelCase, versionCode integer) + exeUrl desktop.
        let m = parse_manifest(&manifest_json(45, "0.1.45")).unwrap();
        assert_eq!(m.version_code, 45);
        assert_eq!(m.version_name, "0.1.45");
        assert_eq!(m.exe_url, "https://bywan.my.id/oasis/Oasis.exe");
        assert_eq!(m.notes, "tes");
        assert_eq!(m.loader_url, None);
    }

    #[test]
    fn parse_manifest_field_hilang_dan_json_rusak() {
        // versionCode hilang.
        let hilang = r#"{"versionName":"0.1.45","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","size":1,"exeUrl":"https://x/Oasis.exe"}"#;
        assert!(parse_manifest(hilang).is_err());
        // exeUrl hilang.
        let hilang2 = r#"{"versionCode":45,"versionName":"0.1.45","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","size":1}"#;
        assert!(parse_manifest(hilang2).is_err());
        // JSON rusak.
        assert!(parse_manifest("{bukan json").is_err());
        assert!(parse_manifest("").is_err());
        // sha256 bukan 64 hex.
        let sha_pendek = manifest_json(45, "0.1.45").replace(&"a".repeat(64), "abc");
        assert!(parse_manifest(&sha_pendek).is_err());
        // exeUrl bukan https.
        let http = manifest_json(45, "0.1.45").replace("https://bywan.my.id", "http://bywan.my.id");
        assert!(parse_manifest(&http).is_err());
    }

    #[test]
    fn banding_version_code_integer_bukan_string() {
        // 44 vs 45 = baru; 44 vs 44 = tidak; live lebih tua
        // dari terinstall = tidak.
        let baru = parse_manifest(&manifest_json(45, "0.1.45")).unwrap();
        let sama = parse_manifest(&manifest_json(44, "0.1.44")).unwrap();
        let tua = parse_manifest(&manifest_json(43, "0.1.43")).unwrap();
        assert!(is_newer(44, &baru));
        assert!(!is_newer(44, &sama));
        assert!(!is_newer(45, &tua));
        assert!(!is_newer(44, &tua));
    }

    #[test]
    fn jebakan_string_019_vs_0110() {
        // Sebagai string "0.1.9" > "0.1.10" (karakter '9' >
        // '1') — banding string SALAH. Per segmen angka:
        // 9 < 10, jadi 0.1.10 lebih baru dari 0.1.9.
        assert!("0.1.9" > "0.1.10");
        assert!(is_version_name_newer("0.1.9", "0.1.10"));
        assert!(!is_version_name_newer("0.1.10", "0.1.9"));
        assert!(!is_version_name_newer("0.1.45", "0.1.45"));
        assert!(is_version_name_newer("0.1.44", "0.1.45"));
        assert!(!is_version_name_newer("0.1.45", "0.1.44"));
        assert_eq!(version_code_from_name("0.1.45"), Some(45));
        assert_eq!(version_code_from_name("0.1.9"), Some(9));
        assert_eq!(version_code_from_name("0.1"), Some(1));
        assert_eq!(version_code_from_name(""), None);
    }

    #[test]
    fn sha256_vektor_dikenal_abc() {
        // Vektor NIST: SHA-256("abc") =
        // ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad.
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(verify_sha256(
            b"abc",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        ));
        // Huruf besar di hash yang diharapkan tetap lolos.
        assert!(verify_sha256(
            b"abc",
            "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
        ));
        assert!(!verify_sha256(b"abc", "00".repeat(32).as_str()));
        assert!(!verify_sha256(
            b"abd",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        ));
        assert!(!verify_sha256(b"abc", "pendek"));
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn pending_json_round_trip() {
        let p = PendingUpdate {
            pid: 1234,
            exe_path: "C:\\Oasis\\Oasis.exe".into(),
            new_exe: "C:\\Users\\x\\AppData\\Roaming\\Oasis\\updates\\Oasis.exe".into(),
            sha256: "a".repeat(64),
            version_name: "0.1.45".into(),
            loader_new: Some(
                "C:\\Users\\x\\AppData\\Roaming\\Oasis\\updates\\WebView2Loader.dll".into(),
            ),
            loader_target: Some("C:\\Oasis\\WebView2Loader.dll".into()),
        };
        let back = PendingUpdate::from_json(&p.to_json()).unwrap();
        assert_eq!(p, back);
        // Field opsional boleh hilang (pending lama).
        let tanpa_loader = r#"{"pid":7,"exePath":"C:\\Oasis\\Oasis.exe","newExe":"C:\\U\\Oasis.exe","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","versionName":"0.1.45"}"#;
        let q = PendingUpdate::from_json(tanpa_loader).unwrap();
        assert_eq!(q.pid, 7);
        assert_eq!(q.loader_new, None);
        // JSON rusak = Err.
        assert!(PendingUpdate::from_json("{rusak").is_err());
        // Hasil update: pesan berhasil/gagal jujur.
        let ok = UpdateResult {
            success: true,
            version_name: "0.1.45".into(),
            error: None,
        };
        assert_eq!(UpdateResult::from_json(&ok.to_json()).unwrap(), ok);
        assert_eq!(ok.message(), "Diupdate ke 0.1.45");
        let gagal = UpdateResult {
            success: false,
            version_name: "0.1.45".into(),
            error: Some("SHA-256 tidak cocok".into()),
        };
        assert!(gagal.message().contains("Update gagal"));
        assert!(gagal.message().contains("versi lama tetap jalan"));
    }

    #[test]
    fn fmt_wib_dari_epoch() {
        // Epoch UTC 00:00 = WIB 07:00; 01:00 UTC = 08:00 WIB.
        assert_eq!(fmt_wib(0), "07:00 WIB");
        assert_eq!(fmt_wib(3600), "08:00 WIB");
        assert_eq!(fmt_wib(17 * 3600 + 30 * 60), "00:30 WIB");
    }

    #[test]
    fn kode_versi_terinstall_ikut_cargo_toml() {
        // Sesudah bump 0.1.57, kode terinstall harus 57 —
        // kalau ini gagal, Cargo.toml belum dibump.
        assert_eq!(current_version_name(), "0.1.57");
        assert_eq!(current_version_code(), 57);
    }

    #[test]
    fn uac_batal_peta_1223_dan_pesan_jujur() {
        // Batch 12 (a): pemetaan murni kode GetLastError() —
        // dites di host, tanpa Win32. 1223 = user tolak prompt
        // UAC (ERROR_CANCELLED); kode lain = gagal biasa.
        assert_eq!(UAC_CANCELLED, 1223);
        assert_eq!(
            classify_elevated_launch_error(1223),
            ElevatedLaunchError::Cancelled
        );
        assert_eq!(
            classify_elevated_launch_error(5),
            ElevatedLaunchError::Failed(5)
        );
        assert_eq!(
            classify_elevated_launch_error(0),
            ElevatedLaunchError::Failed(0)
        );
        assert_eq!(
            ElevatedLaunchError::Cancelled.message(),
            "Update dibatalkan di prompt UAC"
        );
        assert_eq!(
            ElevatedLaunchError::Failed(5).message(),
            "Update batal: helper gagal diluncurkan (kode Windows 5)"
        );
        // Pesan batal-UAC TIDAK boleh menyebut "gagal" sebagai
        // kesalahan app — penolakan user bukan error.
        assert!(!ElevatedLaunchError::Cancelled.message().contains("gagal"));
    }
}
