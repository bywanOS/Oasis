//! Flyout tray (v0.1.44, desain docs/tray-flyout-feasibility-
//! 2026-12-13.md + mock docs/preview-tray-flyout-mock.png).
//!
//! Klik kiri ikon tray -> jendela mini frameless (WS_POPUP,
//! WS_EX_TOPMOST | WS_EX_TOOLWINDOW, DWM rounded + region
//! 28) di atas taskbar, posisi dari tray icon rect
//! (Shell_NotifyIconGetRect) fallback kanan-bawah work area,
//! multi-monitor (monitor tempat tray berada). Isi: cover
//! persegi + judul/artis + status, timeline Garis solid
//! kapsul 4px + waktu kiri-kanan (klik/drag seek), kontrol
//! repeat/prev/play besar/next/heart — semua aksi langsung
//! ke engine lewat Action yang sama seperti player bar
//! (PlayPause/Prev/Next/Repeat/LikeCurrent/Seek), bukan
//! lewat SMTC. Klik cover/judul/artis = buka window utama.
//! Klik kanan tray = menu konteks lama (di wndproc utama).
//! Klik luar (kehilangan aktivasi) / Esc = tutup. SATU
//! floating saja: buka flyout menutup panel melayang utama,
//! buka panel melayang utama menutup flyout (on_action).
//! TIDAK muncul sendiri tiap ganti lagu — cuma klik tray.
//! Tick redraw 250ms hanya saat flyout terbuka + playing
//! (atau flyout_dirty sesudah aksi) — lihat App::tick.
//! SMTC tidak disentuh sama sekali.
//!
//! Render target + bitmap (cover/ikon) milik flyout sendiri:
//! bitmap target utama TIDAK boleh digambar di target lain,
//! jadi cover di-decode ulang dari app.cover_bytes (cuma pas
//! cover_key ganti) dan ikon di-raster ulang dari mask
//! Lucide yang sama (pola App::icon di draw.rs).

use super::*;
use oasis::locale::T;
use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT, D2D_POINT_2F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_PROPERTIES, D2D1_ELLIPSE, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::Gdi::MonitorFromRect;
use windows::Win32::UI::Shell::{Shell_NotifyIconGetRect, NOTIFYICONIDENTIFIER};

/// Hit di dalam flyout (koordinat logis flyout, bukan window).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FlyHit {
    PlayPause,
    Prev,
    Next,
    Repeat,
    Like,
    Seek,
    OpenMain,
}

pub struct TrayFlyout {
    pub hwnd: HWND,
    pub target: ID2D1HwndRenderTarget,
    pub scale: f32,
    pub mouse: (f32, f32),
    pub hover: Option<usize>,
    pub cover_bmp: Option<ID2D1Bitmap>,
    pub cover_key: String,
    pub icon_cache: Vec<(String, ID2D1Bitmap)>,
    pub brush_cache: std::cell::RefCell<Vec<((u32, u32, u32, u32), ID2D1SolidColorBrush)>>,
    pub seek_drag: bool,
    hits: Vec<(D2D_RECT_F, FlyHit)>,
}

pub fn register_class(hinst: HINSTANCE) {
    let wc = WNDCLASSW {
        style: CS_DROPSHADOW,
        lpfnWndProc: Some(flyout_wndproc),
        hInstance: hinst,
        lpszClassName: windows::core::w!("OasisTrayFlyout"),
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW).unwrap_or_default() },
        hbrBackground: windows::Win32::Graphics::Gdi::HBRUSH(0),
        ..Default::default()
    };
    unsafe {
        RegisterClassW(&wc);
    }
}

/// Rect ikon tray Oasis (uID 1 di NOTIFYICONDATAW). None =
/// Windows tidak memberi rect (ikon belum terdaftar / taskbar
/// aneh) -> pemanggil pakai fallback kanan-bawah work area.
fn tray_icon_rect(main_hwnd: HWND) -> Option<(i32, i32, i32, i32)> {
    unsafe {
        let id = NOTIFYICONIDENTIFIER {
            cbSize: std::mem::size_of::<NOTIFYICONIDENTIFIER>() as u32,
            hWnd: main_hwnd,
            uID: 1,
            guidItem: windows::core::GUID::zeroed(),
        };
        Shell_NotifyIconGetRect(&id)
            .ok()
            .map(|r| (r.left, r.top, r.right, r.bottom))
    }
}

