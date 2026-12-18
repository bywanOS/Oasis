//! Jendela login Google simpel kayak Resona: WebView2 HANYA hidup
//! selama jendela ini kebuka (thread sendiri + message loop
//! sendiri). Klik Login YouTube -> jendela ini -> Mr Wan login di
//! halaman Google -> mendarat di music.youtube.com -> cookie sesi
//! diambil -> jendela ditutup -> controller.Close + thread mati,
//! proses WebView ikut mati, RAM balik. Password tidak pernah
//! lewat Oasis. Profil WebView khusus di %APPDATA%\Oasis\
//! webview-login, dihapus saat logout (auth::delete_session).

use super::Msg;
use std::sync::mpsc::{channel, Sender};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{
    CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler,
    GetCookiesCompletedHandler,
};
use windows62::core::{w, Interface, PCWSTR, PWSTR};
use windows62::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows62::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, COINIT_APARTMENTTHREADED};
use windows62::Win32::System::LibraryLoader::GetModuleHandleW;
use windows62::Win32::UI::WindowsAndMessaging::*;

const LOGIN_URL: &str = "https://accounts.google.com/ServiceLogin?service=youtube&continue=https%3A%2F%2Fmusic.youtube.com%2F";
const TIMER_CHECK: usize = 7;

struct LoginState {
    controller: Option<ICoreWebView2Controller>,
    webview: Option<ICoreWebView2>,
    tx: Sender<Msg>,
    main_hwnd: isize,
    done: bool,
    checking: bool,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn pwstr_to_string(p: PWSTR) -> String {
    if p.is_null() {
        return String::new();
    }
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0 as *const core::ffi::c_void));
    s
}

/// Buka jendela login di thread sendiri. Hasil dikirim lewat
/// Msg::AuthDone / Msg::AuthWindowClosed ke UI utama.
pub fn open_login_window(tx: Sender<Msg>, main_hwnd: isize) {
    let _ = std::thread::Builder::new()
        .name("oasis-login".into())
        .stack_size(1024 * 1024)
        .spawn(move || unsafe { run_login_window(tx, main_hwnd) });
}

