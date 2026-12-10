use super::*;
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ELLIPSE, D2D1_ROUNDED_RECT,
};

impl App {
    fn rr(&self, r: D2D_RECT_F, rad: f32, b: &ID2D1SolidColorBrush) {
        // Faktor rounded dari Settings (0,7/1,0/1,3).
        let rad = rad * self.radius_factor;
        unsafe {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: r, radiusX: rad, radiusY: rad },
                b,
            );
        }
    }
    fn fill(&self, r: D2D_RECT_F, b: &ID2D1SolidColorBrush) {
        unsafe { self.target.FillRectangle(&r, b) };
    }
    /// Gradasi semi-transparan horizontal (strip alpha): buat
    /// cover hero fade menyatu ke panel (Mr Wan 17:54 WIB).
    fn grad_h(&self, r: D2D_RECT_F, c: (f32, f32, f32), a0: f32, a1: f32) {
        let n = 40;
        let w = (r.right - r.left) / n as f32;
        for i in 0..n {
            let a = a0 + (a1 - a0) * (i as f32 + 0.5) / n as f32;
            self.fill(rect(r.left + w * i as f32, r.top, r.left + w * (i + 1) as f32 + 0.5, r.bottom),
                      &self.brush(color(c.0, c.1, c.2, a)));
        }
    }
    fn grad_v(&self, r: D2D_RECT_F, c: (f32, f32, f32), a0: f32, a1: f32) {
        let n = 24;
        let h = (r.bottom - r.top) / n as f32;
        for i in 0..n {
            let a = a0 + (a1 - a0) * (i as f32 + 0.5) / n as f32;
            self.fill(rect(r.left, r.top + h * i as f32, r.right, r.top + h * (i + 1) as f32 + 0.5),
                      &self.brush(color(c.0, c.1, c.2, a)));
        }
    }
    fn circle(&self, cx: f32, cy: f32, rad: f32, b: &ID2D1SolidColorBrush) {
        unsafe {
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: cx, y: cy },
                    radiusX: rad,
                    radiusY: rad,
                },
                b,
            );
        }
    }
    /// Hover di koordinat konten (di bawah titlebar custom).
    fn hov(&self, r: D2D_RECT_F) -> bool {
        let y = self.mouse.1 - TITLEBAR_H;
        self.mouse.0 >= r.left && self.mouse.0 <= r.right && y >= r.top && y <= r.bottom
    }
    fn hov_raw(&self, r: D2D_RECT_F) -> bool {
        self.mouse.0 >= r.left && self.mouse.0 <= r.right && self.mouse.1 >= r.top && self.mouse.1 <= r.bottom
    }
    /// Hit konten: disimpan dalam koordinat window (geser titlebar).
    fn hit(&mut self, r: D2D_RECT_F, action: Action, tip: Option<&'static str>) {
        self.hits.push(Hit {
            r: rect(r.left, r.top + TITLEBAR_H, r.right, r.bottom + TITLEBAR_H),
            action,
            tip,
        });
    }
    fn hit_raw(&mut self, r: D2D_RECT_F, action: Action, tip: Option<&'static str>) {
        self.hits.push(Hit { r, action, tip });
    }

    pub fn icon(&mut self, name: &'static str, cx: f32, cy: f32, size: f32, c: D2D1_COLOR_F) {
        // Mask alpha Phosphor 96x96 ditint warna, box-average downscale (pola Nomad).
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
            let props = windows::Win32::Graphics::Direct2D::D2D1_BITMAP_PROPERTIES {
                pixelFormat: windows::Win32::Graphics::Direct2D::Common::D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode:
                        windows::Win32::Graphics::Direct2D::Common::D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
            };
            let Ok(bmp) = (unsafe {
                self.target.CreateBitmap(
                    D2D_SIZE_U { width: px as u32, height: px as u32 },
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
        unsafe {
            let dst = rect(cx - size / 2.0, cy - size / 2.0, cx + size / 2.0, cy + size / 2.0);
            self.target.DrawBitmap(
                &bmp,
                Some(&dst),
                1.0,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                None,
            );
        }
    }

    fn icon_btn(
        &mut self,
        cx: f32,
        cy: f32,
        box_size: f32,
        icon: &'static str,
        icon_size: f32,
        c: D2D1_COLOR_F,
        action: Action,
        tip: &'static str,
    ) {
        let r = rect(cx - box_size / 2.0, cy - box_size / 2.0, cx + box_size / 2.0, cy + box_size / 2.0);
        if self.hov(r) {
            self.rr(r, 8.0, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.14)));
        }
        self.icon(icon, cx, cy, icon_size, c);
        self.hit(r, action, Some(tip));
    }

    /// Tombol pill ikon+teks: grup tengah matematis, pad
    /// kiri=kanan, gap ikon-teks 8 satu token (audit Mr Wan
    /// 16:26 WIB, Play/Shuffle contoh wajib bener).
    fn pill_btn(&mut self, r: D2D_RECT_F, icon: Option<&'static str>, label: &str,
                bg: D2D1_COLOR_F, fg: D2D1_COLOR_F, action: Action) {
        self.rr(r, (r.bottom - r.top) / 2.0, &self.brush(bg));
        if self.hov(r) {
            self.rr(r, (r.bottom - r.top) / 2.0, &self.brush(color(INK.0, INK.1, INK.2, 0.12)));
        }
        let tw = self.text_w(label, &self.f13b.clone());
        let iw = if icon.is_some() { 18.0 } else { 0.0 };
        let gap = if icon.is_some() { 8.0 } else { 0.0 };
        let group = iw + gap + tw;
        let gx = (r.left + r.right - group) / 2.0;
        let cy = (r.top + r.bottom) / 2.0;
        if let Some(ic) = icon {
            self.icon(ic, gx + iw / 2.0, cy, 18.0, fg);
        }
        self.text(label, &self.f13b.clone(),
                  rect(gx + iw + gap, r.top, gx + iw + gap + tw, r.bottom),
                  &self.brush(fg));
        self.hit(r, action, None);
    }
    fn pill_w(&self, icon: bool, label: &str) -> f32 {
        // pad 20 kiri=kanan + ikon 18 + gap 8 + teks terukur.
        40.0 + if icon { 26.0 } else { 0.0 } + self.text_w(label, &self.f13b.clone())
    }

    pub fn draw(&mut self) {
        self.hits.clear();
        let (w, h) = (self.w.max(640.0), self.h.max(420.0));
        unsafe {
            self.target.BeginDraw();
            self.target.Clear(Some(&color(BG.0, BG.1, BG.2, 1.0)));
        }
        self.draw_titlebar(w);
        // Konten digeser ke bawah titlebar custom.
        let ch = h - TITLEBAR_H;
        unsafe {
            self.target.SetTransform(&windows::Foundation::Numerics::Matrix3x2 {
                M11: 1.0,
                M12: 0.0,
                M21: 0.0,
                M22: 1.0,
                M31: 0.0,
                M32: TITLEBAR_H,
            });
        }
        // Layout referensi Mr Wan 15:14 WIB: sidebar panel rounded,
        // konten tengah panel rounded, panel kanan Now Playing.
        let rail_w = if self.layout_collapsed { RAIL_COLLAPSED_W } else { self.layout_rail };
        let right_w = if w >= 1080.0 { self.layout_now + 8.0 } else { 0.0 };
        let main_x = 8.0 + rail_w + 8.0;
        let list_w = (w - main_x - right_w - 8.0).max(280.0);
        // Rounded kelihatan (Mr Wan 16:26): radius panel RADIUS_LG +
        // garis tepi tipis mengikuti sudutnya.
        for pr in [rect(8.0, 8.0, 8.0 + rail_w, ch - NOWBAR_H - 16.0),
                   rect(main_x, 8.0, main_x + list_w, ch - NOWBAR_H - 16.0)] {
            self.rr(pr, RADIUS_LG, &self.brush(color(PANEL.0, PANEL.1, PANEL.2, 1.0)));
            unsafe { let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: pr, radiusX: RADIUS_LG * self.radius_factor, radiusY: RADIUS_LG * self.radius_factor },
                &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.14)), 1.0, None); }
        }
        if right_w > 0.0 {
            let pr = rect(w - right_w, 8.0, w - 8.0, ch - NOWBAR_H - 16.0);
            self.rr(pr, RADIUS_LG, &self.brush(color(PANEL.0, PANEL.1, PANEL.2, 1.0)));
            unsafe { let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: pr, radiusX: RADIUS_LG * self.radius_factor, radiusY: RADIUS_LG * self.radius_factor },
                &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.14)), 1.0, None); }
        }
        self.draw_sidebar(ch);
        self.draw_main(main_x, list_w, ch);
        if right_w > 0.0 {
            if self.lyrics_open {
                self.draw_lyrics(w - right_w, right_w - 8.0, ch);
            } else {
                self.draw_now_playing(w - right_w, right_w - 8.0, ch);
            }
        } else if self.lyrics_open {
            self.draw_lyrics(w - 340.0, 340.0, ch);
        }
        self.draw_dividers(w, ch, rail_w, right_w);
        self.draw_nowbar(w, ch);
        self.draw_add_menu(w, ch);
        self.draw_auth_panel(w, ch);
        self.draw_tooltip();
        unsafe {
            self.target.SetTransform(&windows::Foundation::Numerics::Matrix3x2::identity());
        }
        self.draw_splash(w, h);
        unsafe {
            let _ = self.target.EndDraw(None, None);
        }
    }

    /// Titlebar custom frameless: logo gelombang + Oasis di kiri,
    /// minimize/maximize/close sendiri di kanan (ikon universal
    /// tanpa label, tooltip ada, hover jelas). Drag + resize
    /// diurus WM_NCHITTEST di mod.rs.
    fn draw_titlebar(&mut self, w: f32) {
        self.fill(rect(0.0, 0.0, w, TITLEBAR_H), &self.brush(color(PANEL.0, PANEL.1, PANEL.2, 1.0)));
        if self.logo_bmp.is_none() {
            self.logo_bmp = cover::decode_to(include_bytes!("../../assets/logo-oasis-transparent.png"), 96)
                .and_then(|c| self.bitmap_from_cover(&c));
        }
        self.rr(rect(10.0, 6.0, 38.0, 34.0), RADIUS_SM, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
        let logo_r = rect(13.0, 9.0, 35.0, 31.0);
        match &self.logo_bmp {
            Some(bmp) => unsafe {
                self.target.DrawBitmap(bmp, Some(&logo_r), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            },
            None => self.icon("music-notes", 24.0, 20.0, 18.0, color(TURQ.0, TURQ.1, TURQ.2, 1.0)),
        }
        self.text("Oasis", &self.f13b.clone(), rect(44.0, 0.0, 160.0, TITLEBAR_H), &self.ink(0.95));
        // Search pill tengah (Ctrl+K). Di tab Jelajah pill ini
        // disembunyikan: kotak cari di page itu sendiri sudah
        // ada, dua kotak cari dalam satu page = dobel (audit
        // RP-112, Mr Wan 17:05 WIB soal tombol dobel).
        if self.tab != Tab::YouTube {
        let pill_w = 420.0f32.min(w - 520.0).max(180.0);
        let pill = rect((w - pill_w) / 2.0, 6.0, (w + pill_w) / 2.0, TITLEBAR_H - 6.0);
        self.rr(pill, 14.0, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
        if self.hov_raw(pill) {
            self.rr(pill, 14.0, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.10)));
        }
        self.icon("magnifying-glass", pill.left + 18.0, TITLEBAR_H / 2.0, 16.0, color(DIM.0, DIM.1, DIM.2, 1.0));
        self.text("Cari lagu, artis, playlist", &self.f12.clone(), rect(pill.left + 34.0, 0.0, pill.right - 52.0, TITLEBAR_H), &self.dim(1.0));
        self.text("Ctrl K", &self.f11.clone(), rect(pill.right - 48.0, 0.0, pill.right - 10.0, TITLEBAR_H), &self.dim(0.8));
        self.hit_raw(pill, Action::SearchPill, Some("Cari (Ctrl+K)"));
        }
        // Login/Logout SATU saja di rail bawah dekat status
        // antrean (Mr Wan 17:05 WIB: dua tombol Login dalam
        // satu page). Titlebar bersih, nama akun tampil di
        // sapaan Home.
        let btns = [
            (Action::WinMin, "Minimize"),
            (Action::WinMax, if self.maximized { "Restore" } else { "Maximize" }),
            (Action::WinClose, "Close"),
        ];
        for (i, (act, tip)) in btns.iter().enumerate() {
            let r = rect(w - 46.0 * (3 - i) as f32, 0.0, w - 46.0 * (2 - i) as f32, TITLEBAR_H);
            let hover = self.hov_raw(r);
            if hover {
                let bg = if *act == Action::WinClose {
                    color(SAND.0, SAND.1, SAND.2, 1.0)
                } else {
                    color(TURQ.0, TURQ.1, TURQ.2, 0.16)
                };
                self.fill(r, &self.brush(bg));
            }
            let fg = if hover && *act == Action::WinClose {
                color(BG.0, BG.1, BG.2, 1.0)
            } else {
                color(INK.0, INK.1, INK.2, 0.9)
            };
            let (cx, cy) = ((r.left + r.right) / 2.0, TITLEBAR_H / 2.0);
            let brush = self.brush(fg);
            unsafe {
                match act {
                    Action::WinMin => {
                        self.target.DrawLine(
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: cx - 5.0, y: cy },
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: cx + 5.0, y: cy },
                            &brush,
                            1.2,
                            None,
                        );
                    }
                    Action::WinMax => {
                        if self.maximized {
                            self.target.DrawRectangle(&rect(cx - 3.0, cy - 5.0, cx + 5.0, cy + 3.0), &brush, 1.2, None);
                            self.target.DrawRectangle(&rect(cx - 5.0, cy - 3.0, cx + 3.0, cy + 5.0), &brush, 1.2, None);
                        } else {
                            self.target.DrawRectangle(&rect(cx - 5.0, cy - 5.0, cx + 5.0, cy + 5.0), &brush, 1.2, None);
                        }
                    }
                    _ => {
                        self.target.DrawLine(
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: cx - 5.0, y: cy - 5.0 },
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: cx + 5.0, y: cy + 5.0 },
                            &brush,
                            1.2,
                            None,
                        );
                        self.target.DrawLine(
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: cx + 5.0, y: cy - 5.0 },
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: cx - 5.0, y: cy + 5.0 },
                            &brush,
                            1.2,
                            None,
                        );
                    }
                }
            }
            self.hit_raw(r, *act, Some(tip));
        }
    }

    fn draw_sidebar(&mut self, h: f32) {
        // Rail expand/collapse (Mr Wan 16:29 WIB): ciut = ikon
        // doang + tooltip, lebar = ikon+label sebaris. Toggle
        // chevron di atas, keadaan kesimpan di settings.
        let x = 8.0;
        let rw = if self.layout_collapsed { RAIL_COLLAPSED_W } else { self.layout_rail };
        let collapsed = self.layout_collapsed;
        // Toggle chevron: lingkaran kecil pojok kanan atas rail.
        let tcx = x + rw - 20.0;
        let tcy = 24.0;
        self.circle(tcx, tcy, 13.0, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
        if self.hov(rect(tcx - 13.0, tcy - 13.0, tcx + 13.0, tcy + 13.0)) {
            self.circle(tcx, tcy, 13.0, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.18)));
        }
        let dir = if collapsed { 1.0 } else { -1.0 };
        let brush = self.brush(color(TURQ.0, TURQ.1, TURQ.2, 1.0));
        unsafe {
            let pt = |px: f32, py: f32| windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: px, y: py };
            self.target.DrawLine(pt(tcx - 2.0 * dir, tcy - 5.0), pt(tcx + 3.0 * dir, tcy), &brush, 1.8, None);
            self.target.DrawLine(pt(tcx + 3.0 * dir, tcy), pt(tcx - 2.0 * dir, tcy + 5.0), &brush, 1.8, None);
        }
        self.hit(rect(tcx - 14.0, tcy - 14.0, tcx + 14.0, tcy + 14.0),
                 Action::LayoutToggleRail,
                 Some(if collapsed { "Lebarkan rail" } else { "Ciutkan rail" }));
        let nav = [
            (Tab::Home, "home", "Home", Action::TabHome),
            (Tab::YouTube, "compass", "Jelajah", Action::TabYt),
            (Tab::Playlist, "list-bullets", "Library", Action::TabPlaylist),
            (Tab::History, "clock-counter-clockwise", "Riwayat", Action::TabHistory),
        ];
        let mut y = 48.0;
        for (tab, icon, label, action) in nav.iter() {
            let r = rect(x + 8.0, y, x + rw - 8.0, y + 44.0);
            let active = self.tab == *tab;
            if active {
                self.rr(r, RADIUS, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.20)));
            } else if self.hov(r) {
                self.rr(r, RADIUS, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.07)));
            }
            let c = if active { color(TURQ.0, TURQ.1, TURQ.2, 1.0) } else { color(DIM.0, DIM.1, DIM.2, 1.0) };
            if collapsed {
                self.icon(icon, x + rw / 2.0, y + 22.0, 20.0, c);
                self.hit(r, *action, Some(label));
            } else {
                if active {
                    self.circle(r.left + 8.0, y + 22.0, 2.5, &self.brush(color(SAND.0, SAND.1, SAND.2, 1.0)));
                }
                self.icon(icon, r.left + 28.0, y + 22.0, 20.0, c);
                self.text(label, &self.f13b.clone(), rect(r.left + 46.0, y, r.right - 12.0, y + 44.0), &self.brush(c));
                self.hit(r, *action, None);
            }
            y += 50.0;
        }
        let rows: [(&str, &str, Action, (f32, f32, f32)); 3] = [
            ("heart", "Disukai", Action::LikedSongs, TURQ),
            ("download-simple", "Unduh", Action::Downloads, PALM),
            ("folder-open", "Lokal", Action::TabLocal, SAND),
        ];
        for (icon, label, act, tint) in rows {
            let r = rect(x + 8.0, y, x + rw - 8.0, y + 44.0);
            if self.hov(r) {
                self.rr(r, RADIUS, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.07)));
            }
            if collapsed {
                self.rr(rect(x + rw / 2.0 - 15.0, y + 7.0, x + rw / 2.0 + 15.0, y + 37.0), RADIUS_SM,
                        &self.brush(color(tint.0, tint.1, tint.2, 0.85)));
                self.icon(icon, x + rw / 2.0, y + 22.0, 17.0, color(BG.0, BG.1, BG.2, 1.0));
            } else {
                self.rr(rect(r.left + 13.0, y + 7.0, r.left + 43.0, y + 37.0), RADIUS_SM,
                        &self.brush(color(tint.0, tint.1, tint.2, 0.85)));
                self.icon(icon, r.left + 28.0, y + 22.0, 17.0, color(BG.0, BG.1, BG.2, 1.0));
                self.text(label, &self.f13b.clone(), rect(r.left + 52.0, y, r.right - 12.0, y + 44.0), &self.dim(1.0));
            }
            self.hit(r, act, Some(label));
            y += 50.0;
        }
        let pr = rect(x + 8.0, y, x + rw - 8.0, y + 44.0);
        if self.hov(pr) {
            self.rr(pr, RADIUS, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.07)));
        }
        if collapsed {
            self.icon("plus", x + rw / 2.0, y + 22.0, 19.0, color(TURQ.0, TURQ.1, TURQ.2, 1.0));
        } else {
            self.icon("plus", pr.left + 28.0, y + 22.0, 19.0, color(TURQ.0, TURQ.1, TURQ.2, 1.0));
            self.text("Playlist", &self.f13b.clone(), rect(pr.left + 52.0, y, pr.right - 12.0, y + 44.0), &self.dim(1.0));
        }
        self.hit(pr, Action::TabPlaylistCreate, Some("Buat playlist"));
        // Bawah: login + antrean/status. Mode ciut status teks
        // disembunyikan (jangan sempit kepotong), cukup ikon
        // login + angka antrean, tooltip menjelaskan.
        // Gear Settings: ikon universal TANPA label (tooltip saja),
        // di atas tombol Login, kedua mode rail.
        let ay = h - NOWBAR_H - 16.0 - 132.0;
        let gear_r = rect(x + rw / 2.0 - 22.0, ay - 52.0, x + rw / 2.0 + 22.0, ay - 8.0);
        if self.tab == Tab::Settings {
            self.rr(gear_r, RADIUS, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.20)));
        } else if self.hov(gear_r) {
            self.rr(gear_r, RADIUS, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.07)));
        }
        self.icon("gear", x + rw / 2.0, ay - 30.0, 20.0,
                  if self.tab == Tab::Settings { color(TURQ.0, TURQ.1, TURQ.2, 1.0) } else { color(DIM.0, DIM.1, DIM.2, 1.0) });
        self.hit(gear_r, Action::TabSettings, Some("Pengaturan"));
        let (btn, act, tip) = if self.auth.is_some() {
            ("Logout", Action::AuthLogout, "Logout")
        } else {
            ("Login", Action::AuthOpen, "Login YouTube")
        };
        let btn_r = rect(x + 8.0, ay, x + rw - 8.0, ay + 44.0);
        if collapsed {
            self.rr(btn_r, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
            if self.hov(btn_r) {
                self.rr(btn_r, RADIUS, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.14)));
            }
            self.icon("headphones", x + rw / 2.0, ay + 22.0, 18.0, color(TURQ.0, TURQ.1, TURQ.2, 1.0));
            self.hit(btn_r, act, Some(tip));
            // Mode ciut: TIDAK ada teks label sama sekali
            // (Mr Wan 16:30 WIB), tooltip saja.
        } else {
            self.pill_btn(btn_r, Some("headphones"), btn,
                          color(CARD.0, CARD.1, CARD.2, 1.0),
                          color(TURQ.0, TURQ.1, TURQ.2, 1.0), act);
            self.text(&format!("Antrean {}", self.queue.len()), &self.f12.clone(),
                      rect(x + 16.0, ay + 52.0, x + rw - 16.0, ay + 72.0), &self.dim(1.0));
            self.text(&self.status.clone(), &self.f11wrap.clone(),
                      rect(x + 16.0, ay + 74.0, x + rw - 16.0, ay + 124.0), &self.dim(0.9));
        }
    }

    /// Satu baris lagu, dipakai Search/Home/Detail/Playlist/Lokal.
    /// `add` = aksi tombol + (tambah ke playlist), `remove` = tombol x.
    fn song_row(
        &mut self,
        x: f32,
        w: f32,
        y: f32,
        t: &Track,
        action: Action,
        add: Option<Action>,
        remove: Option<Action>,
    ) {
        let r = rect(x + PAD, y + 2.0, x + w - PAD, y + ROW_H - 2.0);
        let is_cur = self.current_track().map(|c| c.key()) == Some(t.key());
        self.rr(r, RADIUS, &self.brush(color(PANEL.0, PANEL.1, PANEL.2, 1.0)));
        self.grad_v(rect(r.left + 4.0, r.top + 18.0, r.right - 4.0, r.bottom - 4.0), BG, 0.0, 0.34);
        if is_cur {
            self.rr(r, RADIUS, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.14)));
        } else if self.hov(r) {
            self.rr(r, RADIUS, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.07)));
        }
        let th = rect(r.left + 8.0, r.top + 6.0, r.left + 48.0, r.bottom - 6.0);
        self.rr(th, 6.0, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
        let bmp = self.thumbs.get(&t.key()).flatten();
        match bmp {
            Some(bmp) => unsafe {
                self.target.DrawBitmap(&bmp, Some(&th), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            },
            None => {
                self.icon("music-notes", (th.left + th.right) / 2.0, (th.top + th.bottom) / 2.0, 20.0, color(DIM.0, DIM.1, DIM.2, 0.75));
            }
        }
        let mut right = r.right - 64.0;
        if remove.is_some() {
            right -= 40.0;
        }
        if add.is_some() {
            right -= 40.0;
        }
        let title_brush = if is_cur { self.brush(color(TURQ.0, TURQ.1, TURQ.2, 1.0)) } else { self.ink(1.0) };
        self.text(&t.title, &self.f13b.clone(), rect(th.right + 12.0, r.top + 2.0, right, r.top + 26.0), &title_brush);
        let sub = if t.album.is_empty() {
            t.artist.clone()
        } else {
            format!("{} • {}", t.artist, t.album)
        };
        self.text(&sub, &self.f12.clone(), rect(th.right + 12.0, r.top + 26.0, right, r.bottom - 2.0), &self.dim(1.0));
        let dur = if t.duration_sec > 0.0 { oasis::fmt_dur(t.duration_sec) } else { "--:--".to_string() };
        self.text(&dur, &self.f12r.clone(), rect(r.right - 68.0, r.top, r.right - 14.0, r.bottom), &self.dim(1.0));
        if is_cur && self.playing {
            self.icon("pause", r.right - 76.0, (r.top + r.bottom) / 2.0, 16.0, color(SAND.0, SAND.1, SAND.2, 1.0));
        }
        self.hit(r, action, None);
        // Tombol sesudah hit baris supaya menang di hit-test terbalik.
        let cy = (r.top + r.bottom) / 2.0;
        let mut bx = r.right - 92.0;
        if let Some(act) = add {
            self.icon_btn(bx, cy, 36.0, "plus", 18.0, color(INK.0, INK.1, INK.2, 0.85), act, "Tambah ke playlist");
            bx -= 40.0;
        }
        if let Some(act) = remove {
            self.icon_btn(bx, cy, 36.0, "x", 18.0, color(INK.0, INK.1, INK.2, 0.85), act, "Keluarkan dari playlist");
        }
    }

    /// Empty state Oasis (Mr Wan 16:53 WIB): logo gelombang
    /// Oasis SAJA, garis-garisnya transparan tanpa background/
    /// kartu ilustrasi splash, ukuran pas di atas judul.
    /// Grup tengah beneran, gap satu token 16/8.
    fn empty_msg(&mut self, x: f32, w: f32, top: f32, bottom: f32, title: &str, msg: &str, action: Option<(&str, Action)>) {
        if self.empty_bmp.is_none() {
            self.empty_bmp = cover::decode_to(include_bytes!("../../assets/logo-oasis-transparent.png"), 256)
                .and_then(|c| self.bitmap_from_cover(&c));
        }
        let cx = x + w / 2.0;
        let img_w = 128.0f32.min(w - 64.0).max(80.0);
        let img_h = img_w;
        let btn_h = if action.is_some() { 56.0 } else { 0.0 };
        let group_h = img_h + 16.0 + 24.0 + 8.0 + 36.0 + btn_h;
        let mut y = top + ((bottom - top) - group_h).max(0.0) / 2.0;
        let img = rect(cx - img_w / 2.0, y, cx + img_w / 2.0, y + img_h);
        if let Some(bmp) = self.empty_bmp.clone() {
            unsafe {
                self.target.DrawBitmap(&bmp, Some(&img), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            }
        }
        y += img_h + 16.0;
        self.text(title, &self.f15bc.clone(), rect(x + 32.0, y, x + w - 32.0, y + 24.0), &self.ink(1.0));
        y += 32.0;
        self.text(msg, &self.f12cwrap.clone(), rect(cx - 220.0, y, cx + 220.0, y + 36.0), &self.dim(1.0));
        y += 36.0;
        if let Some((label, act)) = action {
            y += 16.0;
            let bw = (self.text_w(label, &self.f13b.clone()) + 48.0).max(160.0);
            let btn = rect(cx - bw / 2.0, y, cx + bw / 2.0, y + 40.0);
            self.rr(btn, 20.0, &self.brush(color(SAND.0, SAND.1, SAND.2, 1.0)));
            if self.hov(btn) {
                self.rr(btn, 20.0, &self.brush(color(INK.0, INK.1, INK.2, 0.14)));
            }
            self.text(label, &self.f13c.clone(), btn, &self.brush(color(BG.0, BG.1, BG.2, 1.0)));
            self.hit(btn, act, None);
        }
    }

    fn scroll_list(
        &mut self,
        x: f32,
        w: f32,
        top: f32,
        bottom: f32,
        total_h: f32,
        draw: &mut dyn FnMut(&mut App, f32),
    ) {
        let max_scroll = (total_h - (bottom - top)).max(0.0);
        self.list_scroll = self.list_scroll.clamp(0.0, max_scroll);
        unsafe {
            self.target.PushAxisAlignedClip(
                &rect(x, top, x + w, bottom),
                windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
        }
        draw(self, top - self.list_scroll);
        unsafe { self.target.PopAxisAlignedClip() };
        if max_scroll > 0.0 {
            // Scrollbar interaktif penuh: drag thumb, klik track
            // lompat, hover membesar/terang (Mr Wan 15:30 WIB).
            self.sb_geom = Some((x, w, top, bottom, total_h));
            let track_h = bottom - top;
            let thumb_h = (track_h * track_h / total_h).max(32.0);
            let thumb_y = top + (track_h - thumb_h) * (self.list_scroll / max_scroll);
            let track = rect(x + w - 14.0, top, x + w - 2.0, bottom);
            let hover = self.hov(track) || self.drag == Some(Action::Scrollbar);
            let (tw, alpha) = if hover { (8.0, 0.85) } else { (4.0, 0.45) };
            self.rr(rect(x + w - 2.0 - tw, thumb_y, x + w - 2.0, thumb_y + thumb_h), tw / 2.0, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, alpha)));
            self.hit(track, Action::Scrollbar, None);
        } else {
            self.sb_geom = None;
        }
    }

    fn draw_main(&mut self, x: f32, w: f32, h: f32) {
        match self.tab {
            Tab::Home => self.draw_home(x, w, h),
            Tab::Playlist => self.draw_playlist_tab(x, w, h),
            Tab::YouTube | Tab::Local => self.draw_search_local(x, w, h),
            Tab::History => self.draw_history(x, w, h),
            Tab::Settings => self.draw_settings(x, w, h),
        }
    }

    fn set_toggle(&mut self, x: f32, w: f32, y: f32, label: &str, desc: &str, on: bool, act: Action) {
        self.text(label, &self.f13b.clone(), rect(x + 20.0, y + 8.0, x + w - 120.0, y + 30.0), &self.ink(1.0));
        self.text(desc, &self.f12.clone(), rect(x + 20.0, y + 30.0, x + w - 120.0, y + 50.0), &self.dim(1.0));
        let tr = rect(x + w - 76.0, y + 16.0, x + w - 20.0, y + 44.0);
        self.rr(tr, 14.0, &self.brush(if on {
            color(TURQ.0, TURQ.1, TURQ.2, 0.85)
        } else {
            color(CARD.0, CARD.1, CARD.2, 1.0)
        }));
        let cx = if on { tr.right - 14.0 } else { tr.left + 14.0 };
        self.circle(cx, y + 30.0, 10.0, &self.brush(color(INK.0, INK.1, INK.2, 1.0)));
        self.hit(tr, act, None);
    }

    fn set_section(&mut self, x: f32, w: f32, y: f32, title: &str, rows: f32) -> f32 {
        let r = rect(x + PAD, y, x + w - PAD, y + 44.0 + rows * 60.0 + 12.0);
        self.rr(r, RADIUS_LG, &self.brush(color(CARD.0, CARD.1, CARD.2, 0.55)));
        self.grad_v(rect(r.left + 6.0, r.top + 40.0, r.right - 6.0, r.bottom - 6.0), BG, 0.0, 0.36);
        self.text(title, &self.f15b.clone(), rect(r.left + 20.0, r.top + 12.0, r.right - 20.0, r.top + 40.0),
                  &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 1.0)));
        r.top + 44.0
    }

    /// Settings (Mr Wan 17:55 WIB): tampilan/rounded, layout,
    /// audio, lirik, akun, tray, About. Semua kontrol beneran
    /// jalan + kesimpan settings.json, bukan pajangan.
    fn draw_settings(&mut self, x: f32, w: f32, h: f32) {
        self.text("Pengaturan", &self.f20b.clone(), rect(x + PAD, 16.0, x + w - PAD, 46.0), &self.ink(1.0));
        let top = 58.0;
        let bottom = h - NOWBAR_H - 16.0;
        let total_h = 1480.0;
        self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
            // Tampilan / rounded
            let mut ry = app.set_section(x, w, y, "Tampilan", 3.0);
            app.text("Sudut rounded", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0), &app.ink(1.0));
            app.text("Skala radius panel, kartu, player bar.", &app.f12.clone(), rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 20.0, ry + 50.0), &app.dim(1.0));
            ry += 60.0;
            let labels = ["Ringkas", "Standar", "Lebih rounded"];
            let factors = [0.7f32, 1.0, 1.3];
            let seg_w = (w - PAD * 2.0 - 40.0 - 16.0) / 3.0;
            for i in 0..3 {
                let r = rect(x + PAD + 20.0 + i as f32 * (seg_w + 8.0), ry + 10.0,
                             x + PAD + 20.0 + i as f32 * (seg_w + 8.0) + seg_w, ry + 50.0);
                let active = (app.radius_factor - factors[i]).abs() < 0.01;
                app.rr(r, RADIUS, &app.brush(if active {
                    color(SAND.0, SAND.1, SAND.2, 1.0)
                } else {
                    color(CARD.0, CARD.1, CARD.2, 1.0)
                }));
                app.text(labels[i], &app.f12c.clone(), r, &app.brush(if active {
                    color(BG.0, BG.1, BG.2, 1.0)
                } else {
                    color(INK.0, INK.1, INK.2, 0.9)
                }));
                app.hit(r, Action::SetRadius(i as u8), None);
            }
            ry += 60.0;
            app.set_toggle(x + PAD, w - PAD * 2.0, ry, "Carousel hero otomatis",
                           "Pilihan Mata Air bergeser sendiri tiap 5 detik.", app.hero_auto, Action::SetToggle(1));
            y += 44.0 + 3.0 * 60.0 + 24.0;
            // Layout
            let mut ry = app.set_section(x, w, y, "Layout", 2.0);
            app.set_toggle(x + PAD, w - PAD * 2.0, ry, "Rail ciut (ikon saja)",
                           "Sidebar menyempit, label disembunyikan.", app.layout_collapsed, Action::SetToggle(3));
            ry += 60.0;
            app.text("Lebar panel", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0), &app.ink(1.0));
            app.text(&format!("Rail {}px · Now Playing {}px. Drag pembatas panel buat ubah.",
                              app.layout_rail as i32, app.layout_now as i32),
                     &app.f12.clone(), rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0), &app.dim(1.0));
            let bw = app.pill_w(false, "Reset layout");
            let br = rect(x + w - PAD - 20.0 - bw, ry + 10.0, x + w - PAD - 20.0, ry + 50.0);
            app.pill_btn(br, None, "Reset layout", color(CARD.0, CARD.1, CARD.2, 1.0),
                         color(INK.0, INK.1, INK.2, 1.0), Action::LayoutReset);
            y += 44.0 + 2.0 * 60.0 + 24.0;
            // Audio
            let mut ry = app.set_section(x, w, y, "Audio", 3.0);
            app.text("Volume", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0), &app.ink(1.0));
            let vol = rect(x + PAD + 20.0, ry + 36.0, x + w - PAD - 80.0, ry + 48.0);
            app.rr(vol, 6.0, &app.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
            app.rr(rect(vol.left, vol.top, vol.left + (vol.right - vol.left) * app.volume, vol.bottom), 6.0,
                   &app.brush(color(TURQ.0, TURQ.1, TURQ.2, 1.0)));
            app.circle(vol.left + (vol.right - vol.left) * app.volume, (vol.top + vol.bottom) / 2.0, 9.0,
                       &app.brush(color(SAND.0, SAND.1, SAND.2, 1.0)));
            app.text(&format!("{}%", (app.volume * 100.0).round() as i32), &app.f12.clone(),
                     rect(vol.right + 12.0, ry + 30.0, x + w - PAD - 20.0, ry + 54.0), &app.dim(1.0));
            app.hit(rect(vol.left, vol.top - 10.0, vol.right, vol.bottom + 10.0), Action::Volume, None);
            ry += 60.0;
            app.set_toggle(x + PAD, w - PAD * 2.0, ry, "Shuffle",
                           "Antrean diputar acak.", app.queue.shuffle, Action::Shuffle);
            ry += 60.0;
            app.text("Repeat", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0), &app.ink(1.0));
            app.text(match app.queue.repeat {
                oasis::queue::Repeat::Off => "Mati",
                oasis::queue::Repeat::All => "Semua lagu",
                oasis::queue::Repeat::One => "Satu lagu",
            }, &app.f12.clone(), rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0), &app.dim(1.0));
            let bw = app.pill_w(false, "Ganti");
            let br = rect(x + w - PAD - 20.0 - bw, ry + 10.0, x + w - PAD - 20.0, ry + 50.0);
            app.pill_btn(br, None, "Ganti", color(CARD.0, CARD.1, CARD.2, 1.0),
                         color(INK.0, INK.1, INK.2, 1.0), Action::Repeat);
            y += 44.0 + 3.0 * 60.0 + 24.0;
            // Lirik
            let mut ry = app.set_section(x, w, y, "Lirik", 2.0);
            app.set_toggle(x + PAD, w - PAD * 2.0, ry, "Lirik ikut lagu (auto-scroll)",
                           "Baris aktif dijaga di tengah panel lirik.", app.lyrics_auto, Action::SetToggle(2));
            ry += 60.0;
            app.text("Panel lirik", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0), &app.ink(1.0));
            app.text("Lirik sinkron dari LRCLIB, kosong kalau tidak ketemu.", &app.f12.clone(),
                     rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0), &app.dim(1.0));
            let bw = app.pill_w(false, if app.lyrics_open { "Tutup lirik" } else { "Buka lirik" });
            let br = rect(x + w - PAD - 20.0 - bw, ry + 10.0, x + w - PAD - 20.0, ry + 50.0);
            app.pill_btn(br, None, if app.lyrics_open { "Tutup lirik" } else { "Buka lirik" },
                         color(CARD.0, CARD.1, CARD.2, 1.0), color(INK.0, INK.1, INK.2, 1.0),
                         Action::LyricsToggle);
            y += 44.0 + 2.0 * 60.0 + 24.0;
            // Akun + tray
            let mut ry = app.set_section(x, w, y, "Akun & tray", 2.0);
            let (acc_label, acc_desc, acc_btn, acc_act) = match &app.auth {
                Some(s) => ("Sudah login Google".to_string(),
                            if s.account_name.is_empty() { "Home personal aktif.".to_string() }
                            else { format!("Akun: {}", s.account_name) },
                            "Logout", Action::AuthLogout),
                None => ("Mode tamu".to_string(),
                         "Login buat Home personal, playlist, riwayat.".to_string(),
                         "Login", Action::AuthOpen),
            };
            app.text(&acc_label, &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0), &app.ink(1.0));
            app.text(&acc_desc, &app.f12.clone(), rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0), &app.dim(1.0));
            let bw = app.pill_w(false, acc_btn);
            let br = rect(x + w - PAD - 20.0 - bw, ry + 10.0, x + w - PAD - 20.0, ry + 50.0);
            app.pill_btn(br, None, acc_btn, color(SAND.0, SAND.1, SAND.2, 1.0),
                         color(BG.0, BG.1, BG.2, 1.0), acc_act);
            ry += 60.0;
            app.set_toggle(x + PAD, w - PAD * 2.0, ry, "Tutup masuk tray",
                           "Musik tetap jalan, klik ikon tray buat buka lagi.", app.close_to_tray, Action::SetToggle(0));
            y += 44.0 + 2.0 * 60.0 + 24.0;
            // About
            let ry = app.set_section(x, w, y, "Tentang Oasis", 3.0);
            if app.logo_bmp.is_none() {
                app.logo_bmp = cover::decode_to(include_bytes!("../../assets/logo-oasis-transparent.png"), 96)
                    .and_then(|c| app.bitmap_from_cover(&c));
            }
            if let Some(bmp) = &app.logo_bmp {
                let lr = rect(x + PAD + 20.0, ry + 8.0, x + PAD + 92.0, ry + 80.0);
                unsafe {
                    app.target.DrawBitmap(bmp, Some(&lr), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                }
            }
            app.text("Oasis", &app.f20b.clone(), rect(x + PAD + 108.0, ry + 10.0, x + w - PAD - 20.0, ry + 42.0), &app.ink(1.0));
            app.text("Open Audio Streaming & Internal Songs", &app.f13.clone(),
                     rect(x + PAD + 108.0, ry + 42.0, x + w - PAD - 20.0, ry + 64.0),
                     &app.brush(color(SAND.0, SAND.1, SAND.2, 1.0)));
            app.text(&format!("Versi {} · YouTube Music + file lokal · Windows", env!("CARGO_PKG_VERSION")),
                     &app.f12.clone(), rect(x + PAD + 20.0, ry + 92.0, x + w - PAD - 20.0, ry + 114.0), &app.dim(1.0));
            app.text("Ikon Phosphor (MIT) · lirik LRCLIB · YouTube Music lewat innertube (tidak resmi, bisa berubah).",
                     &app.f12.clone(), rect(x + PAD + 20.0, ry + 114.0, x + w - PAD - 20.0, ry + 136.0), &app.dim(1.0));
            app.text("Pengaturan kesimpan di %APPDATA%\\Oasis\\settings.json, sesi login terenkripsi di laptop ini saja.",
                     &app.f12.clone(), rect(x + PAD + 20.0, ry + 136.0, x + w - PAD - 20.0, ry + 158.0), &app.dim(1.0));
        });
    }

    fn draw_history(&mut self, x: f32, w: f32, h: f32) {
        self.text("Riwayat", &self.f20b.clone(), rect(x + PAD, 16.0, x + w - PAD, 46.0), &self.ink(1.0));
        let sec = self.home_sections.iter().position(|s| s.title.contains("Riwayat"));
        match sec {
            Some(si) => {
                let songs = self.home_sections[si].songs.clone();
                let top = 58.0;
                let bottom = h - NOWBAR_H - 16.0;
                let total_h = songs.len() as f32 * ROW_H;
                self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
                    for (i, t) in songs.iter().enumerate() {
                        if y + ROW_H > top && y < bottom {
                            app.song_row(x, w, y, t, Action::HomeSong(si, i), Some(Action::AddMenu(2, si, i)), None);
                        }
                        y += ROW_H;
                    }
                });
            }
            None => {
                if self.auth.is_some() {
                    self.empty_msg(x, w, 58.0, h - NOWBAR_H - 16.0, "Riwayatmu masih sepi", "Putar lagu dulu, nanti riwayatnya nongol di sini.", Some(("Ke Home", Action::TabHome)));
                } else {
                    self.empty_msg(x, w, 58.0, h - NOWBAR_H - 16.0, "Riwayatmu masih sepi", "Login Google lewat tombol Login di kiri bawah biar riwayat YouTube-mu kebawa ke Oasis.", None);
                }
            }
        }
    }

    fn draw_home(&mut self, x: f32, w: f32, h: f32) {
        if self.detail.is_some() {
            self.draw_detail(x, w, h);
            return;
        }
        // Sapaan + chips mood + grid 2 kolom + Featured + Quick
        // picks (referensi Mr Wan 15:14 WIB, data asli Home).
        let hour = ((std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
            + 7 * 3600)
            / 3600)
            % 24;
        let greet = match hour {
            4..=10 => "Selamat pagi",
            11..=14 => "Selamat siang",
            15..=18 => "Selamat sore",
            _ => "Selamat malam",
        };
        let name = match &self.auth {
            Some(s) if !s.account_name.is_empty() => format!(", {}", s.account_name),
            _ => String::new(),
        };
        self.text(&format!("{greet}{name}"), &self.f20b.clone(), rect(x + PAD, 16.0, x + w - PAD, 46.0), &self.ink(1.0));
        self.text("Mata air lagumu hari ini", &self.f12.clone(), rect(x + PAD, 44.0, x + w - PAD, 62.0), &self.brush(color(SAND.0, SAND.1, SAND.2, 0.95)));
        if self.home_sections.is_empty() {
            if self.loading {
                self.empty_msg(x, w, 72.0, h - NOWBAR_H - 16.0, "Sebentar ya", "Lagi ngambil rekomendasi buat kamu…", None);
            } else {
                self.empty_msg(x, w, 72.0, h - NOWBAR_H - 16.0, "Mata airnya lagi kering", "Rekomendasi belum kebuka. Cek koneksi, lalu coba lagi.", Some(("Coba lagi", Action::TabHome)));
            }
            return;
        }
        let sections = self.home_sections.clone();
        let top = 72.0;
        let bottom = h - NOWBAR_H - 16.0;
        // Tinggi: chips 44 + grid 4 baris*64 + featured 196 +
        // quick picks + seksi playlist kartu.
        let first = &sections[0];
        let grid_n = first.songs.len().min(8);
        let grid_rows = (grid_n + 1) / 2;
        let quick_n = first.songs.len().saturating_sub(8).min(10);
        let mut total_h = 44.0 + grid_rows as f32 * 64.0 + 16.0 + 212.0 + 16.0 + 40.0 + quick_n as f32 * ROW_H;
        for sec in sections.iter().skip(1) {
            let cols = (((w - PAD * 2.0 + GAP) / (250.0 + GAP)).floor() as usize).clamp(2, 4);
            let grid = (sec.playlists.len() + cols - 1) / cols;
            let card_w = (w - PAD * 2.0 - (cols - 1) as f32 * GAP) / cols as f32;
            let card_h = card_w; // cover kotak utuh + teks fade di dalam
            total_h += 36.0 + sec.songs.len() as f32 * ROW_H + grid as f32 * (card_h + GAP) + GAP;
        }
        self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
            // Carousel hero Pilihan Mata Air (Mr Wan 17:54 WIB):
            // 5 lagu pertama rekomendasi Home asli, auto-slide
            // 5 dtk (tick), dot klik, swipe drag, Play/Shuffle
            // ikut item aktif. Cover kanan fade gradasi ke panel.
            let hero_n = first.songs.len().min(5);
            if hero_n > 0 {
                let r = rect(x + PAD, y, x + w - PAD, y + 196.0);
                if r.bottom > top && r.top < bottom {
                    app.hero_rect = Some(rect(r.left, r.top + TITLEBAR_H, r.right, r.bottom + TITLEBAR_H));
                    app.rr(r, RADIUS_LG, &app.brush(color(PANEL.0, PANEL.1, PANEL.2, 1.0)));
                    app.hit(r, Action::HeroSwipe, None);
                    let idx = app.hero_idx.min(hero_n - 1);
                    // Animasi slide 350ms: item lama geser keluar,
                    // item aktif masuk dari kanan.
                    let prog = (app.hero_anim.elapsed().as_millis() as f32 / 350.0).clamp(0.0, 1.0);
                    let ease = 1.0 - (1.0 - prog) * (1.0 - prog);
                    let mut items: Vec<(usize, f32)> = vec![(idx, (1.0 - ease) * 60.0)];
                    if let Some(prev) = app.hero_prev {
                        if prev < hero_n && prev != idx {
                            items.insert(0, (prev, -ease * 60.0));
                        }
                    }
                    for (i, dx) in items {
                        let t = &first.songs[i];
                        let cov = rect(r.right - 212.0 + dx, r.top + 16.0, r.right - 16.0 + dx, r.bottom - 32.0);
                        app.rr(cov, RADIUS, &app.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
                        match app.thumbs_big.get(&t.key()).flatten().or_else(|| app.thumbs.get(&t.key()).flatten()) {
                            Some(bmp) => unsafe {
                                app.target.DrawBitmap(&bmp, Some(&cov), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                            },
                            None => app.icon("music-notes", (cov.left + cov.right) / 2.0, (cov.top + cov.bottom) / 2.0, 40.0, color(TURQ.0, TURQ.1, TURQ.2, 1.0)),
                        }
                        // Gradasi: cover fade ke panel di kiri +
                        // gelap menyatu di bawah.
                        app.grad_h(rect(cov.left - 90.0, r.top + 8.0, cov.left + 70.0, r.bottom - 24.0), PANEL, 1.0, 0.0);
                        app.grad_v(rect(r.left + 8.0, r.bottom - 90.0, r.right - 8.0, r.bottom - 8.0), BG, 0.0, 0.55);
                        app.text("PILIHAN MATA AIR", &app.f11.clone(), rect(r.left + 20.0 + dx, r.top + 20.0, r.right - 232.0, r.top + 40.0), &app.brush(color(TURQ.0, TURQ.1, TURQ.2, 1.0)));
                        app.text(&t.title, &app.f20b.clone(), rect(r.left + 20.0 + dx, r.top + 42.0, r.right - 232.0, r.top + 76.0), &app.ink(1.0));
                        app.text(&t.artist, &app.f13.clone(), rect(r.left + 20.0 + dx, r.top + 78.0, r.right - 232.0, r.top + 102.0), &app.dim(1.0));
                    }
                    let pw = app.pill_w(true, "Play");
                    let play = rect(r.left + 20.0, r.bottom - 76.0, r.left + 20.0 + pw, r.bottom - 36.0);
                    app.pill_btn(play, Some("play"), "Play",
                                 color(SAND.0, SAND.1, SAND.2, 1.0),
                                 color(BG.0, BG.1, BG.2, 1.0), Action::FeaturedPlay);
                    let sw = app.pill_w(true, "Shuffle");
                    let shuf = rect(play.right + 12.0, play.top, play.right + 12.0 + sw, play.bottom);
                    app.pill_btn(shuf, Some("shuffle"), "Shuffle",
                                 color(CARD.0, CARD.1, CARD.2, 1.0),
                                 color(INK.0, INK.1, INK.2, 1.0), Action::FeaturedShuffle);
                    // Indikator dot: aktif pill pasir, lain titik redup.
                    let mut dot_x = r.left + 20.0;
                    for i in 0..hero_n {
                        let dw = if i == idx { 22.0 } else { 8.0 };
                        let dot = rect(dot_x, r.bottom - 22.0, dot_x + dw, r.bottom - 14.0);
                        app.rr(dot, 4.0, &app.brush(if i == idx {
                            color(SAND.0, SAND.1, SAND.2, 1.0)
                        } else {
                            color(INK.0, INK.1, INK.2, 0.30)
                        }));
                        app.hit(rect(dot_x - 4.0, r.bottom - 28.0, dot_x + dw + 4.0, r.bottom - 8.0),
                                Action::HeroDot(i), None);
                        dot_x += dw + 8.0;
                    }
                }
                y += 212.0;
            }
            // Chips mood -> pencarian mood itu.
            let moods: [(&'static str, &'static str); 7] = [("Segar pagi", "energize morning"), ("Teduh", "relax chill"), ("Cerah", "feel good happy"), ("Sendu", "sad songs"), ("Keringat", "workout"), ("Perjalanan", "commute road trip"), ("Riang", "party")];
            let mut cx = x + PAD;
            for (m, q) in moods {
                let cw = app.text_w(m, &app.f12.clone()) + 28.0;
                if cx + cw > x + w - PAD {
                    break;
                }
                let r = rect(cx, y, cx + cw, y + 32.0);
                app.rr(r, RADIUS, &app.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
                if app.hov(r) {
                    app.rr(r, RADIUS, &app.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.16)));
                }
                app.text(m, &app.f12c.clone(), r, &app.ink(0.95));
                app.hit(r, Action::Mood(q), None);
                cx += cw + 8.0;
            }
            y += 44.0;
            // Grid lagu 2 kolom.
            let col_w = (w - PAD * 2.0 - GAP) / 2.0;
            for i in 0..grid_n {
                let t = &first.songs[i];
                let gx = x + PAD + (i % 2) as f32 * (col_w + GAP);
                let gy = y + (i / 2) as f32 * 64.0;
                if gy + 56.0 > top && gy < bottom {
                    let r = rect(gx, gy, gx + col_w, gy + 56.0);
                    app.rr(r, RADIUS, &app.brush(color(CARD.0, CARD.1, CARD.2, 0.65)));
                    app.grad_v(rect(r.left + 4.0, r.top + 20.0, r.right - 4.0, r.bottom - 4.0), BG, 0.0, 0.38);
                    if app.hov(r) {
                        app.rr(r, RADIUS, &app.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.12)));
                    }
                    let th = rect(r.left, r.top, r.left + 56.0, r.bottom);
                    match app.thumbs.get(&t.key()).flatten() {
                        Some(bmp) => unsafe {
                            app.target.DrawBitmap(&bmp, Some(&th), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                        },
                        None => app.icon("music-notes", (th.left + th.right) / 2.0, (th.top + th.bottom) / 2.0, 22.0, color(DIM.0, DIM.1, DIM.2, 0.8)),
                    }
                    app.text(&t.title, &app.f13b.clone(), rect(th.right + 12.0, r.top + 6.0, r.right - 12.0, r.top + 28.0), &app.ink(1.0));
                    app.text(&t.artist, &app.f12.clone(), rect(th.right + 12.0, r.top + 28.0, r.right - 12.0, r.bottom - 6.0), &app.dim(1.0));
                    app.hit(r, Action::HomeSong(0, i), None);
                }
            }
            y += grid_rows as f32 * 64.0 + 16.0;
            // Quick picks.
            app.text("Riak cepat", &app.f15b.clone(), rect(x + PAD, y, x + w - PAD - 90.0, y + 32.0), &app.ink(1.0));
            let pa = rect(x + w - PAD - 84.0, y, x + w - PAD, y + 32.0);
            app.text("Putar semua", &app.f12c.clone(), pa, &app.dim(1.0));
            app.hit(pa, Action::QuickPlayAll, None);
            y += 40.0;
            for i in 0..quick_n {
                let t = &first.songs[8 + i];
                if y + ROW_H > top && y < bottom {
                    app.song_row(x, w, y, t, Action::HomeSong(0, 8 + i), Some(Action::AddMenu(2, 0, 8 + i)), None);
                }
                y += ROW_H;
            }
            // Seksi lain (playlist rekomendasi / personal) apa adanya.
            for (si, section) in sections.iter().enumerate().skip(1) {
                if y + 36.0 > top && y < bottom {
                    app.text(&section.title, &app.f15b.clone(), rect(x + PAD, y, x + w - PAD, y + 32.0), &app.ink(1.0));
                }
                y += 36.0;
                for (i, t) in section.songs.iter().enumerate() {
                    if y + ROW_H > top && y < bottom {
                        app.song_row(x, w, y, t, Action::HomeSong(si, i), Some(Action::AddMenu(2, si, i)), None);
                    }
                    y += ROW_H;
                }
                // Grid kartu rata (revisi Mr Wan 15:26 WIB): semua
                // kartu ukuran sama persis, cover 16:9 center-crop,
                // gap satu token, baseline teks sejajar.
                let cols = (((w - PAD * 2.0 + GAP) / (250.0 + GAP)).floor() as usize).clamp(2, 4);
                let card_w = (w - PAD * 2.0 - (cols - 1) as f32 * GAP) / cols as f32;
                let card_h = card_w; // cover kotak utuh + teks fade di dalam
                for (i, card) in section.playlists.iter().enumerate() {
                    let cx0 = x + PAD + (i % cols) as f32 * (card_w + GAP);
                    let cy0 = y + (i / cols) as f32 * (card_h + GAP);
                    if cy0 + card_h > top && cy0 < bottom {
                        let r = rect(cx0, cy0, cx0 + card_w, cy0 + card_h);
                        app.rr(r, RADIUS, &app.brush(color(CARD.0, CARD.1, CARD.2, 0.65)));
                        if app.hov(r) {
                            app.rr(r, RADIUS_SM, &app.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.10)));
                        }
                        // Cover KOTAK UTUH tidak dipotong (Mr Wan
                        // 15:47 WIB: center-crop 16:9 motong kepala).
                        // Judul/subjudul di atas fade gelap bawah.
                        let cov = rect(r.left + 8.0, r.top + 8.0, r.right - 8.0, r.bottom - 8.0);
                        app.rr(cov, RADIUS_SM, &app.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
                        match app.thumbs_big.get(&card.key()).flatten().or_else(|| app.thumbs.get(&card.key()).flatten()) {
                            Some(bmp) => unsafe {
                                app.target.DrawBitmap(&bmp, Some(&cov), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                            },
                            None => app.icon("list-bullets", (cov.left + cov.right) / 2.0, (cov.top + cov.bottom) / 2.0, 28.0, color(PALM.0, PALM.1, PALM.2, 1.0)),
                        }
                        // Gradasi semi-transparan gelap: bawah
                        // buat teks + kiri menyatu ke panel.
                        let fade_h = (cov.bottom - cov.top) * 0.52;
                        app.grad_v(rect(cov.left, cov.bottom - fade_h, cov.right, cov.bottom), BG, 0.0, 0.92);
                        app.grad_h(rect(cov.left, cov.top, cov.left + (cov.right - cov.left) * 0.35, cov.bottom), BG, 0.45, 0.0);
                        if app.hov(r) {
                        }
                        app.circle(cov.right - 28.0, cov.bottom - 28.0, 16.0, &app.brush(color(SAND.0, SAND.1, SAND.2, 1.0)));
                        app.icon("play", cov.right - 28.0, cov.bottom - 28.0, 16.0, color(BG.0, BG.1, BG.2, 1.0));
                        app.text(&card.title, &app.f13b.clone(), rect(cov.left + 12.0, cov.bottom - 56.0, cov.right - 52.0, cov.bottom - 32.0), &app.ink(1.0));
                        app.text(&card.subtitle, &app.f12.clone(), rect(cov.left + 12.0, cov.bottom - 32.0, cov.right - 52.0, cov.bottom - 12.0), &app.brush(color(0.85, 0.92, 0.88, 0.92)));
                        app.hit(r, Action::HomeCard(si, i), Some("Lihat isi playlist"));
                    }
                }
                if !section.playlists.is_empty() {
                    let grid_rows = (section.playlists.len() + cols - 1) / cols;
                    y += grid_rows as f32 * (card_h + GAP);
                }
                y += GAP;
            }
        });
    }

    fn draw_detail(&mut self, x: f32, w: f32, h: f32) {
        let (title, tracks) = match &self.detail {
            Some(d) => (d.title.clone(), d.tracks.clone()),
            None => return,
        };
        // Header: kembali (label jelas) + judul + Putar semua.
        let bw = self.pill_w(true, "Kembali");
        let back = rect(x + PAD, 14.0, x + PAD + bw, 54.0);
        self.pill_btn(back, Some("skip-back"), "Kembali",
                      color(CARD.0, CARD.1, CARD.2, 1.0),
                      color(INK.0, INK.1, INK.2, 1.0), Action::DetailBack);
        self.text(&title, &self.f15b.clone(), rect(back.right + 12.0, 14.0, x + w - PAD - 148.0, 50.0), &self.ink(1.0));
        let pw2 = self.pill_w(true, "Putar semua");
        let play_all = rect(x + w - PAD - pw2, 14.0, x + w - PAD, 54.0);
        self.pill_btn(play_all, Some("play"), "Putar semua",
                      color(SAND.0, SAND.1, SAND.2, 1.0),
                      color(BG.0, BG.1, BG.2, 1.0), Action::DetailPlayAll);
        let top = 62.0;
        let bottom = h - NOWBAR_H - 16.0;
        let total_h = tracks.len() as f32 * ROW_H;
        self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
            for (i, t) in tracks.iter().enumerate() {
                if y + ROW_H > top && y < bottom {
                    app.song_row(x, w, y, t, Action::DetailRow(i), Some(Action::AddMenu(3, i, 0)), None);
                }
                y += ROW_H;
            }
        });
    }

    fn draw_playlist_tab(&mut self, x: f32, w: f32, h: f32) {
        if let Some(open) = self.pl_open {
            if open < self.playlists.len() {
                self.draw_playlist_detail(x, w, h, open);
                return;
            }
            self.pl_open = None;
        }
        self.text("Playlist", &self.f20b.clone(), rect(x + PAD, 14.0, x + w - PAD, 44.0), &self.ink(1.0));
        // Buat playlist: nama + tombol berlabel.
        let box_r = rect(x + PAD, 52.0, x + w - PAD - 124.0, 96.0);
        self.rr(box_r, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
        if self.pl_focus {
            unsafe {
                let _ = self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: box_r, radiusX: RADIUS * self.radius_factor, radiusY: RADIUS * self.radius_factor },
                    &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.9)),
                    1.4,
                    None,
                );
            }
        }
        let shown = if self.pl_name_text.is_empty() {
            "Nama playlist baru…".to_string()
        } else {
            self.pl_name_text.clone()
        };
        let brush = if self.pl_name_text.is_empty() { self.dim(0.8) } else { self.ink(1.0) };
        self.text(&shown, &self.f13.clone(), rect(box_r.left + 16.0, box_r.top, box_r.right - 12.0, box_r.bottom), &brush);
        if self.pl_focus && self.caret_on {
            let tw = self.text_w(&self.pl_name_text.clone(), &self.f13.clone());
            let cx = (box_r.left + 16.0 + tw + 2.0).min(box_r.right - 10.0);
            self.fill(rect(cx, box_r.top + 10.0, cx + 1.6, box_r.bottom - 10.0), &self.ink(1.0));
        }
        self.hit(box_r, Action::PlNameBox, None);
        let create = rect(box_r.right + 8.0, 52.0, x + w - PAD, 96.0);
        self.pill_btn(create, Some("plus"), "Buat",
                      color(SAND.0, SAND.1, SAND.2, 1.0),
                      color(BG.0, BG.1, BG.2, 1.0), Action::PlCreate);
        let top = 108.0;
        let bottom = h - NOWBAR_H - 16.0;
        if self.playlists.is_empty() {
            self.empty_msg(x, w, top, bottom, "Belum ada playlist", "Ketik namanya di kotak atas, klik Buat, terus isi lagu favoritmu pakai tombol +.", None);
            return;
        }
        let playlists = self.playlists.clone();
        let total_h = playlists.len() as f32 * ROW_H;
        self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
            for (i, p) in playlists.iter().enumerate() {
                if y + ROW_H > top && y < bottom {
                    let r = rect(x + PAD, y + 2.0, x + w - PAD, y + ROW_H - 2.0);
                    if app.hov(r) {
                        app.rr(r, RADIUS, &app.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.07)));
                    }
                    let th = rect(r.left + 8.0, r.top + 6.0, r.left + 48.0, r.bottom - 6.0);
                    app.rr(th, 6.0, &app.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
                    app.icon("list-bullets", (th.left + th.right) / 2.0, (th.top + th.bottom) / 2.0, 20.0, color(PALM.0, PALM.1, PALM.2, 1.0));
                    app.text(&p.name, &app.f13b.clone(), rect(th.right + 12.0, r.top + 4.0, r.right - 96.0, r.top + 28.0), &app.ink(1.0));
                    app.text(&format!("{} lagu", p.tracks.len()), &app.f12.clone(), rect(th.right + 12.0, r.top + 26.0, r.right - 96.0, r.bottom - 2.0), &app.dim(1.0));
                    app.hit(r, Action::PlOpen(i), Some("Lihat isi playlist"));
                    let cy = (r.top + r.bottom) / 2.0;
                    app.icon_btn(r.right - 64.0, cy, 36.0, "play", 18.0, color(SAND.0, SAND.1, SAND.2, 1.0), Action::PlPlay(i), "Putar playlist");
                    app.icon_btn(r.right - 24.0, cy, 36.0, "trash", 18.0, color(INK.0, INK.1, INK.2, 0.85), Action::PlDelete(i), "Hapus playlist");
                }
                y += ROW_H;
            }
        });
    }

    fn draw_playlist_detail(&mut self, x: f32, w: f32, h: f32, open: usize) {
        let (name, tracks) = {
            let p = &self.playlists[open];
            (p.name.clone(), p.tracks.clone())
        };
        let bw = self.pill_w(true, "Kembali");
        let back = rect(x + PAD, 14.0, x + PAD + bw, 54.0);
        self.pill_btn(back, Some("skip-back"), "Kembali",
                      color(CARD.0, CARD.1, CARD.2, 1.0),
                      color(INK.0, INK.1, INK.2, 1.0), Action::PlBack);
        self.text(&name, &self.f15b.clone(), rect(back.right + 12.0, 14.0, x + w - PAD - 148.0, 50.0), &self.ink(1.0));
        let pw2 = self.pill_w(true, "Putar semua");
        let play_all = rect(x + w - PAD - pw2, 14.0, x + w - PAD, 54.0);
        self.pill_btn(play_all, Some("play"), "Putar semua",
                      color(SAND.0, SAND.1, SAND.2, 1.0),
                      color(BG.0, BG.1, BG.2, 1.0), Action::PlPlayAll);
        let top = 62.0;
        let bottom = h - NOWBAR_H - 16.0;
        if tracks.is_empty() {
            self.empty_msg(x, w, top, bottom, "Playlist ini masih kosong", "Cari lagu, lalu tambah pakai tombol + di baris lagu.", Some(("Cari lagu", Action::TabYt)));
            return;
        }
        let total_h = tracks.len() as f32 * ROW_H;
        self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
            for (i, t) in tracks.iter().enumerate() {
                if y + ROW_H > top && y < bottom {
                    app.song_row(x, w, y, t, Action::PlRow(i), None, Some(Action::PlRowRemove(i)));
                }
                y += ROW_H;
            }
        });
    }

    /// Popup pilih playlist tujuan buat tombol + di baris lagu.
    fn draw_add_menu(&mut self, w: f32, h: f32) {
        let Some(track) = self.add_menu.clone() else { return };
        self.fill(rect(0.0, 0.0, w, h), &self.brush(color(BG.0, BG.1, BG.2, 0.72)));
        self.hit(rect(0.0, 0.0, w, h), Action::AddMenuClose, None);
        let rows = self.playlists.len() + 1;
        let pw = 360.0f32.min(w - 32.0);
        let ph = 84.0 + rows as f32 * 44.0;
        let px = (w - pw) / 2.0;
        let py = ((h - ph) / 2.0).max(16.0);
        let panel = rect(px, py, px + pw, py + ph);
        self.rr(panel, RADIUS_LG, &self.brush(color(PANEL.0, PANEL.1, PANEL.2, 1.0)));
        self.text("Tambah ke playlist", &self.f15b.clone(), rect(px + PAD, py + 12.0, px + pw - PAD, py + 40.0), &self.ink(1.0));
        self.text(&track.title, &self.f12.clone(), rect(px + PAD, py + 38.0, px + pw - PAD, py + 60.0), &self.dim(1.0));
        let mut y = py + 68.0;
        let playlists = self.playlists.clone();
        for (i, p) in playlists.iter().enumerate() {
            let r = rect(px + 12.0, y, px + pw - 12.0, y + 40.0);
            if self.hov(r) {
                self.rr(r, RADIUS, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.10)));
            }
            self.icon("list-bullets", r.left + 23.0, (r.top + r.bottom) / 2.0, 18.0, color(INK.0, INK.1, INK.2, 0.85));
            self.text(&p.name, &self.f13b.clone(), rect(r.left + 40.0, r.top, r.right - 72.0, r.bottom), &self.ink(1.0));
            self.text(&format!("{} lagu", p.tracks.len()), &self.f12r.clone(), rect(r.right - 68.0, r.top, r.right - 14.0, r.bottom), &self.dim(1.0));
            self.hit(r, Action::AddTo(i), None);
            y += 44.0;
        }
        let r = rect(px + 12.0, y, px + pw - 12.0, y + 40.0);
        if self.hov(r) {
            self.rr(r, RADIUS, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.14)));
        }
        self.icon("plus", r.left + 23.0, (r.top + r.bottom) / 2.0, 18.0, color(TURQ.0, TURQ.1, TURQ.2, 1.0));
        self.text("Playlist baru", &self.f13b.clone(), rect(r.left + 40.0, r.top, r.right - 14.0, r.bottom), &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 1.0)));
        self.hit(r, Action::AddToNew, None);
    }


    /// Panel CADANGAN login (muncul kalau jendela Google ditutup
    /// sebelum login / WebView2 tidak ada): login di browser biasa
    /// lalu tempel cookie sesi. Login utama tetap jendela Google
    /// langsung dari tombol sidebar, tanpa Client ID.
    fn draw_auth_panel(&mut self, w: f32, h: f32) {
        if !self.auth_panel {
            return;
        }
        self.fill(rect(0.0, 0.0, w, h), &self.brush(color(BG.0, BG.1, BG.2, 0.78)));
        self.hit(rect(0.0, 0.0, w, h), Action::AuthClose, None);
        let pw = 520.0f32.min(w - 32.0);
        let ph = 380.0f32.min(h - 32.0);
        let px = (w - pw) / 2.0;
        let py = ((h - ph) / 2.0).max(16.0);
        let panel = rect(px, py, px + pw, py + ph);
        self.rr(panel, RADIUS_LG, &self.brush(color(PANEL.0, PANEL.1, PANEL.2, 1.0)));
        self.hit(panel, Action::AuthClose, None);
        self.text("Login YouTube (opsional)", &self.f15b.clone(), rect(px + PAD, py + 14.0, px + pw - PAD, py + 42.0), &self.ink(1.0));
        let info = "Mode tamu tetap full tanpa login. Login membuka Home personal, playlist YouTube Music, lagu disukai, dan riwayat.\n\nCara simpel: klik \u{201c}Login dengan Google\u{201d}, jendela Google kebuka, login kayak biasa, beres.\n\nKalau Google nolak jendela itu: buka music.youtube.com di browser biasa, login, salin cookie sesinya (yang ada SAPISID-nya), tempel di kotak bawah.";
        self.text(info, &self.f11wrap.clone(), rect(px + PAD, py + 44.0, px + pw - PAD, py + 170.0), &self.dim(1.0));
        let google_r = rect(px + PAD, py + 178.0, px + pw - PAD, py + 222.0);
        self.rr(google_r, RADIUS, &self.brush(color(SAND.0, SAND.1, SAND.2, 1.0)));
        self.text(if self.auth_busy { "Jendela login kebuka…" } else { "Login dengan Google" }, &self.f13bc.clone(), google_r, &self.brush(color(BG.0, BG.1, BG.2, 1.0)));
        self.hit(google_r, Action::AuthOpen, None);
        let y = py + 238.0;
        self.text("Cookie sesi (cadangan)", &self.f12.clone(), rect(px + PAD, y, px + pw - PAD, y + 18.0), &self.dim(1.0));
        let box_r = rect(px + PAD, y + 20.0, px + pw - PAD, y + 60.0);
        self.rr(box_r, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
        if self.auth_focus {
            unsafe {
                let _ = self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: box_r, radiusX: RADIUS * self.radius_factor, radiusY: RADIUS * self.radius_factor },
                    &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.9)),
                    1.4,
                    None,
                );
            }
        }
        let shown = if self.auth_cookie_text.is_empty() {
            "Klik lalu Ctrl+V cookie-nya".to_string()
        } else {
            format!("{} karakter tertempel", self.auth_cookie_text.chars().count())
        };
        let brush = if self.auth_cookie_text.is_empty() { self.dim(0.8) } else { self.ink(1.0) };
        self.text(&shown, &self.f12.clone(), rect(box_r.left + 12.0, box_r.top, box_r.right - 12.0, box_r.bottom), &brush);
        self.hit(box_r, Action::AuthCookieBox, None);
        let save_r = rect(px + PAD, py + ph - 60.0, px + 176.0, py + ph - 16.0);
        self.rr(save_r, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
        self.text("Simpan cookie", &self.f13bc.clone(), save_r, &self.ink(1.0));
        self.hit(save_r, Action::AuthCookieSave, None);
        let browser_r = rect(save_r.right + 12.0, py + ph - 60.0, px + pw - PAD - 116.0, py + ph - 16.0);
        self.rr(browser_r, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
        self.text("Buka di browser", &self.f13bc.clone(), browser_r, &self.ink(1.0));
        self.hit(browser_r, Action::AuthBrowser, None);
        let close_r = rect(browser_r.right + 12.0, py + ph - 60.0, px + pw - PAD, py + ph - 16.0);
        self.rr(close_r, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
        self.text("Nanti saja", &self.f13bc.clone(), close_r, &self.ink(1.0));
        self.hit(close_r, Action::AuthClose, None);
    }

    fn draw_search_local(&mut self, x: f32, w: f32, h: f32) {
        let top = PAD;
        match self.tab {
            Tab::YouTube => {
                let box_r = rect(x + PAD, top, x + w - PAD - 52.0, top + 44.0);
                self.rr(box_r, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
                if self.search_focus {
                    unsafe {
                        let _ = self.target.DrawRoundedRectangle(
                            &D2D1_ROUNDED_RECT { rect: box_r, radiusX: RADIUS * self.radius_factor, radiusY: RADIUS * self.radius_factor },
                            &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.9)),
                            1.4,
                            None,
                        );
                    }
                }
                self.icon("magnifying-glass", box_r.left + 24.0, (box_r.top + box_r.bottom) / 2.0, 20.0, color(DIM.0, DIM.1, DIM.2, 1.0));
                let shown = if self.search_text.is_empty() {
                    "Cari lagu, artis, album…".to_string()
                } else {
                    self.search_text.clone()
                };
                let brush = if self.search_text.is_empty() { self.dim(0.8) } else { self.ink(1.0) };
                self.text(&shown, &self.f13.clone(), rect(box_r.left + 44.0, box_r.top, box_r.right - 12.0, box_r.bottom), &brush);
                if self.search_focus && self.caret_on {
                    let tw = self.text_w(&self.search_text.clone(), &self.f13.clone());
                    let cx = (box_r.left + 44.0 + tw + 2.0).min(box_r.right - 10.0);
                    self.fill(rect(cx, box_r.top + 10.0, cx + 1.6, box_r.bottom - 10.0), &self.ink(1.0));
                }
                self.hit(box_r, Action::SearchBox, None);
                let go = rect(box_r.right + 8.0, top, x + w - PAD, top + 44.0);
                self.rr(go, RADIUS, &self.brush(color(SAND.0, SAND.1, SAND.2, 1.0)));
                self.icon("magnifying-glass", (go.left + go.right) / 2.0, (go.top + go.bottom) / 2.0, 20.0, color(BG.0, BG.1, BG.2, 1.0));
                self.hit(go, Action::SearchGo, Some("Cari"));
            }
            _ => {
                let label = self
                    .local_folder
                    .clone()
                    .unwrap_or_else(|| "Belum ada folder dipilih".into());
                let box_r = rect(x + PAD, top, x + w - PAD - 104.0, top + 44.0);
                self.rr(box_r, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
                self.icon("folder-open", box_r.left + 24.0, (box_r.top + box_r.bottom) / 2.0, 20.0, color(DIM.0, DIM.1, DIM.2, 1.0));
                self.text(&label, &self.f13.clone(), rect(box_r.left + 44.0, box_r.top, box_r.right - 12.0, box_r.bottom), &self.ink(0.95));
                let b1 = rect(box_r.right + 8.0, top, box_r.right + 52.0, top + 44.0);
                self.rr(b1, RADIUS, &self.brush(color(SAND.0, SAND.1, SAND.2, 1.0)));
                self.icon("folder-open", (b1.left + b1.right) / 2.0, (b1.top + b1.bottom) / 2.0, 20.0, color(BG.0, BG.1, BG.2, 1.0));
                self.hit(b1, Action::PickFolder, Some("Buka folder"));
                let b2 = rect(b1.right + 8.0, top, x + w - PAD, top + 44.0);
                self.rr(b2, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
                self.icon("plus", (b2.left + b2.right) / 2.0, (b2.top + b2.bottom) / 2.0, 20.0, color(INK.0, INK.1, INK.2, 1.0));
                self.hit(b2, Action::PickFiles, Some("Tambah file"));
            }
        }
        let list_top = top + 44.0 + GAP;
        let list_bottom = h - NOWBAR_H - 16.0;
        let tracks = match self.tab {
            Tab::YouTube => self.yt_results.clone(),
            _ => self.local_tracks.clone(),
        };
        if tracks.is_empty() {
            if self.loading {
                self.empty_msg(x, w, list_top, list_bottom, "Sebentar ya", "Lagi nyari lagunya…", None);
            } else if self.tab == Tab::YouTube {
                self.empty_msg(x, w, list_top, list_bottom, "Mau denger apa?", "Ketik judul atau artis di kotak atas, nanti hasilnya di sini.", None);
            } else {
                self.empty_msg(x, w, list_top, list_bottom, "Koleksi lokalmu", "Buka folder musikmu pakai tombol folder di atas, atau drag-drop file ke jendela ini.", None);
            }
            return;
        }
        let kind: u8 = if self.tab == Tab::YouTube { 0 } else { 1 };
        let total_h = tracks.len() as f32 * ROW_H;
        self.scroll_list(x, w, list_top, list_bottom, total_h, &mut |app, mut y| {
            for (i, t) in tracks.iter().enumerate() {
                if y + ROW_H > list_top && y < list_bottom {
                    app.song_row(x, w, y, t, Action::Row(i), Some(Action::AddMenu(kind, i, 0)), None);
                }
                y += ROW_H;
            }
        });
    }

    fn draw_now_playing(&mut self, x: f32, w: f32, h: f32) {
        let bottom = h - NOWBAR_H - 16.0;
        self.text("Now Playing", &self.f13b.clone(), rect(x + PAD, 20.0, x + w - PAD, 44.0), &self.ink(1.0));
        let track = self.current_track();
        let cov_w = (w - PAD * 2.0).min(bottom - 220.0).max(120.0);
        let cov = rect(x + PAD, 52.0, x + PAD + cov_w, 52.0 + cov_w);
        self.rr(cov, RADIUS_SM, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
        match &self.cover_bmp {
            Some(bmp) => unsafe {
                self.target.DrawBitmap(bmp, Some(&cov), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            },
            None => self.icon("music-notes", (cov.left + cov.right) / 2.0, (cov.top + cov.bottom) / 2.0, 48.0, color(DIM.0, DIM.1, DIM.2, 0.8)),
        }
        let (title, artist, album) = match &track {
            Some(t) => (t.title.clone(), t.artist.clone(), t.album.clone()),
            None => ("Belum ada lagu".into(), "Pilih dari Home".into(), String::new()),
        };
        let mut y = cov.bottom + 14.0;
        self.text(&title, &self.f15b.clone(), rect(x + PAD, y, x + w - PAD - 84.0, y + 26.0), &self.ink(1.0));
        self.icon_btn(x + w - PAD - 58.0, y + 13.0, 36.0, "plus", 20.0, color(INK.0, INK.1, INK.2, 0.9), Action::LikeCurrent, "Tambah ke playlist");
        self.icon_btn(x + w - PAD - 18.0, y + 13.0, 36.0, "share-network", 20.0, color(INK.0, INK.1, INK.2, 0.9), Action::ShareCurrent, "Bagikan link");
        y += 26.0;
        self.text(&artist, &self.f12.clone(), rect(x + PAD, y, x + w - PAD, y + 22.0), &self.dim(1.0));
        y += 34.0;
        // Next in queue dari antrean asli.
        let next = self.queue.current_index().and_then(|i| self.queue.tracks.get(i + 1)).cloned();
        let card = rect(x + PAD, y, x + w - PAD, y + 84.0);
        self.rr(card, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 0.65)));
        self.text("Next in queue", &self.f13b.clone(), rect(card.left + 14.0, card.top + 12.0, card.right - 14.0, card.top + 34.0), &self.ink(1.0));
        match &next {
            Some(t) => {
                self.text(&t.title, &self.f13b.clone(), rect(card.left + 14.0, card.top + 36.0, card.right - 14.0, card.top + 56.0), &self.ink(0.95));
                self.text(&t.artist, &self.f12.clone(), rect(card.left + 14.0, card.top + 56.0, card.right - 14.0, card.bottom - 8.0), &self.dim(1.0));
            }
            None => {
                self.text("Antrean habis sesudah lagu ini.", &self.f12.clone(), rect(card.left + 14.0, card.top + 40.0, card.right - 14.0, card.bottom - 8.0), &self.dim(1.0));
            }
        }
        y += 98.0;
        // About: hanya data yang beneran ada (album), tidak invent.
        if y + 90.0 < bottom {
            let card = rect(x + PAD, y, x + w - PAD, (y + 110.0).min(bottom - 8.0));
            self.rr(card, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 0.65)));
            self.text("About the artist", &self.f13b.clone(), rect(card.left + 14.0, card.top + 10.0, card.right - 14.0, card.top + 32.0), &self.ink(1.0));
            let about = if album.is_empty() {
                format!("{artist}. Info artis belum tersedia di Oasis.")
            } else {
                format!("{artist} — album {album}.")
            };
            self.text(&about, &self.f11wrap.clone(), rect(card.left + 14.0, card.top + 38.0, card.right - 14.0, card.bottom - 10.0), &self.dim(1.0));
        }
    }

    fn draw_lyrics(&mut self, x: f32, w: f32, h: f32) {
        self.fill(rect(x, 0.0, x + w, h - NOWBAR_H), &self.brush(color(PANEL.0, PANEL.1, PANEL.2, 1.0)));
        self.text("Lirik", &self.f15b.clone(), rect(x + PAD, 16.0, x + w - PAD, 44.0), &self.ink(1.0));
        let top = 52.0;
        let bottom = h - NOWBAR_H - 16.0;
        if self.lyrics.is_none() {
            if self.current_track().is_some() {
                self.empty_msg(x, w, top, bottom, "Liriknya belum ketemu", "Buat lagu ini belum ada liriknya.", None);
            } else {
                self.empty_msg(x, w, top, bottom, "Lirik", "Putar lagu dulu, liriknya muncul di sini.", None);
            }
            return;
        };
        let (synced, line_count) = {
            let l = self.lyrics.as_ref().unwrap();
            (l.synced, l.lines.len())
        };
        if !synced {
            self.text("Lirik polos (tidak sinkron per baris)", &self.f11.clone(), rect(x + PAD, 40.0, x + w - PAD, 56.0), &self.dim(0.9));
        }
        let active = oasis::lrc::active_line(&self.lyrics.as_ref().unwrap().lines, self.pos_sec);
        // Auto-scroll: baris aktif dijaga di tengah, kecuali user scroll manual baru-baru ini
        // (sederhana: selalu ikut baris aktif saat playing).
        let line_h = 34.0;
        if self.playing && self.lyrics_auto {
            if let Some(a) = active {
                let target = (a as f32 * line_h - (bottom - top) / 2.0 + line_h).max(0.0);
                self.lyrics_scroll += (target - self.lyrics_scroll) * 0.18;
            }
        }
        unsafe {
            self.target.PushAxisAlignedClip(
                &rect(x, top, x + w, bottom),
                windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
        }
        for i in 0..line_count {
            let y = top + i as f32 * line_h - self.lyrics_scroll;
            if y + line_h < top || y > bottom {
                continue;
            }
            let line_text = self.lyrics.as_ref().unwrap().lines[i].text.clone();
            let is_active = active == Some(i);
            // Highlight aktif harus kelihatan: dulu ink(1.0) vs dim(0.95)
            // nyaris sama di screenshot laptop. Sekarang pill latar +
            // teks pasir bold, baris lewat jauh lebih redup.
            if is_active {
                self.rr(
                    rect(x + 8.0, y + 1.0, x + w - 8.0, y + line_h - 1.0),
                    8.0,
                    &self.brush(color(SAND.0, SAND.1, SAND.2, 0.14)),
                );
            }
            let (fmt, brush) = if is_active {
                (
                    self.f16bwrap.clone(),
                    self.brush(color(SAND.0, SAND.1, SAND.2, 1.0)),
                )
            } else if active.map(|a| i < a).unwrap_or(false) {
                (self.f14wrap.clone(), self.dim(0.45))
            } else {
                (self.f14wrap.clone(), self.dim(0.85))
            };
            let text = if line_text.is_empty() { "♪" } else { &line_text };
            self.text(text, &fmt, rect(x + PAD, y, x + w - PAD, y + line_h), &brush);
        }
        unsafe { self.target.PopAxisAlignedClip() };
    }

    fn draw_nowbar(&mut self, w: f32, h: f32) {
        let y = h - NOWBAR_H - 8.0;
        self.rr(rect(8.0, y, w - 8.0, h - 8.0), RADIUS_LG, &self.brush(color(PANEL.0, PANEL.1, PANEL.2, 1.0)));
        unsafe { let _ = self.target.DrawRoundedRectangle(
            &D2D1_ROUNDED_RECT { rect: rect(8.0, y, w - 8.0, h - 8.0), radiusX: RADIUS_LG * self.radius_factor, radiusY: RADIUS_LG * self.radius_factor },
            &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.14)), 1.0, None); }
        let track = self.current_track();
        // Cover + judul kiri.
        let cov = rect(PAD, y + 14.0, PAD + 56.0, y + 70.0);
        self.rr(cov, 8.0, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
        match &self.cover_bmp {
            Some(bmp) => unsafe {
                self.target.DrawBitmap(bmp, Some(&cov), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            },
            None => {
                self.icon("music-notes", (cov.left + cov.right) / 2.0, (cov.top + cov.bottom) / 2.0, 26.0, color(DIM.0, DIM.1, DIM.2, 0.75));
            }
        }
        let (title, artist) = match &track {
            Some(t) => (t.title.clone(), t.artist.clone()),
            None => ("Belum ada lagu".into(), "Pilih dari daftar".into()),
        };
        self.text(&title, &self.f13b.clone(), rect(cov.right + 12.0, y + 16.0, cov.right + 232.0, y + 42.0), &self.ink(1.0));
        self.text(&artist, &self.f12.clone(), rect(cov.right + 12.0, y + 42.0, cov.right + 232.0, y + 68.0), &self.dim(1.0));
        // Kontrol tengah.
        let cx = w / 2.0;
        let cy = y + 32.0;
        let shuffle_c = if self.queue.shuffle { color(TURQ.0, TURQ.1, TURQ.2, 1.0) } else { color(DIM.0, DIM.1, DIM.2, 1.0) };
        self.icon_btn(cx - 112.0, cy, 36.0, "shuffle", 20.0, shuffle_c, Action::Shuffle, "Shuffle");
        self.icon_btn(cx - 60.0, cy, 40.0, "skip-back", 24.0, color(INK.0, INK.1, INK.2, 1.0), Action::Prev, "Sebelumnya");
        // Play/pause lingkaran pasir (aksen play Oasis).
        let play_r = rect(cx - 24.0, cy - 24.0, cx + 24.0, cy + 24.0);
        self.circle(cx, cy, 22.0, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 1.0)));
        if self.hov(play_r) {
            self.circle(cx, cy, 24.0, &self.brush(color(INK.0, INK.1, INK.2, 0.18)));
        }
        self.icon(if self.playing { "pause" } else { "play" }, cx, cy, 24.0, color(BG.0, BG.1, BG.2, 1.0));
        self.hit(play_r, Action::PlayPause, Some(if self.playing { "Pause" } else { "Play" }));
        self.icon_btn(cx + 60.0, cy, 40.0, "skip-forward", 24.0, color(INK.0, INK.1, INK.2, 1.0), Action::Next, "Berikutnya");
        let repeat_c = if self.queue.repeat != Repeat::Off { color(TURQ.0, TURQ.1, TURQ.2, 1.0) } else { color(DIM.0, DIM.1, DIM.2, 1.0) };
        self.icon_btn(cx + 112.0, cy, 36.0, "repeat", 20.0, repeat_c, Action::Repeat, "Repeat");
        if self.queue.repeat == Repeat::One {
            self.circle(cx + 124.0, cy - 12.0, 7.0, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 1.0)));
            self.text("1", &self.f11.clone(), rect(cx + 117.0, cy - 19.0, cx + 131.0, cy - 5.0), &self.ink(1.0));
        }
        // Seek bar.
        let dur = self.duration();
        let seek = rect(cx - 260.0, y + 62.0, cx + 260.0, y + 74.0);
        let ratio = if dur > 0.0 { (self.pos_sec / dur).clamp(0.0, 1.0) as f32 } else { 0.0 };
        self.rr(rect(seek.left, seek.top + 4.0, seek.right, seek.top + 8.0), 2.0, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.20)));
        self.rr(rect(seek.left, seek.top + 4.0, seek.left + (seek.right - seek.left) * ratio, seek.top + 8.0), 2.0, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 1.0)));
        self.circle(seek.left + (seek.right - seek.left) * ratio, seek.top + 6.0, 7.0, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 1.0)));
        self.circle(seek.left + (seek.right - seek.left) * ratio, seek.top + 6.0, 3.5, &self.brush(color(SAND.0, SAND.1, SAND.2, 1.0)));
        self.hit(seek, Action::Seek, None);
        self.text(&oasis::fmt_dur(self.pos_sec), &self.f11.clone(), rect(seek.left - 52.0, seek.top - 4.0, seek.left - 8.0, seek.bottom + 4.0), &self.dim(1.0));
        self.text(&oasis::fmt_dur(dur), &self.f11.clone(), rect(seek.right + 8.0, seek.top - 4.0, seek.right + 52.0, seek.bottom + 4.0), &self.dim(1.0));
        // Kanan: lirik + volume.
        let lyrics_c = if self.lyrics_open { color(TURQ.0, TURQ.1, TURQ.2, 1.0) } else { color(DIM.0, DIM.1, DIM.2, 1.0) };
        self.icon_btn(w - 196.0, cy, 36.0, "quotes", 20.0, lyrics_c, Action::LyricsToggle, "Lirik");
        let vol_icon = if self.volume <= 0.01 { "speaker-slash" } else { "speaker-high" };
        self.icon_btn(w - 152.0, cy, 36.0, vol_icon, 20.0, color(INK.0, INK.1, INK.2, 1.0), Action::Mute, "Volume");
        let vol = rect(w - 128.0, cy - 6.0, w - PAD, cy + 6.0);
        self.rr(rect(vol.left, vol.top + 4.0, vol.right, vol.top + 8.0), 2.0, &self.brush(color(TURQ.0, TURQ.1, TURQ.2, 0.20)));
        self.rr(rect(vol.left, vol.top + 4.0, vol.left + (vol.right - vol.left) * self.volume, vol.top + 8.0), 2.0, &self.ink(0.95));
        self.circle(vol.left + (vol.right - vol.left) * self.volume, vol.top + 6.0, 6.0, &self.ink(1.0));
        self.hit(vol, Action::Volume, None);
        if self.loading {
            self.text("Memuat…", &self.f11.clone(), rect(w - 196.0, y + 52.0, w - PAD, y + 70.0), &self.dim(1.0));
        }
    }

    /// Pembatas panel bisa didrag langsung (Mr Wan 16:52 WIB,
    /// video drag garis antar panel): hover terang, kursor
    /// resize (WM_SETCURSOR), klik dua kali reset. Hit 12px
    /// di celah 8px antar panel, garis + titik grip di tengah.
    fn draw_dividers(&mut self, w: f32, ch: f32, rail_w: f32, right_w: f32) {
        let top = 8.0;
        let bottom = ch - NOWBAR_H - 16.0;
        let mut divs = vec![(12.0 + rail_w, Action::DividerRail,
                             "Geser buat atur lebar rail, klik dua kali reset")];
        if right_w > 0.0 {
            divs.push((w - right_w - 4.0, Action::DividerNow,
                       "Geser buat atur lebar Now Playing, klik dua kali reset"));
        }
        for (cx, action, tip) in divs {
            let r = rect(cx - 6.0, top, cx + 6.0, bottom);
            let hot = self.hov(r) || self.drag == Some(action);
            let (alpha, lw) = if hot { (0.95, 3.0) } else { (0.22, 1.5) };
            let brush = self.brush(color(TURQ.0, TURQ.1, TURQ.2, alpha));
            unsafe {
                let pt = |px: f32, py: f32| windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: px, y: py };
                self.target.DrawLine(pt(cx, top + 14.0), pt(cx, bottom - 14.0), &brush, lw, None);
            }
            let cy = (top + bottom) / 2.0;
            for dy in [-14.0, 0.0, 14.0] {
                self.circle(cx, cy + dy, if hot { 2.6 } else { 2.0 }, &brush);
            }
            self.hit(r, action, Some(tip));
        }
    }

    fn draw_tooltip(&mut self) {
        let Some(hit) = self.hits.iter().rev().find(|h| h.tip.is_some() && self.hov_raw(h.r)) else {
            return;
        };
        let tip = hit.tip.unwrap();
        let tw = self.text_w(tip, &self.f11.clone()) + 16.0;
        let x = (self.mouse.0 - tw / 2.0).clamp(4.0, (self.w - tw - 4.0).max(4.0));
        let y = (hit.r.top - TITLEBAR_H - 32.0).max(4.0);
        let r = rect(x, y, x + tw, y + 24.0);
        self.rr(r, 6.0, &self.brush(color(CARD.0, CARD.1, CARD.2, 0.97)));
        self.text(tip, &self.f12c.clone(), r, &self.ink(1.0));
    }
}