/// Work area monitor tempat tray berada (fallback: monitor
/// window utama). Bukan seluruh layar — taskbar tidak boleh
/// ketutup flyout.
fn work_area_for(tray: Option<(i32, i32, i32, i32)>, fallback_hwnd: HWND) -> (i32, i32, i32, i32) {
    unsafe {
        let monitor = match tray {
            Some((l, t, r, b)) => {
                let rc = RECT {
                    left: l,
                    top: t,
                    right: r,
                    bottom: b,
                };
                MonitorFromRect(&rc, MONITOR_DEFAULTTONEAREST)
            }
            None => MonitorFromWindow(fallback_hwnd, MONITOR_DEFAULTTONEAREST),
        };
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut mi).as_bool() {
            let w = mi.rcWork;
            (w.left, w.top, w.right, w.bottom)
        } else {
            (0, 0, 1920, 1040)
        }
    }
}

/// Sudut flyout rounded 28 logis (mock): region window
/// dipotong — DWM corner preference saja bocor kotak di
/// WS_POPUP (pola apply_window_region window utama).
fn apply_flyout_region(hwnd: HWND, w_px: i32, h_px: i32, scale: f32) {
    unsafe {
        let d = ((28.0 * scale) * 2.0).round() as i32;
        let rgn = CreateRoundRectRgn(0, 0, w_px + 1, h_px + 1, d, d);
        if SetWindowRgn(hwnd, rgn, true) == 0 {
            let _ = DeleteObject(windows::Win32::Graphics::Gdi::HGDIOBJ(rgn.0));
        }
    }
}

/// Buka flyout. Sudah terbuka = tutup (toggle, dipakai klik
/// kiri tray). Gagal bikin window/target = diam, tidak ada
/// status palsu; klik tray berikutnya coba lagi.
pub fn open(app: &mut App) {
    if app.flyout.is_some() {
        close(app);
        return;
    }
    // SATU floating saja: panel melayang utama tutup dulu.
    app.close_floating();
    let tray = tray_icon_rect(app.hwnd);
    let work = work_area_for(tray, app.hwnd);
    let (mut x, mut y, mut w_px, mut h_px) = oasis::tray_flyout_rect(tray, work, app.scale);
    let hinst = unsafe { GetModuleHandleW(None).expect("module") };
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            windows::core::w!("OasisTrayFlyout"),
            windows::core::w!("Oasis"),
            WS_POPUP,
            x,
            y,
            w_px,
            h_px,
            None,
            None,
            hinst,
            None,
        )
    };
    if hwnd.0 == 0 {
        return;
    }
    unsafe {
        let _ = SetWindowLongPtrW(hwnd, GWLP_USERDATA, app as *mut App as isize);
        // DPI monitor tray bisa beda dari window utama: hitung
        // ulang rect dengan scale asli monitor itu.
        let dpi = GetDpiForWindow(hwnd).max(96) as f32;
        let scale = dpi / 96.0;
        if (scale - app.scale).abs() > 0.01 {
            let (nx, ny, nw, nh) = oasis::tray_flyout_rect(tray, work, scale);
            x = nx;
            y = ny;
            w_px = nw;
            h_px = nh;
            let _ = SetWindowPos(hwnd, HWND_TOPMOST, x, y, w_px, h_px, SWP_SHOWWINDOW);
        }
        let target = match app.factory.CreateHwndRenderTarget(
            &D2D1_RENDER_TARGET_PROPERTIES {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: dpi,
                dpiY: dpi,
                ..Default::default()
            },
            &D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd,
                pixelSize: D2D_SIZE_U {
                    width: w_px.max(1) as u32,
                    height: h_px.max(1) as u32,
                },
                presentOptions: D2D1_PRESENT_OPTIONS_NONE,
            },
        ) {
            Ok(t) => t,
            Err(_) => {
                let _ = DestroyWindow(hwnd);
                return;
            }
        };
        set_dark_frame(hwnd);
        apply_flyout_region(hwnd, w_px, h_px, scale);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        app.flyout = Some(TrayFlyout {
            hwnd,
            target,
            scale,
            mouse: (-1.0, -1.0),
            hover: None,
            cover_bmp: None,
            cover_key: String::new(),
            icon_cache: Vec::new(),
            brush_cache: std::cell::RefCell::new(Vec::new()),
            seek_drag: false,
            hits: Vec::new(),
        });
        app.flyout_dirty = false;
    }
}