unsafe fn run_login_window(tx: Sender<Msg>, main_hwnd: isize) {
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    let fail = |tx: &Sender<Msg>, e: String| {
        let _ = tx.send(Msg::AuthDone(Err(e)));
        post_async(main_hwnd);
    };
    let hinst = match GetModuleHandleW(None) {
        Ok(h) => h,
        Err(e) => return fail(&tx, format!("Jendela login gagal dibuka: {e}")),
    };
    let class_name = w!("OasisLoginWindow");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(login_wndproc),
        hInstance: hinst.into(),
        lpszClassName: class_name,
        hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
        ..Default::default()
    };
    RegisterClassW(&wc);
    let hwnd = match CreateWindowExW(
        WINDOW_EX_STYLE(0),
        class_name,
        w!("Login YouTube — Oasis"),
        WS_OVERLAPPEDWINDOW,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        540,
        700,
        None,
        None,
        Some(hinst.into()),
        None,
    ) {
        Ok(h) => h,
        Err(_) => return fail(&tx, "Jendela login gagal dibuka.".into()),
    };
    super::set_dark_frame(windows::Win32::Foundation::HWND(hwnd.0 as isize));
    if let Ok(icon) = LoadIconW(Some(hinst.into()), PCWSTR(1 as *const u16)) {
        let _ = SendMessageW(
            hwnd,
            WM_SETICON,
            Some(WPARAM(1)),
            Some(LPARAM(icon.0 as isize)),
        );
        let _ = SendMessageW(
            hwnd,
            WM_SETICON,
            Some(WPARAM(0)),
            Some(LPARAM(icon.0 as isize)),
        );
    }
    let state = Box::new(LoginState {
        controller: None,
        webview: None,
        tx: tx.clone(),
        main_hwnd,
        done: false,
        checking: false,
    });
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
    let _ = ShowWindow(hwnd, SW_SHOW);
    let _ = SetForegroundWindow(hwnd);

    // Environment WebView2 dengan profil khusus Oasis.
    let profile = oasis::auth::login_profile_dir();
    let _ = std::fs::create_dir_all(&profile);
    let profile_w = wide(&profile.to_string_lossy());
    let environment = {
        let (etx, erx) = channel();
        let created = CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
            Box::new(move |handler| {
                CreateCoreWebView2EnvironmentWithOptions(
                    PCWSTR::null(),
                    PCWSTR(profile_w.as_ptr()),
                    None,
                    &handler,
                )
                .map_err(webview2_com::Error::WindowsError)
            }),
            Box::new(move |error_code, environment| {
                error_code?;
                let _ = etx.send(environment);
                Ok(())
            }),
        );
        match created.and_then(|_| erx.recv().map_err(|_| webview2_com::Error::SendError)) {
            Ok(Some(env)) => env,
            _ => {
                let _ = DestroyWindow(hwnd);
                return fail(
                    &tx,
                    "WebView2 tidak tersedia di laptop ini, pakai cara cadangan tempel cookie."
                        .into(),
                );
            }
        }
    };
    let controller = {
        let (ctx, crx) = channel();
        let env2 = environment.clone();
        let created = CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
            Box::new(move |handler| {
                env2.CreateCoreWebView2Controller(hwnd, &handler)
                    .map_err(webview2_com::Error::WindowsError)
            }),
            Box::new(move |error_code, controller| {
                error_code?;
                let _ = ctx.send(controller);
                Ok(())
            }),
        );
        match created.and_then(|_| crx.recv().map_err(|_| webview2_com::Error::SendError)) {
            Ok(Some(c)) => c,
            _ => {
                let _ = DestroyWindow(hwnd);
                return fail(
                    &tx,
                    "Jendela login gagal dibuat, pakai cara cadangan.".into(),
                );
            }
        }
    };
    let webview = match controller.CoreWebView2() {
        Ok(wv) => wv,
        Err(e) => {
            let _ = DestroyWindow(hwnd);
            return fail(&tx, format!("Jendela login gagal: {e}"));
        }
    };
    let mut client = RECT::default();
    let _ = GetClientRect(hwnd, &mut client);
    let _ = controller.SetBounds(client);
    let _ = controller.SetIsVisible(true);
    if let Some(state) = state_from(hwnd) {
        state.controller = Some(controller);
        state.webview = Some(webview.clone());
    }
    let url_w = wide(LOGIN_URL);
    let _ = webview.Navigate(PCWSTR(url_w.as_ptr()));
    let _ = SetTimer(Some(hwnd), TIMER_CHECK, 1200, None);

    let mut msg = MSG::default();
    while GetMessageW(&mut msg, None, 0, 0).as_bool() {
        let _ = TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    // Thread mati di sini: WebView2 ikut mati, RAM balik.
}

fn post_async(main_hwnd: isize) {
    unsafe {
        // WM_ASYNC = WM_APP + 2 di app/mod.rs.
        let _ = PostMessageW(
            Some(HWND(main_hwnd as *mut core::ffi::c_void)),
            WM_APP + 2,
            WPARAM(0),
            LPARAM(0),
        );
    }
}

unsafe fn state_from(hwnd: HWND) -> Option<&'static mut LoginState> {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut LoginState;
    if ptr.is_null() {
        None
    } else {
        Some(&mut *ptr)
    }
}

