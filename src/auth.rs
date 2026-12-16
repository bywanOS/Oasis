//! Login YouTube OPSIONAL simpel kayak Resona (gas Mr Wan
//! 2026-12-10 15:07 WIB, menggantikan OAuth Client ID batch 6 yang
//! dinilai ribet): klik Login YouTube -> jendela login Google
//! kebuka (WebView2 hanya hidup selama jendela login, lihat
//! app/login.rs) -> dia login kayak biasa -> cookie sesi diambil,
//! jendela ditutup, WebView mati. TANPA Client ID, TANPA Google
//! Cloud Console. Password hanya di halaman Google, Oasis tidak
//! pernah melihatnya.
//!
//! Harga jujurnya: cookie sesi = kunci akun, jadi disimpan
//! terenkripsi DPAPI di laptop (%APPDATA%\Oasis\auth.bin), tidak
//! masuk log/settings, logout menghapus sesi + profil WebView
//! login. Google bisa menolak login tertanam sewaktu-waktu;
//! cadangan di UI: login di browser biasa + tempel cookie manual.
//! Guest mode tetap full; sesi kedaluwarsa/ditolak = jatuh ke
//! Home umum + status jujur, tidak merusak apa pun.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Serialize, Deserialize)]
pub struct Session {
    /// Header Cookie lengkap buat music.youtube.com (SAPISID dkk).
    pub cookie: String,
    #[serde(default)]
    pub account_name: String,
    /// Foto akun asli account_menu (APK v31), kosong = fallback inisial.
    #[serde(default)]
    pub account_photo: String,
}

// Debug manual: cookie tidak boleh bocor ke log/panic.
impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session")
            .field("account_name", &self.account_name)
            .finish_non_exhaustive()
    }
}