/// Tutup flyout (kalau terbuka). Aman dipanggil berkali-kali.
pub fn close(app: &mut App) {
    if let Some(f) = app.flyout.take() {
        unsafe {
            let _ = DestroyWindow(f.hwnd);
        }
    }
}

/// Minta gambar ulang flyout (kalau terbuka). Dipakai tick
/// (playing/dirty) + WM_ASYNC (ganti lagu / pesan engine).
pub fn invalidate(app: &App) {
    if let Some(f) = &app.flyout {
        unsafe {
            let _ = InvalidateRect(f.hwnd, None, false);
        }
    }
}

/// Kembalikan flyout yang di-take ke App, kecuali window-nya
/// sudah mati di tengah jalan (mis. on_action menutupnya) —
/// struktur window mati jangan disimpan lagi.
fn put_back(app: &mut App, fly: TrayFlyout) {
    unsafe {
        if IsWindow(fly.hwnd).as_bool() {
            app.flyout = Some(fly);
        }
    }
}

fn bitmap_on(target: &ID2D1HwndRenderTarget, c: &cover::Cover) -> Option<ID2D1Bitmap> {
    unsafe {
        target
            .CreateBitmap(
                D2D_SIZE_U {
                    width: c.side,
                    height: c.side,
                },
                Some(c.bgra.as_ptr() as *const std::ffi::c_void),
                c.side * 4,
                &D2D1_BITMAP_PROPERTIES {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.0,
                    dpiY: 96.0,
                },
            )
            .ok()
    }
}

impl TrayFlyout {
    fn brush(&self, c: D2D1_COLOR_F) -> ID2D1SolidColorBrush {
        let key = (c.r.to_bits(), c.g.to_bits(), c.b.to_bits(), c.a.to_bits());
        if let Some((_, b)) = self.brush_cache.borrow().iter().find(|(k, _)| *k == key) {
            return b.clone();
        }
        let b = unsafe { self.target.CreateSolidColorBrush(&c, None).expect("brush") };
        let mut cache = self.brush_cache.borrow_mut();
        if cache.len() < 32 {
            cache.push((key, b.clone()));
        }
        b
    }

