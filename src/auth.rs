//! Login YouTube OPSIONAL lewat OAuth 2.0 device flow resmi Google
//! (jalur TV/limited-input yang sama dipakai ytmusicapi).
//!
//! Kenapa jalur ini, bukan cookie SAPISID / WebView:
//! - Password diisi Mr Wan sendiri di halaman resmi Google
//!   (verification_url), Oasis tidak pernah melihat password.
//! - Tidak ada WebView nyala terus; browser sistem dibuka sekali.
//! - Cookie browser = kunci sesi penuh yang gampang bocor dan
//!   kedaluwarsa; token OAuth bisa dicabut dari akun Google.
//!
//! Harga jujurnya: sejak Nov 2024 Google menghapus client OAuth
//! bersama ytmusicapi, jadi login butuh OAuth client ID/secret
//! "TVs and Limited Input devices" milik Mr Wan sendiri dari Google
//! Cloud Console (sekali buat). Dan innertube tetap antarmuka privat:
//! token bisa ditolak YouTube Music sewaktu-waktu (laporan Sep 2025
//! OAuth mulai kehilangan akses YTM) — guest mode tetap jalan penuh,
//! login gagal tidak merusak apa pun. Sesi disimpan DPAPI di Windows
//! (%APPDATA%\Oasis\auth.bin), tidak pernah masuk log/settings.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

pub const SCOPE: &str = "https://www.googleapis.com/auth/youtube";
const DEVICE_URL: &str = "https://oauth2.googleapis.com/device/code";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const DEVICE_GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";

#[derive(Clone, Serialize, Deserialize)]
pub struct Session {
    pub client_id: String,
    pub client_secret: String,
    pub access_token: String,
    pub refresh_token: String,
    /// Unix epoch detik saat access_token kedaluwarsa.
    pub expires_at: u64,
    #[serde(default)]
    pub account_name: String,
}

// Debug manual: token/secret tidak boleh bocor ke log/panic.
impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session")
            .field("account_name", &self.account_name)
            .field("expires_at", &self.expires_at)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_url: String,
    pub interval_sec: u64,
    pub expires_in_sec: u64,
}

#[derive(Debug, PartialEq)]
pub enum Poll {
    Pending,
    SlowDown,
    Denied,
    Expired,
}

fn now_sec() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn post_form(url: &str, fields: &[(&str, &str)]) -> Result<Value, String> {
    // Agent khusus login: status 4xx BUKAN error transport di sini,
    // body-nya yang bilang authorization_pending/slow_down/dst.
    let mut tls = ureq::tls::TlsConfig::builder()
        .root_certs(ureq::tls::RootCerts::PlatformVerifier);
    #[cfg(windows)]
    {
        tls = tls.provider(ureq::tls::TlsProvider::NativeTls);
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(std::time::Duration::from_secs(8)))
        .timeout_per_read(Some(std::time::Duration::from_secs(20)))
        .tls_config(tls.build())
        .build()
        .into();
    let mut resp = agent
        .post(url)
        .send_form(fields.iter().copied())
        .map_err(|e| format!("jaringan login: {e}"))?;
    resp.body_mut()
        .read_json::<Value>()
        .map_err(|e| format!("respons login tidak terbaca: {e}"))
}

pub fn parse_device_code(data: &Value) -> Result<DeviceCode, String> {
    if let Some(err) = data.get("error").and_then(|v| v.as_str()) {
        return Err(format!("Google menolak permintaan kode: {err}"));
    }
    let get = |k: &str| data.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let dc = DeviceCode {
        device_code: get("device_code"),
        user_code: get("user_code"),
        verification_url: {
            let u = get("verification_url");
            if u.is_empty() { get("verification_uri") } else { u }
        },
        interval_sec: data.get("interval").and_then(|v| v.as_u64()).unwrap_or(5).max(1),
        expires_in_sec: data.get("expires_in").and_then(|v| v.as_u64()).unwrap_or(1800),
    };
    if dc.device_code.is_empty() || dc.user_code.is_empty() || dc.verification_url.is_empty() {
        return Err("Google tidak memberi kode login lengkap".into());
    }
    Ok(dc)
}

pub fn request_device_code(client_id: &str) -> Result<DeviceCode, String> {
    let data = post_form(DEVICE_URL, &[("client_id", client_id), ("scope", SCOPE)])?;
    parse_device_code(&data)
}

/// Vonis satu respons polling token. Ok(session-fields) kalau token
/// sudah keluar; Err(Poll) kalau masih harus nunggu/berhenti.
pub fn parse_poll(
    data: &Value,
    client_id: &str,
    client_secret: &str,
) -> Result<Session, Poll> {
    if let Some(tok) = data.get("access_token").and_then(|v| v.as_str()) {
        return Ok(Session {
            client_id: client_id.into(),
            client_secret: client_secret.into(),
            access_token: tok.into(),
            refresh_token: data
                .get("refresh_token")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .into(),
            expires_at: now_sec()
                + data.get("expires_in").and_then(|v| v.as_u64()).unwrap_or(3600),
            account_name: String::new(),
        });
    }
    match data.get("error").and_then(|v| v.as_str()).unwrap_or("") {
        "authorization_pending" => Err(Poll::Pending),
        "slow_down" => Err(Poll::SlowDown),
        "access_denied" => Err(Poll::Denied),
        _ => Err(Poll::Expired),
    }
}