/// Ambil nilai satu cookie dari header "a=1; b=2".
pub fn cookie_value(header: &str, name: &str) -> Option<String> {
    for part in header.split(';') {
        let part = part.trim();
        if let Some((k, v)) = part.split_once('=') {
            if k.trim() == name && !v.trim().is_empty() {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

/// Normalisasi + validasi header cookie tempelan manual / hasil
/// jendela login. Wajib ada SAPISID atau __Secure-3PAPISID (itu
/// yang membuktikan sesi login Google); pasangan rusak dibuang,
/// CR/LF dibuang biar tidak bisa menyuntik header lain.
pub fn normalize_cookie(raw: &str) -> Option<String> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    // Tempelan bisa multi-baris header: ambil baris Cookie-nya saja
    // kalau ada, baris header lain dibuang.
    let raw = raw
        .lines()
        .find(|l| l.trim_start().to_ascii_lowercase().starts_with("cookie:"))
        .map(|l| l.trim_start()[7..].to_string())
        .unwrap_or_else(|| raw.lines().next().unwrap_or("").to_string());
    for part in raw.split(';') {
        let part = part.trim().trim_start_matches("Cookie:").trim();
        if let Some((k, v)) = part.split_once('=') {
            let (k, v) = (k.trim(), v.trim());
            if k.is_empty()
                || v.is_empty()
                || k.contains(char::is_whitespace)
                || v.contains(char::is_whitespace)
            {
                continue;
            }
            if let Some(slot) = pairs.iter_mut().find(|(name, _)| name == k) {
                slot.1 = v.to_string();
            } else {
                pairs.push((k.to_string(), v.to_string()));
            }
        }
    }
    let header = pairs
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("; ");
    if cookie_value(&header, "SAPISID").is_some()
        || cookie_value(&header, "__Secure-3PAPISID").is_some()
    {
        Some(header)
    } else {
        None
    }
}

fn now_sec() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Header Authorization innertube dari cookie sesi, pola
/// ytmusicapi: SAPISIDHASH/SAPISID1PHASH/SAPISID3PHASH =
/// sha1("{ts} {sapisid} {origin}").
pub fn authorization_header(cookie: &str) -> Option<String> {
    authorization_header_at(cookie, now_sec())
}

pub fn authorization_header_at(cookie: &str, ts: u64) -> Option<String> {
    let origin = "https://music.youtube.com";
    let mut parts = Vec::new();
    for (scheme, name) in [
        ("SAPISIDHASH", "SAPISID"),
        ("SAPISID1PHASH", "__Secure-1PAPISID"),
        ("SAPISID3PHASH", "__Secure-3PAPISID"),
    ] {
        if let Some(v) = cookie_value(cookie, name) {
            let digest = sha1_hex(format!("{ts} {v} {origin}").as_bytes());
            parts.push(format!("{scheme} {ts}_{digest}"));
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" "))
    }
}

/// SHA-1 kecil mandiri (cuma buat SAPISIDHASH; tidak perlu crate).
pub fn sha1_hex(data: &[u8]) -> String {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let tmp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = tmp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

pub fn auth_path() -> PathBuf {
    crate::settings::settings_path().with_file_name("auth.bin")
}

/// Profil WebView2 khusus jendela login. Dihapus saat logout.
pub fn login_profile_dir() -> PathBuf {
    crate::settings::settings_path().with_file_name("webview-login")
}

pub fn save_session(s: &Session) -> Result<(), String> {
    save_session_to(&auth_path(), s)
}

pub fn load_session() -> Option<Session> {
    let s = load_session_from(&auth_path())?;
    // Sesi format lama (OAuth batch 6) tidak punya cookie ->
    // normalize gagal -> mode tamu, bukan error.
    normalize_cookie(&s.cookie).map(|cookie| Session {
        cookie,
        account_name: s.account_name,
        account_photo: s.account_photo,
    })
}

pub fn delete_session() {
    let _ = std::fs::remove_file(auth_path());
    let _ = std::fs::remove_dir_all(login_profile_dir());
}

pub fn save_session_to(path: &std::path::Path, s: &Session) -> Result<(), String> {
    let plain = serde_json::to_vec(s).map_err(|e| e.to_string())?;
    let blob = protect(&plain)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, blob).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn load_session_from(path: &std::path::Path) -> Option<Session> {
    let blob = std::fs::read(path).ok()?;
    let plain = unprotect(&blob).ok()?;
    serde_json::from_slice(&plain).ok()
}

/// Windows: DPAPI (terikat akun Windows Mr Wan, file curian tidak
/// kebuka di mesin/akun lain). Non-Windows cuma buat probe VM:
/// apa adanya + chmod 600, TIDAK dijanjikan terenkripsi.
#[cfg(windows)]
fn protect(plain: &[u8]) -> Result<Vec<u8>, String> {
    use windows::Win32::Security::Cryptography::{
        CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: plain.len() as u32,
            pbData: plain.as_ptr() as *mut u8,
        };
        let mut out = CRYPT_INTEGER_BLOB::default();
        CryptProtectData(
            &input,
            windows::core::w!("Oasis YouTube session"),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
        .map_err(|e| format!("DPAPI gagal menyimpan sesi: {e}"))?;
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = windows::Win32::Foundation::LocalFree(windows::Win32::Foundation::HLOCAL(
            out.pbData as *mut core::ffi::c_void,
        ));
        Ok(bytes)
    }
}

#[cfg(windows)]
fn unprotect(blob: &[u8]) -> Result<Vec<u8>, String> {
    use windows::Win32::Security::Cryptography::{
        CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: blob.len() as u32,
            pbData: blob.as_ptr() as *mut u8,
        };
        let mut out = CRYPT_INTEGER_BLOB::default();
        CryptUnprotectData(
            &input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
        .map_err(|e| format!("DPAPI gagal membuka sesi: {e}"))?;
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = windows::Win32::Foundation::LocalFree(windows::Win32::Foundation::HLOCAL(
            out.pbData as *mut core::ffi::c_void,
        ));
        Ok(bytes)
    }
}

#[cfg(not(windows))]
fn protect(plain: &[u8]) -> Result<Vec<u8>, String> {
    Ok(plain.to_vec())
}

#[cfg(not(windows))]
fn unprotect(blob: &[u8]) -> Result<Vec<u8>, String> {
    Ok(blob.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha1_vectors() {
        assert_eq!(sha1_hex(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            sha1_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "84983e441c3bd26ebaae4aa1f95129e5e54670f1"
        );
    }

    #[test]
    fn cookie_normalize_and_hash() {
        let raw =
            "Cookie: VISITOR_INFO1_LIVE=x; SAPISID=abc123; __Secure-3PAPISID=def456\r\nJahat: 1";
        let h = normalize_cookie(raw).unwrap();
        assert!(h.contains("SAPISID=abc123"));
        assert!(!h.contains("Jahat"));
        assert_eq!(cookie_value(&h, "SAPISID").unwrap(), "abc123");
        let auth = authorization_header_at(&h, 1700000000).unwrap();
        let expect = format!(
            "SAPISIDHASH 1700000000_{}",
            sha1_hex(b"1700000000 abc123 https://music.youtube.com")
        );
        assert!(auth.starts_with(&expect), "{auth}");
        assert!(auth.contains("SAPISID3PHASH 1700000000_"));
        // Tanpa SAPISID = bukan sesi login.
        assert!(normalize_cookie("VISITOR_INFO1_LIVE=x; PREF=y").is_none());
        assert!(authorization_header_at("PREF=y", 1).is_none());
    }

    #[test]
    fn session_roundtrip_file() {
        let dir = std::env::temp_dir().join("oasis-auth-test7");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("auth.bin");
        let s = Session {
            cookie: "SAPISID=rahasia123".into(),
            account_name: "Mr Wan".into(),
            account_photo: String::new(),
        };
        save_session_to(&path, &s).unwrap();
        let back = load_session_from(&path).unwrap();
        assert_eq!(back.account_name, "Mr Wan");
        assert_eq!(back.cookie, "SAPISID=rahasia123");
        // Debug tidak membocorkan cookie.
        assert!(!format!("{s:?}").contains("rahasia123"));
        let _ = std::fs::remove_file(&path);
    }
}