    fn rr(&self, r: D2D_RECT_F, rad: f32, b: &ID2D1SolidColorBrush) {
        unsafe {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: rad,
                    radiusY: rad,
                },
                b,
            );
        }
    }

    fn circle(&self, cx: f32, cy: f32, rad: f32, b: &ID2D1SolidColorBrush) {
        unsafe {
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx, y: cy },
                    radiusX: rad,
                    radiusY: rad,
                },
                b,
            );
        }
    }

    fn text(&self, s: &str, fmt: &IDWriteTextFormat, r: D2D_RECT_F, b: &ID2D1SolidColorBrush) {
        let wide: Vec<u16> = s.encode_utf16().collect();
        unsafe {
            self.target.DrawText(
                &wide,
                fmt,
                &r,
                b,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    /// Ikon Lucide dari mask yang sama seperti App::icon
    /// (draw.rs), tapi bitmap dibuat di target flyout sendiri.
    fn icon(&mut self, name: &'static str, cx: f32, cy: f32, size: f32, c: D2D1_COLOR_F) {
        let px = ((size * 3.0).round() as usize).clamp(24, 96);
        let key = format!("{name}:{px}:{:.2}:{:.2}:{:.2}:{:.2}", c.r, c.g, c.b, c.a);
        let bmp = if let Some((_, bmp)) = self.icon_cache.iter().find(|(n, _)| *n == key) {
            bmp.clone()
        } else {
            let Some(mask) = icon_mask(name) else { return };
            let s = 96usize;
            let mut bgra = Vec::with_capacity(px * px * 4);
            for oy in 0..px {
                for ox in 0..px {
                    let (x0, x1) = (ox * s / px, ((ox + 1) * s / px).max(ox * s / px + 1));
                    let (y0, y1) = (oy * s / px, ((oy + 1) * s / px).max(oy * s / px + 1));
                    let (mut sum, mut cnt) = (0u32, 0u32);
                    for yy in y0..y1 {
                        for xx in x0..x1 {
                            sum += mask[yy * s + xx] as u32;
                            cnt += 1;
                        }
                    }
                    let al = (sum as f32 / cnt.max(1) as f32) / 255.0 * c.a;
                    bgra.push((c.b * al * 255.0) as u8);
                    bgra.push((c.g * al * 255.0) as u8);
                    bgra.push((c.r * al * 255.0) as u8);
                    bgra.push((al * 255.0) as u8);
                }
            }
            let props = D2D1_BITMAP_PROPERTIES {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
            };
            let Ok(bmp) = (unsafe {
                self.target.CreateBitmap(
                    D2D_SIZE_U {
                        width: px as u32,
                        height: px as u32,
                    },
                    Some(bgra.as_ptr() as *const std::ffi::c_void),
                    (px * 4) as u32,
                    &props,
                )
            }) else {
                return;
            };
            self.icon_cache.push((key, bmp.clone()));
            while self.icon_cache.len() > 40 {
                self.icon_cache.remove(0);
            }
            bmp
        };
        // Ukuran optik seragam (pola App::icon): bbox terbesar
        // dinormalkan ke 0,84*size, pusat bbox di (cx,cy).
        let (bx, by, bw, bh) = icon_bbox(name);
        let scale = size * 0.84 / bw.max(bh);
        let drawn = 96.0 * scale;
        let dst = rect(
            cx - (bx + bw / 2.0) * scale,
            cy - (by + bh / 2.0) * scale,
            cx - (bx + bw / 2.0) * scale + drawn,
            cy - (by + bh / 2.0) * scale + drawn,
        );
        unsafe {
            self.target.DrawBitmap(
                &bmp,
                Some(&dst),
                1.0,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                None,
            );
        }
    }
}

/// Satu tombol kontrol flyout: hover halus + ikon + hit.
fn ctrl_btn(
    fly: &mut TrayFlyout,
    icon: &'static str,
    cx: f32,
    cy: f32,
    box_size: f32,
    icon_size: f32,
    c: D2D1_COLOR_F,
    hit: FlyHit,
) {
    let r = rect(
        cx - box_size / 2.0,
        cy - box_size / 2.0,
        cx + box_size / 2.0,
        cy + box_size / 2.0,
    );
    let hov = fly.mouse.0 >= r.left
        && fly.mouse.0 <= r.right
        && fly.mouse.1 >= r.top
        && fly.mouse.1 <= r.bottom;
    if hov {
        fly.rr(
            r,
            8.0,
            &fly.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14)),
        );
    }
    fly.icon(icon, cx, cy, icon_size, c);
    fly.hits.push((r, hit));
}