/// Poll sampai Mr Wan menyetujui di browser, menolak, atau kode
/// kedaluwarsa. `on_code` dipanggil sekali dengan kode buat
/// ditampilkan/dibuka browsernya oleh UI.
pub fn login_blocking<F: FnOnce(&DeviceCode)>(
    client_id: &str,
    client_secret: &str,
    on_code: F,
) -> Result<Session, String> {
    let dc = request_device_code(client_id)?;
    on_code(&dc);
    let deadline = now_sec() + dc.expires_in_sec;
    let mut interval = dc.interval_sec;
    loop {
        std::thread::sleep(std::time::Duration::from_secs(interval));
        if now_sec() > deadline {
            return Err("Kode login kedaluwarsa, coba lagi.".into());
        }
        let data = post_form(
            TOKEN_URL,
            &[
                ("client_id", client_id),
                ("client_secret", client_secret),
                ("device_code", &dc.device_code),
                ("grant_type", DEVICE_GRANT),
            ],
        )?;
        match parse_poll(&data, client_id, client_secret) {
            Ok(s) => return Ok(s),
            Err(Poll::Pending) => continue,
            Err(Poll::SlowDown) => interval += 5,
            Err(Poll::Denied) => return Err("Login ditolak di halaman Google.".into()),
            Err(Poll::Expired) => {
                return Err("Kode login tidak berlaku lagi, coba lagi.".into())
            }
        }
    }
}

/// Access token yang masih berlaku; refresh kalau sudah/nyaris
/// kedaluwarsa. Mengembalikan true kalau sesi berubah (perlu disimpan).
pub fn ensure_fresh(s: &mut Session) -> Result<bool, String> {
    if s.expires_at > now_sec() + 60 {
        return Ok(false);
    }
    if s.refresh_token.is_empty() {
        return Err("Sesi login kedaluwarsa, login lagi.".into());
    }
    let data = post_form(
        TOKEN_URL,
        &[
            ("client_id", &s.client_id),
            ("client_secret", &s.client_secret),
            ("refresh_token", &s.refresh_token),
            ("grant_type", "refresh_token"),
        ],
    )?;
    let tok = data
        .get("access_token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            let e = data.get("error").and_then(|v| v.as_str()).unwrap_or("?");
            format!("Refresh sesi ditolak Google ({e}), login lagi.")
        })?;
    s.access_token = tok.into();
    s.expires_at = now_sec() + data.get("expires_in").and_then(|v| v.as_u64()).unwrap_or(3600);
    if let Some(rt) = data.get("refresh_token").and_then(|v| v.as_str()) {
        if !rt.is_empty() {
            s.refresh_token = rt.into();
        }
    }
    Ok(true)
}

pub fn auth_path() -> PathBuf {
    crate::settings::settings_path().with_file_name("auth.bin")
}

pub fn save_session(s: &Session) -> Result<(), String> {
    save_session_to(&auth_path(), s)
}

pub fn load_session() -> Option<Session> {
    load_session_from(&auth_path())
}

pub fn delete_session() {
    let _ = std::fs::remove_file(auth_path());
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
        CryptProtectData, CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN,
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
        let _ = windows::Win32::Foundation::LocalFree(
            windows::Win32::Foundation::HLOCAL(out.pbData as *mut core::ffi::c_void),
        );
        Ok(bytes)
    }
}

#[cfg(windows)]
fn unprotect(blob: &[u8]) -> Result<Vec<u8>, String> {
    use windows::Win32::Security::Cryptography::{
        CryptUnprotectData, CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN,
    };
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: blob.len() as u32,
            pbData: blob.as_ptr() as *mut u8,
        };
        let mut out = CRYPT_INTEGER_BLOB::default();
        CryptUnprotectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out)
            .map_err(|e| format!("DPAPI gagal membuka sesi: {e}"))?;
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = windows::Win32::Foundation::LocalFree(
            windows::Win32::Foundation::HLOCAL(out.pbData as *mut core::ffi::c_void),
        );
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
    use serde_json::json;

    #[test]
    fn device_code_parse() {
        let dc = parse_device_code(&json!({
            "device_code": "dev123", "user_code": "ABCD-EFGH",
            "verification_url": "https://www.google.com/device",
            "interval": 5, "expires_in": 1800
        }))
        .unwrap();
        assert_eq!(dc.user_code, "ABCD-EFGH");
        assert_eq!(dc.interval_sec, 5);
        assert!(parse_device_code(&json!({"error": "invalid_client"})).is_err());
        assert!(parse_device_code(&json!({})).is_err());
    }

    #[test]
    fn poll_verdicts() {
        assert_eq!(
            parse_poll(&json!({"error": "authorization_pending"}), "i", "s").unwrap_err(),
            Poll::Pending
        );
        assert_eq!(
            parse_poll(&json!({"error": "slow_down"}), "i", "s").unwrap_err(),
            Poll::SlowDown
        );
        assert_eq!(
            parse_poll(&json!({"error": "access_denied"}), "i", "s").unwrap_err(),
            Poll::Denied
        );
        let s = parse_poll(
            &json!({"access_token": "at", "refresh_token": "rt", "expires_in": 3600}),
            "i",
            "s",
        )
        .unwrap();
        assert_eq!(s.access_token, "at");
        assert!(s.expires_at > now_sec());
        // Debug tidak membocorkan token/secret.
        let dbg = format!("{s:?}");
        assert!(!dbg.contains("at\"") && !dbg.contains("rt"));
    }

    #[test]
    fn session_roundtrip_file() {
        let dir = std::env::temp_dir().join("oasis-auth-test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("auth.bin");
        let s = Session {
            client_id: "id".into(),
            client_secret: "secret".into(),
            access_token: "tok".into(),
            refresh_token: "ref".into(),
            expires_at: 9999999999,
            account_name: "Mr Wan".into(),
        };
        save_session_to(&path, &s).unwrap();
        let back = load_session_from(&path).unwrap();
        assert_eq!(back.account_name, "Mr Wan");
        assert_eq!(back.refresh_token, "ref");
        let _ = std::fs::remove_file(&path);
    }
}
