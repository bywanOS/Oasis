use super::*;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_GRADIENT_STOP, D2D_POINT_2F};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP,
    D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT,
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
    /// Gradasi DIAGONAL multi-arah asli D2D (Mr Wan 17:59 WIB:
    /// jangan atas-bawah doang). Brush linear dari p0 ke p1
    /// (boleh diagonal), stop warna/alpha bebas, diisi ke
    /// rounded rect. Gagal bikin brush = tidak gambar (jujur,
    /// bukan strip palsu).
    fn grad_diag(&self, r: D2D_RECT_F, rad: f32, p0: (f32, f32), p1: (f32, f32),
                 stops: &[(f32, (f32, f32, f32), f32)]) {
        let stops: Vec<D2D1_GRADIENT_STOP> = stops.iter()
            .map(|&(pos, c, a)| D2D1_GRADIENT_STOP { position: pos, color: color(c.0, c.1, c.2, a) })
            .collect();
        unsafe {
            let Ok(coll) = self.target.CreateGradientStopCollection(
                &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: p0.0, y: p0.1 },
                endPoint: D2D_POINT_2F { x: p1.0, y: p1.1 },
            };
            let Ok(brush) = self.target.CreateLinearGradientBrush(&props, None, &coll) else { return };
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: r, radiusX: rad * self.radius_factor, radiusY: rad * self.radius_factor },
                &brush);
        }
    }
    /// Glow sudut radial: terang di sudut, memudar menyatu.
    fn glow_corner(&self, r: D2D_RECT_F, rad: f32, cx: f32, cy: f32, radius: f32,
                   c: (f32, f32, f32), a: f32) {
        let stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: color(c.0, c.1, c.2, a) },
            D2D1_GRADIENT_STOP { position: 1.0, color: color(c.0, c.1, c.2, 0.0) },
        ];
        unsafe {
            let Ok(coll) = self.target.CreateGradientStopCollection(
                &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: D2D_POINT_2F { x: cx, y: cy },
                gradientOriginOffset: D2D_POINT_2F { x: 0.0, y: 0.0 },
                radiusX: radius,
                radiusY: radius,
            };
            let Ok(brush) = self.target.CreateRadialGradientBrush(&props, None, &coll) else { return };
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: r, radiusX: rad * self.radius_factor, radiusY: rad * self.radius_factor },
                &brush);
        }
    }
    /// Gradasi kartu: diagonal turquoise tipis kanan-atas ->
    /// gelap kiri-bawah + glow sudut kiri-atas. Bukan vertikal.
    fn grad_card(&self, r: D2D_RECT_F, rad: f32, dark: f32) {
        self.grad_diag(r, rad, (r.right, r.top), (r.left, r.bottom),
            &[(0.0, TURQ(), 0.10), (0.45, PANEL(), 0.0), (1.0, BG(), dark)]);
        self.glow_corner(r, rad, r.left, r.top, (r.right - r.left) * 0.55, TURQ(), 0.12);
    }
    /// Gambar cover MENGISI rect tujuan tanpa distorsi rasio
    /// (Mr Wan 19:30 WIB: cover hero gepeng karena bitmap kotak
    /// dipaksa ke rect persegi panjang): sumber di-crop tengah
    /// mengikuti aspek tujuan (aspect-fill), bukan di-stretch.
    fn cover_fill(&self, bmp: &ID2D1Bitmap, dst: D2D_RECT_F, opacity: f32) {
        unsafe {
            let size = bmp.GetSize();
            if size.width <= 0.0 || size.height <= 0.0 {
                return;
            }
            let dst_aspect = (dst.right - dst.left) / (dst.bottom - dst.top).max(1.0);
            let src_aspect = size.width / size.height;
            let src = if src_aspect > dst_aspect {
                let w = size.height * dst_aspect;
                rect((size.width - w) / 2.0, 0.0, (size.width + w) / 2.0, size.height)
            } else {
                let h = size.width / dst_aspect;
                rect(0.0, (size.height - h) / 2.0, size.width, (size.height + h) / 2.0)
            };
            self.target.DrawBitmap(bmp, Some(&dst), opacity,
                                   D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, Some(&src));
        }
    }
    /// Cover di-clip rounded mengikuti radius wadahnya
    /// (Mr Wan 20:19 WIB: cover kotak tajam nempel di kartu
    /// rounded, sudut luar-dalam tidak sama). Radius dalam
    /// satu skala: inner = outer - padding wadah.
    fn cover_rounded(&self, bmp: &ID2D1Bitmap, dst: D2D_RECT_F, opacity: f32, rad: f32) {
        let clipped = self.push_rounded_clip(dst, rad);
        self.cover_fill(bmp, dst, opacity);
        if clipped {
            unsafe { self.target.PopLayer() };
        }
    }
    /// Clip rounded rect (cover full-bleed hero tidak boleh
    /// nongol di sudut panel). Balik true kalau layer kepasang,
    /// wajib PopLayer sesudahnya.
    fn push_rounded_clip(&self, r: D2D_RECT_F, rad: f32) -> bool {
        use windows::Win32::Graphics::Direct2D::{
            D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_LAYER_OPTIONS_NONE, D2D1_LAYER_PARAMETERS,
        };
        unsafe {
            let Ok(geom) = self.factory.CreateRoundedRectangleGeometry(&D2D1_ROUNDED_RECT {
                rect: r,
                radiusX: rad * self.radius_factor,
                radiusY: rad * self.radius_factor,
            }) else { return false };
            let Ok(layer) = self.target.CreateLayer(None) else { return false };
            let params = D2D1_LAYER_PARAMETERS {
                contentBounds: r,
                geometricMask: std::mem::ManuallyDrop::new(Some(
                    windows::core::Interface::cast(&geom).unwrap(),
                )),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                opacity: 1.0,
                opacityBrush: std::mem::ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS_NONE,
            };
            self.target.PushLayer(&params, &layer);
            true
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

    /// Auto-hide panel melayang (Mr Wan 23:03 WIB): backdrop
    /// sewindow di bawah panel, klik luar = aksi nutup; klik
    /// di dalam panel ditelan Noop (baris/tombol panel yang
    /// didaftarkan sesudahnya tetap menang). Esc + klik kanan
    /// luar + kehilangan fokus diurus di mod.rs.
    fn floating(&mut self, w: f32, ch: f32, panel: D2D_RECT_F, close: Action) {
        self.hit(rect(0.0, -TITLEBAR_H, w, ch), close, None);
        self.hit(panel, Action::Noop, None);
        self.floating_rects.push(rect(panel.left, panel.top + TITLEBAR_H,
                                      panel.right, panel.bottom + TITLEBAR_H));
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
        // Ukuran optik seragam (audit ikon Mr Wan 21:07 WIB):
        // glyph Phosphor bbox-nya beda-beda (x 60px, speaker
        // 87px dari mask 96) jadi nominal sama terlihat beda
        // gede. Dimensi bbox terbesar dinormalkan ke 0,84*size
        // dan pusat bbox ditaruh tepat di (cx,cy) semua ikon.
        let (bx, by, bw, bh) = icon_bbox(name);
        let scale = size * 0.84 / bw.max(bh);
        let drawn = 96.0 * scale;
        let dst = rect(cx - (bx + bw / 2.0) * scale, cy - (by + bh / 2.0) * scale,
                       cx - (bx + bw / 2.0) * scale + drawn,
                       cy - (by + bh / 2.0) * scale + drawn);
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
            self.rr(r, 8.0, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14)));
        }
        self.icon(icon, cx, cy, icon_size, c);
        self.hit(r, action, Some(tip));
    }

    /// Tombol ikon konteks player bar: Phosphor semua
    /// (queue=list-bullets, mini=squares-four,
    /// fullscreen=arrow-square-out), bukan glyph garis
    /// manual lagi (audit ikon 21:07 WIB). Box 32 pitch 32.
    fn glyph_btn(&mut self, cx: f32, cy: f32, kind: &str, c: D2D1_COLOR_F,
                 action: Action, tip: &'static str) {
        let icon = match kind {
            "queue" => "list-bullets",
            "mini" => "squares-four",
            _ => "arrow-square-out",
        };
        self.icon_btn(cx, cy, 32.0, icon, 20.0, c, action, tip);
    }

    /// Tombol pill ikon+teks: grup tengah matematis, pad
    /// kiri=kanan, gap ikon-teks 8 satu token (audit Mr Wan
    /// 16:26 WIB, Play/Shuffle contoh wajib bener).
    fn pill_btn(&mut self, r: D2D_RECT_F, icon: Option<&'static str>, label: &str,
                bg: D2D1_COLOR_F, fg: D2D1_COLOR_F, action: Action) {
        self.rr(r, (r.bottom - r.top) / 2.0, &self.brush(bg));
        if self.hov(r) {
            self.rr(r, (r.bottom - r.top) / 2.0, &self.brush(color(INK().0, INK().1, INK().2, 0.12)));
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
        self.floating_rects.clear();
        let (w, h) = if self.mini {
            (self.w.max(320.0), self.h.max(120.0))
        } else {
            (self.w.max(640.0), self.h.max(420.0))
        };
        unsafe {
            self.target.BeginDraw();
            self.target.Clear(Some(&color(BG().0, BG().1, BG().2, 1.0)));
        }
        if self.mini {
            self.draw_mini(w, h);
            // Mini tanpa titlebar: hit digeser balik -40
            // (hit() menambah TITLEBAR_H buat konten normal).
            for hit in &mut self.hits {
                hit.r.top -= TITLEBAR_H;
                hit.r.bottom -= TITLEBAR_H;
            }
            unsafe { let _ = self.target.EndDraw(None, None); }
            return;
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
            self.rr(pr, RADIUS_LG, &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)));
            unsafe { let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: pr, radiusX: RADIUS_LG * self.radius_factor, radiusY: RADIUS_LG * self.radius_factor },
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14)), 1.0, None); }
        }
        if right_w > 0.0 {
            let pr = rect(w - right_w, 8.0, w - 8.0, ch - NOWBAR_H - 16.0);
            self.rr(pr, RADIUS_LG, &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)));
            unsafe { let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: pr, radiusX: RADIUS_LG * self.radius_factor, radiusY: RADIUS_LG * self.radius_factor },
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14)), 1.0, None); }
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
        if self.queue_open {
            self.draw_queue_panel(w, ch);
        }
        if self.sleep_menu {
            self.draw_sleep_menu(w, ch);
        }
        if self.more_menu {
            self.draw_more_menu(w, ch);
        }
        if self.output_menu {
            self.draw_output_menu(w, ch);
        }
        if self.detail_menu {
            self.draw_detail_menu(w, ch);
        }
        if self.fullscreen {
            self.draw_fullscreen(w, ch);
        }
        if self.translate_menu {
            self.draw_translate_menu(w, ch);
        }
        if self.timeline_menu {
            self.draw_timeline_menu(w, ch);
        }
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
        self.fill(rect(0.0, 0.0, w, TITLEBAR_H), &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)));
        if self.logo_bmp.is_none() {
            self.logo_bmp = cover::decode_to(include_bytes!("../../assets/logo-oasis-transparent.png"), 96)
                .and_then(|c| self.bitmap_from_cover(&c));
        }
        self.rr(rect(10.0, 6.0, 38.0, 34.0), RADIUS_SM, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        let logo_r = rect(13.0, 9.0, 35.0, 31.0);
        match &self.logo_bmp {
            Some(bmp) => unsafe {
                self.target.DrawBitmap(bmp, Some(&logo_r), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            },
            None => self.icon("music-notes", 24.0, 20.0, 18.0, color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
        }
        self.text("Oasis", &self.f13b.clone(), rect(44.0, 0.0, 160.0, TITLEBAR_H), &self.ink(0.95));
        // Search pill tengah (Ctrl+K). Di tab Jelajah pill ini
        // disembunyikan: kotak cari di page itu sendiri sudah
        // ada, dua kotak cari dalam satu page = dobel (audit
        // RP-112, Mr Wan 17:05 WIB soal tombol dobel).
        if self.tab != Tab::YouTube {
        // Search bar TENGAH beneran + lebar + kontras
        // (Mr Wan 20:01 WIB).
        let pill_w = search_pill_w(w);
        let pill = rect((w - pill_w) / 2.0, 4.0, (w + pill_w) / 2.0, TITLEBAR_H - 4.0);
        self.rr(pill, 12.0, &self.brush(color(0.055, 0.180, 0.227, 1.0)));
        unsafe {
            let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: pill, radiusX: 12.0, radiusY: 12.0 },
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, if self.hov_raw(pill) { 0.75 } else { 0.38 })),
                1.2, None);
        }
        if self.hov_raw(pill) {
            self.rr(pill, 12.0, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)));
        }
        self.icon("magnifying-glass", pill.left + 20.0, TITLEBAR_H / 2.0, 18.0, color(TURQ().0, TURQ().1, TURQ().2, 1.0));
        self.text("Cari lagu, artis, playlist", &self.f13.clone(), rect(pill.left + 38.0, 0.0, pill.right - 60.0, TITLEBAR_H), &self.ink(0.85));
        self.text("Ctrl K", &self.f11.clone(), rect(pill.right - 54.0, 0.0, pill.right - 14.0, TITLEBAR_H), &self.dim(0.9));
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
                    color(SAND().0, SAND().1, SAND().2, 1.0)
                } else {
                    color(TURQ().0, TURQ().1, TURQ().2, 0.16)
                };
                self.fill(r, &self.brush(bg));
            }
            let fg = if hover && *act == Action::WinClose {
                color(BG().0, BG().1, BG().2, 1.0)
            } else {
                color(INK().0, INK().1, INK().2, 0.9)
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
                            1.5,
                            None,
                        );
                    }
                    Action::WinMax => {
                        if self.maximized {
                            self.target.DrawRectangle(&rect(cx - 3.0, cy - 5.0, cx + 5.0, cy + 3.0), &brush, 1.5, None);
                            self.target.DrawRectangle(&rect(cx - 5.0, cy - 3.0, cx + 3.0, cy + 5.0), &brush, 1.5, None);
                        } else {
                            self.target.DrawRectangle(&rect(cx - 5.0, cy - 5.0, cx + 5.0, cy + 5.0), &brush, 1.5, None);
                        }
                    }
                    _ => {
                        self.target.DrawLine(
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: cx - 5.0, y: cy - 5.0 },
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: cx + 5.0, y: cy + 5.0 },
                            &brush,
                            1.5,
                            None,
                        );
                        self.target.DrawLine(
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: cx + 5.0, y: cy - 5.0 },
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: cx - 5.0, y: cy + 5.0 },
                            &brush,
                            1.5,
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
        self.circle(tcx, tcy, 13.0, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        if self.hov(rect(tcx - 13.0, tcy - 13.0, tcx + 13.0, tcy + 13.0)) {
            self.circle(tcx, tcy, 13.0, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.18)));
        }
        let dir = if collapsed { 1.0 } else { -1.0 };
        let brush = self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0));
        unsafe {
            let pt = |px: f32, py: f32| windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: px, y: py };
            self.target.DrawLine(pt(tcx - 2.0 * dir, tcy - 5.0), pt(tcx + 3.0 * dir, tcy), &brush, 1.5, None);
            self.target.DrawLine(pt(tcx + 3.0 * dir, tcy), pt(tcx - 2.0 * dir, tcy + 5.0), &brush, 1.5, None);
        }
        self.hit(rect(tcx - 14.0, tcy - 14.0, tcx + 14.0, tcy + 14.0),
                 Action::LayoutToggleRail,
                 Some(if collapsed { "Lebarkan rail" } else { "Ciutkan rail" }));
        let nav = [
            (Tab::Home, "home", "Home", Action::TabHome),
            (Tab::YouTube, "compass", "Jelajah", Action::TabYt),
            (Tab::Playlist, "library", "Library", Action::TabPlaylist),
            (Tab::History, "clock-counter-clockwise", "Riwayat", Action::TabHistory),
        ];
        let mut y = 48.0;
        for (tab, icon, label, action) in nav.iter() {
            let r = rect(x + 8.0, y, x + rw - 8.0, y + 44.0);
            let active = self.tab == *tab;
            if active {
                self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.20)));
            } else if self.hov(r) {
                self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)));
            }
            let c = if active { color(TURQ().0, TURQ().1, TURQ().2, 1.0) } else { color(DIM().0, DIM().1, DIM().2, 1.0) };
            if collapsed {
                self.icon(icon, x + rw / 2.0, y + 22.0, 20.0, c);
                self.hit(r, *action, Some(label));
            } else {
                self.icon(icon, r.left + 28.0, y + 22.0, 20.0, c);
                self.text(label, &self.f13b.clone(), rect(r.left + 52.0, y, r.right - 12.0, y + 44.0), &self.brush(c));
                self.hit(r, *action, None);
            }
            y += 50.0;
        }
        let rows: [(&str, &str, Action, (f32, f32, f32)); 3] = [
            ("heart", "Disukai", Action::LikedSongs, TURQ()),
            ("download-simple", "Unduh", Action::Downloads, PALM()),
            ("folder-open", "Lokal", Action::TabLocal, SAND()),
        ];
        for (icon, label, act, tint) in rows {
            let r = rect(x + 8.0, y, x + rw - 8.0, y + 44.0);
            if self.hov(r) {
                self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)));
            }
            if collapsed {
                self.rr(rect(x + rw / 2.0 - 15.0, y + 7.0, x + rw / 2.0 + 15.0, y + 37.0), RADIUS_SM,
                        &self.brush(color(tint.0, tint.1, tint.2, 0.85)));
                self.icon(icon, x + rw / 2.0, y + 22.0, 17.0, on_fill_c(tint, 1.0));
            } else {
                self.rr(rect(r.left + 13.0, y + 7.0, r.left + 43.0, y + 37.0), RADIUS_SM,
                        &self.brush(color(tint.0, tint.1, tint.2, 0.85)));
                self.icon(icon, r.left + 28.0, y + 22.0, 17.0, on_fill_c(tint, 1.0));
                self.text(label, &self.f13b.clone(), rect(r.left + 52.0, y, r.right - 12.0, y + 44.0), &self.dim(1.0));
            }
            self.hit(r, act, Some(label));
            y += 50.0;
        }
        let pr = rect(x + 8.0, y, x + rw - 8.0, y + 44.0);
        if self.hov(pr) {
            self.rr(pr, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)));
        }
        if collapsed {
            self.icon("plus", x + rw / 2.0, y + 22.0, 20.0, color(TURQ().0, TURQ().1, TURQ().2, 1.0));
        } else {
            self.icon("plus", pr.left + 28.0, y + 22.0, 20.0, color(TURQ().0, TURQ().1, TURQ().2, 1.0));
            self.text("Playlist", &self.f13b.clone(), rect(pr.left + 52.0, y, pr.right - 12.0, y + 44.0), &self.dim(1.0));
        }
        self.hit(pr, Action::TabPlaylistCreate, Some("Buat playlist"));
        // Grup bawah rail (Mr Wan 19:25 WIB: gear jangan
        // melayang sendirian di atas Login): Pengaturan jadi
        // baris nav penuh ikon+label pola sama persis nav atas
        // (tinggi 44, pad sisi 8, ikon di +28, label +46, pitch
        // 50 = gap 6), langsung di atas Login, satu grup
        // menempel bawah panel pad 8. Ciut: ikon saja tanpa
        // label, geometri baris sama, grup tetap di bawah.
        let panel_bottom = h - NOWBAR_H - 16.0;
        // Wide + status antrean di bawah Login kalau muat
        // tanpa nabrak baris Playlist; window pendek: status
        // teks dilepas, grup tetap utuh di bawah.
        let show_status = !collapsed && panel_bottom - 182.0 >= y + 8.0;
        let group_top = if show_status {
            panel_bottom - 182.0
        } else {
            panel_bottom - 8.0 - 44.0 - 6.0 - 44.0
        };
        let set_r = rect(x + 8.0, group_top, x + rw - 8.0, group_top + 44.0);
        let set_active = self.tab == Tab::Settings;
        if set_active {
            self.rr(set_r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.20)));
        } else if self.hov(set_r) {
            self.rr(set_r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)));
        }
        let set_c = if set_active { color(TURQ().0, TURQ().1, TURQ().2, 1.0) } else { color(DIM().0, DIM().1, DIM().2, 1.0) };
        if collapsed {
            self.icon("gear", x + rw / 2.0, group_top + 22.0, 20.0, set_c);
            self.hit(set_r, Action::TabSettings, Some("Pengaturan"));
        } else {
            self.icon("gear", set_r.left + 28.0, group_top + 22.0, 20.0, set_c);
            self.text("Pengaturan", &self.f13b.clone(),
                      rect(set_r.left + 52.0, group_top, set_r.right - 4.0, group_top + 44.0),
                      &self.brush(set_c));
            self.hit(set_r, Action::TabSettings, None);
        }
        let ay = group_top + 50.0;
        let (btn, act, tip) = if self.auth.is_some() {
            ("Logout", Action::AuthLogout, "Logout")
        } else {
            ("Login", Action::AuthOpen, "Login YouTube")
        };
        let btn_r = rect(x + 8.0, ay, x + rw - 8.0, ay + 44.0);
        if collapsed {
            self.rr(btn_r, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
            if self.hov(btn_r) {
                self.rr(btn_r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14)));
            }
            match &self.account_bmp {
                Some(bmp) if self.auth.is_some() => {
                    let pr2 = rect(x + rw/2.0 - 15.0, ay + 7.0, x + rw/2.0 + 15.0, ay + 37.0);
                    self.cover_rounded(bmp, pr2, 1.0, 15.0);
                }
                _ => self.icon("headphones", x + rw / 2.0, ay + 22.0, 20.0, color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
            }
            self.hit(btn_r, act, Some(tip));
            // Mode ciut: TIDAK ada teks label sama sekali
            // (Mr Wan 16:30 WIB), tooltip saja.
        } else {
            self.pill_btn(btn_r, Some("headphones"), btn,
                          color(CARD().0, CARD().1, CARD().2, 1.0),
                          color(TURQ().0, TURQ().1, TURQ().2, 1.0), act);
            if show_status {
                self.text(&format!("Antrean {}", self.queue.len()), &self.f12.clone(),
                          rect(x + 16.0, ay + 52.0, x + rw - 16.0, ay + 72.0), &self.dim(1.0));
                self.text(&self.status.clone(), &self.f11wrap.clone(),
                          rect(x + 16.0, ay + 74.0, x + rw - 16.0, ay + 124.0), &self.dim(0.9));
            }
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
        self.rr(r, RADIUS, &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)));
        self.grad_card(rect(r.left + 2.0, r.top + 2.0, r.right - 2.0, r.bottom - 2.0), RADIUS, 0.34);
        if is_cur {
            self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14)));
        } else if self.hov(r) {
            self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)));
        }
        let th = rect(r.left + 8.0, r.top + 6.0, r.left + 48.0, r.bottom - 6.0);
        self.rr(th, 6.0, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        let bmp = self.thumbs.get(&t.key()).flatten();
        match bmp {
            Some(bmp) => self.cover_rounded(&bmp, th, 1.0, 6.0),
            None => {
                self.icon("music-notes", (th.left + th.right) / 2.0, (th.top + th.bottom) / 2.0, 20.0, color(DIM().0, DIM().1, DIM().2, 0.75));
            }
        }
        let mut right = r.right - 64.0;
        if remove.is_some() {
            right -= 40.0;
        }
        if add.is_some() {
            right -= 40.0;
        }
        let title_brush = if is_cur { self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)) } else { self.ink(1.0) };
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
            self.icon("pause", r.right - 76.0, (r.top + r.bottom) / 2.0, 16.0, color(SAND().0, SAND().1, SAND().2, 1.0));
        }
        self.hit(r, action, None);
        // Tombol sesudah hit baris supaya menang di hit-test terbalik.
        let cy = (r.top + r.bottom) / 2.0;
        let mut bx = r.right - 92.0;
        if let Some(act) = add {
            self.icon_btn(bx, cy, 36.0, "plus", 18.0, color(INK().0, INK().1, INK().2, 0.85), act, "Tambah ke playlist");
            bx -= 40.0;
        }
        if let Some(act) = remove {
            self.icon_btn(bx, cy, 36.0, "x", 18.0, color(INK().0, INK().1, INK().2, 0.85), act, "Keluarkan dari playlist");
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
            self.rr(btn, RADIUS, &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
            if self.hov(btn) {
                self.rr(btn, 20.0, &self.brush(color(INK().0, INK().1, INK().2, 0.14)));
            }
            self.text(label, &self.f13c.clone(), btn, &self.brush(on_fill_c(SAND(), 1.0)));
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
            self.rr(rect(x + w - 2.0 - tw, thumb_y, x + w - 2.0, thumb_y + thumb_h), tw / 2.0, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, alpha)));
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
            color(TURQ().0, TURQ().1, TURQ().2, 0.85)
        } else {
            color(CARD().0, CARD().1, CARD().2, 1.0)
        }));
        let cx = if on { tr.right - 14.0 } else { tr.left + 14.0 };
        self.circle(cx, y + 30.0, 10.0, &self.brush(color(INK().0, INK().1, INK().2, 1.0)));
        self.hit(tr, act, None);
    }

    fn set_section(&mut self, x: f32, w: f32, y: f32, title: &str, rows: f32) -> f32 {
        let r = rect(x + PAD, y, x + w - PAD, y + 44.0 + rows * 60.0 + 12.0);
        self.rr(r, RADIUS_LG, &self.brush(color(CARD().0, CARD().1, CARD().2, 0.55)));
        self.grad_card(rect(r.left + 2.0, r.top + 2.0, r.right - 2.0, r.bottom - 2.0), RADIUS_LG, 0.36);
        self.text(title, &self.f15b.clone(), rect(r.left + 20.0, r.top + 12.0, r.right - 20.0, r.top + 40.0),
                  &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
        r.top + 44.0
    }

    /// Timeline seek 4 gaya APK v15-16. Waveform dari peaks
    /// NYATA file lokal; streaming belum ada peaks = datar
    /// redup, pola tidak dikarang.
    fn draw_seek(&mut self, seek: D2D_RECT_F, ratio: f32) {
        self.draw_seek_style(seek, ratio, self.timeline_style, None);
    }
    fn draw_seek_style(&mut self, seek: D2D_RECT_F, ratio: f32, style: u8, preview: Option<&[f32]>) {
        let cy = (seek.top + seek.bottom) / 2.0;
        let wdt = seek.right - seek.left;
        match style {
            1 | 2 => {
                let n = 72usize;
                let bw = wdt / n as f32;
                for i in 0..n {
                    let peak = preview.map(|p| p[i * p.len() / n])
                        .or_else(|| self.peaks.get(i * self.peaks.len().max(1) / n).copied())
                        .unwrap_or(0.0);
                    let hgt = if peak <= 0.0 { 2.0 } else { 3.0 + peak * (seek.bottom - seek.top - 4.0) };
                    let x = seek.left + i as f32 * bw;
                    let done = (i as f32 + 0.5) / n as f32 <= ratio;
                    let (top, bot) = if style == 1 { (cy - hgt / 2.0, cy + hgt / 2.0) }
                        else { (seek.bottom - 2.0 - hgt, seek.bottom - 2.0) };
                    self.rr(rect(x + 0.5, top, x + bw - 0.5, bot), 1.5,
                        &self.brush(color(TURQ().0, TURQ().1, TURQ().2, if done { 1.0 } else { 0.28 })));
                }
            }
            3 => {
                // Gelombang mengalir: 4 pita, amplitudo envelope
                // peaks nyata (datar kalau belum ada), fase dari
                // posisi lagu.
                let layers = [(0.30f32,0.45f32,0.95f32,0.35f32),(0.55,0.35,0.85,0.45),
                              (0.10,0.75,0.70,0.60),(0.24,0.90,0.84,0.85)];
                let phase = if preview.is_some() { 1.2 } else { self.pos_sec as f32 * 1.6 };
                for (li,(r,g,b,a)) in layers.iter().enumerate() {
                    let steps = 90usize;
                    for i in 0..steps {
                        let t = i as f32 / steps as f32;
                        let peak = preview.map(|p| p[(t * p.len() as f32) as usize % p.len()])
                            .or_else(|| if self.peaks.is_empty() { None } else {
                                Some(self.peaks[(t * self.peaks.len() as f32) as usize % self.peaks.len()]) })
                            .unwrap_or(0.04);
                        let amp = peak * (seek.bottom - seek.top) * 0.42;
                        let y = cy + (t * 22.0 + phase + li as f32 * 1.7).sin() * amp;
                        let x = seek.left + t * wdt;
                        let done = t <= ratio;
                        self.circle(x, y, 1.7, &self.brush(color(*r, *g, *b, if done { *a } else { a * 0.30 })));
                    }
                }
            }
            _ => {
                self.rr(rect(seek.left, cy - 2.0, seek.right, cy + 2.0), 2.0,
                        &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.20)));
                self.rr(rect(seek.left, cy - 2.0, seek.left + wdt * ratio, cy + 2.0), 2.0,
                        &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
            }
        }
        self.circle(seek.left + wdt * ratio, cy, 7.0, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
        self.circle(seek.left + wdt * ratio, cy, 3.5, &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
    }

    /// Picker Timeline seek APK: preview mini tiap gaya +
    /// tanda aktif, floating auto-hide klik luar/Esc.
    fn draw_timeline_menu(&mut self, w: f32, ch: f32) {
        let opts = ["Garis", "Gelombang", "Garis-garis", "Gelombang mengalir"];
        let descs = ["Garis lurus + titik pasir", "Waveform simetris dari audio lagu",
                     "Bar waveform naik dari bawah", "Pita berlapis mengalir ikut irama lagu"];
        let panel_w = 380.0;
        let panel_h = 40.0 + 4.0 * 84.0 + 8.0;
        let (ax, ay) = self.timeline_menu_xy;
        let px = ax.clamp(8.0, (w - panel_w - 8.0).max(8.0));
        let py = (ay + 6.0).clamp(8.0, (ch - panel_h - 8.0).max(8.0));
        let panel = rect(px, py, px + panel_w, py + panel_h);
        self.floating(w, ch, panel, Action::TimelineMenu);
        self.rr(panel, RADIUS_LG, &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)));
        unsafe { let _ = self.target.DrawRoundedRectangle(
            &D2D1_ROUNDED_RECT { rect: panel, radiusX: RADIUS_LG * self.radius_factor, radiusY: RADIUS_LG * self.radius_factor },
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.25)), 1.0, None); }
        self.text("Timeline seek", &self.f13b.clone(),
                  rect(panel.left + 16.0, panel.top + 6.0, panel.right - 16.0, panel.top + 38.0),
                  &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
        // Preview peaks pola contoh (label preview, sama APK).
        let preview: Vec<f32> = (0..160).map(|i| {
            let x = i as f32 / 160.0;
            (0.45 + 0.38 * (x * 19.0).sin() + 0.28 * (x * 47.0 + 1.3).sin()
                + 0.18 * (x * 91.0).sin()).clamp(0.12, 1.0)
        }).collect();
        for i in 0..4u8 {
            let r = rect(panel.left + 6.0, panel.top + 40.0 + i as f32 * 84.0,
                         panel.right - 6.0, panel.top + 40.0 + (i as f32 + 1.0) * 84.0);
            let active = self.timeline_style == i;
            if active {
                self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.16)));
                self.icon("check", r.right - 20.0, r.top + 20.0, 16.0,
                          color(SAND().0, SAND().1, SAND().2, 1.0));
            } else if self.hov(r) {
                self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.08)));
            }
            self.text(opts[i as usize], &self.f13b.clone(),
                      rect(r.left + 14.0, r.top + 4.0, r.right - 36.0, r.top + 28.0),
                      &self.brush(color(if active { TURQ() } else { INK() }.0,
                                        if active { TURQ() } else { INK() }.1,
                                        if active { TURQ() } else { INK() }.2, 1.0)));
            self.text(descs[i as usize], &self.f12.clone(),
                      rect(r.left + 14.0, r.top + 26.0, r.right - 36.0, r.top + 46.0), &self.dim(1.0));
            let pv = rect(r.left + 14.0, r.top + 48.0, r.right - 14.0, r.bottom - 6.0);
            self.draw_seek_style(pv, 0.42, i, Some(&preview));
            self.hit(r, Action::TimelinePick(i), None);
        }
    }

    /// Settings (Mr Wan 17:55 WIB): tampilan/rounded, layout,
    /// audio, lirik, akun, tray, About. Semua kontrol beneran
    /// jalan + kesimpan settings.json, bukan pajangan.
    fn draw_settings(&mut self, x: f32, w: f32, h: f32) {
        self.text("Pengaturan", &self.f20b.clone(), rect(x + PAD, 16.0, x + w - PAD, 46.0), &self.ink(1.0));
        let top = 58.0;
        let bottom = h - NOWBAR_H - 16.0;
        let total_h = 3300.0;
        self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
            // Umum (APK): Library tabs + notifikasi jujur.
            let mut ry = app.set_section(x, w, y, "Umum", 2.0);
            app.text("Library tabs", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0), &app.ink(1.0));
            app.text("Filter Library: Semua/Playlist/Album/Artis.", &app.f12.clone(),
                     rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0), &app.dim(1.0));
            let bw = app.pill_w(false, "Buka Library");
            let br = rect(x + w - PAD - 20.0 - bw, ry + 10.0, x + w - PAD - 20.0, ry + 50.0);
            app.pill_btn(br, None, "Buka Library", color(CARD().0, CARD().1, CARD().2, 1.0),
                         color(INK().0, INK().1, INK().2, 1.0), Action::LibTabs);
            ry += 60.0;
            app.text("Notifications", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0), &app.ink(1.0));
            app.text("Desktop pakai overlay media Windows (SMTC), bukan notifikasi Android.", &app.f12.clone(),
                     rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 20.0, ry + 50.0), &app.dim(1.0));
            y += 44.0 + 2.0 * 60.0 + 24.0;
            // Tampilan / rounded + Theme APK + keep screen + timeline
            let mut ry = app.set_section(x, w, y, "Tampilan", 6.0);
            app.text("Theme", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0), &app.ink(1.0));
            {
                let labels = ["Biru teal Oasis", "Gelap netral", "Pasir terang"];
                let swatches = [[(0.004,0.035,0.047),(0.035,0.133,0.173),(0.243,0.839,0.773),(0.949,0.753,0.471)],
                                [(0.039,0.039,0.047),(0.118,0.118,0.141),(0.243,0.839,0.773),(0.949,0.753,0.471)],
                                [(0.957,0.929,0.878),(1.0,1.0,1.0),(0.055,0.486,0.435),(0.725,0.478,0.118)]];
                let seg_w = (w - PAD * 2.0 - 40.0 - 16.0) / 3.0;
                for i in 0..3 {
                    let r = rect(x + PAD + 20.0 + i as f32 * (seg_w + 8.0), ry + 34.0,
                                 x + PAD + 20.0 + i as f32 * (seg_w + 8.0) + seg_w, ry + 56.0);
                    let active = app.theme == i as u8;
                    app.rr(r, RADIUS, &app.brush(if active { color(SAND().0, SAND().1, SAND().2, 1.0) }
                        else { color(CARD().0, CARD().1, CARD().2, 1.0) }));
                    for (j, c) in swatches[i].iter().enumerate() {
                        app.circle(r.left + 16.0 + j as f32 * 16.0, (r.top + r.bottom) / 2.0, 6.0,
                                   &app.brush(color(c.0, c.1, c.2, 1.0)));
                    }
                    app.text(labels[i], &app.f12.clone(), rect(r.left + 76.0, r.top, r.right - 6.0, r.bottom),
                             &app.brush(if active { on_fill_c(SAND(), 1.0) }
                                        else { color(INK().0, INK().1, INK().2, 0.9) }));
                    app.hit(r, Action::SetTheme(i as u8), None);
                }
            }
            ry += 60.0;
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
                    color(SAND().0, SAND().1, SAND().2, 1.0)
                } else {
                    color(CARD().0, CARD().1, CARD().2, 1.0)
                }));
                app.text(labels[i], &app.f12c.clone(), r, &app.brush(if active {
                    on_fill_c(SAND(), 1.0)
                } else {
                    color(INK().0, INK().1, INK().2, 0.9)
                }));
                app.hit(r, Action::SetRadius(i as u8), None);
            }
            ry += 60.0;
            app.set_toggle(x + PAD, w - PAD * 2.0, ry, "Carousel hero otomatis",
                           "Cover hero bergeser sendiri tiap 5 detik.", app.hero_auto, Action::SetToggle(1));
            ry += 60.0;
            app.set_toggle(x + PAD, w - PAD * 2.0, ry, "Keep screen on",
                           "Layar tetap nyala selama Oasis kebuka.", app.keep_screen, Action::SetToggle(5));
            ry += 60.0;
            app.text("Timeline seek", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 260.0, ry + 30.0), &app.ink(1.0));
            app.text("Gaya seek player bar + fullscreen, ada preview.", &app.f12.clone(),
                     rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 260.0, ry + 50.0), &app.dim(1.0));
            {
                let cur = ["Garis", "Gelombang", "Garis-garis", "Gelombang mengalir"][app.timeline_style as usize];
                let br = rect(x + w - PAD - 240.0, ry + 10.0, x + w - PAD - 20.0, ry + 50.0);
                app.rr(br, RADIUS, &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
                if app.hov(br) { app.rr(br, RADIUS, &app.brush(color(INK().0, INK().1, INK().2, 0.12))); }
                app.text(cur, &app.f12.clone(), rect(br.left + 16.0, br.top, br.right - 28.0, br.bottom),
                         &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
                app.text("\u{25be}", &app.f13bc.clone(), rect(br.right - 28.0, br.top, br.right - 6.0, br.bottom),
                         &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
                app.hit(br, Action::TimelineMenu, Some("Pilih gaya timeline seek"));
            }
            y += 44.0 + 6.0 * 60.0 + 24.0;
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
            app.pill_btn(br, None, "Reset layout", color(CARD().0, CARD().1, CARD().2, 1.0),
                         color(INK().0, INK().1, INK().2, 1.0), Action::LayoutReset);
            y += 44.0 + 2.0 * 60.0 + 24.0;
            // Audio
            let mut ry = app.set_section(x, w, y, "Audio", 4.0);
            // Output suara (Mr Wan 2026-12-11: speaker/TWS/
            // headset): nama pilihan sekarang + tombol buka
            // picker device nyata. Pilihan hilang dari daftar
            // ditampilkan apa adanya, bukan pura-pura default.
            app.text("Output suara", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 300.0, ry + 30.0), &app.ink(1.0));
            let out_name = match &app.audio_output {
                None => "Default sistem".to_string(),
                Some(id) => app.output_devices.iter().find(|d| &d.id == id)
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| "Perangkat pilihan (tidak terhubung)".into()),
            };
            app.text(&out_name, &app.f12.clone(), rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 300.0, ry + 50.0), &app.dim(1.0));
            let br = rect(x + w - PAD - 280.0, ry + 10.0, x + w - PAD - 20.0, ry + 50.0);
            app.rr(br, RADIUS, &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
            if app.hov(br) {
                app.rr(br, RADIUS, &app.brush(color(INK().0, INK().1, INK().2, 0.12)));
            }
            app.icon("speaker-high", br.left + 24.0, (br.top + br.bottom) / 2.0, 18.0,
                     color(TURQ().0, TURQ().1, TURQ().2, 1.0));
            app.text(&out_name, &app.f12.clone(),
                     rect(br.left + 44.0, br.top, br.right - 12.0, br.bottom), &app.ink(0.95));
            app.hit(br, Action::OutputMenu, Some("Pilih output suara"));
            ry += 60.0;
            app.text("Volume", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0), &app.ink(1.0));
            let vol = rect(x + PAD + 20.0, ry + 36.0, x + w - PAD - 80.0, ry + 48.0);
            app.rr(vol, 6.0, &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
            app.rr(rect(vol.left, vol.top, vol.left + (vol.right - vol.left) * app.volume, vol.bottom), 6.0,
                   &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
            app.circle(vol.left + (vol.right - vol.left) * app.volume, (vol.top + vol.bottom) / 2.0, 9.0,
                       &app.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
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
            app.pill_btn(br, None, "Ganti", color(CARD().0, CARD().1, CARD().2, 1.0),
                         color(INK().0, INK().1, INK().2, 1.0), Action::Repeat);
            y += 44.0 + 4.0 * 60.0 + 24.0;
            // Lirik
            let mut ry = app.set_section(x, w, y, "Lirik", 8.0);
            app.set_toggle(x + PAD, w - PAD * 2.0, ry, "Lirik ikut lagu (auto-scroll)",
                           "Baris aktif dijaga di tengah panel lirik.", app.lyrics_auto, Action::SetToggle(2));
            ry += 60.0;
            app.text("Highlight baris aktif", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0), &app.ink(1.0));
            let hl_labels = ["Stabilo", "Huruf kontras", "Mati"];
            let mut hx = x + PAD + 20.0;
            for (i, label) in hl_labels.iter().enumerate() {
                let bw = app.text_w(label, &app.f12.clone()) + 32.0;
                let r = rect(hx, ry + 32.0, hx + bw, ry + 56.0);
                let active = app.lyrics_highlight == i as u8;
                app.rr(r, 12.0, &app.brush(if active {
                    color(SAND().0, SAND().1, SAND().2, 1.0)
                } else {
                    color(CARD().0, CARD().1, CARD().2, 1.0)
                }));
                app.text(label, &app.f12c.clone(), r, &app.brush(if active {
                    on_fill_c(TURQ(), 1.0)
                } else {
                    color(INK().0, INK().1, INK().2, 0.9)
                }));
                app.hit(r, Action::SetLyricsHighlight(i as u8), None);
                hx += bw + 8.0;
            }
            ry += 60.0;
            app.text("Panel lirik", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0), &app.ink(1.0));
            app.text("Lirik sinkron dari LRCLIB, kosong kalau tidak ketemu.", &app.f12.clone(),
                     rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0), &app.dim(1.0));
            let bw = app.pill_w(false, if app.lyrics_open { "Tutup lirik" } else { "Buka lirik" });
            let br = rect(x + w - PAD - 20.0 - bw, ry + 10.0, x + w - PAD - 20.0, ry + 50.0);
            app.pill_btn(br, None, if app.lyrics_open { "Tutup lirik" } else { "Buka lirik" },
                         color(CARD().0, CARD().1, CARD().2, 1.0), color(INK().0, INK().1, INK().2, 1.0),
                         Action::LyricsToggle);
            ry += 60.0;
            // Terjemahan lirik APK v28: toggle + bahasa
            // segmented inline (Settings tanpa dropdown) +
            // hapus cache. Mati default.
            app.set_toggle(x + PAD, w - PAD * 2.0, ry, "Romanization",
                           "Aksara Latin/Kiril/Yunani/Kana/Hangul jadi Latin; Hanzi tetap.",
                           app.romanization, Action::SetToggle(6));
            ry += 60.0;
            app.set_toggle(x + PAD, w - PAD * 2.0, ry, "Terjemahan lirik",
                           "Baris terjemahan di bawah lirik asli, gratis tanpa key.",
                           app.lyric_translate, Action::SetToggle(4));
            ry += 60.0;
            app.text("Bahasa terjemahan", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0), &app.ink(1.0));
            let mut hx = x + PAD + 20.0;
            let mut hy = ry + 32.0;
            for (i, (label, _)) in oasis::translate::LANGS.iter().enumerate() {
                let bw = app.text_w(label, &app.f12.clone()) + 32.0;
                if hx + bw > x + w - PAD - 20.0 {
                    hx = x + PAD + 20.0;
                    hy += 32.0;
                }
                let r = rect(hx, hy, hx + bw, hy + 24.0);
                let active = app.lyric_translate && app.lyric_translate_lang == *label;
                app.rr(r, 12.0, &app.brush(if active {
                    color(SAND().0, SAND().1, SAND().2, 1.0)
                } else {
                    color(CARD().0, CARD().1, CARD().2, 1.0)
                }));
                app.text(label, &app.f12c.clone(), r, &app.brush(if active {
                    on_fill_c(SAND(), 1.0)
                } else {
                    color(INK().0, INK().1, INK().2, 0.9)
                }));
                app.hit(r, Action::TranslatePick(i as u8 + 1), None);
                hx += bw + 8.0;
            }
            ry += 120.0;
            app.text("Cache terjemahan", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0), &app.ink(1.0));
            app.text("Terjemahan tersimpan per lagu, maks 24.", &app.f12.clone(),
                     rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0), &app.dim(1.0));
            let bw = app.pill_w(false, "Hapus cache");
            let br = rect(x + w - PAD - 20.0 - bw, ry + 10.0, x + w - PAD - 20.0, ry + 50.0);
            app.pill_btn(br, None, "Hapus cache", color(CARD().0, CARD().1, CARD().2, 1.0),
                         color(INK().0, INK().1, INK().2, 1.0), Action::TranslateClearCache);
            y += 44.0 + 8.0 * 60.0 + 24.0;
            // Playback (APK)
            let mut ry = app.set_section(x, w, y, "Playback", 7.0);
            app.set_toggle(x + PAD, w - PAD * 2.0, ry, "Crossfade",
                           "Lagu baru fade-in halus (belum overlap dua lagu).", app.crossfade, Action::SetToggle(7));
            ry += 60.0;
            app.set_toggle(x + PAD, w - PAD * 2.0, ry, "Hide explicit",
                           "Lagu bertanda explicit dilewati di antrean.", app.hide_explicit, Action::SetToggle(8));
            ry += 60.0;
            app.set_toggle(x + PAD, w - PAD * 2.0, ry, "Hide video songs",
                           "Lagu video dilewati di antrean.", app.hide_video, Action::SetToggle(9));
            ry += 60.0;
            for (label, desc) in [
                ("Normalize volume", "Belum bisa di desktop: belum ada loudness per lagu."),
                ("Mono audio", "Belum bisa di desktop: downmix mono belum ada."),
                ("Autoplay", "Belum bisa di desktop: radio antrean habis belum ada."),
                ("Equalizer", "Belum bisa di desktop: efek equalizer Android tidak ada di Windows."),
            ] {
                app.text(label, &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0), &app.dim(1.0));
                app.text(desc, &app.f12.clone(), rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 20.0, ry + 50.0), &app.dim(0.8));
                ry += 60.0;
            }
            y += 44.0 + 7.0 * 60.0 + 24.0;
            // Kualitas audio (APK)
            let mut ry = app.set_section(x, w, y, "Kualitas audio", 3.0);
            app.text("Streaming", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0), &app.ink(1.0));
            {
                let labels = ["Hemat", "Standar", "Tinggi"];
                let seg_w = (w - PAD * 2.0 - 40.0 - 16.0) / 3.0;
                for i in 0..3 {
                    let r = rect(x + PAD + 20.0 + i as f32 * (seg_w + 8.0), ry + 34.0,
                                 x + PAD + 20.0 + i as f32 * (seg_w + 8.0) + seg_w, ry + 56.0);
                    let active = app.quality_stream == i as u8;
                    app.rr(r, RADIUS, &app.brush(if active { color(SAND().0, SAND().1, SAND().2, 1.0) }
                        else { color(CARD().0, CARD().1, CARD().2, 1.0) }));
                    app.text(labels[i], &app.f12c.clone(), r,
                             &app.brush(if active { on_fill_c(SAND(), 1.0) }
                                        else { color(INK().0, INK().1, INK().2, 0.9) }));
                    app.hit(r, Action::SetQuality(i as u8), None);
                }
            }
            ry += 60.0;
            app.text("Download", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0), &app.dim(1.0));
            app.text("Download offline belum ada di desktop, jadi belum ada pilihan kualitasnya.", &app.f12.clone(),
                     rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 20.0, ry + 50.0), &app.dim(0.8));
            ry += 60.0;
            app.text("Kualitas video MV", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0), &app.ink(1.0));
            {
                let labels = ["480p", "720p"];
                let seg_w = (w - PAD * 2.0 - 40.0 - 8.0) / 2.0;
                for i in 0..2 {
                    let r = rect(x + PAD + 20.0 + i as f32 * (seg_w + 8.0), ry + 34.0,
                                 x + PAD + 20.0 + i as f32 * (seg_w + 8.0) + seg_w, ry + 56.0);
                    let active = app.video_quality == i as u8;
                    app.rr(r, RADIUS, &app.brush(if active { color(SAND().0, SAND().1, SAND().2, 1.0) }
                        else { color(CARD().0, CARD().1, CARD().2, 1.0) }));
                    app.text(labels[i], &app.f12c.clone(), r,
                             &app.brush(if active { on_fill_c(SAND(), 1.0) }
                                        else { color(INK().0, INK().1, INK().2, 0.9) }));
                    app.hit(r, Action::SetVideoQuality(i as u8), None);
                }
            }
            y += 44.0 + 3.0 * 60.0 + 24.0;
            // Storage (APK)
            let mut ry = app.set_section(x, w, y, "Storage", 2.0);
            app.text("Clear cache", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0), &app.ink(1.0));
            app.text(if app.cache_status.is_empty() { "Cache cover + warna di memori." } else { &app.cache_status },
                     &app.f12.clone(), rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0), &app.dim(1.0));
            let bw = app.pill_w(false, "Bersihkan");
            let br = rect(x + w - PAD - 20.0 - bw, ry + 10.0, x + w - PAD - 20.0, ry + 50.0);
            app.pill_btn(br, None, "Bersihkan", color(CARD().0, CARD().1, CARD().2, 1.0),
                         color(INK().0, INK().1, INK().2, 1.0), Action::ClearCache);
            ry += 60.0;
            app.text("Remove all downloads", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0), &app.dim(1.0));
            app.text("Unduhan offline 0 lagu · download offline belum ada di desktop.", &app.f12.clone(),
                     rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 20.0, ry + 50.0), &app.dim(0.8));
            y += 44.0 + 2.0 * 60.0 + 24.0;
            // Akun + tray
            let mut ry = app.set_section(x, w, y, "Akun & update", 3.0);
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
            app.pill_btn(br, None, acc_btn, color(SAND().0, SAND().1, SAND().2, 1.0),
                         on_fill_c(SAND(), 1.0), acc_act);
            ry += 60.0;
            app.set_toggle(x + PAD, w - PAD * 2.0, ry, "Tutup masuk tray",
                           "Musik tetap jalan, klik ikon tray buat buka lagi.", app.close_to_tray, Action::SetToggle(0));
            ry += 60.0;
            app.text("Check for updates", &app.f13b.clone(), rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0), &app.dim(1.0));
            app.text("Updater desktop belum ada; in-app update baru di APK.", &app.f12.clone(),
                     rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 20.0, ry + 50.0), &app.dim(0.8));
            y += 44.0 + 3.0 * 60.0 + 24.0;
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
                     &app.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
            app.text(&format!("Versi {} · YouTube Music + file lokal · Windows", env!("CARGO_PKG_VERSION")),
                     &app.f12.clone(), rect(x + PAD + 20.0, ry + 92.0, x + w - PAD - 20.0, ry + 114.0), &app.dim(1.0));
            app.text("About & licenses: ikon Phosphor (MIT) · lirik LRCLIB · terjemahan Google Translate/MyMemory · YouTube Music lewat innertube (tidak resmi, bisa berubah). Oasis tidak berafiliasi dengan YouTube/Google.",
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
        // Sapaan "Mata air lagumu hari ini" DIHAPUS total
        // (Mr Wan 21:45 WIB), layout naik: hero langsung di
        // bawah sapaan jam, tidak ada baris kosong bekasnya.
        self.text(&format!("{greet}{name}"), &self.f20b.clone(), rect(x + PAD, 16.0, x + w - PAD, 46.0), &self.ink(1.0));
        if self.home_sections.is_empty() {
            if self.loading {
                self.empty_msg(x, w, 54.0, h - NOWBAR_H - 16.0, "Sebentar ya", "Lagi ngambil rekomendasi buat kamu…", None);
            } else {
                self.empty_msg(x, w, 54.0, h - NOWBAR_H - 16.0, "Mata airnya lagi kering", "Rekomendasi belum kebuka. Cek koneksi, lalu coba lagi.", Some(("Coba lagi", Action::TabHome)));
            }
            return;
        }
        let sections = self.home_sections.clone();
        let top = 54.0;
        let bottom = h - NOWBAR_H - 16.0;
        // Tinggi: chips 44 + grid 4 baris*64 + featured 196 +
        // quick picks + seksi playlist kartu.
        // Seksi pertama YANG ADA LAGUNYA buat hero/grid/quick:
        // Home personal seksi pertamanya kadang playlist saja,
        // hero hilang kalau maksa sections[0].
        let first_idx = sections.iter().position(|s| !s.songs.is_empty()).unwrap_or(0);
        let first = &sections[first_idx];
        let grid_n = first.songs.len().min(8);
        let grid_rows = (grid_n + 1) / 2;
        let quick_n = first.songs.len().saturating_sub(8).min(10);
        let mut total_h = 44.0 + grid_rows as f32 * 64.0 + 16.0 + 212.0 + 16.0 + 40.0 + quick_n as f32 * ROW_H;
        for (si, sec) in sections.iter().enumerate() {
            if si == first_idx { continue; }
            let cols = (((w - PAD * 2.0 + GAP) / (250.0 + GAP)).floor() as usize).clamp(2, 4);
            let grid = (sec.playlists.len() + cols - 1) / cols;
            let card_w = (w - PAD * 2.0 - (cols - 1) as f32 * GAP) / cols as f32;
            let card_h = card_w; // cover kotak utuh + teks fade di dalam
            total_h += 36.0 + sec.songs.len() as f32 * ROW_H + grid as f32 * (card_h + GAP) + GAP;
        }
        self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
            // Carousel hero (Mr Wan 17:54 WIB):
            // 5 lagu pertama rekomendasi Home asli, auto-slide
            // 5 dtk (tick), dot klik, swipe drag, Play/Shuffle
            // ikut item aktif. Cover kanan fade gradasi ke panel.
            let hero_n = first.songs.len().min(5);
            if hero_n > 0 {
                let r = rect(x + PAD, y, x + w - PAD, y + 196.0);
                if r.bottom > top && r.top < bottom {
                    app.hero_rect = Some(rect(r.left, r.top + TITLEBAR_H, r.right, r.bottom + TITLEBAR_H));
                    app.hit(r, Action::HeroSwipe, None);
                    let idx = app.hero_idx.min(hero_n - 1);
                    // Slide SMOOTH (Mr Wan 19:29 WIB): 450ms
                    // easeInOutCubic + crossfade, timer 16ms pas
                    // animasi (tick). Dulu 350ms linear-ish di
                    // timer 250ms = patah, dua teks full-opacity
                    // overlap sesaat.
                    let prog = (app.hero_anim.elapsed().as_millis() as f32 / 300.0).clamp(0.0, 1.0);
                    let ease = if prog < 0.5 {
                        4.0 * prog * prog * prog
                    } else {
                        1.0 - (-2.0 * prog + 2.0).powi(3) / 2.0
                    };
                    // (index, geser x, alpha)
                    let mut items: Vec<(usize, f32, f32)> = Vec::new();
                    if let Some(prev) = app.hero_prev {
                        if prev < hero_n && prev != idx && prog < 1.0 {
                            items.push((prev, -56.0 * ease, 1.0 - ease));
                            items.push((idx, 56.0 * (1.0 - ease), ease));
                        }
                    }
                    if items.is_empty() {
                        items.push((idx, 0.0, 1.0));
                    }
                    // Warna panel ikut cover, diinterpolasi pas
                    // transisi slide biar tidak lompat warna.
                    let col_of = |app: &App, i: usize| first.songs.get(i)
                        .and_then(|t| app.cover_colors.iter().find(|(k,_)| k==&t.key()).map(|(_,c)| *c))
                        .unwrap_or(PANEL());
                    let hero_col = if items.len() > 1 {
                        let a = col_of(app, items[0].0);
                        let b = col_of(app, idx);
                        (a.0 + (b.0-a.0)*ease, a.1 + (b.1-a.1)*ease, a.2 + (b.2-a.2)*ease)
                    } else { col_of(app, idx) };
                    let cov_side0 = r.bottom - r.top;
                    let cov_left0 = r.right - cov_side0;
                    // Panel: warna cover PENUH, gelap hanya overlay
                    // horizontal yang alpha-nya smoothstep turun ke
                    // PERSIS 0 di tepi kiri cover. Batch 32 overlay
                    // diagonal BG masih alpha >0 di tepi cover, jadi
                    // panel kiri cover lebih gelap dari warna fade
                    // di tepi cover = garis seam vertikal (terukur
                    // lompat ~15 RGB di screenshot batch 32).
                    app.rr(r, RADIUS_LG, &app.brush(color(hero_col.0, hero_col.1, hero_col.2, 1.0)));
                    let panel_stops: Vec<(f32,(f32,f32,f32),f32)> = (0..=16).map(|i| {
                        let t = i as f32 / 16.0;
                        let sm = t*t*(3.0-2.0*t);
                        (t, BG(), 0.72*(1.0-sm))
                    }).collect();
                    app.grad_diag(r, RADIUS_LG, (r.left, r.top), (cov_left0, r.top), &panel_stops);
                    // Cover KOTAK UTUH setinggi penuh hero di
                    // sisi kanan, full ke atas-bawah bukan
                    // melebar (koreksi Mr Wan 19:55 WIB:
                    // full-bleed selebar hero malah ke-crop).
                    // Sisi KIRI cover fade gradasi diagonal ke
                    // panel. Label PILIHAN MATA AIR dihapus
                    // (19:29 WIB).
                    let cov_side = r.bottom - r.top;
                    let cov = rect(r.right - cov_side, r.top, r.right, r.bottom);
                    let clipped = app.push_rounded_clip(r, RADIUS_LG);
                    for (i, _dx, alpha) in &items {
                        let t = &first.songs[*i];
                        // Cover crossfade di tempat, TIDAK digeser:
                        // tepi keras cover yang bergeser nongol di
                        // bawah fade semi-transparan = seam sesaat.
                        let dst = cov;
                        match app.thumbs_big.get(&t.key()).flatten().or_else(|| app.thumbs.get(&t.key()).flatten()) {
                            Some(bmp) => app.cover_fill(&bmp, dst, *alpha),
                            None => app.icon("music-notes", (cov.left + cov.right) / 2.0,
                                             (cov.top + cov.bottom) / 2.0, 40.0,
                                             color(TURQ().0, TURQ().1, TURQ().2, *alpha)),
                        }
                    }
                    // Fade cover patokan gambar Mr Wan 21:45 WIB
                    // ("belum fade kyk gini maksud gw"): cover
                    // kanan LARUT ke panel, tidak ada garis
                    // batas sama sekali. Akar garis lama:
                    // gradasi diagonal curam (bawah-kiri ke
                    // atas+30) bikin alpha di tepi kiri cover
                    // beda jauh atas vs bawah, sudut atas cover
                    // muncul sebagai tepi keras. Sekarang
                    // gradasi LEBAR dominan horizontal mulai
                    // 90px sebelum cover sampai dekat tepi
                    // kanan cover, kemiringan diagonal tipis
                    // saja, stop smoothstep: tepi kiri cover
                    // alpha panel ~0,9 di SEMUA tinggi, larut
                    // mulus, kanan cover tetap kebaca.
                    // Fade cover ke panel, warna panel ikut cover,
                    // jangan ada seam: fade selebar cover persis,
                    // alpha 1 di tepi kiri cover larut smoothstep.
                    // 25 stop smoothstep sejati: alpha 1 persis di
                    // tepi kiri cover (= warna panel di titik yang
                    // sama, overlay panel alpha 0 di sana) dan
                    // turunan nol di kedua ujung. Stop kasar lama
                    // (5 stop linear) turunannya patah di tepi =
                    // garis seam walau warnanya ketemu.
                    let fade_stops: Vec<(f32,(f32,f32,f32),f32)> = (0..=24).map(|i| {
                        let t = i as f32 / 24.0;
                        let sm = t*t*(3.0-2.0*t);
                        (t, hero_col, 1.0-sm)
                    }).collect();
                    app.grad_diag(cov, 0.0, (cov.left, r.top), (cov.right, r.top), &fade_stops);
                    // Teks hero ADAPTIF (screenshot Mr Wan 2026-12-12,
                    // theme Pasir terang): latar di bawah judul =
                    // hero_col dicampur overlay BG 0.72. Cover gelap
                    // ("Yang Terdalam" cokelat) + theme terang =
                    // latar cokelat sedang -> INK gelap tidak terbaca.
                    // on_fill_c pilih terang/gelap dari luminansi
                    // latar campuran itu, bukan dari theme mentah.
                    let hero_bg = (hero_col.0 + (BG().0-hero_col.0)*0.72,
                                   hero_col.1 + (BG().1-hero_col.1)*0.72,
                                   hero_col.2 + (BG().2-hero_col.2)*0.72);
                    let hero_ink = on_fill_c(hero_bg, 1.0);
                    for (i, dx, alpha) in &items {
                        let t = &first.songs[*i];
                        app.text(&t.title, &app.f20b.clone(),
                                 rect(r.left + 20.0 + dx, r.top + 24.0, cov.left - 24.0 + dx, r.top + 58.0),
                                 &app.brush(color(hero_ink.r, hero_ink.g, hero_ink.b, *alpha)));
                        app.text(&t.artist, &app.f13.clone(),
                                 rect(r.left + 20.0 + dx, r.top + 60.0, cov.left - 24.0 + dx, r.top + 84.0),
                                 &app.brush(color(hero_ink.r, hero_ink.g, hero_ink.b, *alpha*0.75)));
                    }
                    if clipped {
                        unsafe { app.target.PopLayer() };
                    }
                    let pw = app.pill_w(true, "Play");
                    let play = rect(r.left + 20.0, r.bottom - 76.0, r.left + 20.0 + pw, r.bottom - 36.0);
                    app.pill_btn(play, Some("play"), "Play",
                                 color(SAND().0, SAND().1, SAND().2, 1.0),
                                 on_fill_c(SAND(), 1.0), Action::FeaturedPlay);
                    let sw = app.pill_w(true, "Shuffle");
                    let shuf = rect(play.right + 12.0, play.top, play.right + 12.0 + sw, play.bottom);
                    app.pill_btn(shuf, Some("shuffle"), "Shuffle",
                                 color(CARD().0, CARD().1, CARD().2, 1.0),
                                 color(INK().0, INK().1, INK().2, 1.0), Action::FeaturedShuffle);
                    // Indikator dot: aktif pill pasir, lain titik redup.
                    let mut dot_x = r.left + 20.0;
                    for i in 0..hero_n {
                        let dw = if i == idx { 24.0 } else { 8.0 };
                        let dot = rect(dot_x, r.bottom - 22.0, dot_x + dw, r.bottom - 14.0);
                        app.rr(dot, 4.0, &app.brush(if i == idx {
                            color(SAND().0, SAND().1, SAND().2, 1.0)
                        } else {
                            color(hero_ink.r, hero_ink.g, hero_ink.b, 0.30)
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
                app.rr(r, RADIUS, &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
                if app.hov(r) {
                    app.rr(r, RADIUS, &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.16)));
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
                    app.rr(r, RADIUS, &app.brush(color(CARD().0, CARD().1, CARD().2, 0.65)));
                    app.grad_card(rect(r.left + 2.0, r.top + 2.0, r.right - 2.0, r.bottom - 2.0), RADIUS, 0.38);
                    if app.hov(r) {
                        app.rr(r, RADIUS, &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.12)));
                    }
                    let th = rect(r.left + 6.0, r.top + 6.0, r.left + 50.0, r.bottom - 6.0);
                    app.rr(th, RADIUS_SM, &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
                    match app.thumbs.get(&t.key()).flatten() {
                        Some(bmp) => app.cover_rounded(&bmp, th, 1.0, RADIUS_SM),
                        None => app.icon("music-notes", (th.left + th.right) / 2.0, (th.top + th.bottom) / 2.0, 22.0, color(DIM().0, DIM().1, DIM().2, 0.8)),
                    }
                    app.text(&t.title, &app.f13b.clone(), rect(th.right + 12.0, r.top + 6.0, r.right - 12.0, r.top + 28.0), &app.ink(1.0));
                    app.text(&t.artist, &app.f12.clone(), rect(th.right + 12.0, r.top + 28.0, r.right - 12.0, r.bottom - 6.0), &app.dim(1.0));
                    app.hit(r, Action::HomeSong(first_idx, i), None);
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
                    app.song_row(x, w, y, t, Action::HomeSong(first_idx, 8 + i), Some(Action::AddMenu(2, first_idx, 8 + i)), None);
                }
                y += ROW_H;
            }
            // Seksi lain (playlist rekomendasi / personal) apa adanya.
            for (si, section) in sections.iter().enumerate() {
                if si == first_idx { continue; }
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
                        app.rr(r, RADIUS, &app.brush(color(CARD().0, CARD().1, CARD().2, 0.65)));
                        if app.hov(r) {
                            app.rr(r, RADIUS_SM, &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)));
                        }
                        // Cover KOTAK UTUH tidak dipotong (Mr Wan
                        // 15:47 WIB: center-crop 16:9 motong kepala).
                        // Judul/subjudul di atas fade gelap bawah.
                        let cov = rect(r.left + 8.0, r.top + 8.0, r.right - 8.0, r.bottom - 8.0);
                        app.rr(cov, 6.0, &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
                        match app.thumbs_big.get(&card.key()).flatten().or_else(|| app.thumbs.get(&card.key()).flatten()) {
                            Some(bmp) => app.cover_rounded(&bmp, cov, 1.0, 6.0),
                            None => app.icon("library", (cov.left + cov.right) / 2.0, (cov.top + cov.bottom) / 2.0, 28.0, color(PALM().0, PALM().1, PALM().2, 1.0)),
                        }
                        // Gradasi DIAGONAL (17:59): gelap pekat
                        // kiri-bawah (teks) memudar ke kanan-atas,
                        // glow pasir tipis sudut kiri-bawah.
                        app.grad_diag(cov, 6.0, (cov.left, cov.bottom), (cov.right, cov.top),
                            &[(0.0, BG(), 0.94), (0.35, BG(), 0.62), (0.60, BG(), 0.30),
                              (0.82, BG(), 0.10), (1.0, BG(), 0.0)]);
                        app.glow_corner(cov, 6.0, cov.left, cov.bottom,
                            (cov.right - cov.left) * 0.7, SAND(), 0.10);
                        if app.hov(r) {
                        }
                        app.circle(cov.right - 28.0, cov.bottom - 28.0, 16.0, &app.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
                        app.icon("play", cov.right - 28.0, cov.bottom - 28.0, 16.0, on_fill_c(SAND(), 1.0));
                        app.text(&card.title, &app.f13b.clone(), rect(cov.left + 12.0, cov.bottom - 56.0, cov.right - 52.0, cov.bottom - 32.0), &app.ink(1.0));
                        app.text(&card.subtitle, &app.f12.clone(), rect(cov.left + 12.0, cov.bottom - 32.0, cov.right - 52.0, cov.bottom - 12.0), &app.dim(1.0));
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

    /// Dropdown List/Card detail (APK v31, bukan pill).
    fn detail_view_dropdown(&mut self, right: f32, y: f32) {
        let label = if self.detail_view == 1 { "Card" } else { "List" };
        let dd = rect(right - 104.0, y, right, y + 40.0);
        self.rr(dd, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        self.text(label, &self.f13b.clone(), rect(dd.left + 14.0, dd.top, dd.right - 26.0, dd.bottom), &self.ink(1.0));
        self.text("\u{25be}", &self.f13bc.clone(), rect(dd.right - 26.0, dd.top, dd.right - 2.0, dd.bottom),
                  &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
        self.hit(dd, Action::DetailViewMenu, Some("Tampilan daftar"));
        // Panelnya digambar draw_detail_menu() di akhir draw()
        // supaya backdrop auto-hide tidak ketimpa hit konten.
        self.detail_menu_xy = (right, y);
    }

    fn draw_detail_menu(&mut self, w: f32, ch: f32) {
        let (right, y) = self.detail_menu_xy;
        let panel = rect(right - 150.0, y + 46.0, right, y + 46.0 + 100.0);
        self.floating(w, ch, panel, Action::DetailViewMenu);
        self.rr(panel, RADIUS_LG, &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)));
        for (i, m) in ["List", "Card"].iter().enumerate() {
            let r = rect(panel.left + 6.0, panel.top + 6.0 + i as f32 * 44.0,
                         panel.right - 6.0, panel.top + 50.0 + i as f32 * 44.0);
            if i as u8 == self.detail_view {
                self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.20)));
                self.icon("check", r.right - 20.0, (r.top+r.bottom)/2.0, 16.0, color(SAND().0,SAND().1,SAND().2,1.0));
            } else if self.hov(r) {
                self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.08)));
            }
            self.text(m, &self.f13b.clone(), rect(r.left + 14.0, r.top, r.right - 36.0, r.bottom), &self.ink(1.0));
            self.hit(r, Action::DetailView(i as u8), None);
        }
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
                      color(CARD().0, CARD().1, CARD().2, 1.0),
                      color(INK().0, INK().1, INK().2, 1.0), Action::DetailBack);
        self.text(&title, &self.f15b.clone(), rect(back.right + 12.0, 14.0, x + w - PAD - 148.0, 50.0), &self.ink(1.0));
        let pw2 = self.pill_w(true, "Putar semua");
        let play_all = rect(x + w - PAD - pw2, 14.0, x + w - PAD, 54.0);
        self.pill_btn(play_all, Some("play"), "Putar semua",
                      color(SAND().0, SAND().1, SAND().2, 1.0),
                      on_fill_c(SAND(), 1.0), Action::DetailPlayAll);
        // Header ikut warna cover lagu pertama, fade no seam.
        if let Some(t0) = tracks.first() {
            if let Some((_, c)) = self.cover_colors.iter().find(|(k,_)| k==&t0.key()) {
                let c = *c;
                self.grad_diag(rect(x + PAD, 58.0, x + w - PAD, 66.0), 4.0,
                    (x + PAD, 62.0), (x + w - PAD, 62.0),
                    &[(0.0, c, 0.0), (0.5, c, 0.9), (1.0, c, 0.0)]);
            }
        }
        self.detail_view_dropdown(x + w - PAD - 148.0, 14.0);
        let top = 72.0;
        let bottom = h - NOWBAR_H - 16.0;
        if self.detail_view == 1 {
            let cols = (((w - PAD*2.0 + GAP) / (180.0 + GAP)).floor() as usize).clamp(2, 5);
            let card_w = (w - PAD*2.0 - (cols-1) as f32 * GAP) / cols as f32;
            let rows = (tracks.len() + cols - 1) / cols;
            let total_h = rows as f32 * (card_w + GAP);
            self.scroll_list(x, w, top, bottom, total_h, &mut |app, y0| {
                for (i, t) in tracks.iter().enumerate() {
                    let cx0 = x + PAD + (i % cols) as f32 * (card_w + GAP);
                    let cy0 = y0 + (i / cols) as f32 * (card_w + GAP);
                    if cy0 + card_w > top && cy0 < bottom {
                        let r = rect(cx0, cy0, cx0 + card_w, cy0 + card_w);
                        app.rr(r, RADIUS, &app.brush(color(CARD().0, CARD().1, CARD().2, 0.65)));
                        let cov = rect(r.left+8.0, r.top+8.0, r.right-8.0, r.bottom-8.0);
                        match app.thumbs_big.get(&t.key()).flatten().or_else(|| app.thumbs.get(&t.key()).flatten()) {
                            Some(bmp) => app.cover_rounded(&bmp, cov, 1.0, 6.0),
                            None => app.icon("music-notes", (cov.left+cov.right)/2.0, (cov.top+cov.bottom)/2.0, 28.0, color(TURQ().0,TURQ().1,TURQ().2,1.0)),
                        }
                        app.grad_diag(cov, 6.0, (cov.left, cov.bottom), (cov.right, cov.top),
                            &[(0.0, BG(), 0.94), (0.4, BG(), 0.55), (1.0, BG(), 0.0)]);
                        app.text(&t.title, &app.f13b.clone(), rect(cov.left+12.0, cov.bottom-52.0, cov.right-12.0, cov.bottom-28.0), &app.ink(1.0));
                        app.text(&t.artist, &app.f12.clone(), rect(cov.left+12.0, cov.bottom-28.0, cov.right-12.0, cov.bottom-8.0), &app.dim(1.0));
                        app.hit(r, Action::DetailRow(i), None);
                    }
                }
            });
            return;
        }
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
        if self.builder_open {
            self.draw_builder(x, w, h);
            return;
        }
        if let Some(open) = self.pl_open {
            if open < self.playlists.len() {
                self.draw_playlist_detail(x, w, h, open);
                return;
            }
            self.pl_open = None;
        }
        self.text("Library", &self.f20b.clone(), rect(x + PAD, 16.0, x + 160.0, 44.0), &self.ink(1.0));
        self.text("Koleksi lu: lokal + akun YouTube", &self.f12.clone(), rect(x + 150.0, 22.0, x + w - PAD, 44.0), &self.dim(1.0));
        // Filter Library adaptasi Resona (20:28 WIB):
        // Semua / Playlist / Album / Artis, data asli saja.
        let filters = ["Semua", "Playlist", "Album", "Artis"];
        let mut fx = x + PAD;
        for (i, label) in filters.iter().enumerate() {
            let cw = self.text_w(label, &self.f12.clone()) + 32.0;
            let r = rect(fx, 48.0, fx + cw, 80.0);
            let active = self.lib_filter == i as u8;
            self.rr(r, RADIUS, &self.brush(if active {
                color(TURQ().0, TURQ().1, TURQ().2, 0.85)
            } else {
                color(CARD().0, CARD().1, CARD().2, 1.0)
            }));
            self.text(label, &self.f12c.clone(), r, &self.brush(if active {
                color(BG().0, BG().1, BG().2, 1.0)
            } else {
                color(INK().0, INK().1, INK().2, 0.9)
            }));
            self.hit(r, Action::LibFilter(i as u8), None);
            fx += cw + 8.0;
        }
        // Kartu Liked + Downloads jujur.
        let liked_local = self.playlists.iter().find(|p| p.name == "Lagu Disukai")
            .map_or(0, |p| p.tracks.len());
        let liked_yt = self.home_sections.iter().find(|s| s.title.to_lowercase().contains("disukai"))
            .map_or(0, |s| s.songs.len());
        let card_w = (w - PAD * 2.0 - GAP) / 2.0;
        let liked_r = rect(x + PAD, 92.0, x + PAD + card_w, 156.0);
        self.rr(liked_r, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 0.75)));
        self.grad_card(rect(liked_r.left + 2.0, liked_r.top + 2.0, liked_r.right - 2.0, liked_r.bottom - 2.0), RADIUS, 0.3);
        self.circle(liked_r.left + 34.0, liked_r.top + 32.0, 20.0, &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
        self.icon("heart", liked_r.left + 34.0, liked_r.top + 32.0, 20.0, on_fill_c(SAND(), 1.0));
        self.text("Lagu Disukai", &self.f13b.clone(), rect(liked_r.left + 66.0, liked_r.top + 14.0, liked_r.right - 12.0, liked_r.top + 38.0), &self.ink(1.0));
        self.text(&format!("{liked_local} lokal + {liked_yt} dari akun"), &self.f12.clone(),
                  rect(liked_r.left + 66.0, liked_r.top + 38.0, liked_r.right - 12.0, liked_r.bottom - 8.0), &self.dim(1.0));
        self.hit(liked_r, Action::LikedSongs, Some("Buka lagu disukai akun"));
        let dl_r = rect(x + PAD + card_w + GAP, 92.0, x + w - PAD, 156.0);
        self.rr(dl_r, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 0.75)));
        self.circle(dl_r.left + 34.0, dl_r.top + 32.0, 20.0, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        self.icon("download-simple", dl_r.left + 34.0, dl_r.top + 32.0, 20.0, color(DIM().0, DIM().1, DIM().2, 1.0));
        self.text("Downloads", &self.f13b.clone(), rect(dl_r.left + 66.0, dl_r.top + 14.0, dl_r.right - 12.0, dl_r.top + 38.0), &self.ink(1.0));
        self.text("0 lagu, download offline belum ada", &self.f12.clone(),
                  rect(dl_r.left + 66.0, dl_r.top + 38.0, dl_r.right - 12.0, dl_r.bottom - 8.0), &self.dim(1.0));
        self.hit(dl_r, Action::Downloads, Some("Download offline belum tersedia"));
        if self.lib_filter >= 2 {
            self.draw_library_albums_artists(x, w, h);
            return;
        }
        // Buat playlist: nama + tombol berlabel + Playlist Builder.
        let buat_w = self.pill_w(true, "Buat");
        let builder_w = self.pill_w(true, "Playlist Builder");
        let box_r = rect(x + PAD, 168.0,
                         (x + w - PAD - buat_w - 8.0 - builder_w - 8.0).max(x + PAD + 96.0), 212.0);
        self.rr(box_r, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        if self.pl_focus {
            unsafe {
                let _ = self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: box_r, radiusX: RADIUS * self.radius_factor, radiusY: RADIUS * self.radius_factor },
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.9)),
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
        let create = rect(box_r.right + 8.0, 168.0, box_r.right + 8.0 + buat_w, 212.0);
        self.pill_btn(create, Some("plus"), "Buat",
                      color(SAND().0, SAND().1, SAND().2, 1.0),
                      on_fill_c(SAND(), 1.0), Action::PlCreate);
        let builder = rect(create.right + 8.0, 168.0, create.right + 8.0 + builder_w, 212.0);
        self.pill_btn(builder, Some("music-notes"), "Playlist Builder",
                      color(CARD().0, CARD().1, CARD().2, 1.0),
                      color(TURQ().0, TURQ().1, TURQ().2, 1.0), Action::BuilderOpen);
        let top = 224.0;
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
                        app.rr(r, RADIUS, &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)));
                    }
                    let th = rect(r.left + 8.0, r.top + 6.0, r.left + 48.0, r.bottom - 6.0);
                    app.rr(th, 6.0, &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
                    app.icon("library", (th.left + th.right) / 2.0, (th.top + th.bottom) / 2.0, 20.0, color(PALM().0, PALM().1, PALM().2, 1.0));
                    app.text(&p.name, &app.f13b.clone(), rect(th.right + 12.0, r.top + 4.0, r.right - 96.0, r.top + 28.0), &app.ink(1.0));
                    app.text(&format!("{} lagu", p.tracks.len()), &app.f12.clone(), rect(th.right + 12.0, r.top + 26.0, r.right - 96.0, r.bottom - 2.0), &app.dim(1.0));
                    app.hit(r, Action::PlOpen(i), Some("Lihat isi playlist"));
                    let cy = (r.top + r.bottom) / 2.0;
                    app.icon_btn(r.right - 64.0, cy, 36.0, "play", 18.0, color(SAND().0, SAND().1, SAND().2, 1.0), Action::PlPlay(i), "Putar playlist");
                    app.icon_btn(r.right - 24.0, cy, 36.0, "trash", 18.0, color(INK().0, INK().1, INK().2, 0.85), Action::PlDelete(i), "Hapus playlist");
                }
                y += ROW_H;
            }
        });
    }

    /// Kartu satu langkah wizard Playlist Builder: lingkaran
    /// nomor pasir + judul + subjudul. Balik y konten di dalam
    /// kartu.
    fn builder_panel(&mut self, x: f32, y: f32, w: f32, h: f32, num: &str, title: &str, sub: &str) -> f32 {
        let r = rect(x, y, x + w, y + h);
        self.rr(r, RADIUS_LG, &self.brush(color(CARD().0, CARD().1, CARD().2, 0.75)));
        self.grad_card(rect(r.left + 2.0, r.top + 2.0, r.right - 2.0, r.bottom - 2.0), RADIUS_LG, 0.3);
        self.circle(r.left + 28.0, r.top + 30.0, 13.0, &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
        self.text(num, &self.f13bc.clone(), rect(r.left + 15.0, r.top + 16.0, r.left + 41.0, r.top + 44.0),
                  &self.brush(on_fill_c(SAND(), 1.0)));
        self.text(title, &self.f15b.clone(), rect(r.left + 48.0, r.top + 12.0, r.right - 12.0, r.top + 40.0), &self.ink(1.0));
        self.text(sub, &self.f12.clone(), rect(r.left + 48.0, r.top + 38.0, r.right - 12.0, r.top + 58.0), &self.dim(1.0));
        r.top + 66.0
    }

    /// Chip pilihan wizard: aktif = turquoise isi (teks gelap),
    /// nonaktif = kartu + teks turquoise, sesuai mock.
    fn builder_chip(&mut self, r: D2D_RECT_F, label: &str, active: bool, action: Action) {
        self.rr(r, RADIUS, &self.brush(if active {
            color(SAND().0, SAND().1, SAND().2, 1.0)
        } else {
            color(CARD().0, CARD().1, CARD().2, 1.0)
        }));
        if !active && self.hov(r) {
            self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14)));
        }
        self.text(label, &self.f12c.clone(), r, &self.brush(if active {
            on_fill_c(SAND(), 1.0)
        } else {
            color(TURQ().0, TURQ().1, TURQ().2, 1.0)
        }));
        self.hit(r, action, None);
    }

    /// Baris opsi wizard (energi/jumlah): aktif = turquoise isi
    /// + centang, sesuai mock.
    fn builder_opt(&mut self, r: D2D_RECT_F, title: &str, desc: &str, active: bool, action: Action) {
        self.rr(r, RADIUS, &self.brush(if active {
            color(TURQ().0, TURQ().1, TURQ().2, 0.9)
        } else {
            color(CARD().0, CARD().1, CARD().2, 1.0)
        }));
        if !active && self.hov(r) {
            self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)));
        }
        let title_b = if active { self.brush(color(BG().0, BG().1, BG().2, 1.0)) } else { self.ink(1.0) };
        let desc_b = if active { self.brush(color(BG().0, BG().1, BG().2, 0.85)) } else { self.dim(1.0) };
        self.text(title, &self.f13b.clone(), rect(r.left + 16.0, r.top + 6.0, r.right - 40.0, r.top + 30.0), &title_b);
        self.text(desc, &self.f12.clone(), rect(r.left + 16.0, r.top + 28.0, r.right - 40.0, r.bottom - 4.0), &desc_b);
        if active {
            self.icon("check", r.right - 22.0, (r.top + r.bottom) / 2.0, 18.0,
                      color(BG().0, BG().1, BG().2, 1.0));
        }
        self.hit(r, action, None);
    }

    /// Playlist Builder: wizard 6 langkah sesuai mock
    /// (mood → genre/artis → energi → bahasa/era → jumlah →
    /// hasil). Dua kolom kalau konten cukup lebar, satu kolom
    /// kalau sempit. Semua lagu hasil dari innertube asli;
    /// panel hasil menampilkan angka jujur (dapat X dari Y).
    fn draw_builder(&mut self, x: f32, w: f32, h: f32) {
        let bw = self.pill_w(true, "Kembali");
        let back = rect(x + PAD, 14.0, x + PAD + bw, 54.0);
        self.pill_btn(back, Some("skip-back"), "Kembali",
                      color(CARD().0, CARD().1, CARD().2, 1.0),
                      color(INK().0, INK().1, INK().2, 1.0), Action::BuilderBack);
        self.text("Playlist Builder", &self.f20b.clone(), rect(back.right + 12.0, 14.0, x + w - PAD, 50.0), &self.ink(1.0));
        self.text("Jawab 5 pertanyaan, Oasis bikinin playlist-nya dari YouTube Music asli.",
                  &self.f12.clone(), rect(x + PAD, 56.0, x + w - PAD, 78.0), &self.dim(1.0));
        let top = 84.0;
        let bottom = h - NOWBAR_H - 16.0;
        // Tinggi panel (konten di dalamnya dihitung pas).
        let ph: [f32; 6] = [252.0, 264.0, 266.0, 236.0, 266.0, 440.0];
        let two_col = w >= 720.0;
        let col_w = if two_col { (w - PAD * 2.0 - GAP) / 2.0 } else { w - PAD * 2.0 };
        // (x, y, w, h) tiap panel relatif ke awal konten.
        let mut pos: [(f32, f32, f32, f32); 6] = [(0.0, 0.0, 0.0, 0.0); 6];
        let total_h: f32;
        if two_col {
            let rows = [ph[0].max(ph[1]), ph[2].max(ph[3]), ph[4].max(ph[5])];
            let mut ry = 0.0;
            for (row, rh) in rows.iter().enumerate() {
                for col in 0..2 {
                    let i = row * 2 + col;
                    pos[i] = (PAD + col as f32 * (col_w + GAP), ry, col_w, ph[i]);
                }
                ry += rh + GAP;
            }
            total_h = ry - GAP + 16.0;
        } else {
            let mut ry = 0.0;
            for (i, hgt) in ph.iter().enumerate() {
                pos[i] = (PAD, ry, col_w, *hgt);
                ry += hgt + GAP;
            }
            total_h = ry - GAP + 16.0;
        }
        let choices = self.builder_choices();
        let summary = choices.summary();
        let results = self.builder_results.clone();
        let busy = self.builder_busy;
        let note = self.builder_note.clone();
        let saved = self.builder_saved.is_some();
        let seed = self.builder_seed.clone();
        let seed_focus = self.builder_seed_focus;
        let mood = self.builder_mood;
        let genre = self.builder_genre;
        let energy = self.builder_energy;
        let lang = self.builder_lang;
        let era = self.builder_era;
        let count_idx = self.builder_count;
        let caret = self.caret_on;
        self.scroll_list(x, w, top, bottom, total_h, &mut |app, y0| {
            // Langkah 1: mood, grid 2 kolom.
            let (px, py, pw, _) = pos[0];
            let cy = app.builder_panel(x + px, y0 + py, pw, ph[0], "1", "Lagi ngapain / mood?", "Pilih satu — bisa diganti nanti");
            let chip_w = (pw - PAD * 2.0 - 8.0) / 2.0;
            for (i, m) in oasis::builder::MOODS.iter().enumerate() {
                let cx = x + px + PAD + (i % 2) as f32 * (chip_w + 8.0);
                let cy2 = cy + (i / 2) as f32 * 44.0;
                app.builder_chip(rect(cx, cy2, cx + chip_w, cy2 + 36.0), m, mood as usize == i, Action::BuilderMood(i as u8));
            }
            // Langkah 2: genre/artis acuan, boleh skip.
            let (px, py, pw, _) = pos[1];
            let mut cy = app.builder_panel(x + px, y0 + py, pw, ph[1], "2", "Genre / artis acuan", "Boleh diketik, boleh skip");
            let seed_r = rect(x + px + PAD, cy, x + px + pw - PAD, cy + 44.0);
            app.rr(seed_r, RADIUS, &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
            if seed_focus {
                unsafe {
                    let _ = app.target.DrawRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: seed_r, radiusX: RADIUS * app.radius_factor, radiusY: RADIUS * app.radius_factor },
                        &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.9)),
                        1.4,
                        None,
                    );
                }
            }
            let shown = if seed.is_empty() { "Tulus, Hindia, Bruno Mars…".to_string() } else { seed.clone() };
            let brush = if seed.is_empty() { app.dim(0.8) } else { app.ink(1.0) };
            app.text(&shown, &app.f13.clone(), rect(seed_r.left + 16.0, seed_r.top, seed_r.right - 12.0, seed_r.bottom), &brush);
            if seed_focus && caret {
                let tw = app.text_w(&seed.clone(), &app.f13.clone());
                let cxp = (seed_r.left + 16.0 + tw + 2.0).min(seed_r.right - 10.0);
                app.fill(rect(cxp, seed_r.top + 10.0, cxp + 1.6, seed_r.bottom - 10.0), &app.ink(1.0));
            }
            app.hit(seed_r, Action::BuilderSeedBox, None);
            cy += 52.0;
            let mut gx = x + px + PAD;
            for (i, g) in oasis::builder::GENRES.iter().enumerate() {
                let cw = app.text_w(g, &app.f12.clone()) + 28.0;
                app.builder_chip(rect(gx, cy, gx + cw, cy + 36.0), g, genre == Some(i as u8), Action::BuilderGenre(i as u8));
                gx += cw + 8.0;
            }
            cy += 44.0;
            app.text("Artis acuan dipakai sebagai benih,", &app.f12.clone(),
                     rect(x + px + PAD, cy, x + px + pw - PAD, cy + 20.0), &app.dim(1.0));
            app.text("bukan batas kaku.", &app.f12.clone(),
                     rect(x + px + PAD, cy + 20.0, x + px + pw - PAD, cy + 40.0), &app.dim(1.0));
            let skip_w = app.pill_w(false, "Skip →");
            let skip_r = rect(x + px + PAD, cy + 44.0, x + px + PAD + skip_w, cy + 84.0);
            app.pill_btn(skip_r, None, "Skip →",
                         color(CARD().0, CARD().1, CARD().2, 1.0),
                         color(TURQ().0, TURQ().1, TURQ().2, 1.0), Action::BuilderSkipSeed);
            // Langkah 3: energi.
            let (px, py, pw, _) = pos[2];
            let mut cy = app.builder_panel(x + px, y0 + py, pw, ph[2], "3", "Energi lagunya?", "Ngatur tempo & suasana hasil");
            for (i, (label, desc)) in oasis::builder::ENERGIES.iter().enumerate() {
                app.builder_opt(rect(x + px + PAD, cy, x + px + pw - PAD, cy + 56.0), label, desc,
                                energy as usize == i, Action::BuilderEnergy(i as u8));
                cy += 64.0;
            }
            // Langkah 4: bahasa / era.
            let (px, py, pw, _) = pos[3];
            let mut cy = app.builder_panel(x + px, y0 + py, pw, ph[3], "4", "Bahasa / era", "Pilih yang cocok buat lu");
            app.text("Bahasa", &app.f13b.clone(), rect(x + px + PAD, cy, x + px + pw - PAD, cy + 22.0),
                     &app.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
            cy += 24.0;
            let mut gx = x + px + PAD;
            for (i, l) in oasis::builder::LANGS.iter().enumerate() {
                let cw = app.text_w(l, &app.f12.clone()) + 28.0;
                app.builder_chip(rect(gx, cy, gx + cw, cy + 36.0), l, lang as usize == i, Action::BuilderLang(i as u8));
                gx += cw + 8.0;
            }
            cy += 48.0;
            app.text("Era", &app.f13b.clone(), rect(x + px + PAD, cy, x + px + pw - PAD, cy + 22.0),
                     &app.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
            cy += 24.0;
            let mut gx = x + px + PAD;
            for (i, e) in oasis::builder::ERAS.iter().enumerate() {
                let cw = app.text_w(e, &app.f12.clone()) + 28.0;
                app.builder_chip(rect(gx, cy, gx + cw, cy + 36.0), e, era as usize == i, Action::BuilderEra(i as u8));
                gx += cw + 8.0;
            }
            cy += 48.0;
            app.text("Campur + Bebas = paling gampang ketemu lagu.", &app.f12.clone(),
                     rect(x + px + PAD, cy, x + px + pw - PAD, cy + 20.0), &app.dim(1.0));
            // Langkah 5: jumlah.
            let (px, py, pw, _) = pos[4];
            let mut cy = app.builder_panel(x + px, y0 + py, pw, ph[4], "5", "Berapa lagu?", "Durasi kira-kira ikut dihitung");
            for i in 0..3 {
                let label = format!("{} lagu", oasis::builder::COUNTS[i]);
                app.builder_opt(rect(x + px + PAD, cy, x + px + pw - PAD, cy + 56.0), &label,
                                oasis::builder::COUNT_ESTIMATES[i], count_idx as usize == i,
                                Action::BuilderCount(i as u8));
                cy += 64.0;
            }
            // Langkah 6: hasil.
            let (px, py, pw, _) = pos[5];
            let cy = app.builder_panel(x + px, y0 + py, pw, ph[5], "6", "Hasil: playlist lokal", &summary);
            if busy {
                app.text("Membuat playlist…", &app.f13b.clone(),
                         rect(x + px + PAD, cy, x + px + pw - PAD, cy + 26.0), &app.ink(1.0));
                app.text("Search + radio + kategori YouTube Music lagi jalan.",
                         &app.f12.clone(), rect(x + px + PAD, cy + 26.0, x + px + pw - PAD, cy + 48.0), &app.dim(1.0));
            } else if results.is_empty() {
                app.text("Belum ada hasil.", &app.f13b.clone(),
                         rect(x + px + PAD, cy, x + px + pw - PAD, cy + 26.0), &app.ink(1.0));
                app.text("Pilih jawaban di langkah 1–5, lalu klik Buat playlist.",
                         &app.f12.clone(), rect(x + px + PAD, cy + 26.0, x + px + pw - PAD, cy + 48.0), &app.dim(1.0));
                let bw2 = app.pill_w(true, "Buat playlist");
                let br = rect(x + px + PAD, cy + 56.0, x + px + PAD + bw2, cy + 96.0);
                app.pill_btn(br, Some("play"), "Buat playlist",
                             color(SAND().0, SAND().1, SAND().2, 1.0),
                             on_fill_c(SAND(), 1.0), Action::BuilderGenerate);
            } else {
                let shown_n = results.len().min(4);
                let mut ry = cy;
                for (i, t) in results.iter().take(4).enumerate() {
                    app.song_row(x + px, pw, ry, t, Action::BuilderRow(i), None, None);
                    ry += ROW_H;
                }
                let total = oasis::builder::total_duration(&results);
                let rest = results.len() - shown_n;
                let more = if rest > 0 {
                    format!("+ {rest} lagu lagi • total {}", oasis::builder::format_total(total, results.len()))
                } else {
                    format!("total {}", oasis::builder::format_total(total, results.len()))
                };
                app.text(&more, &app.f12.clone(), rect(x + px + PAD, ry + 4.0, x + px + pw - PAD, ry + 26.0), &app.dim(1.0));
                ry += 32.0;
                if !note.is_empty() {
                    app.text(&note, &app.f11wrap.clone(),
                             rect(x + px + PAD, ry, x + px + pw - PAD, ry + 34.0), &app.dim(1.0));
                    ry += 40.0;
                }
                let play_w = app.pill_w(true, "Putar");
                let save_label = if saved { "Lihat playlist" } else { "Simpan" };
                let save_w = app.pill_w(false, save_label);
                let regen_w = app.pill_w(false, "Cari lagi");
                let mut bx = x + px + PAD;
                let br = rect(bx, ry, bx + play_w, ry + 40.0);
                app.pill_btn(br, Some("play"), "Putar",
                             color(SAND().0, SAND().1, SAND().2, 1.0),
                             on_fill_c(SAND(), 1.0), Action::BuilderPlay);
                bx += play_w + 8.0;
                let br = rect(bx, ry, bx + save_w, ry + 40.0);
                app.pill_btn(br, None, save_label,
                             color(CARD().0, CARD().1, CARD().2, 1.0),
                             color(TURQ().0, TURQ().1, TURQ().2, 1.0), Action::BuilderSave);
                bx += save_w + 8.0;
                let br = rect(bx, ry, bx + regen_w, ry + 40.0);
                app.pill_btn(br, None, "Cari lagi",
                             color(CARD().0, CARD().1, CARD().2, 1.0),
                             color(INK().0, INK().1, INK().2, 1.0), Action::BuilderRegen);
            }
        });
    }

    /// Library Album/Artis dari kolam lagu asli (playlist
    /// lokal + file lokal + disukai akun). Artis lingkaran
    /// inisial, album kotak rounded; klik = isi lagunya.
    fn draw_library_albums_artists(&mut self, x: f32, w: f32, h: f32) {
        let top = 172.0;
        let bottom = h - NOWBAR_H - 16.0;
        if self.lib_filter == 2 {
            let albums = self.library_albums();
            if albums.is_empty() {
                self.empty_msg(x, w, top, bottom, "Belum ada album",
                    "Album muncul dari lagu di playlist lokal, file lokal, dan lagu disukai akunmu.", None);
                return;
            }
            let total_h = albums.len() as f32 * ROW_H;
            self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
                for (i, (album, artist, n)) in albums.iter().enumerate() {
                    if y + ROW_H > top && y < bottom {
                        let r = rect(x + PAD, y + 2.0, x + w - PAD, y + ROW_H - 2.0);
                        if app.hov(r) {
                            app.rr(r, RADIUS, &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)));
                        }
                        let th = rect(r.left + 8.0, r.top + 6.0, r.left + 48.0, r.bottom - 6.0);
                        app.rr(th, 6.0, &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
                        app.icon("music-notes", (th.left + th.right) / 2.0, (th.top + th.bottom) / 2.0,
                                 20.0, color(TURQ().0, TURQ().1, TURQ().2, 1.0));
                        app.text(album, &app.f13b.clone(), rect(th.right + 12.0, r.top + 4.0, r.right - 16.0, r.top + 28.0), &app.ink(1.0));
                        app.text(&format!("{artist} \u{b7} {n} lagu"), &app.f12.clone(),
                                 rect(th.right + 12.0, r.top + 26.0, r.right - 16.0, r.bottom - 2.0), &app.dim(1.0));
                        app.hit(r, Action::LibAlbum(i), Some("Lihat lagu album ini"));
                    }
                    y += ROW_H;
                }
            });
        } else {
            let artists = self.library_artists();
            if artists.is_empty() {
                self.empty_msg(x, w, top, bottom, "Belum ada artis",
                    "Artis muncul dari lagu di playlist lokal, file lokal, dan lagu disukai akunmu.", None);
                return;
            }
            let total_h = artists.len() as f32 * ROW_H;
            self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
                for (i, (artist, n)) in artists.iter().enumerate() {
                    if y + ROW_H > top && y < bottom {
                        let r = rect(x + PAD, y + 2.0, x + w - PAD, y + ROW_H - 2.0);
                        if app.hov(r) {
                            app.rr(r, RADIUS, &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)));
                        }
                        let cx = r.left + 28.0;
                        let cy = (r.top + r.bottom) / 2.0;
                        app.circle(cx, cy, 20.0, &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
                        let initial: String = artist.chars().take(1).collect::<String>().to_uppercase();
                        app.text(&initial, &app.f13bc.clone(), rect(cx - 20.0, cy - 14.0, cx + 20.0, cy + 14.0),
                                 &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
                        app.text(artist, &app.f13b.clone(), rect(r.left + 60.0, r.top + 4.0, r.right - 16.0, r.top + 28.0), &app.ink(1.0));
                        app.text(&format!("{n} lagu"), &app.f12.clone(),
                                 rect(r.left + 60.0, r.top + 26.0, r.right - 16.0, r.bottom - 2.0), &app.dim(1.0));
                        app.hit(r, Action::LibArtist(i), Some("Lihat lagu artis ini"));
                    }
                    y += ROW_H;
                }
            });
        }
    }

    fn draw_playlist_detail(&mut self, x: f32, w: f32, h: f32, open: usize) {
        let (name, tracks) = {
            let p = &self.playlists[open];
            (p.name.clone(), p.tracks.clone())
        };
        let bw = self.pill_w(true, "Kembali");
        let back = rect(x + PAD, 14.0, x + PAD + bw, 54.0);
        self.pill_btn(back, Some("skip-back"), "Kembali",
                      color(CARD().0, CARD().1, CARD().2, 1.0),
                      color(INK().0, INK().1, INK().2, 1.0), Action::PlBack);
        self.text(&name, &self.f15b.clone(), rect(back.right + 12.0, 14.0, x + w - PAD - 148.0, 50.0), &self.ink(1.0));
        let pw2 = self.pill_w(true, "Putar semua");
        let play_all = rect(x + w - PAD - pw2, 14.0, x + w - PAD, 54.0);
        self.pill_btn(play_all, Some("play"), "Putar semua",
                      color(SAND().0, SAND().1, SAND().2, 1.0),
                      on_fill_c(SAND(), 1.0), Action::PlPlayAll);
        self.detail_view_dropdown(x + w - PAD - 148.0, 14.0);
        let top = 72.0;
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
        self.fill(rect(0.0, 0.0, w, h), &self.brush(color(BG().0, BG().1, BG().2, 0.72)));
        self.hit(rect(0.0, -TITLEBAR_H, w, h), Action::AddMenuClose, None);
        let rows = self.playlists.len() + 1;
        let pw = 360.0f32.min(w - 32.0);
        let ph = 84.0 + rows as f32 * 44.0;
        let px = (w - pw) / 2.0;
        let py = ((h - ph) / 2.0).max(16.0);
        let panel = rect(px, py, px + pw, py + ph);
        self.hit(panel, Action::Noop, None);
        self.floating_rects.push(rect(panel.left, panel.top + TITLEBAR_H,
                                      panel.right, panel.bottom + TITLEBAR_H));
        self.rr(panel, RADIUS_LG, &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)));
        self.text("Tambah ke playlist", &self.f15b.clone(), rect(px + PAD, py + 12.0, px + pw - PAD, py + 40.0), &self.ink(1.0));
        self.text(&track.title, &self.f12.clone(), rect(px + PAD, py + 38.0, px + pw - PAD, py + 60.0), &self.dim(1.0));
        let mut y = py + 68.0;
        let playlists = self.playlists.clone();
        for (i, p) in playlists.iter().enumerate() {
            let r = rect(px + 12.0, y, px + pw - 12.0, y + 40.0);
            if self.hov(r) {
                self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)));
            }
            self.icon("library", r.left + 23.0, (r.top + r.bottom) / 2.0, 18.0, color(INK().0, INK().1, INK().2, 0.85));
            self.text(&p.name, &self.f13b.clone(), rect(r.left + 40.0, r.top, r.right - 72.0, r.bottom), &self.ink(1.0));
            self.text(&format!("{} lagu", p.tracks.len()), &self.f12r.clone(), rect(r.right - 68.0, r.top, r.right - 14.0, r.bottom), &self.dim(1.0));
            self.hit(r, Action::AddTo(i), None);
            y += 44.0;
        }
        let r = rect(px + 12.0, y, px + pw - 12.0, y + 40.0);
        if self.hov(r) {
            self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14)));
        }
        self.icon("plus", r.left + 23.0, (r.top + r.bottom) / 2.0, 18.0, color(TURQ().0, TURQ().1, TURQ().2, 1.0));
        self.text("Playlist baru", &self.f13b.clone(), rect(r.left + 40.0, r.top, r.right - 14.0, r.bottom), &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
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
        self.fill(rect(0.0, 0.0, w, h), &self.brush(color(BG().0, BG().1, BG().2, 0.78)));
        self.hit(rect(0.0, -TITLEBAR_H, w, h), Action::AuthClose, None);
        let pw = 520.0f32.min(w - 32.0);
        let ph = 380.0f32.min(h - 32.0);
        let px = (w - pw) / 2.0;
        let py = ((h - ph) / 2.0).max(16.0);
        let panel = rect(px, py, px + pw, py + ph);
        self.rr(panel, RADIUS_LG, &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)));
        self.hit(panel, Action::Noop, None);
        self.floating_rects.push(rect(panel.left, panel.top + TITLEBAR_H,
                                      panel.right, panel.bottom + TITLEBAR_H));
        self.text("Login YouTube (opsional)", &self.f15b.clone(), rect(px + PAD, py + 14.0, px + pw - PAD, py + 42.0), &self.ink(1.0));
        let info = "Mode tamu tetap full tanpa login. Login membuka Home personal, playlist YouTube Music, lagu disukai, dan riwayat.\n\nCara simpel: klik \u{201c}Login dengan Google\u{201d}, jendela Google kebuka, login kayak biasa, beres.\n\nKalau Google nolak jendela itu: buka music.youtube.com di browser biasa, login, salin cookie sesinya (yang ada SAPISID-nya), tempel di kotak bawah.";
        self.text(info, &self.f11wrap.clone(), rect(px + PAD, py + 44.0, px + pw - PAD, py + 170.0), &self.dim(1.0));
        let google_r = rect(px + PAD, py + 178.0, px + pw - PAD, py + 222.0);
        self.rr(google_r, RADIUS, &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
        self.text(if self.auth_busy { "Jendela login kebuka…" } else { "Login dengan Google" }, &self.f13bc.clone(), google_r, &self.brush(on_fill_c(SAND(), 1.0)));
        self.hit(google_r, Action::AuthOpen, None);
        let y = py + 238.0;
        self.text("Cookie sesi (cadangan)", &self.f12.clone(), rect(px + PAD, y, px + pw - PAD, y + 18.0), &self.dim(1.0));
        let box_r = rect(px + PAD, y + 20.0, px + pw - PAD, y + 60.0);
        self.rr(box_r, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        if self.auth_focus {
            unsafe {
                let _ = self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: box_r, radiusX: RADIUS * self.radius_factor, radiusY: RADIUS * self.radius_factor },
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.9)),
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
        self.rr(save_r, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        self.text("Simpan cookie", &self.f13bc.clone(), save_r, &self.ink(1.0));
        self.hit(save_r, Action::AuthCookieSave, None);
        let browser_r = rect(save_r.right + 12.0, py + ph - 60.0, px + pw - PAD - 116.0, py + ph - 16.0);
        self.rr(browser_r, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        self.text("Buka di browser", &self.f13bc.clone(), browser_r, &self.ink(1.0));
        self.hit(browser_r, Action::AuthBrowser, None);
        let close_r = rect(browser_r.right + 12.0, py + ph - 60.0, px + pw - PAD, py + ph - 16.0);
        self.rr(close_r, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        self.text("Nanti saja", &self.f13bc.clone(), close_r, &self.ink(1.0));
        self.hit(close_r, Action::AuthClose, None);
    }

    fn draw_search_local(&mut self, x: f32, w: f32, h: f32) {
        let top = PAD;
        match self.tab {
            Tab::YouTube => {
                let box_r = rect(x + PAD, top, x + w - PAD - 52.0, top + 44.0);
                self.rr(box_r, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
                if self.search_focus {
                    unsafe {
                        let _ = self.target.DrawRoundedRectangle(
                            &D2D1_ROUNDED_RECT { rect: box_r, radiusX: RADIUS * self.radius_factor, radiusY: RADIUS * self.radius_factor },
                            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.9)),
                            1.4,
                            None,
                        );
                    }
                }
                self.icon("magnifying-glass", box_r.left + 24.0, (box_r.top + box_r.bottom) / 2.0, 20.0, color(DIM().0, DIM().1, DIM().2, 1.0));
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
                self.rr(go, RADIUS, &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
                self.icon("magnifying-glass", (go.left + go.right) / 2.0, (go.top + go.bottom) / 2.0, 20.0, on_fill_c(SAND(), 1.0));
                self.hit(go, Action::SearchGo, Some("Cari"));
            }
            _ => {
                let label = self
                    .local_folder
                    .clone()
                    .unwrap_or_else(|| "Belum ada folder dipilih".into());
                let box_r = rect(x + PAD, top, x + w - PAD - 104.0, top + 44.0);
                self.rr(box_r, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
                self.icon("folder-open", box_r.left + 24.0, (box_r.top + box_r.bottom) / 2.0, 20.0, color(DIM().0, DIM().1, DIM().2, 1.0));
                self.text(&label, &self.f13.clone(), rect(box_r.left + 44.0, box_r.top, box_r.right - 12.0, box_r.bottom), &self.ink(0.95));
                let b1 = rect(box_r.right + 8.0, top, box_r.right + 52.0, top + 44.0);
                self.rr(b1, RADIUS, &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
                self.icon("folder-open", (b1.left + b1.right) / 2.0, (b1.top + b1.bottom) / 2.0, 20.0, on_fill_c(SAND(), 1.0));
                self.hit(b1, Action::PickFolder, Some("Buka folder"));
                let b2 = rect(b1.right + 8.0, top, x + w - PAD, top + 44.0);
                self.rr(b2, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
                self.icon("plus", (b2.left + b2.right) / 2.0, (b2.top + b2.bottom) / 2.0, 20.0, color(INK().0, INK().1, INK().2, 1.0));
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
                // Explore kategori (APK v31): kartu cover playlist
                // asli dari Home + gradient, klik = cari mood itu.
                // Cover kosong = gradient jujur, bukan karangan.
                self.text("Jelajah kategori", &self.f15b.clone(), rect(x+PAD, list_top, x+w-PAD, list_top+32.0), &self.ink(1.0));
                let cats: [(&str,&str);8] = [("Bepergian","travel songs"),("Fokus","focus lofi"),("Gaming","gaming hits"),("Senang","feel good happy"),("Olah Raga","workout"),("Pesta","party"),("Romantis","romantic songs"),("Santai","chill relax")];
                let covers: Vec<Option<String>> = self.home_sections.iter()
                    .flat_map(|s| s.playlists.iter().map(|c| Some(c.key())))
                    .chain(self.home_sections.iter().flat_map(|s| s.songs.iter().map(|t| Some(t.key()))))
                    .collect();
                let cols = 4usize;
                let card_w = (w - PAD*2.0 - (cols-1) as f32 * GAP) / cols as f32;
                let card_h = card_w * 0.72;
                for (i,(label,q)) in cats.iter().enumerate() {
                    let cx0 = x + PAD + (i%cols) as f32 * (card_w+GAP);
                    let cy0 = list_top + 40.0 + (i/cols) as f32 * (card_h+GAP);
                    if cy0 + card_h > list_bottom { break; }
                    let r = rect(cx0, cy0, cx0+card_w, cy0+card_h);
                    self.rr(r, RADIUS, &self.brush(color(CARD().0,CARD().1,CARD().2,1.0)));
                    if let Some(Some(k)) = covers.get(i*3) {
                        if let Some(bmp) = self.thumbs_big.get(k).flatten().or_else(|| self.thumbs.get(k).flatten()) {
                            self.cover_rounded(&bmp, r, 1.0, RADIUS);
                        }
                    }
                    self.grad_diag(r, RADIUS, (r.left, r.bottom), (r.right, r.top),
                        &[(0.0, BG(), 0.92), (0.55, BG(), 0.35), (1.0, TURQ(), 0.12)]);
                    if self.hov(r) { self.rr(r, RADIUS, &self.brush(color(TURQ().0,TURQ().1,TURQ().2,0.12))); }
                    self.text(label, &self.f13b.clone(), rect(r.left+14.0, r.bottom-36.0, r.right-12.0, r.bottom-10.0), &self.ink(1.0));
                    self.hit(r, Action::Mood(q), None);
                }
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
        // Cover FLUID ikut lebar panel (Mr Wan 21:54 WIB: panel
        // di-drag melebar tapi cover fixed 248, gap kanan
        // besar). Lebar = isi panel penuh padding rata,
        // dibatasi anggaran tinggi biar judul+Next+Credits
        // tetap muat; kalau kena batas tinggi cover di-TENGAH
        // horizontal (padding kiri=kanan), bukan nempel kiri.
        let budget_h = (bottom - 52.0 - 78.0 - 100.0 - 140.0).max(120.0);
        let cov_w = (w - PAD * 2.0).min(budget_h).max(120.0);
        let cov_x = x + (w - cov_w) / 2.0;
        let cov = rect(cov_x, 52.0, cov_x + cov_w, 52.0 + cov_w);
        self.rr(cov, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        match &self.cover_bmp {
            Some(bmp) => self.cover_rounded(bmp, cov, 1.0, RADIUS),
            None => self.icon("music-notes", (cov.left + cov.right) / 2.0, (cov.top + cov.bottom) / 2.0, 48.0, color(DIM().0, DIM().1, DIM().2, 0.8)),
        }
        let (title, artist, album) = match &track {
            Some(t) => (t.title.clone(), t.artist.clone(), t.album.clone()),
            None => ("Belum ada lagu".into(), "Pilih dari Home".into(), String::new()),
        };
        let mut y = cov.bottom + 16.0;
        self.text(&title, &self.f15b.clone(), rect(x + PAD, y, x + w - PAD - 84.0, y + 26.0), &self.ink(1.0));
        self.icon_btn(x + w - PAD - 58.0, y + 13.0, 36.0, "plus", 20.0, color(INK().0, INK().1, INK().2, 0.9), Action::AddCurrent, "Tambah ke playlist");
        self.icon_btn(x + w - PAD - 18.0, y + 13.0, 36.0, "share-network", 20.0, color(INK().0, INK().1, INK().2, 0.9), Action::ShareCurrent, "Bagikan link");
        y += 26.0;
        self.text(&artist, &self.f12.clone(), rect(x + PAD, y, x + w - PAD, y + 22.0), &self.dim(1.0));
        y += 36.0;
        // Next in queue dari antrean asli.
        let next = self.queue.current_index().and_then(|i| self.queue.tracks.get(i + 1)).cloned();
        let card = rect(x + PAD, y, x + w - PAD, y + 84.0);
        self.rr(card, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 0.65)));
        self.text("Next in queue", &self.f13b.clone(), rect(card.left + 16.0, card.top + 12.0, card.right - 16.0, card.top + 34.0), &self.ink(1.0));
        match &next {
            Some(t) => {
                self.text(&t.title, &self.f13b.clone(), rect(card.left + 16.0, card.top + 36.0, card.right - 16.0, card.top + 56.0), &self.ink(0.95));
                self.text(&t.artist, &self.f12.clone(), rect(card.left + 16.0, card.top + 56.0, card.right - 16.0, card.bottom - 8.0), &self.dim(1.0));
            }
            None => {
                self.text("Antrean habis sesudah lagu ini.", &self.f12.clone(), rect(card.left + 16.0, card.top + 40.0, card.right - 16.0, card.bottom - 8.0), &self.dim(1.0));
            }
        }
        // Open queue: panel antrean penuh (adaptasi Resona).
        let oq = rect(card.right - 108.0, card.top + 12.0, card.right - 16.0, card.top + 40.0);
        self.rr(oq, RADIUS_SM, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.16)));
        self.text("Open queue", &self.f12c.clone(), oq, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
        self.hit(oq, Action::QueueToggle, Some("Lihat antrean penuh"));
        y += 100.0;
        // Credits: HANYA data asli track (judul/artis/album/
        // durasi/sumber). Audience/plays/tanggal tidak ada di
        // innertube Oasis, tidak dikarang.
        if y + 140.0 < bottom {
            let card = rect(x + PAD, y, x + w - PAD, y + 124.0);
            self.rr(card, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 0.65)));
            self.text("Credits", &self.f13b.clone(), rect(card.left + 16.0, card.top + 12.0, card.right - 16.0, card.top + 34.0), &self.ink(1.0));
            let (dur_s, src_s) = match &track {
                Some(t) => (oasis::fmt_dur(t.duration_sec), match &t.source {
                    Source::YouTube { .. } => "YouTube Music",
                    Source::Local { .. } => "File lokal",
                }),
                None => ("--:--".into(), "-"),
            };
            let rows = [("Judul", title.clone()), ("Artis", artist.clone()),
                        ("Album", if album.is_empty() { "-".into() } else { album.clone() }),
                        ("Durasi", dur_s), ("Sumber", src_s.into())];
            for (i, (k, v)) in rows.iter().enumerate() {
                let ry = card.top + 38.0 + i as f32 * 17.0;
                self.text(k, &self.f12.clone(), rect(card.left + 16.0, ry, card.left + 76.0, ry + 17.0), &self.dim(1.0));
                self.text(v, &self.f12.clone(), rect(card.left + 80.0, ry, card.right - 16.0, ry + 17.0), &self.ink(0.95));
            }
            y += 140.0;
        }
        // About: hanya data yang beneran ada (album), tidak invent.
        if y + 90.0 < bottom {
            let card = rect(x + PAD, y, x + w - PAD, (y + 110.0).min(bottom - 8.0));
            self.rr(card, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 0.65)));
            self.text("About the artist", &self.f13b.clone(), rect(card.left + 14.0, card.top + 10.0, card.right - 14.0, card.top + 32.0), &self.ink(1.0));
            let about = if album.is_empty() {
                format!("{artist}. Info artis belum tersedia di Oasis.")
            } else {
                format!("{artist} — album {album}.")
            };
            self.text(&about, &self.f11wrap.clone(), rect(card.left + 14.0, card.top + 38.0, card.right - 14.0, card.bottom - 10.0), &self.dim(1.0));
        }
    }

    /// Pill bahasa terjemahan (APK v28 header lirik): label
    /// bahasa/Mati + chevron, bukan ikon universal jadi label
    /// terlihat memang wajib. Klik buka menu floating.
    /// Balik lebar pill buat penempatan kanan.
    fn translate_pill_w(&self) -> f32 {
        let label = if self.lyric_translate { self.lyric_translate_lang.as_str() } else { "Mati" };
        self.text_w(label, &self.f13b.clone()) + 48.0
    }
    fn draw_translate_pill(&mut self, x: f32, y: f32) {
        let label = if self.lyric_translate {
            self.lyric_translate_lang.clone()
        } else {
            "Mati".to_string()
        };
        let pw = self.translate_pill_w();
        let r = rect(x, y, x + pw, y + 36.0);
        self.rr(r, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 0.92)));
        if self.hov(r) {
            self.rr(r, RADIUS, &self.brush(color(INK().0, INK().1, INK().2, 0.10)));
        }
        let col = if self.lyric_translate {
            color(TURQ().0, TURQ().1, TURQ().2, 1.0)
        } else {
            color(DIM().0, DIM().1, DIM().2, 1.0)
        };
        self.text(&label, &self.f13b.clone(),
                  rect(r.left + 14.0, r.top, r.right - 26.0, r.bottom), &self.brush(col));
        self.text("\u{25be}", &self.f13bc.clone(),
                  rect(r.right - 26.0, r.top, r.right - 4.0, r.bottom),
                  &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
        self.hit(r, Action::TranslateMenu, Some("Terjemahan lirik"));
    }

    /// Menu bahasa terjemahan: Mati + 9 bahasa APK, floating
    /// auto-hide klik luar/Esc (backdrop pola draw::floating),
    /// tanda aktif check pasir, satu menu saja.
    fn draw_translate_menu(&mut self, w: f32, ch: f32) {
        let row_h = 40.0f32.min(((ch - 64.0) / 10.0).max(28.0));
        let panel_w = 232.0;
        let panel_h = 40.0 + 10.0 * row_h + 8.0;
        let (ax, ay) = self.translate_menu_xy;
        let px = ax.clamp(8.0, (w - panel_w - 8.0).max(8.0));
        let py = (ay + 6.0).clamp(8.0, (ch - panel_h - 8.0).max(8.0));
        let panel = rect(px, py, px + panel_w, py + panel_h);
        self.floating(w, ch, panel, Action::TranslateMenu);
        self.rr(panel, RADIUS_LG, &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)));
        unsafe { let _ = self.target.DrawRoundedRectangle(
            &D2D1_ROUNDED_RECT { rect: panel, radiusX: RADIUS_LG * self.radius_factor, radiusY: RADIUS_LG * self.radius_factor },
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.25)), 1.0, None); }
        self.text("Terjemahan lirik", &self.f13b.clone(),
                  rect(panel.left + 16.0, panel.top + 6.0, panel.right - 16.0, panel.top + 38.0),
                  &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
        for i in 0..10u8 {
            let (label, desc, active) = if i == 0 {
                ("Mati", "Lirik asli saja", !self.lyric_translate)
            } else {
                let (l, _) = oasis::translate::LANGS[(i - 1) as usize];
                (l, "", self.lyric_translate && self.lyric_translate_lang == l)
            };
            let r = rect(panel.left + 6.0, panel.top + 40.0 + i as f32 * row_h,
                         panel.right - 6.0, panel.top + 40.0 + (i as f32 + 1.0) * row_h);
            if active {
                self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.20)));
                self.icon("check", r.right - 20.0, (r.top + r.bottom) / 2.0, 16.0,
                          color(SAND().0, SAND().1, SAND().2, 1.0));
            } else if self.hov(r) {
                self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.08)));
            }
            self.text(label, &self.f13b.clone(),
                      rect(r.left + 14.0, r.top, r.right - 36.0, r.bottom), &self.ink(1.0));
            if !desc.is_empty() {
                let dw = self.text_w(label, &self.f13b.clone());
                self.text(desc, &self.f12.clone(),
                          rect(r.left + 22.0 + dw, r.top, r.right - 36.0, r.bottom), &self.dim(1.0));
            }
            self.hit(r, Action::TranslatePick(i), None);
        }
    }

    fn draw_lyrics(&mut self, x: f32, w: f32, h: f32) {
        self.fill(rect(x, 0.0, x + w, h - NOWBAR_H), &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)));
        let pill_w = self.translate_pill_w();
        self.text("Lirik", &self.f15b.clone(), rect(x + PAD, 16.0, x + w - PAD - pill_w - 8.0, 44.0), &self.ink(1.0));
        self.draw_translate_pill(x + w - PAD - pill_w, 10.0);
        // Search di dalam lirik (Mr Wan 17:58 WIB): kotak cari +
        // hitungan hasil + lompat prev/next + bersihkan.
        let matches = self.lyrics_matches();
        let box_r = rect(x + PAD, 48.0, x + w - PAD - 116.0, 88.0);
        self.rr(box_r, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        if self.lyrics_search_focus {
            unsafe {
                let _ = self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: box_r, radiusX: RADIUS * self.radius_factor, radiusY: RADIUS * self.radius_factor },
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.9)), 1.4, None);
            }
        }
        self.icon("magnifying-glass", box_r.left + 22.0, (box_r.top + box_r.bottom) / 2.0, 18.0,
                  color(DIM().0, DIM().1, DIM().2, 1.0));
        let shown = if self.lyrics_query.is_empty() {
            "Cari di lirik…".to_string()
        } else {
            self.lyrics_query.clone()
        };
        let brush = if self.lyrics_query.is_empty() { self.dim(0.8) } else { self.ink(1.0) };
        self.text(&shown, &self.f13.clone(),
                  rect(box_r.left + 40.0, box_r.top, box_r.right - 30.0, box_r.bottom), &brush);
        if self.lyrics_search_focus && self.caret_on {
            let tw = self.text_w(&self.lyrics_query.clone(), &self.f13.clone());
            let cx = (box_r.left + 40.0 + tw + 2.0).min(box_r.right - 28.0);
            self.fill(rect(cx, box_r.top + 10.0, cx + 1.6, box_r.bottom - 10.0), &self.ink(1.0));
        }
        self.hit(box_r, Action::LyricsSearchBox, Some("Cari di lirik (Ctrl+F)"));
        if !self.lyrics_query.is_empty() {
            let clr = rect(box_r.right - 30.0, box_r.top + 5.0, box_r.right - 2.0, box_r.bottom - 5.0);
            self.icon("x", (clr.left + clr.right) / 2.0, (clr.top + clr.bottom) / 2.0, 14.0,
                      color(DIM().0, DIM().1, DIM().2, 1.0));
            self.hit(clr, Action::LyricsSearchClear, Some("Bersihkan pencarian"));
        }
        // Hitungan + prev/next (glyph panah polos, tooltip jelas).
        let count = if self.lyrics_query.trim().is_empty() {
            String::new()
        } else if matches.is_empty() {
            "0 hasil".to_string()
        } else {
            format!("{}/{}", self.lyrics_match.min(matches.len() - 1) + 1, matches.len())
        };
        self.text(&count, &self.f12c.clone(),
                  rect(box_r.right + 4.0, 48.0, box_r.right + 52.0, 88.0), &self.dim(1.0));
        for (i, (glyph, act, tip)) in [
            ("↑", Action::LyricsSearchPrev, "Hasil sebelumnya"),
            ("↓", Action::LyricsSearchNext, "Hasil berikutnya"),
        ].iter().enumerate() {
            let br = rect(box_r.right + 52.0 + i as f32 * 32.0, 52.0,
                          box_r.right + 52.0 + (i as f32 + 1.0) * 32.0, 84.0);
            self.rr(br, RADIUS_SM, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
            self.text(glyph, &self.f13bc.clone(), br, &self.ink(0.95));
            self.hit(br, *act, Some(tip));
        }
        // Area lirik di bawah search. Baris aktif MIDDLE
        // VERTIKAL: tepat tengah tinggi area, ruang atas-bawah
        // seimbang; scroll negatif diizinkan supaya baris
        // pertama/terakhir juga bisa tengah (18:00 WIB).
        let top = 104.0;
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
        // Status terjemahan jujur (loading/aktif/gagal/sudah
        // bahasa tujuan) di strip yang sama dengan catatan
        // lirik polos; status terjemahan menang kalau ada.
        if !self.translation_status.is_empty() {
            let st = self.translation_status.clone();
            let col = if st.starts_with("Terjemahan aktif") {
                color(TURQ().0, TURQ().1, TURQ().2, 0.95)
            } else {
                color(DIM().0, DIM().1, DIM().2, 0.95)
            };
            self.text(&st, &self.f12c.clone(),
                      rect(x + PAD, 88.0, x + w - PAD, 104.0), &self.brush(col));
        } else if !synced {
            self.text("Lirik polos (tidak sinkron per baris)", &self.f12c.clone(),
                      rect(x + PAD, 88.0, x + w - PAD, 104.0), &self.dim(0.9));
        }
        let active = oasis::lrc::active_line(&self.lyrics.as_ref().unwrap().lines, self.pos_sec);
        // Tinggi per baris: wrap 2-3 baris dapat tinggi dobel,
        // pill tidak motong teks (screenshot 20:29 WIB).
        let heights = self.lyric_heights(w);
        let offsets: Vec<f32> = heights.iter().scan(0.0, |acc, hh| {
            let o = *acc; *acc += hh; Some(o)
        }).collect();
        let view_h = bottom - top;
        let first_h = heights.first().copied().unwrap_or(34.0);
        let last_off = offsets.last().copied().unwrap_or(0.0);
        let last_h = heights.last().copied().unwrap_or(34.0);
        let min_scroll = -view_h / 2.0 + first_h / 2.0;
        let max_scroll = last_off - view_h / 2.0 + last_h / 2.0;
        if self.playing && self.lyrics_auto && self.lyrics_query.trim().is_empty() {
            if let Some(a) = active {
                let target = offsets[a] - view_h / 2.0 + heights[a] / 2.0;
                self.lyrics_scroll += (target - self.lyrics_scroll) * 0.18;
            }
        }
        self.lyrics_scroll = self.lyrics_scroll.clamp(min_scroll, max_scroll.max(min_scroll));
        let cur_match_line = matches.get(self.lyrics_match).copied();
        unsafe {
            self.target.PushAxisAlignedClip(
                &rect(x, top, x + w, bottom),
                windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
        }
        for i in 0..line_count {
            let line_h = heights[i];
            let y = top + offsets[i] - self.lyrics_scroll;
            if y + line_h < top || y > bottom {
                continue;
            }
            let raw_text = self.lyrics.as_ref().unwrap().lines[i].text.clone();
            let line_text = if self.romanization { oasis::romanize::romanize(&raw_text) } else { raw_text };
            let is_active = active == Some(i);
            let is_match = matches.contains(&i);
            let is_cur_match = cur_match_line == Some(i);
            // Highlight RATA TENGAH (Mr Wan 20:11 WIB): pill
            // memeluk teks, padding kiri=kanan 16, pusat pill
            // = pusat panel = pusat teks. Dulu pill lebar
            // penuh, teks pendek di tengah kelihatan tidak rata.
            let hl_text = if line_text.is_empty() { "♪" } else { &line_text };
            let hl_fmt = if is_active { self.f16bcwrap.clone() } else { self.f14cwrap.clone() };
            let hl_w = (self.text_w(hl_text, &hl_fmt) + 32.0).min(w - PAD * 2.0);
            let hl_cx = x + w / 2.0;
            // Pill MEMELUK teks (Mr Wan 21:37 WIB): tinggi dari
            // jumlah baris wrap terukur + padding atas=bawah 6,
            // teks tengah vertikal pill. Dulu pill setinggi
            // slot baris, teks nempel atas (format wrap NEAR).
            let avail = (w - PAD * 2.0 - 16.0).max(80.0);
            let rows = (self.text_w(hl_text, &hl_fmt) / avail).ceil().clamp(1.0, 3.0);
            let pill_h = rows * 20.0 + 12.0;
            // Terjemahan di bawah asli sejajar waktu (APK
            // v28): slot ekstra dihitung lyric_heights, pill
            // asli tengah di sisa slot di atas terjemahan.
            let trans = self.translation_line(i).map(|s| s.to_string());
            let show_trans = oasis::translate::show_line(&line_text, trans.as_deref());
            let extra = if show_trans {
                let test = trans.as_deref().unwrap_or("").chars().count() as f32 * 6.4;
                24.0 * (test / avail).ceil().clamp(1.0, 2.0)
            } else {
                0.0
            };
            let pill_y = y + ((line_h - extra) - pill_h) / 2.0;
            let hl_r = rect(hl_cx - hl_w / 2.0, pill_y, hl_cx + hl_w / 2.0, pill_y + pill_h);
            if is_match {
                self.rr(hl_r, RADIUS_SM,
                        &self.brush(color(TURQ().0, TURQ().1, TURQ().2, if is_cur_match { 0.30 } else { 0.15 })));
            }
            // Gaya highlight dari Settings: 0 stabilo pill
            // pasir, 1 huruf kontras tanpa blok, 2 mati
            // (baris aktif sama kayak baris lain).
            if is_active && self.lyrics_highlight == 0 {
                self.rr(hl_r, RADIUS_SM,
                        &self.brush(color(SAND().0, SAND().1, SAND().2, 0.14)));
            }
            if is_cur_match {
                unsafe {
                    let _ = self.target.DrawRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: hl_r,
                            radiusX: RADIUS_SM * self.radius_factor,
                            radiusY: RADIUS_SM * self.radius_factor,
                        },
                        &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.95)), 1.4, None);
                }
            }
            // Teks RATA TENGAH horizontal (17:58 WIB).
            let (fmt, brush) = if is_active && self.lyrics_highlight != 2 {
                (self.f16bcwrap.clone(), self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)))
            } else if is_match {
                (self.f14cwrap.clone(), self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)))
            } else if active.map(|a| i < a).unwrap_or(false) {
                (self.f14cwrap.clone(), self.dim(0.45))
            } else {
                (self.f14cwrap.clone(), self.dim(0.85))
            };
            let text = if line_text.is_empty() { "♪" } else { &line_text };
            self.text(text, &fmt, rect(x + PAD + 8.0, pill_y + 6.0, x + w - PAD - 8.0, pill_y + pill_h - 6.0), &brush);
            if show_trans {
                // Turquoise di bawah asli, rata tengah sama
                // (APK: aktif TURQ(), lain abu-turquoise).
                let tcol = if is_active {
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0)
                } else {
                    color(0.37, 0.49, 0.52, 1.0)
                };
                self.text(trans.as_deref().unwrap_or(""), &self.f12cwrap.clone(),
                          rect(x + PAD + 8.0, y + line_h - extra, x + w - PAD - 8.0, y + line_h),
                          &self.brush(tcol));
            }
            if synced {
                self.hit(rect(x + PAD, y, x + w - PAD, y + line_h),
                         Action::LyricsLine(i), Some("Lompat ke baris ini"));
            }
        }
        unsafe { self.target.PopAxisAlignedClip() };
        if !self.lyrics_query.trim().is_empty() && matches.is_empty() {
            self.text("Tidak ketemu di lirik ini.", &self.f12c.clone(),
                      rect(x + PAD, bottom - 28.0, x + w - PAD, bottom), &self.dim(1.0));
        }
    }

    fn draw_nowbar(&mut self, w: f32, h: f32) {
        let y = h - NOWBAR_H - 8.0;
        self.rr(rect(8.0, y, w - 8.0, h - 8.0), RADIUS_LG, &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)));
        unsafe { let _ = self.target.DrawRoundedRectangle(
            &D2D1_ROUNDED_RECT { rect: rect(8.0, y, w - 8.0, h - 8.0), radiusX: RADIUS_LG * self.radius_factor, radiusY: RADIUS_LG * self.radius_factor },
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14)), 1.0, None); }
        let track = self.current_track();
        // Grup kiri cover+judul/artis (Mr Wan 20:04 WIB:
        // "kyk nempel doang"): wadah halus satu grup, padding
        // Mr Wan 21:10 WIB: bg wadah kiri DIHAPUS, cover +
        // judul + artis langsung di player bar tanpa panel
        // bersarang. Geometri: tepi bar kiri x8, pad kiri 16
        // (= pad kanan grup volume), cover 52 di x24,
        // atas-bawah (84-52)/2 = 16 rata, gap cover-teks 14,
        // blok teks judul 24 + artis 20 pusat y+42 = pusat
        // cover = pusat bar.
        let cov = rect(24.0, y + 16.0, 76.0, y + 68.0);
        self.rr(cov, RADIUS_SM, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        match &self.cover_bmp {
            Some(bmp) => self.cover_rounded(bmp, cov, 1.0, RADIUS_SM),
            None => {
                self.icon("music-notes", (cov.left + cov.right) / 2.0, (cov.top + cov.bottom) / 2.0, 26.0, color(DIM().0, DIM().1, DIM().2, 0.75));
            }
        }
        let (title, artist) = match &track {
            Some(t) => (t.title.clone(), t.artist.clone()),
            None => ("Belum ada lagu".into(), "Pilih dari daftar".into()),
        };
        self.text(&title, &self.f13b.clone(), rect(cov.right + 14.0, y + 20.0, cov.right + 214.0, y + 44.0), &self.ink(1.0));
        self.text(&artist, &self.f12.clone(), rect(cov.right + 14.0, y + 44.0, cov.right + 214.0, y + 64.0), &self.dim(1.0));
        // Kontrol tengah.
        let cx = w / 2.0;
        let cy = y + 32.0;
        let shuffle_c = if self.queue.shuffle { color(TURQ().0, TURQ().1, TURQ().2, 1.0) } else { color(DIM().0, DIM().1, DIM().2, 1.0) };
        self.icon_btn(cx - 112.0, cy, 36.0, "shuffle", 20.0, shuffle_c, Action::Shuffle, "Shuffle");
        self.icon_btn(cx - 60.0, cy, 40.0, "skip-back", 24.0, color(INK().0, INK().1, INK().2, 1.0), Action::Prev, "Sebelumnya");
        // Play/pause lingkaran pasir (aksen play Oasis).
        let play_r = rect(cx - 24.0, cy - 24.0, cx + 24.0, cy + 24.0);
        self.circle(cx, cy, 22.0, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
        if self.hov(play_r) {
            self.circle(cx, cy, 24.0, &self.brush(color(INK().0, INK().1, INK().2, 0.18)));
        }
        self.icon(if self.playing { "pause" } else { "play" }, cx, cy, 24.0, color(BG().0, BG().1, BG().2, 1.0));
        self.hit(play_r, Action::PlayPause, Some(if self.playing { "Pause" } else { "Play" }));
        self.icon_btn(cx + 60.0, cy, 40.0, "skip-forward", 24.0, color(INK().0, INK().1, INK().2, 1.0), Action::Next, "Berikutnya");
        let repeat_c = if self.queue.repeat != Repeat::Off { color(TURQ().0, TURQ().1, TURQ().2, 1.0) } else { color(DIM().0, DIM().1, DIM().2, 1.0) };
        self.icon_btn(cx + 112.0, cy, 36.0, "repeat", 20.0, repeat_c, Action::Repeat, "Repeat");
        if self.queue.repeat == Repeat::One {
            self.circle(cx + 124.0, cy - 12.0, 7.0, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
            self.text("1", &self.f11.clone(), rect(cx + 117.0, cy - 19.0, cx + 131.0, cy - 5.0), &self.ink(1.0));
        }
        // Seek bar.
        let dur = self.duration();
        let seek = rect(cx - 260.0, y + 62.0, cx + 260.0, y + 74.0);
        let ratio = if dur > 0.0 { (self.pos_sec / dur).clamp(0.0, 1.0) as f32 } else { 0.0 };
        self.draw_seek(rect(seek.left, seek.top - 8.0, seek.right, seek.bottom + 8.0), ratio);
        self.hit(seek, Action::Seek, None);
        self.text(&oasis::fmt_dur(self.pos_sec), &self.f11.clone(), rect(seek.left - 52.0, seek.top - 4.0, seek.left - 8.0, seek.bottom + 4.0), &self.dim(1.0));
        self.text(&oasis::fmt_dur(dur), &self.f11.clone(), rect(seek.right + 8.0, seek.top - 4.0, seek.right + 52.0, seek.bottom + 4.0), &self.dim(1.0));
        // Kanan: SATU grup terukur, gap VISUAL satu token 16
        // (Mr Wan 20:03 WIB: gap quotes-volume-slider-tepi
        // tidak rata). Dulu gap dihitung dari box hit 36 yang
        // tidak kelihatan: visual quotes->speaker 25,4,
        // speaker->slider 17, slider->tepi bar 8. Sekarang
        // dihitung dari glyph yang kelihatan (quotes 23px
        // glyph 19,2 lebar, speaker 20px glyph 18,1):
        // quotes |16| speaker |16| slider 96 |16| tepi bar.
        // Cover kiri juga pad 16 dari tepi bar. Ikon quotes
        // DIPERTAHANKAN (ACC Mr Wan), ukuran optik 23.
        // Grup kanan INTI saja (Mr Wan 22:39 WIB: ikon kanan
        // numpuk). Sekunder (tambah playlist, antrean, sleep,
        // mini, fullscreen) pindah ke menu titik-tiga
        // BERLABEL. Sisa: hati, lirik, titik-tiga, volume.
        // Pitch 44 lega rata, slider 96.
        let bar_right = w - 8.0;
        let slider_w = 96.0;
        let slider_right = bar_right - 16.0;
        let slider_left = slider_right - slider_w;
        let vol_cx = slider_left - 8.0 - 9.0;
        let group_right = slider_right;
        let lyrics_c = if self.lyrics_open { color(TURQ().0, TURQ().1, TURQ().2, 1.0) } else { color(INK().0, INK().1, INK().2, 0.9) };
        let cy_r = y + 42.0;
        let dots_cx = vol_cx - 44.0;
        let dots_c = if self.more_menu { color(TURQ().0, TURQ().1, TURQ().2, 1.0) } else { color(INK().0, INK().1, INK().2, 0.9) };
        self.icon_btn(dots_cx, cy_r, 40.0, "dots-three", 22.0, dots_c,
                      Action::MoreMenu, "Menu lainnya");
        let lyrics_cx = dots_cx - 44.0;
        self.icon_btn(lyrics_cx, cy_r, 40.0, "quotes", 24.0, lyrics_c, Action::LyricsToggle, "Lirik");
        let heart_cx = lyrics_cx - 44.0;
        // Hati OUTLINE saat belum disukai, FILL penuh pasir
        // saat disukai (Mr Wan 22:39 WIB: bukan ganti warna
        // doang). Toggle masuk/keluar Lagu Disukai persisten
        // (save_settings di handler LikeCurrent).
        let liked = track.as_ref().map_or(false, |t| self.is_liked(t));
        if liked {
            self.icon_btn(heart_cx, cy_r, 40.0, "heart-fill", 21.0,
                          color(SAND().0, SAND().1, SAND().2, 1.0),
                          Action::LikeCurrent, "Keluarkan dari Lagu Disukai");
        } else {
            self.icon_btn(heart_cx, cy_r, 40.0, "heart-outline", 21.0,
                          color(INK().0, INK().1, INK().2, 0.9),
                          Action::LikeCurrent, "Suka lagu ini");
        }
        let vol_icon = if self.volume <= 0.01 { "speaker-slash" } else { "speaker-high" };
        self.icon_btn(vol_cx, cy_r, 36.0, vol_icon, 20.0, color(INK().0, INK().1, INK().2, 1.0), Action::Mute, "Volume");
        let vol = rect(slider_left + 6.0, cy_r - 6.0, group_right - 6.0, cy_r + 6.0);
        self.rr(rect(vol.left, vol.top + 4.0, vol.right, vol.top + 8.0), 2.0, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.20)));
        self.rr(rect(vol.left, vol.top + 4.0, vol.left + (vol.right - vol.left) * self.volume, vol.top + 8.0), 2.0, &self.ink(0.95));
        self.circle(vol.left + (vol.right - vol.left) * self.volume, vol.top + 6.0, 6.0, &self.ink(1.0));
        self.hit(vol, Action::Volume, None);
        if self.loading {
            self.text("Memuat…", &self.f12r.clone(), rect(lyrics_cx - 18.0, y + 52.0, group_right, y + 70.0), &self.dim(1.0));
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
            let brush = self.brush(color(TURQ().0, TURQ().1, TURQ().2, alpha));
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

    /// Panel antrean penuh (queue): lagu sekarang + berikutnya,
    /// klik = lompat putar. Overlay kanan di atas panel.
    fn draw_queue_panel(&mut self, w: f32, ch: f32) {
        let pw = 348.0;
        let r = rect(w - pw - 8.0, 8.0, w - 8.0, ch - NOWBAR_H - 16.0);
        self.floating(w, ch, r, Action::QueueToggle);
        self.rr(r, RADIUS_LG, &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)));
        unsafe { let _ = self.target.DrawRoundedRectangle(
            &D2D1_ROUNDED_RECT { rect: r, radiusX: RADIUS_LG * self.radius_factor, radiusY: RADIUS_LG * self.radius_factor },
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.35)), 1.2, None); }
        self.text("Antrean", &self.f15b.clone(), rect(r.left + PAD, r.top + 14.0, r.right - 56.0, r.top + 42.0), &self.ink(1.0));
        self.icon_btn(r.right - 28.0, r.top + 28.0, 36.0, "x", 18.0,
                      color(INK().0, INK().1, INK().2, 0.9), Action::QueueToggle, "Tutup antrean");
        let cur = self.queue.current_index().unwrap_or(0);
        let total = self.queue.tracks.len();
        self.text(&format!("{} lagu, sekarang nomor {}", total, if total == 0 { 0 } else { cur + 1 }),
                  &self.f12.clone(), rect(r.left + PAD, r.top + 42.0, r.right - PAD, r.top + 62.0), &self.dim(1.0));
        if total == 0 {
            self.text("Antrean kosong. Putar lagu dari Home dulu.", &self.f12cwrap.clone(),
                      rect(r.left + PAD, r.top + 90.0, r.right - PAD, r.top + 140.0), &self.dim(1.0));
            return;
        }
        // Tampilkan dari lagu sekarang, maks yang muat.
        let top = r.top + 70.0;
        let rows = (((r.bottom - 12.0 - top) / 52.0).floor() as usize).max(1);
        let start = cur.min(total.saturating_sub(rows));
        for (n, i) in (start..total.min(start + rows)).enumerate() {
            let t = self.queue.tracks[i].clone();
            let row = rect(r.left + 8.0, top + n as f32 * 52.0, r.right - 8.0, top + n as f32 * 52.0 + 48.0);
            if i == cur {
                self.rr(row, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.16)));
            } else if self.hov(row) {
                self.rr(row, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)));
            }
            let th = rect(row.left + 6.0, row.top + 6.0, row.left + 42.0, row.bottom - 6.0);
            self.rr(th, RADIUS_SM, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
            match self.thumbs.get(&t.key()).flatten() {
                Some(bmp) => self.cover_rounded(&bmp, th, 1.0, RADIUS_SM),
                None => self.icon("music-notes", (th.left + th.right) / 2.0, (th.top + th.bottom) / 2.0,
                                  16.0, color(DIM().0, DIM().1, DIM().2, 0.8)),
            }
            let tc = if i == cur { color(TURQ().0, TURQ().1, TURQ().2, 1.0) } else { color(INK().0, INK().1, INK().2, 1.0) };
            self.text(&t.title, &self.f13b.clone(), rect(th.right + 12.0, row.top + 4.0, row.right - 52.0, row.top + 26.0), &self.brush(tc));
            self.text(&t.artist, &self.f12.clone(), rect(th.right + 12.0, row.top + 26.0, row.right - 52.0, row.bottom - 4.0), &self.dim(1.0));
            self.text(&oasis::fmt_dur(t.duration_sec), &self.f12r.clone(),
                      rect(row.right - 52.0, row.top, row.right - 12.0, row.bottom), &self.dim(1.0));
            self.hit(row, Action::QueueJump(i), Some("Putar lagu ini"));
        }
        if start + rows < total {
            self.text(&format!("+{} lagu lagi sesudahnya", total - start - rows), &self.f12c.clone(),
                      rect(r.left + PAD, r.bottom - 30.0, r.right - PAD, r.bottom - 8.0), &self.dim(1.0));
        }
    }


    /// Menu sekunder player bar (Mr Wan 22:39 WIB): ikon
    /// kanan numpuk, yang sekunder pindah sini BERLABEL.
    fn draw_more_menu(&mut self, w: f32, ch: f32) {
        let rows: [(&str, &str, Action); 5] = [
            ("plus", "Tambah ke playlist", Action::AddCurrent),
            ("list-bullets", "Antrean", Action::QueueToggle),
            ("moon", "Sleep timer", Action::SleepMenu),
            ("squares-four", "Mini player", Action::MiniToggle),
            ("arrow-square-out", "Fullscreen", Action::FullscreenToggle),
        ];
        let mw = 240.0;
        let mh = 16.0 + rows.len() as f32 * 44.0;
        let r = rect(w - mw - 16.0, ch - NOWBAR_H - 16.0 - mh, w - 16.0, ch - NOWBAR_H - 16.0);
        self.floating(w, ch, r, Action::MoreMenu);
        self.rr(r, RADIUS_LG, &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)));
        unsafe { let _ = self.target.DrawRoundedRectangle(
            &D2D1_ROUNDED_RECT { rect: r, radiusX: RADIUS_LG * self.radius_factor, radiusY: RADIUS_LG * self.radius_factor },
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.35)), 1.2, None); }
        for (i, (icon, label, action)) in rows.iter().enumerate() {
            let row = rect(r.left + 8.0, r.top + 8.0 + i as f32 * 44.0,
                           r.right - 8.0, r.top + 8.0 + (i as f32 + 1.0) * 44.0);
            if self.hov(row) {
                self.rr(row, RADIUS_SM, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.12)));
            }
            let active = (*action == Action::QueueToggle && self.queue_open)
                || (*action == Action::SleepMenu && self.sleep_until.is_some());
            let c = if active { color(SAND().0, SAND().1, SAND().2, 1.0) }
                    else { color(INK().0, INK().1, INK().2, 0.92) };
            self.icon(icon, row.left + 24.0, (row.top + row.bottom) / 2.0, 20.0, c);
            self.text(label, &self.f13.clone(),
                      rect(row.left + 48.0, row.top, row.right - 12.0, row.bottom),
                      &self.brush(c));
            self.hit(row, *action, None);
        }
    }

    /// Picker output audio: default sistem + device Windows
    /// nyata (speaker/TWS/headset), centang pilihan aktif.
    /// Floating auto-hide klik luar/Esc pola yang sama.
    fn draw_output_menu(&mut self, w: f32, ch: f32) {
        let devices = self.output_devices.clone();
        let rows = devices.len() + 1;
        let mw = 380.0f32.min(w - 32.0);
        let mh = 52.0 + rows as f32 * 44.0 + 8.0;
        let top = (ch - NOWBAR_H - 16.0 - mh).max(8.0);
        let r = rect(w - mw - 16.0, top, w - 16.0, top + mh);
        self.floating(w, ch, r, Action::OutputMenu);
        self.rr(r, RADIUS_LG, &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)));
        unsafe { let _ = self.target.DrawRoundedRectangle(
            &D2D1_ROUNDED_RECT { rect: r, radiusX: RADIUS_LG * self.radius_factor, radiusY: RADIUS_LG * self.radius_factor },
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.35)), 1.2, None); }
        self.icon("speaker-high", r.left + 28.0, r.top + 26.0, 18.0, color(SAND().0, SAND().1, SAND().2, 1.0));
        self.text("Output suara", &self.f13b.clone(), rect(r.left + 46.0, r.top + 10.0, r.right - 12.0, r.top + 42.0), &self.ink(1.0));
        // Baris 0: default sistem. Berikutnya device nyata.
        for i in 0..rows {
            let row = rect(r.left + 8.0, r.top + 52.0 + i as f32 * 44.0,
                           r.right - 8.0, r.top + 52.0 + (i as f32 + 1.0) * 44.0);
            let (label, sub, active, pick) = if i == 0 {
                ("Default sistem".to_string(), "Ikut pengaturan Windows".to_string(),
                 self.audio_output.is_none(), -1i32)
            } else {
                let d = &devices[i - 1];
                (d.name.clone(),
                 if d.is_default { "Default Windows sekarang".into() } else { String::new() },
                 self.audio_output.as_deref() == Some(d.id.as_str()),
                 (i - 1) as i32)
            };
            if self.hov(row) || active {
                self.rr(row, RADIUS_SM, &self.brush(color(TURQ().0, TURQ().1, TURQ().2,
                    if active { 0.16 } else { 0.10 })));
            }
            if active {
                self.icon("check", row.left + 22.0, (row.top + row.bottom) / 2.0, 16.0,
                          color(SAND().0, SAND().1, SAND().2, 1.0));
            }
            self.text(&label, &self.f13.clone(),
                      rect(row.left + 44.0, row.top + 4.0, row.right - 12.0, row.top + 26.0),
                      &self.ink(0.95));
            if !sub.is_empty() {
                self.text(&sub, &self.f12.clone(),
                          rect(row.left + 44.0, row.top + 24.0, row.right - 12.0, row.bottom - 2.0),
                          &self.dim(1.0));
            }
            self.hit(row, Action::OutputPick(pick), None);
        }
        if devices.is_empty() {
            self.text("Tidak ada perangkat output terdeteksi.",
                      &self.f12.clone(),
                      rect(r.left + 16.0, r.bottom - 30.0, r.right - 12.0, r.bottom - 6.0),
                      &self.dim(1.0));
        }
    }

    /// Menu sleep timer di atas player bar kanan.
    fn draw_sleep_menu(&mut self, w: f32, ch: f32) {
        let opts: [(u16, &str); 5] = [(0, "Mati"), (15, "15 menit"), (30, "30 menit"),
                                      (45, "45 menit"), (60, "60 menit")];
        let mw = 200.0;
        let mh = 44.0 + opts.len() as f32 * 40.0 + 8.0;
        let r = rect(w - mw - 16.0, ch - NOWBAR_H - 16.0 - mh, w - 16.0, ch - NOWBAR_H - 16.0);
        self.floating(w, ch, r, Action::SleepMenu);
        self.rr(r, RADIUS_LG, &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)));
        unsafe { let _ = self.target.DrawRoundedRectangle(
            &D2D1_ROUNDED_RECT { rect: r, radiusX: RADIUS_LG * self.radius_factor, radiusY: RADIUS_LG * self.radius_factor },
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.35)), 1.2, None); }
        self.icon("moon", r.left + 28.0, r.top + 24.0, 18.0, color(SAND().0, SAND().1, SAND().2, 1.0));
        self.text("Sleep timer", &self.f13b.clone(), rect(r.left + 46.0, r.top + 8.0, r.right - 12.0, r.top + 40.0), &self.ink(1.0));
        if let Some(until) = self.sleep_until {
            let left = until.saturating_duration_since(std::time::Instant::now()).as_secs();
            self.text(&format!("sisa {}:{:02}", left / 60, left % 60), &self.f12r.clone(),
                      rect(r.right - 76.0, r.top + 8.0, r.right - 14.0, r.top + 40.0),
                      &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
        }
        for (i, (min, label)) in opts.iter().enumerate() {
            let row = rect(r.left + 8.0, r.top + 44.0 + i as f32 * 40.0, r.right - 8.0, r.top + 82.0 + i as f32 * 40.0);
            if self.hov(row) {
                self.rr(row, RADIUS_SM, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.12)));
            }
            self.text(label, &self.f13.clone(), rect(row.left + 14.0, row.top, row.right - 14.0, row.bottom), &self.ink(0.95));
            self.hit(row, Action::SleepSet(*min), None);
        }
    }

    /// Fullscreen Now Playing + lirik gede center middle,
    /// cover vinyl lingkaran + cincin resonansi Oasis.
    /// Layout sendiri, bukan plek ketiplek Resona. Esc keluar.

    /// Cincin gelombang tidak beraturan ala logo Oasis:
    /// r(theta) = base + amp*(sin3 + sin5 + sin8 beda fase),
    /// amp membesar seiring base mengembang. Path 96 segmen
    /// tertutup, digambar sekali per cincin per frame.
    fn wavy_ring(&mut self, cx: f32, cy: f32, base: f32, phase: f32, seed: f32,
                 col: D2D1_COLOR_F, width: f32) {
        use windows::Win32::Graphics::Direct2D::Common::{D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED};
        let amp = 3.0 + phase * 7.0;
        let pt = |t: f32| {
            let r = base
                + amp * (0.55 * (3.0 * t + seed + phase * 6.283).sin()
                    + 0.30 * (5.0 * t - seed * 1.3 - phase * 4.0).sin()
                    + 0.15 * (8.0 * t + seed * 2.1 + phase * 9.0).sin());
            D2D_POINT_2F { x: cx + r * t.cos(), y: cy + r * t.sin() }
        };
        unsafe {
            if let Ok(geom) = self.factory.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(pt(0.0), D2D1_FIGURE_BEGIN_HOLLOW);
                    for k in 1..96 {
                        sink.AddLine(pt(k as f32 / 96.0 * std::f32::consts::TAU));
                    }
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    self.target.DrawGeometry(&geom, &self.brush(col), width, None);
                }
            }
        }
    }

    fn draw_fullscreen(&mut self, w: f32, ch: f32) {
        let full = rect(0.0, -TITLEBAR_H, w, ch);
        let fs_col = self.current_track()
            .and_then(|t| self.cover_colors.iter().find(|(k,_)| k==&t.key()).map(|(_,c)| *c))
            .unwrap_or(PANEL());
        self.fill(full, &self.brush(color(fs_col.0*0.55, fs_col.1*0.55, fs_col.2*0.55, 1.0)));
        if self.np_mode == 3 {
            // Video: MV samar belum decode di desktop; latar
            // cover samar + status jujur, bukan MV palsu.
            if let Some(bmp) = &self.cover_bmp {
                self.cover_fill(bmp, full, 0.20);
            }
            self.fill(full, &self.brush(color(BG().0, BG().1, BG().2, 0.55)));
        }
        self.grad_diag(full, 0.0, (0.0, ch), (w, -TITLEBAR_H),
            &[(0.0, fs_col, 0.55), (0.55, BG(), 0.0), (1.0, TURQ(), 0.10)]);
        self.glow_corner(full, 0.0, w, -TITLEBAR_H, w * 0.5, TURQ(), 0.14);
        let track = self.current_track();
        let (title, artist) = match &track {
            Some(t) => (t.title.clone(), t.artist.clone()),
            None => ("Belum ada lagu".into(), "Pilih dari Home".into()),
        };
        // Kiri: vinyl resonansi.
        let (cx, rad) = match self.np_mode {
            1 => (w * 0.50, (ch * 0.30).min(w * 0.24).max(110.0)),
            _ => (w * 0.27, (ch * 0.26).min(w * 0.17).max(90.0)),
        };
        let cy = ch * 0.42;
        // Riak resonansi Oasis (Mr Wan 21:04 WIB): 3 cincin
        // mengembang keluar + memudar berurutan, fase digeser
        // 1/3 siklus. Pause = riak ikut melambat (fase dari
        // kecepatan putaran di tick); reduced motion / diam =
        // cincin statis samar saja.
        // Riak BUKAN lingkaran sempurna (Mr Wan 21:22 WIB):
        // gelombang resonansi tidak beraturan organik seperti
        // logo Oasis, radius dimodulasi sinus bertumpuk beda
        // frekuensi + fase jalan, mengembang sambil memudar.
        let show_vinyl = self.np_mode != 2;
        // Judul/artis/lirik/kontrol fullscreen ADAPTIF: latar =
        // warna cover digelapkan 0.55 (bukan PANEL/BG theme) ->
        // cover gelap = INK gelap tidak terbaca di theme apa pun.
        // on_fill_c pilih terang/gelap dari latar itu. Didefinisi
        // di sini (luar if show_vinyl) biar cabang else + lirik +
        // kontrol di bawah juga bisa pakai.
        let fs_bg = (fs_col.0*0.55, fs_col.1*0.55, fs_col.2*0.55);
        let fs_ink = on_fill_c(fs_bg, 1.0);
        let fs_dim = on_fill_c(fs_bg, 0.78);
        let ripple_live = show_vinyl && !self.reduced_motion && self.playing;
        if show_vinyl {
        for i in 0..3 {
            let (base, a, seed) = if ripple_live {
                let phase = (self.vinyl_ripple + i as f32 / 3.0) % 1.0;
                (rad + 12.0 + phase * 58.0, (1.0 - phase) * 0.38, phase)
            } else {
                (rad + 18.0 + i as f32 * 16.0, [0.10, 0.16, 0.24][i], i as f32 / 3.0)
            };
            self.wavy_ring(cx, cy, base, seed, i as f32 * 1.7,
                           color(TURQ().0, TURQ().1, TURQ().2, a), 1.8);
        }
        self.circle(cx, cy, rad + 6.0, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        // Cover + alur vinyl + penanda pasir berputar bareng
        // (transform rotasi di pusat vinyl). Clip lingkaran
        // tetap diam, isinya yang muter.
        let spin = if self.reduced_motion { 0.0 } else { self.vinyl_angle };
        unsafe {
            // Rotasi di koordinat konten: offset titlebar
            // (M32) wajib dipertahankan, identity polos
            // menggeser semua gambar sesudah vinyl naik 40px.
            // D2D1MakeRotateMatrix angle = DERAJAT, bukan
            // radian (bug 21:22 WIB: to_radians bikin vinyl
            // cuma goyang 0-6,28 derajat, tidak muter 360).
            let mut m = windows::Foundation::Numerics::Matrix3x2::rotation(
                spin, cx, cy);
            m.M32 += TITLEBAR_H;
            self.target.SetTransform(&m);
        }
        match &self.cover_bmp {
            Some(bmp) => {
                // Clip lingkaran vinyl.
                let clipped = {
                    use windows::Win32::Graphics::Direct2D::{
                        D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_LAYER_OPTIONS_NONE, D2D1_LAYER_PARAMETERS,
                    };
                    unsafe {
                        match self.factory.CreateEllipseGeometry(&D2D1_ELLIPSE {
                            point: windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x: cx, y: cy },
                            radiusX: rad, radiusY: rad,
                        }) {
                            Ok(geom) => match self.target.CreateLayer(None) {
                                Ok(layer) => {
                                    let params = D2D1_LAYER_PARAMETERS {
                                        contentBounds: rect(cx - rad, cy - rad, cx + rad, cy + rad),
                                        geometricMask: std::mem::ManuallyDrop::new(Some(
                                            windows::core::Interface::cast(&geom).unwrap())),
                                        maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                                        maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                                        opacity: 1.0,
                                        opacityBrush: std::mem::ManuallyDrop::new(None),
                                        layerOptions: D2D1_LAYER_OPTIONS_NONE,
                                    };
                                    self.target.PushLayer(&params, &layer);
                                    true
                                }
                                Err(_) => false,
                            },
                            Err(_) => false,
                        }
                    }
                };
                self.cover_fill(bmp, rect(cx - rad, cy - rad, cx + rad, cy + rad), 1.0);
                if clipped {
                    unsafe { self.target.PopLayer() };
                }
            }
            None => self.icon("music-notes", cx, cy, 64.0, color(TURQ().0, TURQ().1, TURQ().2, 0.8)),
        }
        // Alur vinyl + penanda pasir di tepi: ikut berputar,
        // jadi putarannya kebaca walau cover-nya simetris.
        for gr in [0.55, 0.72, 0.88] {
            unsafe {
                self.target.DrawEllipse(
                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy },
                                    radiusX: rad * gr, radiusY: rad * gr },
                    &self.brush(color(BG().0, BG().1, BG().2, 0.28)), 1.2, None);
            }
        }
        self.circle(cx + rad * 0.88, cy, 5.0, &self.brush(color(SAND().0, SAND().1, SAND().2, 0.95)));
        unsafe {
            self.target.SetTransform(&windows::Foundation::Numerics::Matrix3x2 {
                M11: 1.0, M12: 0.0, M21: 0.0, M22: 1.0, M31: 0.0, M32: TITLEBAR_H,
            });
        }
        self.circle(cx, cy, 14.0, &self.brush(color(BG().0, BG().1, BG().2, 1.0)));
        self.circle(cx, cy, 5.0, &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
        self.text(&title, &self.f15bc.clone(), rect(cx - rad - 40.0, cy + rad + 34.0, cx + rad + 40.0, cy + rad + 66.0), &self.brush(fs_ink));
        self.text(&artist, &self.f12c.clone(), rect(cx - rad - 40.0, cy + rad + 66.0, cx + rad + 40.0, cy + rad + 92.0), &self.brush(fs_dim));
        } else {
            self.text(&title, &self.f15bc.clone(), rect(w*0.2, 56.0, w*0.8, 88.0), &self.brush(fs_ink));
            self.text(&artist, &self.f12c.clone(), rect(w*0.2, 88.0, w*0.8, 112.0), &self.brush(fs_dim));
        }
        // Kanan: lirik gede, baris aktif center + middle.
        let (lx, lw) = if self.np_mode == 2 { (w * 0.16, w * 0.68) } else { (w * 0.50, w * 0.46) };
        let mid_y = ch * 0.44;
        match &self.lyrics {
            _ if self.np_mode == 1 => {}
            Some(l) if !l.lines.is_empty() => {
                let active = oasis::lrc::active_line(&l.lines, self.pos_sec).unwrap_or(0);
                // Slot melebar kalau terjemahan tampil biar
                // baris terjemahan di bawah asli tidak nabrak
                // baris berikut; grup aktif tetap center+middle.
                let has_trans = self.lyric_translate && self.translation.is_some();
                let slot = if has_trans { 84.0 } else { 64.0 };
                for d in -3i32..=3 {
                    let i = active as i32 + d;
                    if i < 0 || i as usize >= l.lines.len() { continue; }
                    let text = &l.lines[i as usize].text;
                    let shown_owned = if self.romanization { oasis::romanize::romanize(text) } else { text.clone() };
                    let shown = if shown_owned.is_empty() { "♪" } else { shown_owned.as_str() };
                    let trans = self.translation_line(i as usize).map(|s| s.to_string());
                    let show_trans = oasis::translate::show_line(text, trans.as_deref());
                    let y = mid_y + d as f32 * slot - slot / 2.0;
                    if d == 0 {
                        let hl_w = (self.text_w(shown, &self.f28bcwrap.clone()) + 48.0).min(lw);
                        let rows = (self.text_w(shown, &self.f28bcwrap.clone()) / (lw - 48.0).max(80.0)).ceil().clamp(1.0, 3.0);
                        let pill_h = rows * 34.0 + 16.0;
                        let group_h = pill_h + if show_trans { 28.0 } else { 0.0 };
                        let pill_y = mid_y - group_h / 2.0;
                        let hl = rect(lx + (lw - hl_w) / 2.0, pill_y, lx + (lw + hl_w) / 2.0, pill_y + pill_h);
                        if self.lyrics_highlight == 0 {
                            self.rr(hl, RADIUS, &self.brush(color(SAND().0, SAND().1, SAND().2, 0.14)));
                        }
                        let brush = if self.lyrics_highlight == 2 {
                            self.brush(color(fs_ink.r, fs_ink.g, fs_ink.b, 0.85))
                        } else {
                            self.brush(color(SAND().0, SAND().1, SAND().2, 1.0))
                        };
                        self.text(shown, &self.f28bcwrap.clone(), rect(lx, pill_y + 8.0, lx + lw, pill_y + pill_h - 8.0), &brush);
                        if show_trans {
                            self.text(trans.as_deref().unwrap_or(""), &self.f14cwrap.clone(),
                                      rect(lx, pill_y + pill_h + 2.0, lx + lw, pill_y + pill_h + 28.0),
                                      &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
                        }
                    } else {
                        let a = 0.75 - (d.abs() as f32) * 0.18;
                        let orig_h = if show_trans { slot - 26.0 } else { slot };
                        self.text(shown, &self.f18cwrap.clone(),
                                  rect(lx, y + 6.0, lx + lw, y + orig_h - 2.0), &self.brush(color(fs_ink.r, fs_ink.g, fs_ink.b, a.max(0.2)*0.75)));
                        if show_trans {
                            self.text(trans.as_deref().unwrap_or(""), &self.f12cwrap.clone(),
                                      rect(lx, y + slot - 26.0, lx + lw, y + slot),
                                      &self.brush(color(0.37, 0.49, 0.52, 1.0)));
                        }
                    }
                }
            }
            _ => {
                self.text("Liriknya belum ketemu buat lagu ini.", &self.f18cwrap.clone(),
                          rect(lx, mid_y - 24.0, lx + lw, mid_y + 24.0), &self.brush(fs_dim));
            }
        }
        // Bawah: seek + kontrol + volume satu grup tengah.
        let by = ch - 92.0;
        let dur = self.duration();
        let seek = rect(w * 0.18, by, w * 0.82, by + 14.0);
        let ratio = if dur > 0.0 { (self.pos_sec / dur).clamp(0.0, 1.0) as f32 } else { 0.0 };
        self.draw_seek(rect(seek.left, seek.top - 10.0, seek.right, seek.bottom + 10.0), ratio);
        self.hit(seek, Action::Seek, None);
        self.text(&oasis::fmt_dur(self.pos_sec), &self.f11.clone(),
                  rect(seek.left - 52.0, seek.top - 2.0, seek.left - 8.0, seek.bottom + 2.0), &self.brush(fs_dim));
        self.text(&oasis::fmt_dur(dur), &self.f11.clone(),
                  rect(seek.right + 8.0, seek.top - 2.0, seek.right + 52.0, seek.bottom + 2.0), &self.brush(fs_dim));
        let ccx = w / 2.0;
        let ccy = by + 44.0;
        self.icon_btn(ccx - 112.0, ccy, 40.0, "shuffle", 22.0,
                      if self.queue.shuffle { color(TURQ().0, TURQ().1, TURQ().2, 1.0) } else { color(fs_dim.r, fs_dim.g, fs_dim.b, 1.0) },
                      Action::Shuffle, "Shuffle");
        self.icon_btn(ccx - 60.0, ccy, 44.0, "skip-back", 26.0, color(fs_ink.r, fs_ink.g, fs_ink.b, 1.0), Action::Prev, "Sebelumnya");
        self.circle(ccx, ccy, 26.0, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
        self.icon(if self.playing { "pause" } else { "play" }, ccx, ccy, 27.0, color(BG().0, BG().1, BG().2, 1.0));
        self.hit(rect(ccx - 28.0, ccy - 28.0, ccx + 28.0, ccy + 28.0), Action::PlayPause,
                 Some(if self.playing { "Pause" } else { "Play" }));
        self.icon_btn(ccx + 60.0, ccy, 44.0, "skip-forward", 26.0, color(fs_ink.r, fs_ink.g, fs_ink.b, 1.0), Action::Next, "Berikutnya");
        self.icon_btn(ccx + 112.0, ccy, 40.0, "repeat", 22.0,
                      if self.queue.repeat != Repeat::Off { color(TURQ().0, TURQ().1, TURQ().2, 1.0) } else { color(fs_dim.r, fs_dim.g, fs_dim.b, 1.0) },
                      Action::Repeat, "Repeat");
        // Volume kanan bawah.
        let vol = rect(w - 190.0, ccy - 6.0, w - 64.0, ccy + 6.0);
        self.icon_btn(w - 216.0, ccy, 36.0,
                      if self.volume <= 0.01 { "speaker-slash" } else { "speaker-high" },
                      20.0, color(fs_ink.r, fs_ink.g, fs_ink.b, 1.0), Action::Mute, "Volume");
        self.rr(rect(vol.left, vol.top + 4.0, vol.right, vol.top + 8.0), 2.0,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.20)));
        self.rr(rect(vol.left, vol.top + 4.0, vol.left + (vol.right - vol.left) * self.volume, vol.top + 8.0), 2.0,
                &self.ink(0.95));
        self.circle(vol.left + (vol.right - vol.left) * self.volume, vol.top + 6.0, 6.0, &self.ink(1.0));
        self.hit(vol, Action::Volume, None);
        self.icon_btn(w - 36.0, 8.0, 40.0, "x", 20.0, color(fs_ink.r, fs_ink.g, fs_ink.b, 0.9),
                      Action::FullscreenToggle, "Keluar fullscreen (Esc)");
        // Dropdown mode Both/Cover/Lirik/Video (bukan pill).
        let modes = ["Both", "Cover", "Lirik", "Video"];
        let dd = rect(20.0, 8.0, 150.0, 48.0);
        self.rr(dd, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 0.92)));
        self.text(modes[self.np_mode.min(3) as usize], &self.f13b.clone(),
                  rect(dd.left + 16.0, dd.top, dd.right - 28.0, dd.bottom), &self.ink(1.0));
        self.text("\u{25be}", &self.f13bc.clone(), rect(dd.right - 28.0, dd.top, dd.right - 4.0, dd.bottom),
                  &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
        self.hit(dd, Action::NpMenu, Some("Mode tampilan"));
        // Pill bahasa terjemahan di samping dropdown mode
        // (kontrol cepat APK v28, layout desktop tetap).
        self.draw_translate_pill(158.0, 10.0);
        if !self.translation_status.is_empty() && self.np_mode != 3 {
            let st = self.translation_status.clone();
            self.text(&st, &self.f12c.clone(), rect(w * 0.32, 14.0, w * 0.72, 42.0), &self.brush(fs_dim));
        }
        if self.np_menu {
            let panel = rect(20.0, 54.0, 190.0, 54.0 + 4.0 * 44.0 + 12.0);
            // Backdrop auto-hide klik luar (audit batch 32:
            // menu mode batch 31 stay kebuka klik luar).
            self.floating(w, ch, panel, Action::NpMenu);
            self.rr(panel, RADIUS_LG, &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)));
            for (i, m) in modes.iter().enumerate() {
                let r = rect(panel.left + 6.0, panel.top + 6.0 + i as f32 * 44.0,
                             panel.right - 6.0, panel.top + 50.0 + i as f32 * 44.0);
                if i as u8 == self.np_mode {
                    self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.20)));
                    self.icon("check", r.right - 20.0, (r.top + r.bottom) / 2.0, 16.0,
                              color(SAND().0, SAND().1, SAND().2, 1.0));
                } else if self.hov(r) {
                    self.rr(r, RADIUS, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.08)));
                }
                self.text(m, &self.f13b.clone(), rect(r.left + 14.0, r.top, r.right - 36.0, r.bottom), &self.ink(1.0));
                self.hit(r, Action::NpMode(i as u8), None);
            }
        }
        if self.np_mode == 3 && !self.mv_status.is_empty() {
            self.text(&self.mv_status.clone(), &self.f12c.clone(),
                      rect(w*0.2, 14.0, w*0.8, 42.0), &self.brush(fs_dim));
        }
    }

    /// Mini player 460x168: cover + judul + kontrol ringkas.
    fn draw_mini(&mut self, w: f32, h: f32) {
        self.fill(rect(0.0, 0.0, w, h), &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)));
        let track = self.current_track();
        let cov = rect(16.0, 16.0, 104.0, 104.0);
        self.rr(cov, RADIUS, &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
        match &self.cover_bmp {
            Some(bmp) => self.cover_rounded(bmp, cov, 1.0, RADIUS),
            None => self.icon("music-notes", 60.0, 60.0, 36.0, color(TURQ().0, TURQ().1, TURQ().2, 0.8)),
        }
        let (title, artist) = match &track {
            Some(t) => (t.title.clone(), t.artist.clone()),
            None => ("Belum ada lagu".into(), "Oasis".into()),
        };
        self.text(&title, &self.f15b.clone(), rect(120.0, 22.0, w - 56.0, 50.0), &self.ink(1.0));
        self.text(&artist, &self.f12.clone(), rect(120.0, 50.0, w - 56.0, 74.0), &self.dim(1.0));
        self.glyph_btn(w - 28.0, 34.0, "fullscreen", color(INK().0, INK().1, INK().2, 0.9),
                       Action::MiniToggle, "Balik ukuran penuh");
        // Seek tipis + kontrol.
        let dur = self.duration();
        let seek = rect(16.0, 118.0, w - 16.0, 130.0);
        let ratio = if dur > 0.0 { (self.pos_sec / dur).clamp(0.0, 1.0) as f32 } else { 0.0 };
        self.draw_seek(rect(seek.left, seek.top - 6.0, seek.right, seek.bottom + 6.0), ratio);
        self.hit(seek, Action::Seek, None);
        let ccx = w / 2.0;
        let ccy = h - 24.0;
        self.icon_btn(ccx - 56.0, ccy, 36.0, "skip-back", 22.0, color(INK().0, INK().1, INK().2, 1.0), Action::Prev, "Sebelumnya");
        self.circle(ccx, ccy, 19.0, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
        self.icon(if self.playing { "pause" } else { "play" }, ccx, ccy, 22.0, color(BG().0, BG().1, BG().2, 1.0));
        self.hit(rect(ccx - 21.0, ccy - 21.0, ccx + 21.0, ccy + 21.0), Action::PlayPause,
                 Some(if self.playing { "Pause" } else { "Play" }));
        self.icon_btn(ccx + 56.0, ccy, 36.0, "skip-forward", 22.0, color(INK().0, INK().1, INK().2, 1.0), Action::Next, "Berikutnya");
        self.text(&format!("{} / {}", oasis::fmt_dur(self.pos_sec), oasis::fmt_dur(dur)),
                  &self.f11.clone(), rect(16.0, ccy - 10.0, 120.0, ccy + 10.0), &self.dim(1.0));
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
        self.rr(r, 6.0, &self.brush(color(CARD().0, CARD().1, CARD().2, 0.97)));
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