fn draw_flyout(app: &mut App, fly: &mut TrayFlyout) {
    let l = oasis::tray_flyout_layout();
    let (w, h) = (oasis::TRAY_FLYOUT_W, oasis::TRAY_FLYOUT_H);
    // Cover: decode ulang cuma pas lagu/cover ganti; tanpa
    // cover = logo gelombang (placeholder, sama kayak mock).
    if app.cover_key != fly.cover_key {
        fly.cover_key = app.cover_key.clone();
        fly.cover_bmp = app
            .cover_bytes
            .as_ref()
            .and_then(|b| cover::decode_to(b, 256))
            .and_then(|c| bitmap_on(&fly.target, &c))
            .or_else(|| {
                cover::decode_to(logo_bytes(), 96).and_then(|c| bitmap_on(&fly.target, &c))
            });
    }
    fly.hits.clear();
    unsafe {
        fly.target.BeginDraw();
        fly.target
            .Clear(Some(&color(PANEL().0, PANEL().1, PANEL().2, 1.0)));
    }
    // Outline turquoise 0.35: outline kartu MELAYANG (pola
    // panel queue/sleep/more), BUKAN divider — tidak ada garis
    // yang memisahkan dua wilayah layout di dalam flyout.
    unsafe {
        let _ = fly.target.DrawRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: rect(0.5, 0.5, w - 0.5, h - 0.5),
                radiusX: 27.0,
                radiusY: 27.0,
            },
            &fly.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.35)),
            1.2,
            None,
        );
    }
    // Cover persegi 112 (mock: kotak, tanpa rounded). Bitmap
    // di-clone dulu (AddRef murah) supaya cabang fallback
    // boleh pinjam fly secara mutabel buat gambar ikon.
    let cov = rect(l.cover.0, l.cover.1, l.cover.2, l.cover.3);
    let cover_bmp = fly.cover_bmp.clone();
    match &cover_bmp {
        Some(bmp) => unsafe {
            fly.target.DrawBitmap(
                bmp,
                Some(&cov),
                1.0,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                None,
            );
        },
        None => {
            fly.rr(
                cov,
                RADIUS_SM,
                &fly.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
            );
            fly.icon(
                "music",
                (cov.left + cov.right) / 2.0,
                (cov.top + cov.bottom) / 2.0,
                48.0,
                color(DIM().0, DIM().1, DIM().2, 0.75),
            );
        }
    }
    let track = app.current_track();
    let (title, artist) = match &track {
        Some(t) => (t.title.clone(), t.artist.clone()),
        None => (
            app.tr(T::FlyoutNoSong).into(),
            app.tr(T::FlyoutPickFromList).into(),
        ),
    };
    let status = if track.is_none() {
        app.tr(T::FlyoutNoSongTitle).to_string()
    } else if app.loading {
        app.tr(T::FlyoutLoading).to_string()
    } else if app.playing {
        app.tr(T::FlyoutPlaying).to_string()
    } else {
        app.tr(T::FlyoutPaused).to_string()
    };
    let ink = fly.brush(color(INK().0, INK().1, INK().2, 1.0));
    let dim = fly.brush(color(DIM().0, DIM().1, DIM().2, 1.0));
    let turq = fly.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0));
    fly.text(
        &title,
        &app.f20b.clone(),
        rect(l.title.0, l.title.1, l.title.2, l.title.3),
        &ink,
    );
    fly.text(
        &artist,
        &app.f13.clone(),
        rect(l.artist.0, l.artist.1, l.artist.2, l.artist.3),
        &dim,
    );
    fly.text(
        &status,
        &app.f12.clone(),
        rect(l.status.0, l.status.1, l.status.2, l.status.3),
        &turq,
    );
    // Timeline: SELALU Garis solid kapsul 4px (v0.1.42) —
    // satu kapsul utuh, radius 2, tidak ikut radius_factor.
    let dur = app.duration();
    let ratio = if dur > 0.0 {
        (app.pos_sec / dur).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let seek = rect(l.seek.0, l.seek.1, l.seek.2, l.seek.3);
    let cy = (seek.top + seek.bottom) / 2.0;
    let half = 2.0;
    let sw = seek.right - seek.left;
    fly.rr(
        rect(seek.left, cy - half, seek.right, cy + half),
        2.0,
        &fly.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.20)),
    );
    let px = seek.left + sw * ratio;
    if px > seek.left {
        fly.rr(
            rect(seek.left, cy - half, px, cy + half),
            2.0,
            &fly.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
        );
    }
    // fix28 (Mr Wan 22:53 WIB): titik playhead BALIK —
    // lingkaran turquoise r7 + inti pasir r3,5 di ujung
    // progress (nilai persis sebelum fix24). Flyout tray
    // SELALU Garis solid kapsul 4px.
    let px = oasis::seek_dot_x(seek.left, sw, ratio);
    fly.circle(
        px,
        cy,
        7.0,
        &fly.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
    );
    fly.circle(
        px,
        cy,
        3.5,
        &fly.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
    );
    fly.text(
        &oasis::fmt_dur(app.pos_sec),
        &app.f12.clone(),
        rect(l.time_left.0, l.time_left.1, l.time_left.2, l.time_left.3),
        &dim,
    );
    fly.text(
        &oasis::fmt_dur(dur),
        &app.f12r.clone(),
        rect(
            l.time_right.0,
            l.time_right.1,
            l.time_right.2,
            l.time_right.3,
        ),
        &dim,
    );
    // Kontrol: repeat/prev/play besar/next/heart (mock).
    let liked = track.as_ref().map_or(false, |t| app.is_liked(t));
    let ccx = |r: (f32, f32, f32, f32)| (r.0 + r.2) / 2.0;
    let ccy = |r: (f32, f32, f32, f32)| (r.1 + r.3) / 2.0;
    let repeat_c = if app.queue.repeat != Repeat::Off {
        color(TURQ().0, TURQ().1, TURQ().2, 1.0)
    } else {
        color(DIM().0, DIM().1, DIM().2, 1.0)
    };
    ctrl_btn(
        fly,
        app.queue.repeat.icon(),
        ccx(l.repeat),
        ccy(l.repeat),
        44.0,
        20.0,
        repeat_c,
        FlyHit::Repeat,
    );
    ctrl_btn(
        fly,
        "skip-back",
        ccx(l.prev),
        ccy(l.prev),
        44.0,
        24.0,
        color(INK().0, INK().1, INK().2, 1.0),
        FlyHit::Prev,
    );
    // Play TANPA lingkaran (v0.1.54, Mr Wan 04:28 WIB) —
    // ikon 30px INK langsung via ctrl_btn (hover wash
    // TURQ 0,14), bukan disc TURQ r24 lagi.
    ctrl_btn(
        fly,
        if app.playing { "pause" } else { "play" },
        ccx(l.play),
        ccy(l.play),
        52.0,
        30.0,
        color(INK().0, INK().1, INK().2, 1.0),
        FlyHit::PlayPause,
    );
    ctrl_btn(
        fly,
        "skip-forward",
        ccx(l.next),
        ccy(l.next),
        44.0,
        24.0,
        color(INK().0, INK().1, INK().2, 1.0),
        FlyHit::Next,
    );
    let heart_c = if liked {
        color(SAND().0, SAND().1, SAND().2, 1.0)
    } else {
        color(DIM().0, DIM().1, DIM().2, 1.0)
    };
    ctrl_btn(
        fly,
        "heart",
        ccx(l.heart),
        ccy(l.heart),
        44.0,
        20.0,
        heart_c,
        FlyHit::Like,
    );
    // Hit: cover/judul/artis = buka window utama; seek = drag.
    fly.hits.push((cov, FlyHit::OpenMain));
    fly.hits.push((
        rect(l.title.0, l.title.1, l.title.2, l.title.3),
        FlyHit::OpenMain,
    ));
    fly.hits.push((
        rect(l.artist.0, l.artist.1, l.artist.2, l.artist.3),
        FlyHit::OpenMain,
    ));
    fly.hits.push((seek, FlyHit::Seek));
    unsafe {
        let _ = fly.target.EndDraw(None, None);
    }
}