/// Cek berkala: sudah mendarat di music.youtube.com? Ambil cookie
/// sesi; ada SAPISID = login berhasil, kirim sesi + tutup jendela.
unsafe fn check_login(hwnd: HWND) {
    let Some(state) = state_from(hwnd) else {
        return;
    };
    if state.done || state.checking {
        return;
    }
    let Some(webview) = state.webview.clone() else {
        return;
    };
    let mut src = PWSTR::null();
    if webview.Source(&mut src).is_err() {
        return;
    }
    let url = pwstr_to_string(src);
    if !url.contains("music.youtube.com") {
        return;
    }
    let Ok(wv2) = webview.cast::<ICoreWebView2_2>() else {
        return;
    };
    let Ok(cookies) = wv2.CookieManager() else {
        return;
    };
    state.checking = true;
    let tx = state.tx.clone();
    let main_hwnd = state.main_hwnd;
    let login_hwnd = hwnd.0 as isize;
    let uri_w = wide("https://music.youtube.com");
    let handler = GetCookiesCompletedHandler::create(Box::new(move |error_code, list| {
        let mut header = String::new();
        if error_code.is_ok() {
            if let Some(list) = list {
                let mut count = 0u32;
                if list.Count(&mut count).is_ok() {
                    for i in 0..count {
                        if let Ok(cookie) = list.GetValueAtIndex(i) {
                            let mut name = PWSTR::null();
                            let mut value = PWSTR::null();
                            if cookie.Name(&mut name).is_ok() && cookie.Value(&mut value).is_ok() {
                                let (n, v) = (pwstr_to_string(name), pwstr_to_string(value));
                                if !n.is_empty() && !v.is_empty() {
                                    if !header.is_empty() {
                                        header.push_str("; ");
                                    }
                                    header.push_str(&format!("{n}={v}"));
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(cookie) = oasis::auth::normalize_cookie(&header) {
            let session = oasis::auth::Session {
                cookie,
                account_name: String::new(),
                account_photo: String::new(),
            };
            let _ = oasis::auth::save_session(&session);
            let _ = tx.send(Msg::AuthDone(Ok(session)));
            post_async(main_hwnd);
            let _ = PostMessageW(
                Some(HWND(login_hwnd as *mut core::ffi::c_void)),
                WM_CLOSE,
                WPARAM(0),
                LPARAM(0),
            );
        } else {
            // Belum login beneran (mis. halaman tamu): cek lagi
            // di timer berikutnya.
            let _ = PostMessageW(
                Some(HWND(login_hwnd as *mut core::ffi::c_void)),
                WM_APP + 7,
                WPARAM(0),
                LPARAM(0),
            );
        }
        Ok(())
    }));
    if cookies
        .GetCookies(PCWSTR(uri_w.as_ptr()), &handler)
        .is_err()
    {
        if let Some(state) = state_from(hwnd) {
            state.checking = false;
        }
    }
}

unsafe extern "system" fn login_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TIMER => {
            check_login(hwnd);
            LRESULT(0)
        }
        m if m == WM_APP + 7 => {
            if let Some(state) = state_from(hwnd) {
                state.checking = false;
            }
            LRESULT(0)
        }
        WM_SIZE => {
            if let Some(state) = state_from(hwnd) {
                if let Some(controller) = &state.controller {
                    let mut client = RECT::default();
                    let _ = GetClientRect(hwnd, &mut client);
                    let _ = controller.SetBounds(client);
                }
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            if let Some(state) = state_from(hwnd) {
                if !state.done {
                    state.done = true;
                    // Tutup tanpa sesi terkirim = batal / Google
                    // nolak: UI nawarin cara cadangan. Kalau sesi
                    // sudah terkirim, AuthDone yang menang (UI
                    // abaikan AuthWindowClosed sesudah login).
                    let _ = state.tx.send(Msg::AuthWindowClosed);
                    post_async(state.main_hwnd);
                }
                if let Some(controller) = state.controller.take() {
                    let _ = controller.Close();
                }
                state.webview = None;
            }
            let _ = KillTimer(Some(hwnd), TIMER_CHECK);
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut LoginState;
            if !ptr.is_null() {
                drop(Box::from_raw(ptr));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