impl App {
    /// Splash ilustrasi oasis (ACC Mr Wan): full-window cover-fit,
    /// decode seukuran tampil (maks 1180x787), bitmap dilepas
    /// sesudah splash lewat/klik (tick + WM_LBUTTONDOWN).
    fn draw_splash(&mut self, w: f32, h: f32) {
        if self.splash_done || std::time::Instant::now() >= self.splash_until {
            return;
        }
        if self.splash_bmp.is_none() {
            if let Some((bw, bh, px)) =
                cover::decode_fit(include_bytes!("../../assets/splash-oasis.jpg"), 1180, 787)
            {
                self.splash_size = (bw, bh);
                self.splash_bmp = self.bitmap_from_pixels(bw, bh, &px);
            }
        }
        let Some(bmp) = self.splash_bmp.clone() else { return };
        let (bw, bh) = (self.splash_size.0 as f32, self.splash_size.1 as f32);
        if bw == 0.0 || bh == 0.0 {
            return;
        }
        // Cover-fit: crop sumber mengikuti aspek window.
        let win_aspect = w / h;
        let img_aspect = bw / bh;
        let src = if img_aspect > win_aspect {
            let sw = bh * win_aspect;
            rect((bw - sw) / 2.0, 0.0, (bw + sw) / 2.0, bh)
        } else {
            let sh = bw / win_aspect;
            rect(0.0, (bh - sh) / 2.0, bw, (bh + sh) / 2.0)
        };
        unsafe {
            self.target.DrawBitmap(
                &bmp,
                Some(&rect(0.0, 0.0, w, h)),
                1.0,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                Some(&src),
            );
        }
    }
}