unsafe extern "system" fn flyout_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_NCHITTEST => LRESULT(HTCLIENT as isize),
        WM_PAINT => {
            let Some(app) = app_from(hwnd) else {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            };
            let Some(mut fly) = app.flyout.take() else {
                return LRESULT(0);
            };
            let mut ps = PAINTSTRUCT::default();
            let _ = BeginPaint(hwnd, &mut ps);
            draw_flyout(app, &mut fly);
            let _ = EndPaint(hwnd, &ps);
            put_back(app, fly);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let Some(app) = app_from(hwnd) else {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            };
            let Some(mut fly) = app.flyout.take() else {
                return LRESULT(0);
            };
            let x = (lparam.0 & 0xffff) as i16 as f32 / fly.scale;
            let y = ((lparam.0 >> 16) & 0xffff) as i16 as f32 / fly.scale;
            fly.mouse = (x, y);
            let hit = fly
                .hits
                .iter()
                .rev()
                .find(|(r, _)| x >= r.left && x <= r.right && y >= r.top && y <= r.bottom)
                .map(|(r, h)| (*r, *h));
            match hit {
                Some((_, FlyHit::OpenMain)) => {
                    // Klik cover/judul/artis = buka window utama.
                    // Window flyout dimatikan dulu; struktur yang
                    // di-take sengaja TIDAK dikembalikan.
                    let _ = DestroyWindow(hwnd);
                    show_window(app.hwnd);
                    let _ = InvalidateRect(app.hwnd, None, false);
                    return LRESULT(0);
                }
                Some((r, FlyHit::Seek)) => {
                    // Drag seek = preview posisi saja (pola
                    // player bar 18:06 WIB); seek beneran pas
                    // mouse dilepas (seek_commit di LBUTTONUP).
                    fly.seek_drag = true;
                    app.drag = Some(Action::Seek);
                    SetCapture(hwnd);
                    app.on_action(Action::Seek, r, x);
                }
                Some((r, h)) => {
                    let action = match h {
                        FlyHit::PlayPause => Action::PlayPause,
                        FlyHit::Prev => Action::Prev,
                        FlyHit::Next => Action::Next,
                        FlyHit::Repeat => Action::Repeat,
                        FlyHit::Like => Action::LikeCurrent,
                        _ => Action::Noop,
                    };
                    app.on_action(action, r, x);
                }
                None => {}
            }
            app.flyout_dirty = true;
            let alive = IsWindow(hwnd).as_bool();
            if alive {
                let _ = InvalidateRect(hwnd, None, false);
            }
            put_back(app, fly);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let Some(app) = app_from(hwnd) else {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            };
            let Some(mut fly) = app.flyout.take() else {
                return LRESULT(0);
            };
            let x = (lparam.0 & 0xffff) as i16 as f32 / fly.scale;
            let y = ((lparam.0 >> 16) & 0xffff) as i16 as f32 / fly.scale;
            fly.mouse = (x, y);
            let hov_idx = fly
                .hits
                .iter()
                .rposition(|(r, _)| x >= r.left && x <= r.right && y >= r.top && y <= r.bottom);
            let changed = hov_idx != fly.hover;
            fly.hover = hov_idx;
            if fly.seek_drag {
                if let Some((r, _)) = fly
                    .hits
                    .iter()
                    .find(|(_, h)| *h == FlyHit::Seek)
                    .map(|(r, h)| (*r, *h))
                {
                    app.on_action(Action::Seek, r, x);
                    app.flyout_dirty = true;
                }
                let _ = InvalidateRect(hwnd, None, false);
            } else if changed {
                let _ = InvalidateRect(hwnd, None, false);
            }
            put_back(app, fly);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let Some(app) = app_from(hwnd) else {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            };
            if app.flyout.as_ref().map_or(false, |f| f.seek_drag) {
                // Seek beneran SEKALI pas dilepas.
                app.seek_commit();
                app.drag = None;
                if let Some(f) = &mut app.flyout {
                    f.seek_drag = false;
                }
                let _ = ReleaseCapture();
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            // Esc = tutup (aturan auto-hide semua panel).
            if wparam.0 as u16 == VK_ESCAPE.0 {
                if let Some(app) = app_from(hwnd) {
                    close(app);
                }
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            // Kehilangan aktivasi = klik di luar / pindah app =
            // tutup. WA_INACTIVE = 0 (low word wparam).
            if (wparam.0 & 0xffff) == 0 {
                if let Some(app) = app_from(hwnd) {
                    close(app);
                }
            }
            LRESULT(0)
        }
        WM_SIZE => {
            if let Some(app) = app_from(hwnd) {
                if let Some(fly) = &mut app.flyout {
                    let w_px = (lparam.0 & 0xffff) as u32;
                    let h_px = ((lparam.0 >> 16) & 0xffff) as u32;
                    if w_px > 0 && h_px > 0 {
                        let _ = fly.target.Resize(&D2D_SIZE_U {
                            width: w_px,
                            height: h_px,
                        });
                    }
                }
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            if let Some(app) = app_from(hwnd) {
                if let Some(fly) = &mut app.flyout {
                    fly.scale = ((wparam.0 & 0xffff) as f32 / 96.0).max(0.5);
                    unsafe { fly.target.SetDpi(96.0 * fly.scale, 96.0 * fly.scale) };
                    let mut r = RECT::default();
                    if GetWindowRect(hwnd, &mut r).is_ok() {
                        apply_flyout_region(hwnd, r.right - r.left, r.bottom - r.top, fly.scale);
                    }
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            // Window mati: jangan simpan struktur basi.
            if let Some(app) = app_from(hwnd) {
                app.flyout = None;
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
