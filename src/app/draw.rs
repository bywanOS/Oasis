use super::*;
use oasis::locale::T;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_GRADIENT_STOP, D2D_POINT_2F};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP, D2D1_GAMMA_2_2,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
    D2D1_ROUNDED_RECT,
};

impl App {
    fn rr(&self, r: D2D_RECT_F, rad: f32, b: &ID2D1SolidColorBrush) {
        // Faktor rounded dari Settings (0,7/1,0/1,3).
        let rad = rad * self.radius_factor;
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
    fn fill(&self, r: D2D_RECT_F, b: &ID2D1SolidColorBrush) {
        unsafe { self.target.FillRectangle(&r, b) };
    }
    /// Outline tipis turquoise menempel isi (v0.1.43): penanda
    /// aktif mode ciut buat baris yang ikonnya duduk di chip
    /// warna identitas (chip tetap, label tidak ada) — BUKAN
    /// blok isi. Radius ikut radius_factor kayak rr().
    fn outline_rr(&self, r: D2D_RECT_F, rad: f32) {
        let rad = rad * self.radius_factor;
        unsafe {
            let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: rad,
                    radiusY: rad,
                },
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
                1.5,
                None,
            );
        }
    }
    /// Outline rounded rect warna/ketebalan bebas (fix16):
    /// dipakai tepi Glass + cincin animasi ikon (ring).
    fn outline_rr_c(&self, r: D2D_RECT_F, rad: f32, c: D2D1_COLOR_F, width: f32) {
        let rad = rad * self.radius_factor;
        unsafe {
            let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: rad,
                    radiusY: rad,
                },
                &self.brush(c),
                width,
                None,
            );
        }
    }
    /// Cincin klik ikon player (fix16, keyframe Space iaRing):
    /// lingkaran border membesar + memudar di sekitar tombol.
    /// `t` = progress 0..1 durasi cincin itu (hati .3s, flip
    /// .22s, play/pause .25s — lihat oasis::icon_ring).
    /// Diameter awal = box tombol - 10 (inset 5px Space),
    /// membesar 0,35 -> 2x, alpha 0,95 -> 0.
    fn icon_ring_at(&self, cx: f32, cy: f32, box_size: f32, t: f32, c: D2D1_COLOR_F) {
        let (scale, op) = oasis::icon_ring(t);
        if op <= 0.0 {
            return;
        }
        let rad = (box_size - 10.0).max(4.0) / 2.0 * scale;
        unsafe {
            let _ = self.target.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx, y: cy },
                    radiusX: rad,
                    radiusY: rad,
                },
                &self.brush(color(c.r, c.g, c.b, c.a * op)),
                2.0,
                None,
            );
        }
    }
    /// Tema Glass aktif? (tema 3, Space Glass — BUKAN default).
    fn is_glass(&self) -> bool {
        THEME.load(std::sync::atomic::Ordering::Relaxed) == 3
    }
    /// Tepi Glass Space (fix16, tema 3 SAJA — di tema lain
    /// tidak gambar apa-apa, aturan "garis tepi panel dibuang
    /// total" v0.1.43 tetap berlaku di luar Glass): garis 1px
    /// putih alpha `border_a` + kilap tepi atas alpha `top_a`
    /// (Space: panel border .08; kartu border .09 + top .15;
    /// strip-card border .10 tanpa kilap atas).
    /// Bayangan lembut Space (0 10px 28px blur) TIDAK dibuat:
    /// HwndRenderTarget tidak punya efek blur — bayangan
    /// kotak keras tanpa blur justru merusak (dicatat jujur).
    fn glass_edge(&self, r: D2D_RECT_F, rad: f32, border_a: f32, top_a: f32) {
        if !self.is_glass() {
            return;
        }
        self.outline_rr_c(
            r,
            rad,
            color(1.0, 1.0, 1.0, border_a),
            1.0,
        );
        if top_a > 0.0 {
            let rf = rad * self.radius_factor;
            self.fill(
                rect(
                    r.left + rf,
                    r.top,
                    (r.right - rf).max(r.left + rf),
                    r.top + 1.0,
                ),
                &self.brush(color(1.0, 1.0, 1.0, top_a)),
            );
        }
    }
    /// Outline AMBER baris yang di-drag (fix11 W1, video
    /// Nomad): rounded rect 2px, radius baris yang sama
    /// (RADIUS * radius_factor). Batch 14: warna persis
    /// Space #F5B301 (DRAG_AMBER), bukan SAND() pasir
    /// (#F2C078).
    fn drag_outline(&self, r: D2D_RECT_F, rad: f32) {
        let rad = rad * self.radius_factor;
        unsafe {
            let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: rad,
                    radiusY: rad,
                },
                &self.brush(color(
                    oasis::DRAG_AMBER.0,
                    oasis::DRAG_AMBER.1,
                    oasis::DRAG_AMBER.2,
                    1.0,
                )),
                2.0,
                None,
            );
        }
    }
    /// Garis PUTUS-PUTUS horizontal (fix11 W1, video Nomad):
    /// penanda posisi drop. Segmen 12px + jeda 8px, tebal
    /// 2px, warna amber Space #F5B301 (batch 14, dulu SAND).
    /// Digambar manual per segmen (bukan
    /// stroke style D2D) supaya tidak ada state brush baru.
    fn dashed_line(&self, x0: f32, x1: f32, y: f32) {
        let b = self.brush(color(
            oasis::DRAG_AMBER.0,
            oasis::DRAG_AMBER.1,
            oasis::DRAG_AMBER.2,
            0.9,
        ));
        let mut x = x0;
        while x < x1 {
            let xe = (x + 12.0).min(x1);
            self.fill(rect(x, y - 1.0, xe, y + 1.0), &b);
            x += 20.0;
        }
    }
    /// Gradasi DIAGONAL multi-arah asli D2D (Mr Wan 17:59 WIB:
    /// jangan atas-bawah doang). Brush linear dari p0 ke p1
    /// (boleh diagonal), stop warna/alpha bebas, diisi ke
    /// rounded rect. Gagal bikin brush = tidak gambar (jujur,
    /// bukan strip palsu).
    fn grad_diag(
        &self,
        r: D2D_RECT_F,
        rad: f32,
        p0: (f32, f32),
        p1: (f32, f32),
        stops: &[(f32, (f32, f32, f32), f32)],
    ) {
        let stops: Vec<D2D1_GRADIENT_STOP> = stops
            .iter()
            .map(|&(pos, c, a)| D2D1_GRADIENT_STOP {
                position: pos,
                color: color(c.0, c.1, c.2, a),
            })
            .collect();
        unsafe {
            let Ok(coll) = self.target.CreateGradientStopCollection(
                &stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            ) else {
                return;
            };
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: p0.0, y: p0.1 },
                endPoint: D2D_POINT_2F { x: p1.0, y: p1.1 },
            };
            let Ok(brush) = self.target.CreateLinearGradientBrush(&props, None, &coll) else {
                return;
            };
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: rad * self.radius_factor,
                    radiusY: rad * self.radius_factor,
                },
                &brush,
            );
        }
    }
    /// Glow sudut radial: terang di sudut, memudar menyatu.
    fn glow_corner(
        &self,
        r: D2D_RECT_F,
        rad: f32,
        cx: f32,
        cy: f32,
        radius: f32,
        c: (f32, f32, f32),
        a: f32,
    ) {
        let stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: color(c.0, c.1, c.2, a),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: color(c.0, c.1, c.2, 0.0),
            },
        ];
        unsafe {
            let Ok(coll) = self.target.CreateGradientStopCollection(
                &stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            ) else {
                return;
            };
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: D2D_POINT_2F { x: cx, y: cy },
                gradientOriginOffset: D2D_POINT_2F { x: 0.0, y: 0.0 },
                radiusX: radius,
                radiusY: radius,
            };
            let Ok(brush) = self.target.CreateRadialGradientBrush(&props, None, &coll) else {
                return;
            };
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: rad * self.radius_factor,
                    radiusY: rad * self.radius_factor,
                },
                &brush,
            );
        }
    }
    /// Gradasi kartu: diagonal turquoise tipis kanan-atas ->
    /// gelap kiri-bawah + glow sudut kiri-atas. Bukan vertikal.
    fn grad_card(&self, r: D2D_RECT_F, rad: f32, dark: f32) {
        self.grad_diag(
            r,
            rad,
            (r.right, r.top),
            (r.left, r.bottom),
            &[(0.0, TURQ(), 0.10), (0.45, PANEL(), 0.0), (1.0, BG(), dark)],
        );
        self.glow_corner(
            r,
            rad,
            r.left,
            r.top,
            (r.right - r.left) * 0.55,
            TURQ(),
            0.12,
        );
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
                rect(
                    (size.width - w) / 2.0,
                    0.0,
                    (size.width + w) / 2.0,
                    size.height,
                )
            } else {
                let h = size.width / dst_aspect;
                rect(
                    0.0,
                    (size.height - h) / 2.0,
                    size.width,
                    (size.height + h) / 2.0,
                )
            };
            self.target.DrawBitmap(
                bmp,
                Some(&dst),
                opacity,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                Some(&src),
            );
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
    /// Bitmap di-clip lingkaran (fix batch 5 item 2, pola
    /// clip ellipse vinyl fullscreen): foto artis tetap
    /// bulat walau bitmap-nya persegi — cover_fill sendiri
    /// center-crop ke kotak, clip yang membulatkan.
    fn cover_circle(&self, bmp: &ID2D1Bitmap, cx: f32, cy: f32, rad: f32, opacity: f32) {
        let clipped = {
            use windows::Win32::Graphics::Direct2D::{
                D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_LAYER_OPTIONS_NONE, D2D1_LAYER_PARAMETERS,
            };
            unsafe {
                match self.factory.CreateEllipseGeometry(&D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx, y: cy },
                    radiusX: rad,
                    radiusY: rad,
                }) {
                    Ok(geom) => match self.target.CreateLayer(None) {
                        Ok(layer) => {
                            let params = D2D1_LAYER_PARAMETERS {
                                contentBounds: rect(cx - rad, cy - rad, cx + rad, cy + rad),
                                geometricMask: std::mem::ManuallyDrop::new(Some(
                                    windows::core::Interface::cast(&geom).unwrap(),
                                )),
                                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                                maskTransform:
                                    windows::Foundation::Numerics::Matrix3x2::identity(),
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
        self.cover_fill(bmp, rect(cx - rad, cy - rad, cx + rad, cy + rad), opacity);
        if clipped {
            unsafe { self.target.PopLayer() };
        }
    }
    /// Foto artis di dalam lingkaran (fix batch 5 item 2):
    /// balik true kalau foto kegambar. URL dari
    /// `artist_thumbs` (resolve search B1 / halaman artis B2,
    /// lihat `innertube::artist_thumb`); bitmap dari cache
    /// thumb yang sudah ada (tier kecil 160/96, pola baris
    /// lagu) atau di-fetch lewat `fetch_thumb_urls` dan
    /// digambar frame berikut. Belum ada / tidak ada foto =
    /// false — pemanggil tetap gambar inisial huruf
    /// (fallback jujur, bukan foto karangan).
    fn artist_photo(&mut self, name: &str, cx: f32, cy: f32, rad: f32, alpha: f32) -> bool {
        let key = oasis::artist_thumbs::key_of(name);
        let Some(url) = self.artist_thumbs.get(&key).cloned().flatten() else {
            return false;
        };
        let sized = oasis::avatar_url_sized(&url, 160);
        if let Some(bmp) = self
            .thumbs_big
            .get(&sized)
            .flatten()
            .or_else(|| self.thumbs.get(&sized).flatten())
        {
            self.cover_circle(&bmp, cx, cy, rad, alpha);
            return true;
        }
        // fix17: minta ulang pakai request_thumb (throttle
        // 10 dtk) — pola sama di semua situs draw.
        self.request_thumb(sized.clone(), sized, false);
        false
    }
    /// Clip rounded rect (cover full-bleed hero tidak boleh
    /// nongol di sudut panel). Balik true kalau layer kepasang,
    /// wajib PopLayer sesudahnya.
    fn push_rounded_clip(&self, r: D2D_RECT_F, rad: f32) -> bool {
        use windows::Win32::Graphics::Direct2D::{
            D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_LAYER_OPTIONS_NONE, D2D1_LAYER_PARAMETERS,
        };
        unsafe {
            let Ok(geom) = self
                .factory
                .CreateRoundedRectangleGeometry(&D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: rad * self.radius_factor,
                    radiusY: rad * self.radius_factor,
                })
            else {
                return false;
            };
            let Ok(layer) = self.target.CreateLayer(None) else {
                return false;
            };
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
                    point: windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F {
                        x: cx,
                        y: cy,
                    },
                    radiusX: rad,
                    radiusY: rad,
                },
                b,
            );
        }
    }

    /// Kapsul (stadium) tebal tetap (v0.1.42): ujung setengah
    /// lingkaran persis, radius = setengah sisi pendek —
    /// TIDAK ikut radius_factor Settings. Radius 2.0 x
    /// faktor 0,7/1,3 di garis 4px bikin ujung tidak kapsul
    /// penuh dan garis terbaca putus-putus (screenshot Mr Wan
    /// 2026-12-13, "timeline garis masa gini").
    fn capsule(&self, r: D2D_RECT_F, b: &ID2D1SolidColorBrush) {
        let rad = oasis::seek_capsule_radius(r.right - r.left, r.bottom - r.top);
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

    /// Polyline halus (v0.1.42): path terbuka di-stroke
    /// sekali jalan, BUKAN titik-titik (titik berjarak =
    /// terbaca putus-putus). Pola sama wavy_ring.
    fn polyline(&self, pts: &[D2D_POINT_2F], col: D2D1_COLOR_F, width: f32) {
        use windows::Win32::Graphics::Direct2D::Common::{
            D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN,
        };
        if pts.len() < 2 {
            return;
        }
        unsafe {
            if let Ok(geom) = self.factory.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(pts[0], D2D1_FIGURE_BEGIN_HOLLOW);
                    for p in &pts[1..] {
                        sink.AddLine(*p);
                    }
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    self.target
                        .DrawGeometry(&geom, &self.brush(col), width, None);
                }
            }
        }
    }

    /// Segitiga ▾ TERISI (0.1.56): jangan teks U+25BE — font
    /// Wine tidak punya glyph itu (di screenshot Wine jadi
    /// kotak kosong tofu), dan di Windows bentuknya ikut
    /// font. Segitiga geometri = sama persis di mana-mana.
    /// Dipakai trigger Card/List (Home + detail).
    fn chev_down(&mut self, cx: f32, cy: f32, half: f32, col: D2D1_COLOR_F) {
        use windows::Win32::Graphics::Direct2D::Common::{
            D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED,
        };
        unsafe {
            if let Ok(geom) = self.factory.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(
                        D2D_POINT_2F {
                            x: cx - half,
                            y: cy - half * 0.7,
                        },
                        D2D1_FIGURE_BEGIN_FILLED,
                    );
                    sink.AddLine(D2D_POINT_2F {
                        x: cx + half,
                        y: cy - half * 0.7,
                    });
                    sink.AddLine(D2D_POINT_2F {
                        x: cx,
                        y: cy + half * 0.7,
                    });
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    self.target.FillGeometry(&geom, &self.brush(col), None);
                }
            }
        }
    }

    /// Hover di koordinat konten (di bawah titlebar custom).
    fn hov(&self, r: D2D_RECT_F) -> bool {
        let y = self.mouse.1 - TITLEBAR_H;
        self.mouse.0 >= r.left && self.mouse.0 <= r.right && y >= r.top && y <= r.bottom
    }
    fn hov_raw(&self, r: D2D_RECT_F) -> bool {
        self.mouse.0 >= r.left
            && self.mouse.0 <= r.right
            && self.mouse.1 >= r.top
            && self.mouse.1 <= r.bottom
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
    /// v0.1.49: backdrop TIDAK lagi sewindow — batas bawahnya
    /// tepi atas player bar (oasis::floating_backdrop_bottom).
    /// Akar seek "nggk aktif": backdrop lama (0..ch) didaftar
    /// SESUDAH draw_nowbar, hit dicari rev = backdrop MENANG
    /// atas seek, jadi selagi antrean/menu terbuka klik seek
    /// cuma menutup panel. Panel berakhir di ch-NOWBAR_H-16
    /// (di atas player bar), jadi player bar tetap hidup
    /// selagi panel terbuka; klik luar DI ATAS player bar
    /// tetap menutup seperti dulu.
    fn floating(&mut self, w: f32, ch: f32, panel: D2D_RECT_F, close: Action) {
        self.hit(
            rect(
                0.0,
                -TITLEBAR_H,
                w,
                oasis::floating_backdrop_bottom(ch, NOWBAR_H),
            ),
            close,
            None,
        );
        self.hit(panel, Action::Noop, None);
        self.floating_rects.push(rect(
            panel.left,
            panel.top + TITLEBAR_H,
            panel.right,
            panel.bottom + TITLEBAR_H,
        ));
    }

    pub fn icon(&mut self, name: &'static str, cx: f32, cy: f32, size: f32, c: D2D1_COLOR_F) {
        self.icon_at(name, cx, cy, size, c, 1.0, 1.0, 1.0);
    }

    /// Ikon Lucide dengan transformasi (v0.1.56 fix batch 11
    /// W2, animasi ikon): `sx`/`sy` = skala terhadap pusat
    /// bbox (1,0 = normal), `opacity` = pengali alpha gambar
    /// (1,0 = penuh). Opacity LEWAT argumen DrawBitmap,
    /// BUKAN dibakar ke warna — kalau dibakar ke warna, tiap
    /// nilai alpha bikin entri cache bitmap baru (key ikut
    /// rgba) dan 15 frame animasi menendang 30 entri cache
    /// lain keluar (cache cuma 40). Mask + normalisasi optik
    /// SAMA PERSIS kayak icon() — animasi tidak mengubah
    /// gambar dasarnya, cuma transformasinya.
    pub fn icon_at(
        &mut self,
        name: &'static str,
        cx: f32,
        cy: f32,
        size: f32,
        c: D2D1_COLOR_F,
        sx: f32,
        sy: f32,
        opacity: f32,
    ) {
        // Mask alpha Lucide 96x96 ditint warna, box-average downscale (pola Nomad).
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
        // Ukuran optik seragam (audit ikon Mr Wan 21:07 WIB):
        // glyph Lucide bbox-nya beda-beda (x 60px, speaker
        // 87px dari mask 96) jadi nominal sama terlihat beda
        // gede. Dimensi bbox terbesar dinormalkan ke 0,84*size
        // dan pusat bbox ditaruh tepat di (cx,cy) semua ikon.
        // Skala animasi (sx/sy) diterapkan TERHADAP pusat
        // bbox itu — ikon membesar/menciut dari tengahnya,
        // bukan bergeser.
        let (bx, by, bw, bh) = icon_bbox(name);
        let scale = size * 0.84 / bw.max(bh);
        let drawn_w = 96.0 * scale * sx;
        let drawn_h = 96.0 * scale * sy;
        let dst = rect(
            cx - (bx + bw / 2.0) * scale * sx,
            cy - (by + bh / 2.0) * scale * sy,
            cx - (bx + bw / 2.0) * scale * sx + drawn_w,
            cy - (by + bh / 2.0) * scale * sy + drawn_h,
        );
        unsafe {
            self.target.DrawBitmap(
                &bmp,
                Some(&dst),
                opacity.clamp(0.0, 1.0),
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                None,
            );
        }
    }

    /// Ikon Lucide + ROTASI whole-mask (batch 13 W2, hover
    /// micro-animation): sama kayak icon_at, tapi mask
    /// diputar `rot_deg` derajat terhadap pusat bbox
    /// (cx, cy) — pusat rotasi situs (transformOrigin
    /// 12px 12px = tengah glyph 24px). `rot_deg` 0 =
    /// langsung icon_at (tanpa SetTransform — nol overhead
    /// buat ikon diam). Transform DIBANGUN dari transform
    /// yang sedang aktif (GetTransform): rotasi diterapkan
    /// DALAM ruang konten dulu, lalu transform aktif
    /// (geser titlebar / mini / fullscreen) — jadi benar
    /// di semua jalur draw, bukan cuma konten normal.
    /// Transform aktif DIPULIHKAN sesudah gambar, jadi
    /// gambar berikutnya tidak ikut muter.
    /// D2D1MakeRotateMatrix angle = DERAJAT (sama kayak
    /// vinyl batch 18-22), bukan radian.
    fn icon_at_rot(
        &mut self,
        name: &'static str,
        cx: f32,
        cy: f32,
        size: f32,
        c: D2D1_COLOR_F,
        sx: f32,
        sy: f32,
        opacity: f32,
        rot_deg: f32,
    ) {
        if rot_deg == 0.0 {
            self.icon_at(name, cx, cy, size, c, sx, sy, opacity);
            return;
        }
        use windows::Foundation::Numerics::Matrix3x2;
        let mut cur = Matrix3x2::identity();
        unsafe {
            self.target.GetTransform(&mut cur);
            // rotasi dulu (ruang konten), lalu transform aktif:
            // p * (R * cur) = (p * R) * cur.
            let m = Matrix3x2::rotation(rot_deg, cx, cy) * cur;
            self.target.SetTransform(&m);
        }
        self.icon_at(name, cx, cy, size, c, sx, sy, opacity);
        unsafe {
            self.target.SetTransform(&cur);
        }
    }

    /// Ikon Lucide dicerminkan horizontal terhadap (cx, cy)
    /// (fix15, Space .ic.flip{transform:scaleX(-1)}: ikon
    /// toggle panel-right-close). Matriks scale(-1,1) di
    /// sekitar pusat — dibangun manual (M31 = 2*cx) supaya
    /// tidak bergantung pada helper scale windows-numerics.
    /// Transform aktif DIPULIHKAN sesudah gambar, sama kayak
    /// icon_at_rot.
    fn icon_flip_x(
        &mut self,
        name: &'static str,
        cx: f32,
        cy: f32,
        size: f32,
        c: D2D1_COLOR_F,
    ) {
        use windows::Foundation::Numerics::Matrix3x2;
        let mut cur = Matrix3x2::identity();
        unsafe {
            self.target.GetTransform(&mut cur);
            let m = Matrix3x2 {
                M11: -1.0,
                M12: 0.0,
                M21: 0.0,
                M22: 1.0,
                M31: 2.0 * cx,
                M32: 0.0,
            } * cur;
            self.target.SetTransform(&m);
        }
        self.icon(name, cx, cy, size, c);
        unsafe {
            self.target.SetTransform(&cur);
        }
    }

    /// Ikon Lucide + hover micro-animation (batch 13 W2):
    /// `spec` = nama spesifikasi animasi di
    /// oasis::icon_hover_xform (biasanya sama dengan `name`,
    /// kecuali heart: spec "heart", mask "heart-fill" /
    /// "heart-outline"). `hovered` dihitung pemanggil
    /// (hov / hov_raw — titlebar pakai hov_raw, konten
    /// pakai hov). Transform hover (dx/dy/rot/scale/
    /// opacity) DITAMBAH ke skala/opacity dasar (sx/sy/
    /// opacity) — jadi pop klik batch 11 (nav_scale,
    /// icon_pop) tetap jalan, hover menumpang di atasnya.
    /// Ikon tanpa definisi = icon_at biasa, nol perubahan
    /// visual maupun perilaku.
    #[allow(clippy::too_many_arguments)]
    fn icon_hover_at(
        &mut self,
        spec: &'static str,
        name: &'static str,
        cx: f32,
        cy: f32,
        size: f32,
        c: D2D1_COLOR_F,
        sx: f32,
        sy: f32,
        opacity: f32,
        hovered: bool,
    ) {
        // Skala TEKAN Space (batch 14, iaHover): tombol yang
        // sedang ditekan digambar scale 0.8 — klik menang atas
        // hover. pressed_xy diisi WM_LBUTTONDOWN (koordinat
        // konten), dikosongkan pas lepas; radius 20px dari
        // pusat ikon aman (pitch tombol >= 32). Ikut gerbang
        // "Kurangi animasi" juga (mati = tanpa gerak tekan).
        if self.icon_anim_enabled() {
            if let Some((px, py)) = self.pressed_xy {
                if (px - cx).abs() <= 20.0 && (py - cy).abs() <= 20.0 {
                    self.icon_at(name, cx, cy, size, c, 0.8, 0.8, opacity);
                    return;
                }
            }
        }
        let xf = self.icon_hover_xform_for(spec, cx, cy, hovered);
        if xf.is_identity() {
            self.icon_at(name, cx, cy, size, c, sx, sy, opacity);
            return;
        }
        self.icon_at_rot(
            name,
            cx + xf.dx,
            cy + xf.dy,
            size,
            c,
            sx * xf.scale,
            sy * xf.scale,
            opacity * xf.opacity,
            xf.rot_deg,
        );
    }

    /// Wash hover + rect tombol ikon (v0.1.56 fix batch 11
    /// W2): diekstrak dari icon_btn supaya tombol ikon
    /// beranimasi (play/heart/mode) memakai wash + hit yang
    /// SAMA PERSIS, tanpa menduplikasi 6 baris di tiap
    /// helper.
    fn icon_btn_bg(&mut self, cx: f32, cy: f32, box_size: f32) -> D2D_RECT_F {
        let r = rect(
            cx - box_size / 2.0,
            cy - box_size / 2.0,
            cx + box_size / 2.0,
            cy + box_size / 2.0,
        );
        if self.hov(r) {
            self.rr(
                r,
                8.0,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14)),
            );
        }
        r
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
        let r = self.icon_btn_bg(cx, cy, box_size);
        // Batch 13 W2: hover micro-animation Lucide (situs)
        // — ikon tanpa definisi = icon_at biasa, nol
        // perubahan. Ikon beranimasi (plus, search,
        // chevron-*, check, download, maximize, dst) ikut
        // definisi situs; shuffle/repeat/volume/skip/dll
        // tetap diam (lihat BUILD-W2.md).
        let hovered = self.hov(r);
        self.icon_hover_at(icon, icon, cx, cy, icon_size, c, 1.0, 1.0, 1.0, hovered);
        self.hit(r, action, Some(tip));
    }

    /// Tombol play/pause BERANIMASI (v0.1.56 fix batch 11
    /// W2): morph crossfade + jepit-X dari DUA mask Lucide
    /// SOLID verbatim (oasis::icon_morph) selama
    /// ICON_ANIM_PLAY_MS. Di luar animasi = icon_btn biasa
    /// (play kalau pause, pause kalau playing). Box/hover/
    /// hit/tooltip SAMA kayak sebelum animasi ada — cuma
    /// gambar ikonnya yang bergerak.
    fn icon_btn_play(&mut self, cx: f32, cy: f32, box_size: f32, icon_size: f32, c: D2D1_COLOR_F) {
        let r = self.icon_btn_bg(cx, cy, box_size);
        if let Some((to, start)) = self.icon_play_anim {
            let t = oasis::icon_anim_t(start.elapsed().as_millis(), oasis::ICON_ANIM_PLAY_MS);
            let (fa, ta, fsx, tsx) = oasis::icon_morph(t);
            // fix16: cincin klik Space (ia-pp, border turq,
            // .25s = durasi morph yang sama).
            self.icon_ring_at(
                cx,
                cy,
                box_size,
                t,
                color(TURQ().0, TURQ().1, TURQ().2, 1.0),
            );
            // `to` = state playing yang dituju: playing ->
            // ikon pause, pause -> ikon play.
            let (from, to_name) = if to {
                ("play", "pause")
            } else {
                ("pause", "play")
            };
            self.icon_at(from, cx, cy, icon_size, c, fsx, 1.0, fa);
            self.icon_at(to_name, cx, cy, icon_size, c, tsx, 1.0, ta);
        } else {
            // Batch 13 W2: hover wiggle situs (play x
            // [0,-1,2,0] + rot [0,-10,0,0], 500ms) HANYA
            // pas tidak ada morph klik batch 11 yang jalan
            // — klik menang, hover tidak menumpang di atas
            // morph (dua transform sekaligus = goyang dobel).
            // Glyph "pause" tidak punya definisi hover
            // (stagger dua rect situs tidak portabel) = diam.
            let glyph = if self.playing { "pause" } else { "play" };
            let hovered = self.hov(r);
            self.icon_hover_at(glyph, glyph, cx, cy, icon_size, c, 1.0, 1.0, 1.0, hovered);
        }
        self.hit(
            r,
            Action::PlayPause,
            Some(if self.playing { "Pause" } else { "Play" }),
        );
    }

    /// Tombol hati BERANIMASI (v0.1.56 fix batch 11 W2):
    /// pop scale 1 -> 1,3 -> 1 (oasis::icon_pop), glyph
    /// bertukar TEPAT di puncak (outline <-> fill pasir).
    /// `liked` + warna = state SEKARANG (sesudah toggle);
    /// animasi hanya jalan kalau slot heart aktif DAN
    /// key-nya = lagu sekarang (cek di sini, supaya hati
    /// lagu lain yang kebetulan digambar tidak ikut pop).
    /// Di luar animasi = icon_btn biasa.
    fn icon_btn_heart(
        &mut self,
        cx: f32,
        cy: f32,
        box_size: f32,
        icon_size: f32,
        liked: bool,
        action: Action,
        tip: &'static str,
    ) {
        let r = self.icon_btn_bg(cx, cy, box_size);
        let cur_key = self.current_track().map(|t| t.key());
        let anim_here = match (&self.icon_heart_anim, &cur_key) {
            (Some((k, _, _)), Some(ck)) if k == ck => true,
            _ => false,
        };
        if anim_here {
            let (to_liked, start) = match &self.icon_heart_anim {
                Some((_, to, start)) => (*to, *start),
                None => (liked, std::time::Instant::now()),
            };
            let t = oasis::icon_anim_t(start.elapsed().as_millis(), oasis::ICON_ANIM_HEART_MS);
            let (scale, show_to) = oasis::icon_pop(t, 0.30);
            // fix16: cincin klik Space (ia-heart::after,
            // border pasir, .3s = durasi pop yang sama).
            self.icon_ring_at(
                cx,
                cy,
                box_size,
                t,
                color(SAND().0, SAND().1, SAND().2, 1.0),
            );
            // Warna ikut state: fill pasir kalau disukai,
            // outline INK kalau belum (aturan 22:39 WIB).
            // Sebelum tengah = glyph LAMA (kebalikan tujuan),
            // sesudah tengah = glyph BARU (tujuan).
            let fill_c = color(SAND().0, SAND().1, SAND().2, 1.0);
            let out_c = color(INK().0, INK().1, INK().2, 0.9);
            let show_liked = if show_to { to_liked } else { !to_liked };
            let (name, col) = if show_liked {
                ("heart-fill", fill_c)
            } else {
                ("heart-outline", out_c)
            };
            self.icon_at(name, cx, cy, icon_size, col, scale, scale, 1.0);
        } else if liked {
            // Batch 13 W2: hover pulse situs (heart scale
            // [1,1.08,1], 450ms, repeat 2) HANYA pas tidak
            // ada pop klik batch 11 yang jalan — klik menang.
            // Spec "heart", mask "heart-fill" (situs tidak
            // punya definisi toggle isi outline<->fill).
            let hovered = self.hov(r);
            self.icon_hover_at(
                "heart",
                "heart-fill",
                cx,
                cy,
                icon_size,
                color(SAND().0, SAND().1, SAND().2, 1.0),
                1.0,
                1.0,
                1.0,
                hovered,
            );
        } else {
            let hovered = self.hov(r);
            self.icon_hover_at(
                "heart",
                "heart-outline",
                cx,
                cy,
                icon_size,
                color(INK().0, INK().1, INK().2, 0.9),
                1.0,
                1.0,
                1.0,
                hovered,
            );
        }
        self.hit(r, action, Some(tip));
    }

    /// Tombol mode putar BERANIMASI (v0.1.56 fix batch 11
    /// W2): flip — skala menciut ke 0,55 di tengah lalu
    /// membesar lagi (oasis::icon_flip), ikon bertukar di
    /// tengah (ikon lama = base/mode sebelum ganti, ikon
    /// baru = mode tujuan). Warna ikut mode SEKARANG
    /// (TURQ aktif / DIM mati) — warna tidak dianimasikan,
    /// bentuknya yang bergerak. Di luar animasi =
    /// icon_btn biasa. Off dan Repeat All SAMA-SAMA ikon
    /// "repeat" (PlayMode::icon) — flip tetap jalan karena
    /// warnanya berubah (DIM -> TURQ) + skala bergerak.
    /// fix16: flip = keyframe Space iaFlip .22s verbatim
    /// (putar -360 + membesar 1,45, bukan menciut 0,55) +
    /// cincin turq .22s.
    fn icon_btn_mode(&mut self, cx: f32, cy: f32, box_size: f32, icon_size: f32, c: D2D1_COLOR_F) {
        let r = self.icon_btn_bg(cx, cy, box_size);
        if let Some((to_mode, start)) = self.icon_mode_anim {
            let t = oasis::icon_anim_t(start.elapsed().as_millis(), oasis::ICON_ANIM_MODE_MS);
            let (scale, rot, show_to) = oasis::icon_flip2(t);
            let name = if show_to {
                to_mode.icon()
            } else {
                self.icon_mode_base.icon()
            };
            self.icon_ring_at(
                cx,
                cy,
                box_size,
                t,
                color(TURQ().0, TURQ().1, TURQ().2, 1.0),
            );
            self.icon_at_rot(name, cx, cy, icon_size, c, scale, scale, 1.0, rot);
        } else {
            self.icon(self.queue.play_mode().icon(), cx, cy, icon_size, c);
        }
        self.hit(r, Action::PlayMode, Some(self.tr(T::PlayMode)));
    }

    /// Tombol prev/next BERANIMASI klik (fix16, keyframe
    /// Space iaSlideL/R .5s): geser +/-7px + scale 1,3 pas
    /// diklik (slot icon_slide_anim, arah ikut tombol).
    /// Di luar animasi = icon_btn biasa. Klik menang atas
    /// hover (pola Space :not(.ia-click)).
    #[allow(clippy::too_many_arguments)]
    fn icon_btn_slide(
        &mut self,
        cx: f32,
        cy: f32,
        box_size: f32,
        icon: &'static str,
        icon_size: f32,
        c: D2D1_COLOR_F,
        action: Action,
        tip: &'static str,
        right: bool,
    ) {
        if let Some((dir, start)) = self.icon_slide_anim {
            if dir == right {
                let r = self.icon_btn_bg(cx, cy, box_size);
                let t = oasis::icon_anim_t(
                    start.elapsed().as_millis(),
                    oasis::ICON_ANIM_SLIDE_MS,
                );
                let (dx, scale) = oasis::icon_slide(t, right);
                self.icon_at_rot(icon, cx + dx, cy, icon_size, c, scale, scale, 1.0, 0.0);
                self.hit(r, action, Some(tip));
                return;
            }
        }
        self.icon_btn(cx, cy, box_size, icon, icon_size, c, action, tip);
    }

    /// Tombol mute BERANIMASI klik (fix16, keyframe Space
    /// iaVol/iaPop .55s): pop scale 1,5 rot -10 pas tombol
    /// mute diklik (slot icon_vol_anim). Di luar animasi =
    /// icon_btn biasa. Gelombang per-anak speaker Space
    /// (iaWave) tidak portabel ke mask raster — pop seluruh
    /// ikon adalah pendekatannya.
    fn icon_btn_vol(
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
        if let Some(start) = self.icon_vol_anim {
            let r = self.icon_btn_bg(cx, cy, box_size);
            let t = oasis::icon_anim_t(start.elapsed().as_millis(), oasis::ICON_ANIM_VOL_MS);
            let (scale, rot) = oasis::icon_vol_pop(t);
            self.icon_at_rot(icon, cx, cy, icon_size, c, scale, scale, 1.0, rot);
            self.hit(r, action, Some(tip));
            return;
        }
        self.icon_btn(cx, cy, box_size, icon, icon_size, c, action, tip);
    }

    /// Tombol ikon konteks player bar: Lucide semua
    /// (queue=list-music, mini=picture-in-picture-2,
    /// fullscreen=maximize), bukan glyph garis
    /// manual lagi (audit ikon 21:07 WIB). Box 32 pitch 32.
    fn glyph_btn(
        &mut self,
        cx: f32,
        cy: f32,
        kind: &str,
        c: D2D1_COLOR_F,
        action: Action,
        tip: &'static str,
    ) {
        let icon = match kind {
            "queue" => "list-music",
            "mini" => "picture-in-picture-2",
            _ => "maximize",
        };
        self.icon_btn(cx, cy, 32.0, icon, 20.0, c, action, tip);
    }

    /// Tombol pill ikon+teks: grup tengah matematis, pad
    /// kiri=kanan, gap ikon-teks 8 satu token (audit Mr Wan
    /// 16:26 WIB, Play/Shuffle contoh wajib bener).
    fn pill_btn(
        &mut self,
        r: D2D_RECT_F,
        icon: Option<&'static str>,
        label: &str,
        bg: D2D1_COLOR_F,
        fg: D2D1_COLOR_F,
        action: Action,
    ) {
        self.rr(r, (r.bottom - r.top) / 2.0, &self.brush(bg));
        if self.hov(r) {
            self.rr(
                r,
                (r.bottom - r.top) / 2.0,
                &self.brush(color(INK().0, INK().1, INK().2, 0.12)),
            );
        }
        let tw = self.text_w(label, &self.f13b.clone());
        let iw = if icon.is_some() { 18.0 } else { 0.0 };
        let gap = if icon.is_some() { 8.0 } else { 0.0 };
        let group = iw + gap + tw;
        let gx = (r.left + r.right - group) / 2.0;
        let cy = (r.top + r.bottom) / 2.0;
        if let Some(ic) = icon {
            // Batch 13 W2: hover micro-animation Lucide —
            // hover = seluruh pill (bukan cuma ikon). Pill
            // "Play" = wiggle play; pill "Shuffle"/"Tidak
            // tertarik" (eye-off) = diam (tidak ada definisi).
            let hovered = self.hov(r);
            self.icon_hover_at(ic, ic, gx + iw / 2.0, cy, 18.0, fg, 1.0, 1.0, 1.0, hovered);
        }
        self.text(
            label,
            &self.f13b.clone(),
            rect(gx + iw + gap, r.top, gx + iw + gap + tw, r.bottom),
            &self.brush(fg),
        );
        self.hit(r, action, None);
    }
    fn pill_w(&self, icon: bool, label: &str) -> f32 {
        // pad 20 kiri=kanan + ikon 18 + gap 8 + teks terukur.
        40.0 + if icon { 26.0 } else { 0.0 } + self.text_w(label, &self.f13b.clone())
    }

    pub fn draw(&mut self) {
        self.hits.clear();
        self.floating_rects.clear();
        self.strip_rects.clear();
        // Batch 14: mode window-mini DIHAPUS (diganti flyout
        // mini player 400x232 di atas player bar, Space) —
        // window selalu ukuran normal.
        let (w, h) = (self.w.max(640.0), self.h.max(420.0));
        unsafe {
            self.target.BeginDraw();
            self.target.Clear(Some(&color(BG().0, BG().1, BG().2, 1.0)));
        }
        // fix16 (isu 1, tema Glass = tema 3 SAJA): latar Space
        // tema 3 — linear 165deg #232326 -> #1B1B1E (55%) ->
        // #202023 + tiga radial hangat. Di tema lain latar
        // tetap BG() polos (Clear di atas). Blur backdrop
        // beneran TIDAK ada (HwndRenderTarget tidak punya
        // efek blur) — yang dibuat: warna + border + kilap.
        if self.is_glass() {
            let len = (w * w + h * h).sqrt();
            let dx = 0.2588 * len / 2.0;
            let dy = 0.9659 * len / 2.0;
            self.grad_diag(
                rect(0.0, 0.0, w, h),
                0.0,
                (w / 2.0 - dx, h / 2.0 - dy),
                (w / 2.0 + dx, h / 2.0 + dy),
                &[
                    (0.0, (0x23 as f32 / 255.0, 0x23 as f32 / 255.0, 0x26 as f32 / 255.0), 1.0),
                    (0.55, (0x1B as f32 / 255.0, 0x1B as f32 / 255.0, 0x1E as f32 / 255.0), 1.0),
                    (1.0, (0x20 as f32 / 255.0, 0x20 as f32 / 255.0, 0x23 as f32 / 255.0), 1.0),
                ],
            );
            let s = (w / 1440.0).clamp(0.7, 1.5);
            self.glow_corner(
                rect(0.0, 0.0, w, h),
                0.0,
                w * 0.18,
                h * -0.12,
                620.0 * s,
                (214.0 / 255.0, 69.0 / 255.0, 48.0 / 255.0),
                0.10,
            );
            self.glow_corner(
                rect(0.0, 0.0, w, h),
                0.0,
                w * 0.84,
                h * -0.14,
                560.0 * s,
                (232.0 / 255.0, 116.0 / 255.0, 44.0 / 255.0),
                0.07,
            );
            self.glow_corner(
                rect(0.0, 0.0, w, h),
                0.0,
                w * -0.12,
                h * 0.46,
                620.0 * s,
                (214.0 / 255.0, 164.0 / 255.0, 32.0 / 255.0),
                0.06,
            );
        }
        self.draw_titlebar(w);
        // Konten digeser ke bawah titlebar custom.
        let ch = h - TITLEBAR_H;
        unsafe {
            self.target
                .SetTransform(&windows::Foundation::Numerics::Matrix3x2 {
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
        // v0.1.50: panel kanan bisa di-HIDE (np_hidden) — hide =
        // right_w 0, konten melebar mengisi panel.
        let rail_w = self.rail_w();
        let right_w = if w >= 1080.0 && !self.np_hidden {
            self.layout_now + 8.0
        } else {
            0.0
        };
        // Batch 14 (port Space): main_x dari
        // oasis::content_main_x — slot tab rail DIHAPUS,
        // jadi rail ciut = 72 (panel rail 56 + gap 8),
        // rail sembunyi = 16, rail lebar = 8+rail_w+8.
        let main_x = oasis::content_main_x(self.layout_hidden, self.layout_collapsed, rail_w);
        // NP tersembunyi (w>=1080): konten berakhir di
        // np_tab_content_right (w-62) — slot tab 22px + gap 16 di
        // kedua sisi; dulu konten sampai w-8 sehingga teks halaman
        // artis (About/Wikipedia, sampai x+w-PAD) jalan di bawah
        // tab 1266..1288. Panel konten (bg di bawah) ikut menyempit.
        let content_right = if w >= 1080.0 && self.np_hidden {
            oasis::np_tab_content_right(w)
        } else {
            w - 8.0
        };
        let list_w = (content_right - main_x - right_w).max(280.0);
        // Rounded kelihatan (Mr Wan 16:26): radius panel RADIUS_LG.
        // v0.1.43: GARIS TEPI PANEL DIBUANG TOTAL (Mr Wan 2026-12-13,
        // "satu-satu ngilanginnya") — panel cuma isi warna, tanpa
        // stroke apa pun; stroke 0.14 di tepi panel kiri/kanan
        // terbaca sebagai garis divider antar wilayah. Panel tetap
        // kebaca dari beda isi PANEL() vs BG() di celah 8px.
        // fix16: PENGECUALIAN tema Glass (tema 3) SAJA — Space
        // Glass punya border hairline .08 di panel (lihat
        // glass_edge); di tema lain tetap tanpa tepi.
        for pr in [
            rect(8.0, 8.0, 8.0 + rail_w, ch - NOWBAR_H - 16.0),
            rect(main_x, 8.0, main_x + list_w, ch - NOWBAR_H - 16.0),
        ] {
            // v0.1.39: sidebar sembunyi = rail 0, panel kiri tidak
            // digambar sama sekali (rect lebar 0 dilewati, bukan
            // garis artefak di tepi).
            if pr.right - pr.left <= 0.0 {
                continue;
            }
            self.rr(
                pr,
                RADIUS_LG,
                &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)),
            );
            self.glass_edge(pr, RADIUS_LG, 0.08, 0.0);
        }
        if right_w > 0.0 {
            let pr = rect(w - right_w, 8.0, w - 8.0, ch - NOWBAR_H - 16.0);
            self.rr(
                pr,
                RADIUS_LG,
                &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)),
            );
            self.glass_edge(pr, RADIUS_LG, 0.08, 0.0);
        }
        // Fix batch 5 ITEM 1+4: konten clip ke areanya sendiri.
        // Sidebar ciut ter-clip ke panel rail (8..8+rail_w), konten
        // ter-clip ke panel konten (main_x..main_x+list_w) saat slot
        // tab NP ada — supaya konten yang menggambar sampai tepi
        // panel tidak bisa bocor ke bawah tab walau rect-nya sudah
        // mengalah. Clip di-pop langsung sesudah gambar; tab digambar
        // sesudahnya (draw_dividers / blok NP di bawah) di luar clip.
        let sidebar_clipped = if self.layout_collapsed && !self.layout_hidden {
            unsafe {
                self.target.PushAxisAlignedClip(
                    &rect(8.0, 8.0, 8.0 + rail_w, ch - NOWBAR_H - 16.0),
                    windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                );
            }
            true
        } else {
            false
        };
        self.draw_sidebar(ch);
        if sidebar_clipped {
            unsafe { self.target.PopAxisAlignedClip() };
        }
        let main_clipped = if w >= 1080.0 && self.np_hidden {
            unsafe {
                self.target.PushAxisAlignedClip(
                    &rect(main_x, 8.0, main_x + list_w, ch - NOWBAR_H - 16.0),
                    windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                );
            }
            true
        } else {
            false
        };
        self.draw_main(main_x, list_w, ch);
        if main_clipped {
            unsafe { self.target.PopAxisAlignedClip() };
        }
        if right_w > 0.0 {
            if self.lyrics_open {
                self.draw_lyrics(w - right_w, right_w - 8.0, ch);
            } else {
                self.draw_now_playing(w - right_w, right_w - 8.0, ch);
            }
        } else if self.lyrics_open {
            self.draw_lyrics(w - 340.0, 340.0, ch);
        } else if self.np_overlay_open {
            // v0.1.50: window sempit (w<1080) + antrean dibuka =
            // panel kanan sebagai overlay 340px di atas konten
            // (pola fallback lirik). Panel digambar rounded.
            // Backdrop floating (pola popout lama): klik luar
            // overlay = QueueToggle = tutup; hit isi panel
            // (draw_now_playing, didaftar sesudah) menang di
            // dalam panel.
            let orect = rect(w - 340.0, 8.0, w - 8.0, ch - NOWBAR_H - 16.0);
            self.floating(w, ch, orect, Action::QueueToggle);
            self.rr(
                orect,
                RADIUS_LG,
                &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)),
            );
            self.draw_now_playing(w - 340.0, 332.0, ch);
        }
        self.draw_dividers(w, ch, rail_w, right_w, main_x);
        // v0.1.50: panel kanan hide -> tab di tepi kanan buat
        // buka lagi (Mr Wan 21:44 WIB). 0.1.56 fix batch
        // (Mr Wan 02:47 WIB): pill pendek 22x88 DIBATALKAN —
        // tab = STRIP SETINGGI PENUH panel NP (y 8.0 sampai
        // ch-NOWBAR_H-16.0, sama kayak rect panel), lebar 22
        // di tepi kanan (w-46..w-24 — fix batch 3: diinset
        // PAD 16 dari tepi panel w-8, dulu w-30..w-8 flush).
        // Fix batch 5 ITEM 1+4: tab ini SLOT LAYOUT SENDIRI —
        // konten sudah berakhir di np_tab_content_right (w-62)
        // + ter-clip ke panelnya, jadi tab tidak lagi menggambar
        // di atas teks (About/Wikipedia) seperti sebelumnya.
        // Ukur mock SVG (layer now-playing-panel): strip 22,7 lebar, setinggi panel
        // penuh, rx 11,8, chevron 18px di tengah vertikal.
        // Chevron = tombol showing: klik sekali = NP nongol
        // (NpToggle). BUKAN scrollbar: tidak ada thumb/track,
        // tidak bisa diseret sebagai scroll.
        if w >= 1080.0 && self.np_hidden {
            let (tl, tt, tr, tb) = oasis::np_tab_strip(w, ch, NOWBAR_H);
            let tab = rect(tl, tt, tr, tb);
            self.rr(
                tab,
                11.0,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 0.92)),
            );
            let (tcx, tcy) = ((tab.left + tab.right) / 2.0, (tab.top + tab.bottom) / 2.0);
            // Batch 13 W2: chevron-left hover (geser kiri
            // 2px, 500ms, situs).
            self.icon_hover_at(
                "chevron-left",
                "chevron-left",
                tcx,
                tcy,
                18.0,
                color(TURQ().0, TURQ().1, TURQ().2, 0.95),
                1.0,
                1.0,
                1.0,
                self.hov(tab),
            );
            self.hit(tab, Action::NpToggle, Some(self.tr(T::ShowNowPlaying)));
        }
        self.draw_nowbar(w, ch);
        // v0.1.50: popout antrean DIBUANG (Mr Wan 21:53 WIB) —
        // antrean sekarang seksi inline di panel kanan
        // (draw_now_playing). Tidak ada draw_queue_panel lagi.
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
        if self.theme_menu {
            self.draw_theme_menu(w, ch);
        }
        if self.language_menu {
            self.draw_language_menu(w, ch);
        }
        if self.quality_menu {
            self.draw_quality_menu(w, ch);
        }
        // Batch 14 (port Space): mini player flyout 400x232
        // di atas player bar, pojok kanan bawah.
        if self.mini_flyout {
            self.draw_mini_flyout(w, ch);
        }
        self.draw_add_menu(w, ch);
        self.draw_lib_plus_menu(w, ch);
        self.draw_import_panel(w, ch);
        self.draw_pl_menu(w, ch);
        self.draw_pl_rename(w, ch);
        self.draw_lyric_candidates(w, ch);
        self.draw_auth_panel(w, ch);
        if self.update_popup {
            self.draw_update_popup(w, ch);
        }
        self.draw_tooltip();
        unsafe {
            self.target
                .SetTransform(&windows::Foundation::Numerics::Matrix3x2::identity());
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
        self.fill(
            rect(0.0, 0.0, w, TITLEBAR_H),
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)),
        );
        // fix15 (replika Space): logo + "Oasis" PINDAH dari
        // titlebar ke DALAM panel sidebar paling atas
        // (digambar di draw_sidebar, brand block). Titlebar
        // kiri sekarang: [toggle][back][fwd] saja — chip
        // CARD 28x28 + logo + teks titlebar DIHAPUS total.
        // (Lazy-load logo_bmp ikut pindah ke draw_sidebar;
        // pemakaian lain — foto akun Settings — memuat
        // sendiri di tempatnya.)
        // Toggle sidebar di UJUNG KIRI titlebar (fix15,
        // replika Space .tb-toggle: SATU tombol 28x28,
        // SELALU tampil — lebar, ciut, maupun sembunyi total;
        // rect TETAP oasis::sidebar_toggle_rect = 8..36,
        // cy 20). Ikon panel-right-close 18px (Lucide asli),
        // warna DIM tampil jelas, hover bg turq 0.10 +
        // ink — TIDAK faint lagi (alpha 0,55 + wash batch
        // 14 DIHAPUS). Ikon dicerminkan horizontal
        // (.ic.flip Space — di Space flip-nya statis di
        // HTML, selalu aktif di kedua keadaan; ikut Space
        // apa adanya, bukan cuma pas ciut).
        // Hit didaftar hit_raw + WM_NCHITTEST mengembalikan
        // HTCLIENT di rect yang sama (lihat
        // oasis::sidebar_toggle_rect), supaya klik toggle
        // tidak jadi drag window.
        if let Some((tl, tt, tr, tb)) = oasis::sidebar_toggle_rect(self.rail_w(), w) {
            let tcx = (tl + tr) / 2.0;
            let tcy = (tt + tb) / 2.0;
            let trect = rect(tl, tt, tr, tb);
            let hov = self.hov_raw(trect);
            if hov {
                self.circle(
                    tcx,
                    tcy,
                    13.0,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)),
                );
            }
            let gc = if hov {
                color(INK().0, INK().1, INK().2, 1.0)
            } else {
                color(DIM().0, DIM().1, DIM().2, 1.0)
            };
            self.icon_flip_x("panel-right-close", tcx, tcy, 18.0, gc);
            let tip = if self.layout_hidden || self.layout_collapsed {
                self.tr(T::OpenSidebar)
            } else {
                self.tr(T::CloseSidebar)
            };
            self.hit_raw(trect, Action::LayoutToggleRail, Some(tip));
        }
        // Back/forward (fix15, replika Space .nav-pill):
        // LINGKARAN 28px TRANSPARAN di titlebar kiri tepat
        // sesudah toggle (back 40..68, fwd 70..98, gap 2,
        // margin-left 4 dari toggle; rect TETAP dari
        // oasis::nav_btn_rects — tidak ikut lebar rail).
        // Ikon arrow-left/arrow-right Lucide ASLI 16px.
        // Disabled = opacity 0.30 jujur (APK v30), tanpa hit;
        // hover (bila bisa diklik) = bg CARD lingkaran + ink.
        // Dulu: dua PILL 44x28 gelap di ujung kiri area
        // konten (ikut lebar rail), ikon 20px.
        // Hit hit_raw + WM_NCHITTEST (nav_btn_rects) = klik,
        // bukan drag window — pola yang sama kayak toggle.
        // Search pill tengah DIBUANG TOTAL di sini:
        // search pindah ke kotak cari konten Home/Jelajah
        // (audit §32 — pill 32px di strip atas ketutup pill
        // Nomad, bukan input beneran).
        // 0.1.56 fix batch 6 (keputusan Mr Wan 2026-12-16
        // 19:46 WIB): window back aktif juga saat history
        // kosong tapi overlay artis/detail/semua-artis
        // terbuka (fallback pill in-page yang dihapus pindah
        // ke sini) — `can_go_back()`, bukan `nav.can_back()`
        // mentah.
        let (nb, nf) = oasis::nav_btn_rects();
        for (rt, can, name, act, tip) in [
            (
                nb,
                self.can_go_back(),
                "arrow-left",
                Action::NavBack,
                self.tr(T::Back),
            ),
            (
                nf,
                self.nav.can_forward(),
                "arrow-right",
                Action::NavFwd,
                "Maju",
            ),
        ] {
            let r = rect(rt.0, rt.1, rt.2, rt.3);
            let (cx, cy) = ((r.left + r.right) / 2.0, (r.top + r.bottom) / 2.0);
            let a = if can { 1.0 } else { 0.30 };
            let hov = can && self.hov_raw(r);
            if hov {
                self.circle(
                    cx,
                    cy,
                    14.0,
                    &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
                );
            }
            let ic = if hov {
                color(INK().0, INK().1, INK().2, 1.0)
            } else {
                color(DIM().0, DIM().1, DIM().2, a)
            };
            // Batch 13 W2: hover micro-animation Lucide
            // (adaptasi: arrow geser x [0,+/-3,0], 400ms).
            // Panah mati (can=false, alpha 0,30) tidak
            // beranimasi — hover cuma kalau bisa diklik.
            self.icon_hover_at(
                name,
                name,
                cx,
                cy,
                16.0,
                ic,
                1.0,
                1.0,
                1.0,
                hov,
            );
            if can {
                self.hit_raw(r, act, Some(tip));
            }
        }
        // v0.1.50 (Mr Wan 21:44 WIB): Pengaturan PINDAH ke
        // kanan atas titlebar, di samping minimize — bukan di
        // bawah sidebar lagi (insiden 0.1.48: klik Pengaturan
        // mendarat di pill Logout, auth.bin terhapus). v0.1.53
        // (Mr Wan 04:15 WIB): Login DIHAPUS dari titlebar —
        // Login cuma ada di halaman Settings > Account (sudah
        // ada tombol Login/Logout di sana, jangan dobel).
        // Satu sel 46px sejajar tombol window: [settings][Min]
        // [Max][Close]. Gear tetap di sini.
        {
            let sr = oasis::titlebar_account_rects(w);
            let r = rect(sr.0, sr.1, sr.2, sr.3);
            if self.hov_raw(r) {
                self.fill(r, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.16)));
            }
            let (cx, cy) = ((r.left + r.right) / 2.0, TITLEBAR_H / 2.0);
            // Batch 13 W2: gear settings putar 180 spring
            // situs (stiffness 50, damping 10). Titlebar =
            // koordinat window, jadi hov_raw (bukan hov).
            // fix16: klik = spin Space (iaSpin .65s: putar
            // 360 + scale 1,3) — klik menang atas hover.
            if let Some(start) = self.icon_settings_anim {
                let t = oasis::icon_anim_t(
                    start.elapsed().as_millis(),
                    oasis::ICON_ANIM_SPIN_MS,
                );
                let (rot, scale) = oasis::icon_spin(t);
                self.icon_at_rot(
                    "settings",
                    cx,
                    cy,
                    20.0,
                    color(INK().0, INK().1, INK().2, 0.9),
                    scale,
                    scale,
                    1.0,
                    rot,
                );
            } else {
                self.icon_hover_at(
                    "settings",
                    "settings",
                    cx,
                    cy,
                    20.0,
                    color(INK().0, INK().1, INK().2, 0.9),
                    1.0,
                    1.0,
                    1.0,
                    self.hov_raw(r),
                );
            }
            self.hit_raw(r, Action::TabSettings, Some(self.tr(T::SettingsTip)));
        }
        let btns = [
            (Action::WinMin, "Minimize"),
            (
                Action::WinMax,
                if self.maximized {
                    "Restore"
                } else {
                    "Maximize"
                },
            ),
            (Action::WinClose, "Close"),
        ];
        for (i, (act, tip)) in btns.iter().enumerate() {
            let r = rect(
                w - 46.0 * (3 - i) as f32,
                0.0,
                w - 46.0 * (2 - i) as f32,
                TITLEBAR_H,
            );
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
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F {
                                x: cx - 5.0,
                                y: cy,
                            },
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F {
                                x: cx + 5.0,
                                y: cy,
                            },
                            &brush,
                            1.5,
                            None,
                        );
                    }
                    Action::WinMax => {
                        if self.maximized {
                            self.target.DrawRectangle(
                                &rect(cx - 3.0, cy - 5.0, cx + 5.0, cy + 3.0),
                                &brush,
                                1.5,
                                None,
                            );
                            self.target.DrawRectangle(
                                &rect(cx - 5.0, cy - 3.0, cx + 3.0, cy + 5.0),
                                &brush,
                                1.5,
                                None,
                            );
                        } else {
                            self.target.DrawRectangle(
                                &rect(cx - 5.0, cy - 5.0, cx + 5.0, cy + 5.0),
                                &brush,
                                1.5,
                                None,
                            );
                        }
                    }
                    _ => {
                        self.target.DrawLine(
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F {
                                x: cx - 5.0,
                                y: cy - 5.0,
                            },
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F {
                                x: cx + 5.0,
                                y: cy + 5.0,
                            },
                            &brush,
                            1.5,
                            None,
                        );
                        self.target.DrawLine(
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F {
                                x: cx + 5.0,
                                y: cy - 5.0,
                            },
                            windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F {
                                x: cx - 5.0,
                                y: cy + 5.0,
                            },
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

    /// Tombol slide seksi horizontal (revisi Mr Wan 17:41 +
    /// koreksi 17:42 WIB, diperbaiki 0.1.48): pill vertikal
    /// GELAP rounded, glyph chevron Lucide putih di tengah,
    /// NEMPEL di tepi kiri/kanan strip (pemanggil pakai
    /// slide_pill_rect, tanpa inset). v0.1.56 (revisi Mr Wan
    /// 04:23-04:24 WIB): pill SETINGGI PENUH strip/card
    /// (tinggi datang dari `r`, bukan lagi 40x80) — glyph
    /// chevron 28px tetap di tengah vertikal pill. Radius
    /// 24.0 dibiarkan (D2D meng-clamp ke setengah lebar).
    /// fix18 (Mr Wan 2026-12-20 07:50 WIB, "chevronnya
    /// dibikin pudar ... munculnya pas hover doang terus
    /// faded gitu jadi nggk ganggu", video referensi strip
    /// poster film — chevron "<" tepi strip muncul pas
    /// hover, pudar, tanpa lingkaran tegas): pill SEMBUNYI
    /// kalau mouse tidak di atas strip (`strip_r`); pas
    /// mouse di atas strip, pill muncul PUDAR (bg 0,25/
    /// glyph 0,60); pas mouse tepat di atas pill, naik
    /// sedikit (0,45/0,75) — tidak pernah seterang hover
    /// lama (0,75/1,0). SELAMA animasi strip, pill memudar
    /// lagi ke bg 0,25 (slide_pill_anim_alpha, R5) supaya
    /// kartu masuk kelihatan tumbuh dari celah, bukan
    /// tertutup pill. Klik TETAP terdaftar walau pill tidak
    /// kelihatan (hit di bawah tidak berubah) — perilaku
    /// klik sama. fix23 (Mr Wan 2026-12-20 11:02 WIB,
    /// "untuk chevronnya yang ke arah card itu
    /// transparansinya 100% cuy, jadi nyatu gitu.. terus
    /// ke paling tepi baru agak gelap.."): latar pill
    /// digradasi horizontal — sisi menghadap kartu
    /// transparan 100% (nyatu sama kartu), tepi luar
    /// gelap tipis alpha bg_a fix18; lihat
    /// slide_pill_gradient_ends. Pemanggil yang memutuskan tampil/tidak:
    /// hanya pas seksi BISA di-scroll ke arah itu.
    fn draw_slide_pill(&mut self, r: D2D_RECT_F, strip_r: D2D_RECT_F, left: bool, action: Action) {
        // v0.1.50 (Mr Wan 21:51 WIB): pill 48x96 — panah di
        // dalam pill gelap yang JELAS kelihatan kayak Resona
        // (dulu 36x72 "MASIH kekecilan"). v0.1.52: 40x80
        // (48x96 nutupin cover). v0.1.53 (Mr Wan 04:14 WIB):
        // isi pill BALIK ke ◧/◨ — pill kiri ◧, pill kanan ◨,
        // ukuran 20, putih. 0.1.56: isi pill = Lucide
        // chevron-left/right ASLI 28px, putih — jangan
        // half_square lagi. Bentuk pill 40x80 gelap tetap.
        // v0.1.56 (revisi Mr Wan 04:23-04:24 WIB): pill
        // SETINGGI PENUH strip (tinggi dari `r`, dihitung
        // pemanggil via slide_pill_rect) — bukan 40x80 lagi.
        // Default tetap redup dibanding hover (0,45/0,75 ->
        // 0,75/1,0 — v0.1.56 fix batch 8, dulu 0,72/0,90 ->
        // 0,95/1,0) — dibesarin ukurannya, bukan cahayanya;
        // jangan stay nyala. v0.1.56 fix batch 8 (R5): pas
        // strip ini sedang beranimasi, alpha dipudar ke
        // bg 0,25 (slide_pill_anim_alpha) — pill tidak
        // menutupi kartu yang sedang tumbuh dari celah.
        // fix18 (Mr Wan 2026-12-20 07:50 WIB): pill SEMBUNYI
        // kalau mouse tidak di atas strip; muncul PUDAR
        // (0,25/0,60) pas hover strip, naik sedikit
        // (0,45/0,75) pas hover pill — lihat
        // slide_pill_alpha. Hit di bawah tetap didaftar
        // walau pill tidak kelihatan (klik tidak berubah).
        let strip_hov = self.hov(strip_r);
        let pill_hov = self.hov(r);
        let (mut bg_a, mut ch_a) = oasis::slide_pill_alpha(strip_hov, pill_hov);
        let kind = match action {
            Action::StripLeft(k) | Action::StripRight(k) => Some(k),
            Action::BrowseCatLeft | Action::BrowseCatRight => {
                Some(StripKind::BrowseCat)
            }
            Action::ArtistAlbumsLeft | Action::ArtistAlbumsRight => {
                Some(StripKind::ArtistAlbums)
            }
            _ => None,
        };
        if let Some(k) = kind {
            if matches!(self.strip_anim, Some((ak, _, _, _)) if ak == k) {
                (bg_a, ch_a) = oasis::slide_pill_anim_alpha(bg_a, ch_a);
            }
        }
        // fix18: sembunyi = jangan gambar apa-apa (alpha
        // 0,0); hit tetap didaftar di bawah.
        if bg_a > 0.0 || ch_a > 0.0 {
            // fix23 (Mr Wan 2026-12-20 11:02 WIB, "untuk
            // chevronnya yang ke arah card itu
            // transparansinya 100% cuy, jadi nyatu gitu..
            // terus ke paling tepi baru agak gelap.."):
            // latar pill BUKAN lagi solid — gradasi
            // horizontal (grad_diag, stop dari
            // slide_pill_gradient_ends): sisi menghadap
            // kartu alpha 0 (nyatu sama kartu), tepi luar
            // gelap tipis alpha bg_a (0,25/0,45 fix18).
            // Glyph + alpha hover tidak berubah.
            let (a_left, a_right) = oasis::slide_pill_gradient_ends(left, bg_a);
            let (cx, cy) = ((r.left + r.right) / 2.0, (r.top + r.bottom) / 2.0);
            self.grad_diag(
                r,
                24.0,
                (r.left, cy),
                (r.right, cy),
                &[
                    (0.0, oasis::SLIDE_PILL_RGB, a_left),
                    (1.0, oasis::SLIDE_PILL_RGB, a_right),
                ],
            );
            // Batch 13 W2: chevron strip geser +/-2px situs.
            // Opacity ikut ch_a (pill meredup pas strip jalan).
            let chev = if left {
                "chevron-left"
            } else {
                "chevron-right"
            };
            self.icon_hover_at(
                chev,
                chev,
                cx,
                cy,
                28.0,
                color(1.0, 1.0, 1.0, ch_a),
                1.0,
                1.0,
                1.0,
                pill_hov,
            );
        }
        self.hit(
            r,
            action,
            // Batch 14 (port Space): tulisan geser DIHAPUS —
            // Space tidak punya teks
            // itu di mana pun (cuma aria-label tak terlihat).
            // Tooltip dihapus, bukan diganti kata lain.
            None,
        );
    }

    fn draw_sidebar(&mut self, h: f32) {
        // v0.1.39: sidebar sembunyi total = tidak ada panel/isi
        // sama sekali; yang tersisa cuma edge handle half-square
        // di draw_dividers (tepi kiri) buat buka lagi.
        if self.layout_hidden {
            return;
        }
        // Rail expand/collapse (Mr Wan 16:29 WIB): ciut = ikon
        // doang + tooltip, lebar = ikon+label sebaris. Toggle
        // half-square di baris titlebar sebaris logo (v0.1.43),
        // keadaan kesimpan di settings.
        let x = 8.0;
        let rw = self.rail_w();
        let collapsed = self.layout_collapsed;
        // fix15: kompresi kolom (oasis::sidebar_compact,
        // anggaran dihitung ulang buat ritme Space) — kolom
        // lebar penuh butuh panel_bottom >= 617 (kotak teks
        // footer 80, bukan cadangan 94 — padding atas 14px
        // footer itu kosong, lihat SIDEBAR_FOOTER_TEXT_BOX);
        // di bawah itu baris "+ Playlist" disembunyikan
        // penjaga kalau tidak dikompresi. Tahap: sembunyikan
        // kotak cari pintasan + divider + header
        // "Your Library" (cuma pintasan/label), lalu pitch
        // 48->46. panel_bottom dipakai juga buat anggaran
        // Recents + grup bawah, jadi dihitung di awal, bukan
        // sesudah baris Playlist seperti dulu. Grup bawah =
        // footer kontekstual Space + status live (bukan lagi
        // "Antrean N").
        let panel_bottom = h - NOWBAR_H - 16.0;
        let (compact, pitch) = oasis::sidebar_compact(panel_bottom, collapsed);
        // fix15: nav mulai y=52 di SEMUA mode (lebar + ciut,
        // oasis::sidebar_nav_top) — brand (logo 26px + teks
        // "Oasis") pindah ke dalam panel di atas nav, jadi
        // nav tidak lagi mulai y=16.
        let nav_y = oasis::sidebar_nav_top(collapsed);
        // Detail "Lagu Disukai" yang sedang dibuka = halaman
        // Disukai, bukan Home (tab tetap Home di balik detail;
        // tanpa ini Home + Disukai aktif berbarengan = dua
        // penanda aktif, melanggar SATU penanda).
        let liked_open = self
            .detail
            .as_ref()
            .map(|d| d.title.to_lowercase().contains("disukai"))
            .unwrap_or(false);
        let downloaded_open = self
            .detail
            .as_ref()
            .map(|d| d.title == "Downloaded")
            .unwrap_or(false);
        // Teks footer kontekstual (fix15, Space FOOT):
        // dipetakan dari tab + detail + kotak cari; angka
        // dari data ASLI (total lagu/playlist Home, jumlah
        // kategori Jelajah) — lihat oasis::sidebar_foot_text.
        let foot_ctx = if liked_open {
            oasis::SidebarFootCtx::Liked
        } else if downloaded_open {
            oasis::SidebarFootCtx::Downloads
        } else if self.detail.is_some() {
            oasis::SidebarFootCtx::Detail
        } else if !self.search_text.trim().is_empty() {
            oasis::SidebarFootCtx::Search
        } else {
            match self.tab {
                Tab::Home => oasis::SidebarFootCtx::Home,
                Tab::YouTube => oasis::SidebarFootCtx::Browse,
                Tab::Playlist => oasis::SidebarFootCtx::Library,
                Tab::Local => oasis::SidebarFootCtx::Local,
                Tab::History => oasis::SidebarFootCtx::History,
                Tab::Settings => oasis::SidebarFootCtx::Settings,
            }
        };
        let home_songs: usize = self
            .home_sections
            .iter()
            .map(|s| s.songs.len())
            .sum();
        let home_playlists: usize = self
            .home_sections
            .iter()
            .map(|s| s.playlists.len())
            .sum();
        let foot_text = oasis::sidebar_foot_text(
            foot_ctx,
            home_songs,
            home_playlists,
            self.explore_categories.len(),
            self.auth.is_some(),
            self.ui_lang,
        );
        // Brand (fix15, Space .side-brand: padding 4px 12px
        // 14px, gap 10px): logo 26px TANPA chip background
        // + teks "Oasis" 15px bold (f15b — Space font-weight
        // 700) — PINDAH dari titlebar ke dalam panel paling
        // atas. Logo x=12, teks x=48 (offset dari tepi panel;
        // x di sini = 8). Ciut: logo 26px di tengah panel,
        // tanpa teks. Panel mulai y=8 -> logo y=12..38,
        // pad bawah 14 -> nav mulai y=52.
        if self.logo_bmp.is_none() {
            self.logo_bmp =
                cover::decode_to(logo_bytes(), 96).and_then(|c| self.bitmap_from_cover(&c));
        }
        let logo_cx = if collapsed {
            x + rw / 2.0
        } else {
            x + 12.0 + 13.0
        };
        let logo_r = rect(logo_cx - 13.0, 12.0, logo_cx + 13.0, 38.0);
        match &self.logo_bmp {
            Some(bmp) => unsafe {
                self.target.DrawBitmap(
                    bmp,
                    Some(&logo_r),
                    1.0,
                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    None,
                );
            },
            None => self.icon(
                "music",
                logo_cx,
                25.0,
                22.0,
                color(TURQ().0, TURQ().1, TURQ().2, 1.0),
            ),
        }
        if !collapsed {
            self.text(
                "Oasis",
                &self.f15b.clone(),
                rect(x + 48.0, 12.0, x + rw - 12.0, 38.0),
                &self.ink(0.95),
            );
        }
        let nav = [
            (Tab::Home, "house", "Home", Action::TabHome),
            (Tab::YouTube, "compass", "Browse", Action::TabYt),
            (Tab::Playlist, "library", "Library", Action::TabPlaylist),
            (Tab::History, "history", "History", Action::TabHistory),
        ];
        let mut y = nav_y;
        for (tab, icon, label, action) in nav.iter() {
            // fix15 (Space .nav-item: width 100%, height 44,
            // margin 0 0 4px, padding 0 12px, gap 16): baris
            // FULL-WIDTH (dulu inset 8px), pitch 48 (dulu 50),
            // ikon 20px di x=12 (pusat x+22), label x=48
            // (dulu x+60, gap 24 -> 16).
            let r = rect(x, y, x + rw, y + 44.0);
            // v0.1.43: aktif TANPA blok — cukup ikon+teks turquoise
            // (Mr Wan 2026-12-13: blok teal membulat "nggk enak
            // banget lihatnya"). Hover tetap isi halus 0.07, hanya
            // pas tidak aktif (hover di atas aktif = blok lagi).
            let active = self.tab == *tab && !(*tab == Tab::Home && liked_open);
            // fix15: flash baris yang BARU jadi aktif (Space
            // iaNavBg: bg turq 0.30 -> 0, 0.8 dtk) + label
            // slide (iaNavLbl, 0.5 dtk) — mengikuti pola
            // icon_nav_anim yang ada.
            let flash_ms = match self.icon_nav_anim {
                Some((atab, start)) if atab == *tab => {
                    Some(start.elapsed().as_millis())
                }
                _ => None,
            };
            let flash_bg = flash_ms
                .map(oasis::nav_flash_bg_alpha)
                .unwrap_or(0.0);
            if flash_bg > 0.0 {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, flash_bg)),
                );
            }
            if !active && self.hov(r) {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)),
                );
            }
            let c = if active {
                color(TURQ().0, TURQ().1, TURQ().2, 1.0)
            } else {
                color(DIM().0, DIM().1, DIM().2, 1.0)
            };
            // v0.1.56 fix batch 11 W2: pop ikon nav yang BARU
            // jadi aktif (scale 1 -> 1,18 -> 1, 250ms) —
            // penanda aktif tetap ikon+teks TURQ tanpa blok
            // (aturan 0.1.43), pop-nya cuma gerakan.
            let nav_scale = match self.icon_nav_anim {
                Some((atab, start)) if atab == *tab => {
                    let t =
                        oasis::icon_anim_t(start.elapsed().as_millis(), oasis::ICON_ANIM_NAV_MS);
                    oasis::icon_pop(t, 0.18).0
                }
                _ => 1.0,
            };
            // fix15 (Space .nav-item.active .ic scale 1.12):
            // SEMUA ikon nav scale 1.12 pas aktif — dulu cuma
            // Library yang scale 1.12 (batch 14).
            let nav_scale = if active {
                nav_scale * 1.12
            } else {
                nav_scale
            };
            // Label slide flash (iaNavLbl): geser -7px ->
            // 0, opacity 0.3 -> 1 selama 0.5 dtk.
            let (lbl_dx, lbl_op) = flash_ms
                .map(oasis::nav_flash_label)
                .unwrap_or((0.0, 1.0));
            // fix16 (port CSS Space .ic.solid): ikon nav yang
            // AKTIF render SOLID turq — house/compass diisi +
            // cutout panel.
            // fix17 (Mr Wan 06:22 WIB, "History & Library ikut
            // SOLID" — keputusan dia MENANG atas Space):
            // history/library JUGA solid beneran sekarang
            // (Space .ic.solid.nav-history/.nav-library
            // memang outline stroke 2.7/3.1 — itu yang
            // ditiru fix16 — tapi dia minta solid). Mask
            // history-solid = cakram + jarum cutout,
            // library-solid = 4 batang buku terisi.
            // Spec hover tetap nama asli (compass aktif tetap bisa
            // putar 360 pas hover, kayak Space).
            let mask: &'static str = if active {
                match *icon {
                    "house" => "house-solid",
                    "compass" => "compass-solid",
                    "library" => "library-solid",
                    "history" => "history-solid",
                    _ => icon,
                }
            } else {
                icon
            };
            if collapsed {
                // Batch 13 W2: hover micro-animation Lucide
                // menumpang di atas pop nav batch 11
                // (nav_scale): compass = putar 360 spring;
                // house/library/history = diam (tidak ada
                // definisi portabel).
                self.icon_hover_at(
                    icon,
                    mask,
                    x + rw / 2.0,
                    y + 22.0,
                    20.0,
                    c,
                    nav_scale,
                    nav_scale,
                    1.0,
                    self.hov(r),
                );
                self.hit(r, *action, Some(label));
            } else {
                self.icon_hover_at(
                    icon,
                    mask,
                    x + 22.0,
                    y + 22.0,
                    20.0,
                    c,
                    nav_scale,
                    nav_scale,
                    1.0,
                    self.hov(r),
                );
                let lc = color(c.r, c.g, c.b, lbl_op);
                self.text(
                    label,
                    &self.f13b.clone(),
                    rect(x + 48.0 + lbl_dx, y, x + rw - 12.0, y + 44.0),
                    &self.brush(lc),
                );
                self.hit(r, *action, None);
            }
            y += pitch;
        }
        // Kotak cari KECIL sidebar (revisi Resona 0.1.47,
        // mode lebar saja): pintasan ke kotak cari konten
        // Home — SATU input beneran di sana, ini bukan input
        // kedua (anti-dobel). Ciut: tidak ada (tanpa label).
        // v0.1.49: di window pendek kotak ini + divider +
        // header "Your Library" DISEMBUNYIKAN (compact) —
        // pintasan dan label mengalah buat nav + grup bawah
        // yang muat.
        // fix15 (Space .side-search: margin 6px 0 0, height
        // 40px, padding 0 11px, gap 16px): FULL-WIDTH (dulu
        // inset 8px), tinggi 40 (dulu 36), ikon 20px di
        // x=11 (pusat x+21, dulu 16px di x+20), teks 12px
        // di x=47 (dulu x+36). Radius tetap 14, bg CARD tetap.
        if !collapsed && !compact {
            y += 6.0;
            let sbox = rect(x, y, x + rw, y + 40.0);
            self.rr(
                sbox,
                RADIUS,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
            );
            // Batch 13 W2: search sidebar lompat kecil
            // situs (x [0,0,-3,0], y [0,-4,0,0], 1000ms).
            self.icon_hover_at(
                "search",
                "search",
                x + 21.0,
                y + 20.0,
                20.0,
                color(DIM().0, DIM().1, DIM().2, 1.0),
                1.0,
                1.0,
                1.0,
                self.hov(sbox),
            );
            let shown = if self.search_text.is_empty() {
                "Search".to_string()
            } else {
                self.search_text.clone()
            };
            let brush = if self.search_text.is_empty() {
                self.dim(0.8)
            } else {
                self.ink(0.95)
            };
            self.text(
                &shown,
                &self.f12.clone(),
                rect(x + 47.0, y, x + rw - 8.0, y + 40.0),
                &brush,
            );
            self.hit(sbox, Action::SidebarSearch, Some("Search (Ctrl+K)"));
            y += 40.0;
            // Divider GARIS di atas "Your Library" (v0.1.50,
            // Mr Wan 21:51 WIB): nav Home/Browse/Library/
            // History dipisah garis tipis dari seksi library.
            // Garis polos 1px DIM 0,30 — BUKAN motif gelombang
            // (motif gelombang tetap dilarang, 16:20 WIB).
            // fix15 (Space .side-divider: margin 16px 12px
            // 12px): margin 16 atas + 12 bawah (dulu 8 atas),
            // inset x+12..x+rw-12 (dulu x+16).
            y += 16.0;
            self.fill(
                rect(x + 12.0, y, x + rw - 12.0, y + 1.0),
                &self.brush(color(DIM().0, DIM().1, DIM().2, 0.30)),
            );
            y += 1.0 + 12.0;
            // Your Library (revisi Resona 0.1.47): header seksi
            // di atas baris Liked songs / Downloads / Lokal.
            // fix15 (Space .side-label: padding 0 12px,
            // height 22px): x=12 (dulu x+16), tinggi 22
            // (dulu 24), font 12 dim tetap.
            self.text(
                "Your Library",
                &self.f12.clone(),
                rect(x + 12.0, y, x + rw - 12.0, y + 22.0),
                &self.dim(1.0),
            );
            y += 22.0;
        }
        let rows: [(&str, &str, Action, (f32, f32, f32)); 3] = [
            ("heart", "Liked songs", Action::LikedSongs, TURQ()),
            ("download", "Downloads", Action::Downloads, PALM()),
            ("folder-open", "Lokal", Action::TabLocal, SAND()),
        ];
        for (icon, label, act, tint) in rows {
            // v0.1.43: baris ini akhirnya punya penanda aktif
            // (dulu tidak ada sama sekali). Disukai aktif = detail
            // lagu disukai sedang dibuka; Lokal aktif = tab Local;
            // Downloads aktif = detail Downloaded dibuka (v0.1.47:
            // sudah punya halaman beneran, bukan status lagi).
            let active = match act {
                Action::LikedSongs => liked_open,
                Action::TabLocal => self.tab == Tab::Local,
                Action::Downloads => downloaded_open,
                _ => false,
            };
            // fix15 (Space .lib-item: width 100%, height 44,
            // margin 0 0 4px, padding 0 12px, gap 10px):
            // FULL-WIDTH (dulu inset 8px), pitch 48 (dulu 50).
            let r = rect(x, y, x + rw, y + 44.0);
            if !active && self.hov(r) {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)),
                );
            }
            // Chip identitas warna tetap (bukan penanda aktif);
            // aktif dibaca dari label turquoise (lebar) / outline
            // tipis menempel chip (ciut, label tidak ada).
            // fix15 (Space .lib-chip: 26x26, radius 8, ikon
            // 15px, warna ikon gelap #1A1206 via on_fill_c):
            // chip 30x30 -> 26x26 (dulu 30x30), ikon 17 -> 15,
            // chip x=12 (dulu x+21), label x=48 (dulu x+60),
            // gap chip-label 10.
            let chip = if collapsed {
                rect(x + rw / 2.0 - 13.0, y + 9.0, x + rw / 2.0 + 13.0, y + 35.0)
            } else {
                rect(x + 12.0, y + 9.0, x + 38.0, y + 35.0)
            };
            self.rr(
                chip,
                RADIUS_SM,
                &self.brush(color(tint.0, tint.1, tint.2, 0.85)),
            );
            if collapsed && active {
                self.outline_rr(chip, RADIUS_SM);
            }
            // Batch 13 W2: heart/download/folder-open di
            // chip baris Library — heart pulse, download y+2
            // (adaptasi), folder-open goyang rotate situs.
            // fix17 (Mr Wan 06:22 WIB, SOLID): baris Library
            // pas aktif ikonnya SOLID (mask varian terisi) —
            // label sudah turq dari dulu. Spec hover tetap
            // nama asli (animasi ikut spec, bukan mask).
            let mask = if active {
                match icon {
                    "heart" => "heart-fill",
                    "download" => "download-solid",
                    "folder-open" => "folder-open-solid",
                    _ => icon,
                }
            } else {
                icon
            };
            self.icon_hover_at(
                icon,
                mask,
                (chip.left + chip.right) / 2.0,
                y + 22.0,
                15.0,
                on_fill_c(tint, 1.0),
                1.0,
                1.0,
                1.0,
                self.hov(r),
            );
            if !collapsed {
                let lc = if active {
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0)
                } else {
                    color(DIM().0, DIM().1, DIM().2, 1.0)
                };
                self.text(
                    label,
                    &self.f13b.clone(),
                    rect(x + 48.0, y, x + rw - 12.0, y + 44.0),
                    &self.brush(lc),
                );
            }
            self.hit(r, act, Some(label));
            y += pitch;
        }
        // Grup bawah + anggarannya dihitung DI SINI (v0.1.49,
        // angka fix15), sebelum Recents: show_status butuh y
        // sesudah baris lib, dan anggaran Recents butuh
        // group_top (dulu anggaran Recents = panel_bottom-182
        // yang lupa baris Playlist 44 + gap 8 sesudahnya —
        // pas Recents tampil, Playlist tetap nabrak grup bawah
        // 28px bahkan di h=900). group_top yang sama dipakai
        // clip + cek muat baris Playlist di bawah.
        // fix15: grup bawah = footer kontekstual Space
        // (bottom-anchored, cadangan 94: pad 14 + maks 4
        // baris x 18 + 8) + status live di atasnya (cadangan
        // 52) HANYA bila status tidak kosong DAN berbeda dari
        // teks FOOT view itu — status adalah satu-satunya
        // kanal feedback, jadi tetap ada jalurnya; saat tidak
        // ada status, sidebar sama persis seperti Space.
        // Baris "Antrean N" DIHAPUS (jumlah antrean terlihat
        // di panel antrean). Baris Playlist (44) + gap 8
        // sesudah y HARUS muat di atas group_top; kalau
        // tidak, status dilepas dan grup bawah tinggal
        // footer (ciut: grup bawah cuma pad 8, tanpa
        // footer/status — ikut Space yang menyembunyikan
        // .side-foot pas ciut).
        // fix15-threshold: group_top pakai kotak teks footer
        // 80 (SIDEBAR_FOOTER_TEXT_BOX), bukan cadangan 94 —
        // padding atas 14px footer itu kosong, jadi baris
        // Playlist cukup clear kotak teks + gap 8.
        let show_status = !collapsed
            && !self.status.is_empty()
            && self.status != foot_text
            && panel_bottom
                - oasis::SIDEBAR_FOOTER_TEXT_BOX
                - oasis::SIDEBAR_STATUS_RESERVE
                >= y + 52.0;
        let group_top = if collapsed {
            panel_bottom - 8.0
        } else {
            panel_bottom
                - oasis::SIDEBAR_FOOTER_TEXT_BOX
                - if show_status {
                    oasis::SIDEBAR_STATUS_RESERVE
                } else {
                    0.0
                }
        };
        // Penjaga clip (v0.1.49): di window sangat pendek
        // Recents/Playlist tidak boleh mengecat grup bawah —
        // potong visual di group_top-8 (hit di bawah dicek
        // muat dulu, jadi tidak ada hit tak terlihat).
        let clipped = if group_top - 8.0 > y {
            unsafe {
                self.target.PushAxisAlignedClip(
                    &rect(x, y, x + rw, group_top - 8.0),
                    windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                );
            }
            true
        } else {
            false
        };
        // Recents (revisi Resona 0.1.47, mode lebar saja):
        // riwayat putar ASLI dari seksi Riwayat Home (server
        // pas login; tamu = kosong, seksi disembunyikan).
        // Baris ringkas 40px, jumlah menyesuaikan tinggi
        // jendela (maks 5) biar tidak nabrak grup bawah.
        if !collapsed {
            if let Some(si) = self
                .home_sections
                .iter()
                .position(|s| s.title.to_lowercase().contains("riwayat"))
            {
                // Indeks = posisi di daftar TAMPIL (filter
                // "tidak tertarik"), sama kayak HomeSong.
                let songs: Vec<_> = self.home_sections[si]
                    .songs
                    .iter()
                    .filter(|t| {
                        !oasis::hidden::is_hidden(t, &self.hidden_tracks, &self.hidden_artists)
                    })
                    .cloned()
                    .collect();
                if !songs.is_empty() {
                    // Anggaran Recents (v0.1.49): berakhir
                    // sebelum baris Playlist (44) + gap 8 di
                    // atas grup bawah — 60 = 44 + 8 + 8 margin
                    // dari rumus n di bawah (avail-28)/40.
                    let avail = group_top - y - 60.0;
                    let n = ((avail - 28.0) / 40.0).floor().max(0.0) as usize;
                    let n = n.min(5).min(songs.len());
                    if n > 0 {
                        self.text(
                            "Recents",
                            &self.f12.clone(),
                            rect(x + 16.0, y, x + rw - 16.0, y + 24.0),
                            &self.dim(1.0),
                        );
                        y += 28.0;
                        for i in 0..n {
                            let t = &songs[i];
                            let r = rect(x + 8.0, y, x + rw - 8.0, y + 36.0);
                            if self.hov(r) {
                                self.rr(
                                    r,
                                    RADIUS,
                                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)),
                                );
                            }
                            let th = rect(r.left + 4.0, r.top + 2.0, r.left + 36.0, r.bottom - 2.0);
                            self.rr(
                                th,
                                RADIUS_SM,
                                &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
                            );
                            match self.thumbs.get(&t.key()).flatten() {
                                Some(bmp) => self.cover_rounded(&bmp, th, 1.0, RADIUS_SM),
                                None => self.icon(
                                    "music",
                                    (th.left + th.right) / 2.0,
                                    (th.top + th.bottom) / 2.0,
                                    14.0,
                                    color(DIM().0, DIM().1, DIM().2, 0.8),
                                ),
                            }
                            self.text(
                                &t.title,
                                &self.f12.clone(),
                                rect(th.right + 8.0, r.top, r.right - 8.0, r.bottom),
                                &self.ink(0.95),
                            );
                            self.hit(r, Action::HomeSong(si, i), Some(self.tr(T::PlayThis)));
                            y += 40.0;
                        }
                        y += 8.0;
                    }
                }
            }
        }
        // Baris "+ Playlist" (v0.1.49): digambar HANYA kalau
        // muat penuh di atas grup bawah (y+44 <= group_top-8).
        // Di window sangat pendek baris ini disembunyikan
        // sementara (buat playlist tetap lewat tab Library),
        // daripada menimpa grup bawah seperti dulu.
        // Clip di atas dipasang sebelum Recents, dilepas di
        // sini sesudah baris Playlist.
        if y + 44.0 <= group_top - 8.0 {
            // fix15 (Space .lib-item + .lib-plus): baris
            // FULL-WIDTH (dulu inset 8px), pitch 48; plus
            // masuk kotak 26x26 transparan (.lib-plus, ikon
            // plus 20px turquoise) di x=12 (dulu plus 20px
            // tanpa kotak, pusat x+36); label "Playlist"
            // x=48 (dulu x+60). Ciut: kotak 26x26 di tengah.
            let pr = rect(x, y, x + rw, y + 44.0);
            // v0.1.43: + Playlist akhirnya punya penanda aktif
            // (tab Playlist). Ikon plus memang selalu turquoise,
            // jadi aktif dibaca dari label (lebar) / outline tipis
            // 26x26 menempel kotak plus (ciut, label tidak ada).
            let pl_active = self.tab == Tab::Playlist;
            if !pl_active && self.hov(pr) {
                self.rr(
                    pr,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)),
                );
            }
            let plus_cx = if collapsed {
                x + rw / 2.0
            } else {
                x + 12.0 + 13.0
            };
            if collapsed && pl_active {
                self.outline_rr(
                    rect(plus_cx - 13.0, y + 9.0, plus_cx + 13.0, y + 35.0),
                    RADIUS_SM,
                );
            }
            // Batch 13 W2: plus baris Playlist sidebar
            // putar 180 spring situs.
            self.icon_hover_at(
                "plus",
                "plus",
                plus_cx,
                y + 22.0,
                20.0,
                color(TURQ().0, TURQ().1, TURQ().2, 1.0),
                1.0,
                1.0,
                1.0,
                self.hov(pr),
            );
            if !collapsed {
                let plc = if pl_active {
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0)
                } else {
                    color(DIM().0, DIM().1, DIM().2, 1.0)
                };
                self.text(
                    "Playlist",
                    &self.f13b.clone(),
                    rect(x + 48.0, y, x + rw - 12.0, y + 44.0),
                    &self.brush(plc),
                );
            }
            // v0.1.52 (Mr Wan 02:29 WIB): "+" bukan langsung
            // buat — buka menu "New playlist" + "Import a
            // playlist from a link". Buat langsung tetap ada
            // di dalam menu (LibPlusNew = TabPlaylistCreate).
            self.hit(pr, Action::LibPlusMenu, Some(self.tr(T::NewPlaylistTip)));
        }
        if clipped {
            unsafe { self.target.PopAxisAlignedClip() };
        }
        // Grup bawah rail (fix15, Space .side-foot): footer
        // kontekstual bottom-anchored (f12, dim, line-height
        // 1.5, padding 14px atas — rect teks panel_bottom-80
        // .. panel_bottom-8) + status live di atasnya HANYA
        // bila status tidak kosong dan berbeda dari teks
        // FOOT (f11wrap, dim 0.9). Mode lebar saja; ciut:
        // footer + status disembunyikan (ikut Space).
        // group_top + show_status sudah dihitung di atas
        // (sebelum Recents) — jangan hitung ulang. Foto akun
        // tampil di Settings > Account (bukan di sini).
        if !collapsed {
            if show_status {
                self.text(
                    &self.status.clone(),
                    &self.f11wrap.clone(),
                    rect(x + 12.0, group_top + 4.0, x + rw - 12.0, group_top + 48.0),
                    &self.dim(0.9),
                );
            }
            self.text(
                &foot_text,
                &self.f12wrap.clone(),
                rect(
                    x + 12.0,
                    panel_bottom - oasis::SIDEBAR_FOOTER_RESERVE + 14.0,
                    x + rw - 12.0,
                    panel_bottom - 8.0,
                ),
                &self.dim(1.0),
            );
        }
    }

    /// Satu baris lagu, dipakai Search/Home/Detail/Playlist/Lokal.
    /// `add` = aksi tombol + (tambah ke playlist), `remove` = tombol x.
    /// `lifted` (fix11 W1) = baris yang sedang di-drag: bg CARD
    /// 0.92 + outline SAND, kontrol (+/×/grip/durasi) tetap
    /// digambar lengkap TANPA hit (klik tidak jalan selama drag).
    fn song_row(
        &mut self,
        x: f32,
        w: f32,
        y: f32,
        t: &Track,
        action: Action,
        add: Option<Action>,
        remove: Option<Action>,
        drag: Option<Action>,
        lifted: bool,
    ) {
        let r = rect(x + PAD, y + 2.0, x + w - PAD, y + ROW_H - 2.0);
        let is_cur = self.current_track().map(|c| c.key()) == Some(t.key());
        if lifted {
            self.rr(
                r,
                RADIUS,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 0.92)),
            );
        } else {
            self.rr(
                r,
                RADIUS,
                &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)),
            );
            self.grad_card(
                rect(r.left + 2.0, r.top + 2.0, r.right - 2.0, r.bottom - 2.0),
                RADIUS,
                0.34,
            );
        }
        if is_cur && !lifted {
            self.rr(
                r,
                RADIUS,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14)),
            );
        } else if self.hov(r) && !lifted {
            self.rr(
                r,
                RADIUS,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)),
            );
        }
        let th = rect(r.left + 8.0, r.top + 6.0, r.left + 48.0, r.bottom - 6.0);
        self.rr(
            th,
            6.0,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        let bmp = self.thumbs.get(&t.key()).flatten();
        match bmp {
            Some(bmp) => self.cover_rounded(&bmp, th, 1.0, 6.0),
            None => {
                self.icon(
                    "music",
                    (th.left + th.right) / 2.0,
                    (th.top + th.bottom) / 2.0,
                    20.0,
                    color(DIM().0, DIM().1, DIM().2, 0.75),
                );
            }
        }
        let mut right = r.right - 64.0;
        if remove.is_some() {
            right -= 40.0;
        }
        if add.is_some() {
            right -= 40.0;
        }
        if drag.is_some() {
            right -= 40.0; // ruang gagang 6-titik di kanan
        }
        let title_brush = if is_cur {
            self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0))
        } else {
            self.ink(1.0)
        };
        self.text(
            &t.title,
            &self.f13b.clone(),
            rect(th.right + 12.0, r.top + 2.0, right, r.top + 26.0),
            &title_brush,
        );
        let sub = if t.album.is_empty() {
            t.artist.clone()
        } else {
            format!("{} • {}", t.artist, t.album)
        };
        self.text(
            &sub,
            &self.f12.clone(),
            rect(th.right + 12.0, r.top + 26.0, right, r.bottom - 2.0),
            &self.dim(1.0),
        );
        let dur = if t.duration_sec > 0.0 {
            oasis::fmt_dur(t.duration_sec)
        } else {
            "--:--".to_string()
        };
        // Slot kanan dari oasis::song_row_right (fix batch 5
        // item 8): durasi + "+" (+ "x" + gagang drag). TIDAK
        // ADA lagi ikon "pause" di baris yang diputar — dulu
        // digambar di r.right-76, menumpuk ke kotak "+" dan
        // terbaca "+□□" (2 rect stroke kosong). Penanda baris
        // diputar cukup tint + judul turquoise di atas.
        let slots = oasis::song_row_right(
            r.right,
            add.is_some(),
            remove.is_some(),
            drag.is_some(),
        );
        self.text(
            &dur,
            &self.f12r.clone(),
            rect(slots.dur_l, r.top, slots.dur_r, r.bottom),
            &self.dim(1.0),
        );
        // `lifted`: kontrol tetap digambar (ikon saja, tanpa
        // hit) — baris terangkat satu unit utuh; klik tidak
        // jalan selama drag berlangsung.
        if !lifted {
            self.hit(r, action, None);
        }
        // Tombol sesudah hit baris supaya menang di hit-test terbalik.
        let cy = (r.top + r.bottom) / 2.0;
        if let Some(act) = add {
            if lifted {
                self.icon(
                    "plus",
                    slots.add_cx.unwrap(),
                    cy,
                    18.0,
                    color(INK().0, INK().1, INK().2, 0.85),
                );
            } else {
                self.icon_btn(
                    slots.add_cx.unwrap(),
                    cy,
                    36.0,
                    "plus",
                    18.0,
                    color(INK().0, INK().1, INK().2, 0.85),
                    act,
                    self.tr(T::AddToPlaylist),
                );
            }
        }
        if let Some(act) = remove {
            if lifted {
                self.icon(
                    "x",
                    slots.remove_cx.unwrap(),
                    cy,
                    18.0,
                    color(INK().0, INK().1, INK().2, 0.85),
                );
            } else {
                self.icon_btn(
                    slots.remove_cx.unwrap(),
                    cy,
                    36.0,
                    "x",
                    18.0,
                    color(INK().0, INK().1, INK().2, 0.85),
                    act,
                    self.tr(T::RemoveFromPlaylist),
                );
            }
        }
        // Gagang drag 6-titik (v0.1.47, port APK v27): paling
        // kanan, didaftar paling akhir supaya menang.
        if let Some(act) = drag {
            let (gx, gy) = (slots.drag_cx.unwrap(), cy);
            for (dx, dy) in [
                (-4.0, -7.0),
                (4.0, -7.0),
                (-4.0, 0.0),
                (4.0, 0.0),
                (-4.0, 7.0),
                (4.0, 7.0),
            ] {
                self.circle(
                    gx + dx,
                    gy + dy,
                    1.8,
                    &self.brush(color(DIM().0, DIM().1, DIM().2, 0.9)),
                );
            }
            if !lifted {
                self.hit(
                    rect(r.right - 48.0, r.top, r.right - 12.0, r.bottom),
                    act,
                    Some(self.tr(T::DragReorderPlaylist)),
                );
            }
        }
        if lifted {
            self.drag_outline(r, RADIUS);
        }
    }

    /// Kartu lagu kotak 1:1 (v0.1.46, APK v10: TANPA ikon play
    /// di kartu mana pun — klik kartu = play). Cover inset 8
    /// rounded 6, fade diagonal bawah, judul/artis di atas
    /// fade, teks selebar cover penuh (dulu judul dibatasi
    /// cov.right-52 buat lingkaran play yang sekarang dibuang).
    /// Lagu yang sedang diputar: tint turquoise seperti baris.
    /// Dipakai Home Card + detail Card + playlist lokal Card.
    fn song_card(&mut self, r: D2D_RECT_F, t: &Track, action: Action) {
        let is_cur = self.current_track().map(|c| c.key()) == Some(t.key());
        // v0.1.52 (Mr Wan 02:25 WIB): cover FULL-BLEED —
        // cover nempel penuh ke tepi kartu (tanpa inset 8px /
        // frame di dalam kartu), kayak APK. Dulu cover inset
        // 8 radius 6 di atas kartu = tepi kartu kelihatan
        // sebagai bingkai. Sekarang cover = kartu itu sendiri
        // (radius kartu RADIUS), teks fade di atasnya.
        self.rr(
            r,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 0.65)),
        );
        if is_cur {
            self.rr(
                r,
                RADIUS,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14)),
            );
        } else if self.hov(r) {
            self.rr(
                r,
                RADIUS_SM,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)),
            );
        }
        match self
            .thumbs_big
            .get(&t.key())
            .flatten()
            .or_else(|| self.thumbs.get(&t.key()).flatten())
        {
            Some(bmp) => self.cover_rounded(&bmp, r, 1.0, RADIUS),
            None => self.icon(
                "music",
                (r.left + r.right) / 2.0,
                (r.top + r.bottom) / 2.0,
                28.0,
                color(TURQ().0, TURQ().1, TURQ().2, 1.0),
            ),
        }
        self.grad_diag(
            r,
            RADIUS,
            (r.left, r.bottom),
            (r.right, r.top),
            &[
                (0.0, BG(), 0.94),
                (0.35, BG(), 0.62),
                (0.60, BG(), 0.30),
                (0.82, BG(), 0.10),
                (1.0, BG(), 0.0),
            ],
        );
        let title_b = if is_cur {
            self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0))
        } else {
            self.ink(1.0)
        };
        self.text(
            &t.title,
            &self.f13b.clone(),
            rect(
                r.left + 12.0,
                r.bottom - 56.0,
                r.right - 12.0,
                r.bottom - 32.0,
            ),
            &title_b,
        );
        self.text(
            &t.artist,
            &self.f12.clone(),
            rect(
                r.left + 12.0,
                r.bottom - 32.0,
                r.right - 12.0,
                r.bottom - 12.0,
            ),
            &self.dim(1.0),
        );
        // fix16 Glass: tepi kartu .10 (Space .mix-card img).
        self.glass_edge(r, RADIUS, 0.10, 0.0);
        self.hit(r, action, None);
    }

    /// Strip lagu Home (v0.1.51, perintah Mr Wan 21:44 WIB):
    /// seksi lagu Card = SATU baris horizontal yang bisa
    /// di-drag/swipe kayak APK (bukan grid vertikal diam
    /// 0.1.46-0.1.50). Mekanisme sama persis kayak strip
    /// playlist 0.1.50: drag ikut jari, lepas = berhenti di
    /// situ TANPA SNAP (fix batch 9, item 6 — dulu snap
    /// 600ms easeInOutCubic), peel NYINGKAP berbasis lebar
    /// (peel_rects,
    /// v0.1.56 fix batch 4, spek §10 + APK v6/v7: tinggi/gap
    /// tetap, cover terungkap bukan di-scale; ScrollCraft
    /// 0.1.54 dicabut di strip ini) — v0.1.56 fix batch 9
    /// (spek §27): cover CENTER_CROP ke rect kelihatan,
    /// tanpa parallax, label tanpa fade, alpha tepi 1,0.
    /// Klik (|dx|<6) diteruskan ke hit kartu di strip_drag_end. `songs` = potongan lagu
    /// seksi; `act(i)` = aksi klik kartu ke-i (indeks ASLI
    /// di seksi — pemanggil yang menggesernya, mis. quick
    /// picks +8). `id` = kunci scroll/geometri (lihat
    /// StripKind::HomeSongs). Kembalian: y sesudah strip
    /// (y + card_w + GAP kalau ada lagu, y utuh kalau
    /// kosong) — total_h draw_home WAJIB pakai rumus sama.
    fn draw_song_strip(
        &mut self,
        x: f32,
        w: f32,
        y: f32,
        top: f32,
        bottom: f32,
        songs: &[Track],
        id: usize,
        card_w: f32,
        act: impl Fn(usize) -> Action,
    ) -> f32 {
        if songs.is_empty() {
            return y;
        }
        let kind = StripKind::HomeSongs(id);
        let total = songs.len() as f32 * (card_w + GAP) - GAP;
        let view = w - PAD * 2.0;
        self.home_songs_geom.insert(id, (total, view, card_w + GAP));
        let max = (total - view).max(0.0);
        let scroll = self.strip_scroll(kind).clamp(0.0, max);
        let strip_r = rect(x + PAD, y, x + w - PAD, y + card_w);
        let clipped = if strip_r.bottom > top && strip_r.top < bottom {
            // fix16: clip viewport strip ROUNDED (RADIUS = radius
            // kartu) — singkap tetap rounded, bukan kotak rigid.
            // Deviasi dari spek tugas (16px): radius kartu
            // desktop RADIUS = 14, clip 16 akan men-shave sudut
            // kartu 2px. Pop-nya PopLayer (pola push_rounded_clip).
            self.push_rounded_clip(strip_r, RADIUS)
        } else {
            false
        };
        for (i, t) in songs.iter().enumerate() {
            let cx0 = x + PAD + i as f32 * (card_w + GAP) - scroll;
            if cx0 + card_w < x + PAD || cx0 > x + w - PAD {
                continue;
            }
            // v0.1.56 fix batch 4 (spek §10 + APK v6/v7):
            // peel NYINGKAP berbasis lebar — kartu digambar
            // di rect layout penuh (tinggi/gap tetap, TIDAK
            // di-scale, TIDAK turun); yang menyempit cuma
            // lebar kelihatan, dipotong clip strip di tepi.
            // ScrollCraft 0.1.54 (skala 0,82 + turun 12px)
            // DICABUT di strip ini: video referensi kartu
            // tepi tingginya sama persis, cuma lebarnya
            // terpotong viewport. Hit tetap selebar kartu penuh.
            // v0.1.56 fix batch 9 (spek §27): cover CENTER_CROP
            // ke rect kelihatan (peel_rects) — tanpa parallax,
            // alpha tepi 1,0.
            let (rt, cvt, vis_w, alpha) =
                oasis::peel_rects(cx0, y, card_w, x + PAD, x + w - PAD);
            if vis_w <= 0.0 {
                continue;
            }
            let r = rect(rt.0, rt.1, rt.2, rt.3);
            if r.bottom <= top || r.top >= bottom {
                continue;
            }
            let is_cur = self.current_track().map(|c| c.key()) == Some(t.key());
            self.rr(
                r,
                RADIUS,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 0.65 * alpha)),
            );
            if is_cur {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14 * alpha)),
                );
            } else if self.hov(r) {
                self.rr(
                    r,
                    RADIUS_SM,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10 * alpha)),
                );
            }
            // Cover FULL-BLEED (v0.1.52, Mr Wan 02:25 WIB):
            // cover = kartu itu sendiri (r), tanpa inset 8px
            // / frame di dalam kartu. v0.1.56 fix batch 9
            // (spek §27): cover CENTER_CROP ke rect kelihatan
            // (peel_rects) — tengah cover di tengah rect
            // kelihatan, terpotong clip kartu/strip, tanpa
            // parallax dan tanpa diskala.
            let cov = rect(cvt.0, cvt.1, cvt.2, cvt.3);
            let cc = self.push_rounded_clip(r, RADIUS);
            self.rr(
                cov,
                RADIUS,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0 * alpha)),
            );
            match self
                .thumbs_big
                .get(&t.key())
                .flatten()
                .or_else(|| self.thumbs.get(&t.key()).flatten())
            {
                Some(bmp) => self.cover_rounded(&bmp, cov, alpha, RADIUS),
                None => {
                    // fix17: strip lagu DULU tidak pernah minta
                    // cover sendiri — cuma nunggu batch
                    // fetch_home_thumbs (kecil, take 24 dari
                    // 53 lagu Home). Sekali gagal/dipotong/
                    // ter-evict = placeholder not musik
                    // selamanya (akar Mix lagu + Quick picks
                    // kosong di screenshot Mr Wan 06:22 WIB).
                    // Sekarang minta sendiri pas tampil
                    // (tier kecil 160, sama kayak batch;
                    // throttle 10 dtk di request_thumb).
                    if let Some(url) = &t.cover_url {
                        self.request_thumb(t.key(), oasis::cover_url_sized(url, 160), false);
                    }
                    self.icon(
                        "music",
                        (cov.left + cov.right) / 2.0,
                        (cov.top + cov.bottom) / 2.0,
                        28.0,
                        color(TURQ().0, TURQ().1, TURQ().2, 1.0 * alpha),
                    )
                }
            }
            if cc {
                unsafe { self.target.PopLayer() };
            }
            self.grad_diag(
                r,
                RADIUS,
                (r.left, r.bottom),
                (r.right, r.top),
                &[
                    (0.0, BG(), 0.94 * alpha),
                    (0.35, BG(), 0.62 * alpha),
                    (0.60, BG(), 0.30 * alpha),
                    (0.82, BG(), 0.10 * alpha),
                    (1.0, BG(), 0.0),
                ],
            );
            // v0.1.56 fix batch 5 ITEM 7: scrim bawah zona
            // label — gradasi diagonal saja meninggalkan
            // kanan-bawah terlalu terang, teks cover ("JADI
            // DUA") tabrakan sama label. Scrim vertikal
            // 56px (zona label) menutupi teks cover di bawah
            // label, label jadi satu-satunya teks terbaca.
            // Diagonal di atas tetap (desain tidak berubah).
            self.grad_diag(
                r,
                RADIUS,
                (r.left, r.bottom),
                (r.left, r.bottom - 56.0),
                &[
                    (0.0, BG(), 0.70 * alpha),
                    (0.55, BG(), 0.22 * alpha),
                    (1.0, BG(), 0.0),
                ],
            );
            // Label (v0.1.56 fix batch 9, spek §27): TANPA
            // fade — alpha 1,0 selalu, kepotong biasa di tepi
            // kayak Resona. Rect layout TETAP rect kartu penuh
            // (peel_label_rects): DrawText me-layout dari tepi
            // kiri rect, jadi memotong kiri rect akan me-restart
            // judul di tepi view, bukan memotongnya tengah kata.
            // Potongan ke rect kelihatan dikerjakan DrawText
            // CLIP (ke rect kartu) + clip strip selevel di atas
            // (PushAxisAlignedClip strip_r = view, aktif selama
            // loop ini) — label tampak hanya di irisan keduanya.
            let (title_r, artist_r) = oasis::peel_label_rects(rt);
            let title_b = if is_cur {
                self.brush(color(TURQ().0, TURQ().1, TURQ().2, alpha))
            } else {
                self.brush(color(INK().0, INK().1, INK().2, alpha))
            };
            self.text(
                &t.title,
                &self.f13b.clone(),
                rect(title_r.0, title_r.1, title_r.2, title_r.3),
                &title_b,
            );
            self.text(
                &t.artist,
                &self.f12.clone(),
                rect(artist_r.0, artist_r.1, artist_r.2, artist_r.3),
                &self.brush(color(DIM().0, DIM().1, DIM().2, alpha)),
            );
            // fix16 Glass: tepi kartu strip .10 (Space
            // .strip-card: border .10, tanpa backdrop-filter
            // dan tanpa kilap atas).
            self.glass_edge(r, RADIUS, 0.10, 0.0);
            self.hit(r, act(i), None);
        }
        if clipped {
            unsafe { self.target.PopLayer() };
        }
        // Rect strip (koordinat window) buat scroll trackpad
        // WM_MOUSEHWHEEL / Shift+wheel (v0.1.52).
        self.strip_rects.push((
            kind,
            rect(
                strip_r.left,
                strip_r.top + TITLEBAR_H,
                strip_r.right,
                strip_r.bottom + TITLEBAR_H,
            ),
        ));
        // Drag strip didaftar sesudah kartu (menang pas tekan),
        // pill slide sesudah drag (menang di zona pill). Klik
        // (|dx|<6) diteruskan ke hit kartu di strip_drag_end.
        self.hit(strip_r, Action::StripDrag(kind), None);
        if max > 0.0 {
            let (pl, pr) = (
                oasis::slide_pill_rect(x + PAD, x + w - PAD, y, card_w, true),
                oasis::slide_pill_rect(x + PAD, x + w - PAD, y, card_w, false),
            );
            if scroll > 0.0 {
                self.draw_slide_pill(
                    rect(pl.0, pl.1, pl.2, pl.3),
                    strip_r,
                    true,
                    Action::StripLeft(kind),
                );
            }
            if scroll < max {
                self.draw_slide_pill(
                    rect(pr.0, pr.1, pr.2, pr.3),
                    strip_r,
                    false,
                    Action::StripRight(kind),
                );
            }
        }
        y + card_w + GAP
    }

    /// Strip "Recommended artists" Home (v0.1.52, Mr Wan
    /// 02:26 + 02:29 WIB): kartu artis BULAT (lingkaran 84
    /// + nama di bawah, total 112) yang bisa di-slide kayak
    /// strip lagu — drag, tanpa snap, peel fade + edge scale.
    /// Avatar WAJIB lingkaran (APK v24): edge scale di sini
    /// mengecilkan DIAMETER, bukan lebar — tidak pernah
    /// gepeng/ellipse. Tanpa parallax (APK v25: peel HANYA
    /// buat kartu cover kotak, avatar/chip plain). Foto artis
    /// dari server (fix batch 5 item 2: resolve search B1 /
    /// halaman artis B2, cache per nama — lihat
    /// `innertube::artist_thumb`); inisial huruf cuma
    /// fallback kalau foto belum ke-load / tidak ada.
    /// Klik kartu = halaman artis (ArtistCard). Kembalian:
    /// y + 112 + GAP — total_h draw_home WAJIB pakai rumus
    /// sama.
    fn draw_artist_strip(&mut self, x: f32, w: f32, y: f32, top: f32, bottom: f32) -> f32 {
        let names = self.home_artists.clone();
        if names.is_empty() {
            return y;
        }
        let kind = StripKind::HomeArtists;
        let d = 84.0;
        let card_h = 112.0;
        let step = d + GAP;
        let total = names.len() as f32 * step - GAP;
        let view = w - PAD * 2.0;
        self.home_artists_total = total;
        self.home_artists_view = view;
        let max = (total - view).max(0.0);
        let scroll = self.strip_scroll(kind).clamp(0.0, max);
        let strip_r = rect(x + PAD, y, x + w - PAD, y + card_h);
        let clipped = if strip_r.bottom > top && strip_r.top < bottom {
            // fix16: clip strip ROUNDED (RADIUS) — lihat
            // draw_song_strip buat alasan 14 vs 16.
            self.push_rounded_clip(strip_r, RADIUS)
        } else {
            false
        };
        for (i, name) in names.iter().enumerate() {
            let cx0 = x + PAD + i as f32 * step - scroll;
            if cx0 + d < x + PAD || cx0 > x + w - PAD {
                continue;
            }
            let (vis_w, _) = oasis::strip_card_reveal(cx0, d, x + PAD, x + w - PAD);
            if vis_w <= 0.0 {
                continue;
            }
            let (scale, dy, alpha) =
                oasis::scrollcraft(cx0 + d / 2.0, x + PAD, x + w - PAD, vis_w / d);
            let dd = d * scale;
            let ccx = cx0 + d / 2.0;
            let ccy = y + d / 2.0 + dy;
            let r = rect(cx0, y, cx0 + d, y + card_h);
            if r.bottom <= top || r.top >= bottom {
                continue;
            }
            self.circle(
                ccx,
                ccy,
                dd / 2.0,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0 * alpha)),
            );
            // Foto artis (fix batch 5 item 2); kalau belum
            // ke-load / server tidak kirim foto, inisial
            // huruf turquoise pola Library.
            if !self.artist_photo(name, ccx, ccy, dd / 2.0, alpha) {
                let initial = name
                    .chars()
                    .next()
                    .unwrap_or('?')
                    .to_string()
                    .to_uppercase();
                self.text(
                    &initial,
                    &self.f15bc.clone(),
                    rect(ccx - dd / 2.0, ccy - 16.0, ccx + dd / 2.0, ccy + 16.0),
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, alpha)),
                );
            }
            self.text(
                name,
                &self.f12c.clone(),
                rect(cx0 - 4.0, y + d + 8.0, cx0 + d + 4.0, y + d + 28.0),
                &self.brush(color(INK().0, INK().1, INK().2, alpha)),
            );
            // 0.1.56 fix batch 3: TANPA tooltip "Lihat artis"
            // — tooltip digambar 32px di atas hit (draw_tooltip)
            // sehingga menimpa judul "Recommended artists" di
            // atas strip (Mr Wan 04:35 WIB, teks di atas teks).
            // Klik kartu tetap buka halaman artis; tidak ada
            // link "Lihat artis" di header (tujuan link tidak
            // ada — tiap artis dibuka dari lingkarannya).
            self.hit(r, Action::ArtistCard(i), None);
        }
        if clipped {
            unsafe { self.target.PopLayer() };
        }
        self.strip_rects.push((
            kind,
            rect(
                strip_r.left,
                strip_r.top + TITLEBAR_H,
                strip_r.right,
                strip_r.bottom + TITLEBAR_H,
            ),
        ));
        self.hit(strip_r, Action::StripDrag(kind), None);
        if max > 0.0 {
            // v0.1.56 (revisi Mr Wan 04:23-04:24 WIB): pill
            // SETINGGI PENUH kartu artis 112 (lingkaran 84 +
            // nama 28 di bawah), bukan cuma setinggi lingkaran.
            let (pl, pr) = (
                oasis::slide_pill_rect(x + PAD, x + w - PAD, y, card_h, true),
                oasis::slide_pill_rect(x + PAD, x + w - PAD, y, card_h, false),
            );
            if scroll > 0.0 {
                self.draw_slide_pill(
                    rect(pl.0, pl.1, pl.2, pl.3),
                    strip_r,
                    true,
                    Action::StripLeft(kind),
                );
            }
            if scroll < max {
                self.draw_slide_pill(
                    rect(pr.0, pr.1, pr.2, pr.3),
                    strip_r,
                    false,
                    Action::StripRight(kind),
                );
            }
        }
        y + card_h + GAP
    }

    /// Baris lingkaran artis SATU SEKSI Home (batch 10, W4):
    /// `section.artists` (kartu UC dari server) — pola
    /// draw_artist_strip yang sudah ada: lingkaran 84 +
    /// nama 28, scrollcraft tepi, pill slide setinggi kartu,
    /// drag strip. Beda: foto dari cover_url kartu (eksak
    /// dari server, bukan resolve by-name), fallback
    /// artist_photo (cache artist_thumbs), lalu inisial.
    /// Klik = HomeArtistCard(si, i) -> halaman artis via UC.
    fn draw_section_artist_strip(
        &mut self,
        x: f32,
        w: f32,
        y: f32,
        top: f32,
        bottom: f32,
        si: usize,
        cards: &[oasis::model::PlaylistCard],
    ) -> f32 {
        if cards.is_empty() {
            return y;
        }
        let kind = StripKind::HomeSecArtists(si);
        let d = 84.0;
        let card_h = 112.0;
        let step = d + GAP;
        let total = cards.len() as f32 * step - GAP;
        let view = w - PAD * 2.0;
        self.home_sec_artists_geom.insert(si, (total, view, step));
        let max = (total - view).max(0.0);
        let scroll = self.strip_scroll(kind).clamp(0.0, max);
        let strip_r = rect(x + PAD, y, x + w - PAD, y + card_h);
        let clipped = if strip_r.bottom > top && strip_r.top < bottom {
            // fix16: clip strip ROUNDED (RADIUS) — lihat
            // draw_song_strip buat alasan 14 vs 16.
            self.push_rounded_clip(strip_r, RADIUS)
        } else {
            false
        };
        for (i, card) in cards.iter().enumerate() {
            let cx0 = x + PAD + i as f32 * step - scroll;
            if cx0 + d < x + PAD || cx0 > x + w - PAD {
                continue;
            }
            let (vis_w, _) = oasis::strip_card_reveal(cx0, d, x + PAD, x + w - PAD);
            if vis_w <= 0.0 {
                continue;
            }
            let (scale, dy, alpha) =
                oasis::scrollcraft(cx0 + d / 2.0, x + PAD, x + w - PAD, vis_w / d);
            let dd = d * scale;
            let ccx = cx0 + d / 2.0;
            let ccy = y + d / 2.0 + dy;
            let r = rect(cx0, y, cx0 + d, y + card_h);
            if r.bottom <= top || r.top >= bottom {
                continue;
            }
            self.circle(
                ccx,
                ccy,
                dd / 2.0,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0 * alpha)),
            );
            // Foto: cover_url kartu (eksak server) dulu —
            // pola artist_photo (avatar 160, cache thumbs).
            // Tanpa cover_url: artist_photo by-name (cache
            // artist_thumbs). Tanpa keduanya: inisial.
            let mut drew_photo = false;
            if let Some(url) = &card.cover_url {
                let sized = oasis::avatar_url_sized(url, 160);
                if let Some(bmp) = self
                    .thumbs_big
                    .get(&sized)
                    .flatten()
                    .or_else(|| self.thumbs.get(&sized).flatten())
                {
                    self.cover_circle(&bmp, ccx, ccy, dd / 2.0, alpha);
                    drew_photo = true;
                } else {
                    // fix17: throttle 10 dtk (request_thumb).
                    self.request_thumb(sized.clone(), sized, false);
                }
            }
            if !drew_photo && !self.artist_photo(&card.title, ccx, ccy, dd / 2.0, alpha) {
                let initial = card
                    .title
                    .chars()
                    .next()
                    .unwrap_or('?')
                    .to_string()
                    .to_uppercase();
                self.text(
                    &initial,
                    &self.f15bc.clone(),
                    rect(ccx - dd / 2.0, ccy - 16.0, ccx + dd / 2.0, ccy + 16.0),
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, alpha)),
                );
            }
            self.text(
                &card.title,
                &self.f12c.clone(),
                rect(cx0 - 4.0, y + d + 8.0, cx0 + d + 4.0, y + d + 28.0),
                &self.brush(color(INK().0, INK().1, INK().2, alpha)),
            );
            // TANPA tooltip (pola draw_artist_strip batch 3).
            self.hit(r, Action::HomeArtistCard(si, i), None);
        }
        if clipped {
            unsafe { self.target.PopLayer() };
        }
        self.strip_rects.push((
            kind,
            rect(
                strip_r.left,
                strip_r.top + TITLEBAR_H,
                strip_r.right,
                strip_r.bottom + TITLEBAR_H,
            ),
        ));
        self.hit(strip_r, Action::StripDrag(kind), None);
        if max > 0.0 {
            let (pl, pr) = (
                oasis::slide_pill_rect(x + PAD, x + w - PAD, y, card_h, true),
                oasis::slide_pill_rect(x + PAD, x + w - PAD, y, card_h, false),
            );
            if scroll > 0.0 {
                self.draw_slide_pill(
                    rect(pl.0, pl.1, pl.2, pl.3),
                    strip_r,
                    true,
                    Action::StripLeft(kind),
                );
            }
            if scroll < max {
                self.draw_slide_pill(
                    rect(pr.0, pr.1, pr.2, pr.3),
                    strip_r,
                    false,
                    Action::StripRight(kind),
                );
            }
        }
        y + card_h + GAP
    }

    /// Empty state Oasis (Mr Wan 16:53 WIB): logo gelombang
    /// Oasis SAJA, garis-garisnya transparan tanpa background/
    /// kartu ilustrasi splash, ukuran pas di atas judul.
    /// Grup tengah beneran, gap satu token 16/8.
    fn empty_msg(
        &mut self,
        x: f32,
        w: f32,
        top: f32,
        bottom: f32,
        title: &str,
        msg: &str,
        action: Option<(&str, Action)>,
    ) {
        if self.empty_bmp.is_none() {
            self.empty_bmp =
                cover::decode_to(logo_bytes(), 256).and_then(|c| self.bitmap_from_cover(&c));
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
                self.target.DrawBitmap(
                    &bmp,
                    Some(&img),
                    1.0,
                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    None,
                );
            }
        }
        y += img_h + 16.0;
        self.text(
            title,
            &self.f15bc.clone(),
            rect(x + 32.0, y, x + w - 32.0, y + 24.0),
            &self.ink(1.0),
        );
        y += 32.0;
        self.text(
            msg,
            &self.f12cwrap.clone(),
            rect(cx - 220.0, y, cx + 220.0, y + 36.0),
            &self.dim(1.0),
        );
        y += 36.0;
        if let Some((label, act)) = action {
            y += 16.0;
            let bw = (self.text_w(label, &self.f13b.clone()) + 48.0).max(160.0);
            let btn = rect(cx - bw / 2.0, y, cx + bw / 2.0, y + 40.0);
            self.rr(
                btn,
                RADIUS,
                &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
            );
            if self.hov(btn) {
                self.rr(
                    btn,
                    20.0,
                    &self.brush(color(INK().0, INK().1, INK().2, 0.14)),
                );
            }
            self.text(
                label,
                &self.f13c.clone(),
                btn,
                &self.brush(on_fill_c(SAND(), 1.0)),
            );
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
            self.rr(
                rect(x + w - 2.0 - tw, thumb_y, x + w - 2.0, thumb_y + thumb_h),
                tw / 2.0,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, alpha)),
            );
            self.hit(track, Action::Scrollbar, None);
        } else {
            self.sb_geom = None;
        }
    }

    fn draw_main(&mut self, x: f32, w: f32, h: f32) {
        match self.tab {
            Tab::Home => {
                // Halaman artis menimpa Home (v0.1.47, port APK
                // v8); Kembali = window back (history, atau
                // tutup overlay kalau history kosong — fix
                // batch 6), Home tab menutup.
                if self.artist_page.is_some() {
                    self.draw_artist(x, w, h);
                } else if self.artist_loading {
                    self.empty_msg(
                        x,
                        w,
                        72.0,
                        h - NOWBAR_H - 16.0,
                        self.tr(T::OpeningArtistPage),
                        self.tr(T::LoadingArtistData),
                        None,
                    );
                } else if self.all_artists_open {
                    // v0.1.56 fix batch 4: daftar semua artis
                    // rekomendasi dari link "Lihat artis".
                    self.draw_all_artists(x, w, h);
                } else {
                    self.draw_home(x, w, h)
                }
            }
            Tab::Playlist => self.draw_playlist_tab(x, w, h),
            Tab::YouTube | Tab::Local => self.draw_search_local(x, w, h),
            Tab::History => self.draw_history(x, w, h),
            Tab::Settings => self.draw_settings(x, w, h),
        }
    }

    fn set_toggle(
        &mut self,
        x: f32,
        w: f32,
        y: f32,
        label: &str,
        desc: &str,
        on: bool,
        act: Action,
    ) {
        self.text(
            label,
            &self.f13b.clone(),
            rect(x + 20.0, y + 8.0, x + w - 120.0, y + 30.0),
            &self.ink(1.0),
        );
        self.text(
            desc,
            &self.f12.clone(),
            rect(x + 20.0, y + 30.0, x + w - 120.0, y + 50.0),
            &self.dim(1.0),
        );
        let tr = rect(x + w - 76.0, y + 16.0, x + w - 20.0, y + 44.0);
        self.rr(
            tr,
            14.0,
            &self.brush(if on {
                color(TURQ().0, TURQ().1, TURQ().2, 0.85)
            } else {
                color(CARD().0, CARD().1, CARD().2, 1.0)
            }),
        );
        let cx = if on { tr.right - 14.0 } else { tr.left + 14.0 };
        self.circle(
            cx,
            y + 30.0,
            10.0,
            &self.brush(color(INK().0, INK().1, INK().2, 1.0)),
        );
        self.hit(tr, act, None);
    }

    fn set_section(&mut self, x: f32, w: f32, y: f32, title: &str, rows: f32) -> (f32, f32) {
        let (row_y, next_y) = oasis::settings::section_geom(y, rows);
        let r = rect(x + PAD, y, x + w - PAD, next_y - 12.0);
        self.rr(
            r,
            RADIUS_LG,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 0.55)),
        );
        self.grad_card(
            rect(r.left + 2.0, r.top + 2.0, r.right - 2.0, r.bottom - 2.0),
            RADIUS_LG,
            0.36,
        );
        self.text(
            title,
            &self.f15b.clone(),
            rect(r.left + 20.0, r.top + 12.0, r.right - 20.0, r.top + 40.0),
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
        );
        (row_y, next_y)
    }

    /// Timeline seek 4 gaya APK v15-16. Waveform dari peaks
    /// NYATA: lokal utuh, streaming progresif dari tap PCM.
    /// Bucket belum ter-decode = datar redup; peaks KOSONG
    /// (belum ada data) = Garis solid netral, bukan garis
    /// titik-titik / pita yang menyiratkan gelombang.
    fn draw_seek(&mut self, seek: D2D_RECT_F, ratio: f32) {
        self.draw_seek_style(seek, ratio, self.timeline_style, None);
    }
    fn draw_seek_style(
        &mut self,
        seek: D2D_RECT_F,
        ratio: f32,
        style: u8,
        preview: Option<&[f32]>,
    ) {
        let cy = (seek.top + seek.bottom) / 2.0;
        let wdt = seek.right - seek.left;
        // Peaks kosong = BELUM ada data PCM terukur (streaming baru
        // mulai / lagu sunyi): gaya waveform jangan tampil sebagai
        // garis titik-titik atau pita yang menyiratkan data —
        // jatuh ke Garis solid (keputusan ITEM B, batch 4).
        // Preview menu tidak ikut: itu contoh berlabel, bukan data.
        let style = if preview.is_none() && !oasis::peaks::has_data(&self.peaks) {
            0
        } else {
            style
        };
        match style {
            1 | 2 => {
                let n = 72usize;
                let bw = wdt / n as f32;
                for i in 0..n {
                    let peak = preview
                        .map(|p| p[i * p.len() / n])
                        .or_else(|| self.peaks.get(i * self.peaks.len().max(1) / n).copied())
                        .unwrap_or(0.0);
                    let hgt = if peak <= 0.0 {
                        2.0
                    } else {
                        3.0 + peak * (seek.bottom - seek.top - 4.0)
                    };
                    let x = seek.left + i as f32 * bw;
                    let done = (i as f32 + 0.5) / n as f32 <= ratio;
                    let (top, bot) = if style == 1 {
                        (cy - hgt / 2.0, cy + hgt / 2.0)
                    } else {
                        (seek.bottom - 2.0 - hgt, seek.bottom - 2.0)
                    };
                    self.rr(
                        rect(x + 0.5, top, x + bw - 0.5, bot),
                        1.5,
                        &self.brush(color(
                            TURQ().0,
                            TURQ().1,
                            TURQ().2,
                            if done { 1.0 } else { 0.28 },
                        )),
                    );
                }
            }
            3 => {
                // Gelombang mengalir (v0.1.42): 4 pita di-STROKE
                // sebagai polyline utuh, bukan 90 titik per pita.
                // Titik berjarak 5-6px (r 1.7) = terbaca
                // putus-putus — itu yang kelihatan "garis masa
                // gini" di screenshot, karena gaya ini default
                // (def_timeline = 3). Pita redup digambar penuh
                // dulu, pita terang menimpa bagian terlewat.
                let layers = [
                    (0.30f32, 0.45f32, 0.95f32, 0.35f32),
                    (0.55, 0.35, 0.85, 0.45),
                    (0.10, 0.75, 0.70, 0.60),
                    (0.24, 0.90, 0.84, 0.85),
                ];
                let phase = if preview.is_some() {
                    1.2
                } else {
                    self.pos_sec as f32 * 1.6
                };
                let steps = 90usize;
                for (li, (r, g, b, a)) in layers.iter().enumerate() {
                    let mut pts: Vec<D2D_POINT_2F> = Vec::with_capacity(steps + 1);
                    for i in 0..=steps {
                        let t = i as f32 / steps as f32;
                        let peak = preview
                            .map(|p| p[(t * p.len() as f32) as usize % p.len()])
                            .or_else(|| {
                                if self.peaks.is_empty() {
                                    None
                                } else {
                                    Some(
                                        self.peaks[(t * self.peaks.len() as f32) as usize
                                            % self.peaks.len()],
                                    )
                                }
                            })
                            .unwrap_or(0.04);
                        let amp = peak * (seek.bottom - seek.top) * 0.42;
                        let y = cy + (t * 22.0 + phase + li as f32 * 1.7).sin() * amp;
                        pts.push(D2D_POINT_2F {
                            x: seek.left + t * wdt,
                            y,
                        });
                    }
                    self.polyline(&pts, color(*r, *g, *b, a * 0.30), 2.5);
                    let done_n = oasis::flowing_done_points(steps, ratio);
                    if done_n >= 2 {
                        self.polyline(&pts[..done_n], color(*r, *g, *b, *a), 2.5);
                    }
                }
            }
            _ => {
                // Garis (v0.1.42): SATU kapsul utuh tebal tetap
                // 4px dari ujung ke ujung — bukan segmen, bukan
                // titik, radius tidak ikut radius_factor.
                // Sisa turquoise 0.20, terlewat turquoise penuh
                // sampai ujung garis playhead (garis pasir fix24
                // menutup ujung kapsul progress, tidak ada
                // celah/nub).
                let half = 2.0;
                self.capsule(
                    rect(seek.left, cy - half, seek.right, cy + half),
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.20)),
                );
                let px = seek.left + wdt * ratio;
                if px > seek.left {
                    self.capsule(
                        rect(seek.left, cy - half, px, cy + half),
                        &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
                    );
                }
            }
        }
        // fix24 (Mr Wan 11:09 WIB, "jangan ada titik nya dong
        // coba, tapi ganti jadi garisnya aja yang berwarna beda
        // cuy"): playhead TANPA titik — garis vertikal pasir
        // setinggi area seek, lebar 2px, di ujung progress.
        // Warna pasir = warna titik lama (SAND), jadi sinyal
        // "posisi sekarang" tetap dikenali, cuma bentuknya
        // berubah dari titik jadi garis. Berlaku keempat gaya
        // + semua pemanggil draw_seek (player bar, fullscreen,
        // mini player, preview menu timeline).
        let px = oasis::seek_line_x(seek.left, wdt, ratio);
        self.rr(
            rect(px - 1.0, seek.top, px + 1.0, seek.bottom),
            1.0,
            &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
        );
    }

    /// Picker Timeline seek APK: preview mini tiap gaya +
    /// tanda aktif, floating auto-hide klik luar/Esc.
    fn draw_timeline_menu(&mut self, w: f32, ch: f32) {
        let opts = [
            self.tr(T::TimelineLine),
            self.tr(T::TimelineWave),
            self.tr(T::TimelineBars),
            self.tr(T::TimelineFlow),
        ];
        let descs = [
            self.tr(T::TimelineLineDesc),
            self.tr(T::TimelineWaveDesc),
            self.tr(T::TimelineBarsDesc),
            self.tr(T::TimelineFlowDesc),
        ];
        let panel_w = 380.0;
        let panel_h = 40.0 + 4.0 * 84.0 + 8.0;
        let (ax, ay) = self.timeline_menu_xy;
        let px = ax.clamp(8.0, (w - panel_w - 8.0).max(8.0));
        let py = (ay + 6.0).clamp(8.0, (ch - panel_h - 8.0).max(8.0));
        let panel = rect(px, py, px + panel_w, py + panel_h);
        self.floating(w, ch, panel, Action::TimelineMenu);
        self.rr(
            panel,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)),
        );
        unsafe {
            let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: panel,
                    radiusX: RADIUS_LG * self.radius_factor,
                    radiusY: RADIUS_LG * self.radius_factor,
                },
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.25)),
                1.0,
                None,
            );
        }
        self.text(
            self.tr(T::TimelineSeek),
            &self.f13b.clone(),
            rect(
                panel.left + 16.0,
                panel.top + 6.0,
                panel.right - 16.0,
                panel.top + 38.0,
            ),
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
        );
        // Preview peaks pola contoh (label preview, sama APK).
        let preview: Vec<f32> = (0..160)
            .map(|i| {
                let x = i as f32 / 160.0;
                (0.45
                    + 0.38 * (x * 19.0).sin()
                    + 0.28 * (x * 47.0 + 1.3).sin()
                    + 0.18 * (x * 91.0).sin())
                .clamp(0.12, 1.0)
            })
            .collect();
        for i in 0..4u8 {
            let r = rect(
                panel.left + 6.0,
                panel.top + 40.0 + i as f32 * 84.0,
                panel.right - 6.0,
                panel.top + 40.0 + (i as f32 + 1.0) * 84.0,
            );
            let active = self.timeline_style == i;
            if active {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.16)),
                );
                // Batch 13 W2: check menu timeline = pop
                // scale 0.5->1 + fade (SEBAGIAN situs; bagian
                // draw pathLength tidak bisa).
                self.icon_hover_at(
                    "check",
                    "check",
                    r.right - 20.0,
                    r.top + 20.0,
                    16.0,
                    color(SAND().0, SAND().1, SAND().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(r),
                );
            } else if self.hov(r) {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.08)),
                );
            }
            self.text(
                opts[i as usize],
                &self.f13b.clone(),
                rect(r.left + 14.0, r.top + 4.0, r.right - 36.0, r.top + 28.0),
                &self.brush(color(
                    if active { TURQ() } else { INK() }.0,
                    if active { TURQ() } else { INK() }.1,
                    if active { TURQ() } else { INK() }.2,
                    1.0,
                )),
            );
            self.text(
                descs[i as usize],
                &self.f12.clone(),
                rect(r.left + 14.0, r.top + 26.0, r.right - 36.0, r.top + 46.0),
                &self.dim(1.0),
            );
            let pv = rect(r.left + 14.0, r.top + 48.0, r.right - 14.0, r.bottom - 6.0);
            self.draw_seek_style(pv, 0.42, i, Some(&preview));
            self.hit(r, Action::TimelinePick(i), None);
        }
    }

    /// Settings (Mr Wan 17:55 WIB): tampilan/rounded, layout,
    /// audio, lirik, akun, tray, About. Semua kontrol beneran
    /// jalan + kesimpan settings.json, bukan pajangan.
    /// Menu dropdown Theme Settings (revisi Resona 0.1.47):
    /// 4 theme + tanda aktif, floating auto-hide klik luar/
    /// Esc (pola timeline_menu). Batch 14: Glass jadi
    /// pilihan ke-4 (nama "Glass" saja — sebutan lama
    /// yang dilarang Mr Wan tidak boleh muncul di mana pun).
    fn draw_theme_menu(&mut self, w: f32, ch: f32) {
        let opts = theme_names(self.ui_lang);
        let descs = theme_descs(self.ui_lang);
        let panel_w = 280.0;
        // fix22: dropdown dipadatkan — header 28 (dulu 40),
        // baris 36 (dulu 48), bawah 8; panel 240 -> 180.
        // Isi, pilihan, centang + fungsi tetap.
        let panel_h = oasis::dropdown_panel_h(28.0, 36.0, 4.0, 8.0);
        let (ax, ay) = self.theme_menu_xy;
        let px = ax.clamp(8.0, (w - panel_w - 8.0).max(8.0));
        let py = (ay + 6.0).clamp(8.0, (ch - panel_h - 8.0).max(8.0));
        let panel = rect(px, py, px + panel_w, py + panel_h);
        self.floating(w, ch, panel, Action::ThemeMenu);
        self.rr(
            panel,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)),
        );
        unsafe {
            let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: panel,
                    radiusX: RADIUS_LG * self.radius_factor,
                    radiusY: RADIUS_LG * self.radius_factor,
                },
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.25)),
                1.0,
                None,
            );
        }
        self.text(
            self.tr(T::Theme),
            &self.f13b.clone(),
            rect(
                panel.left + 16.0,
                panel.top + 4.0,
                panel.right - 16.0,
                panel.top + 24.0,
            ),
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
        );
        for i in 0..4u8 {
            let r = rect(
                panel.left + 6.0,
                panel.top + 28.0 + i as f32 * 36.0,
                panel.right - 6.0,
                panel.top + 28.0 + (i as f32 + 1.0) * 36.0,
            );
            let active = self.theme == i;
            if active {
                // Batch 13 W2: check menu theme = pop scale
                // 0.5->1 + fade (SEBAGIAN situs).
                self.icon_hover_at(
                    "check",
                    "check",
                    r.right - 20.0,
                    (r.top + r.bottom) / 2.0,
                    16.0,
                    color(SAND().0, SAND().1, SAND().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(r),
                );
            } else if self.hov(r) {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.08)),
                );
            }
            // Nama tema + sub-label netral dua baris dalam
            // baris 36px (dulu 48px) — judul tengah ~12px,
            // deskripsi tengah ~26px dari atas baris.
            self.text(
                opts[i as usize],
                &self.f13b.clone(),
                rect(r.left + 14.0, r.top + 4.0, r.right - 36.0, r.top + 20.0),
                &self.brush(if active {
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0)
                } else {
                    color(INK().0, INK().1, INK().2, 1.0)
                }),
            );
            self.text(
                descs[i as usize],
                &self.f11.clone(),
                rect(r.left + 14.0, r.top + 20.0, r.right - 36.0, r.bottom - 4.0),
                &self.dim(1.0),
            );
            self.hit(r, Action::SetTheme(i), None);
        }
    }

    /// Menu dropdown Bahasa Settings (fix21): Indonesia +
    /// English, pola draw_theme_menu (floating auto-hide
    /// klik luar/Esc, tanda aktif, langsung berlaku tanpa
    /// restart karena semua draw membaca App::tr).
    /// Baris satu baris (nama bahasa saja, tanpa sub-label
    /// — kode "id"/"en" sebagai sub-label terlalu teknis).
    fn draw_language_menu(&mut self, w: f32, ch: f32) {
        let opts = oasis::locale::UI_LANGS;
        let panel_w = 300.0;
        let panel_h = 40.0 + 2.0 * 40.0 + 8.0;
        let (ax, ay) = self.language_menu_xy;
        let px = ax.clamp(8.0, (w - panel_w - 8.0).max(8.0));
        let py = (ay + 6.0).clamp(8.0, (ch - panel_h - 8.0).max(8.0));
        let panel = rect(px, py, px + panel_w, py + panel_h);
        self.floating(w, ch, panel, Action::LanguageMenu);
        self.rr(
            panel,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)),
        );
        unsafe {
            let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: panel,
                    radiusX: RADIUS_LG * self.radius_factor,
                    radiusY: RADIUS_LG * self.radius_factor,
                },
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.25)),
                1.0,
                None,
            );
        }
        self.text(
            self.tr(T::Language),
            &self.f13b.clone(),
            rect(
                panel.left + 16.0,
                panel.top + 6.0,
                panel.right - 16.0,
                panel.top + 38.0,
            ),
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
        );
        for i in 0..2u8 {
            let r = rect(
                panel.left + 6.0,
                panel.top + 40.0 + i as f32 * 40.0,
                panel.right - 6.0,
                panel.top + 40.0 + (i as f32 + 1.0) * 40.0,
            );
            let active = self.ui_lang as u8 == i;
            if active {
                self.icon_hover_at(
                    "check",
                    "check",
                    r.right - 20.0,
                    (r.top + r.bottom) / 2.0,
                    16.0,
                    color(SAND().0, SAND().1, SAND().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(r),
                );
            } else if self.hov(r) {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.08)),
                );
            }
            self.text(
                opts[i as usize].0,
                &self.f13b.clone(),
                rect(r.left + 14.0, r.top + 8.0, r.right - 36.0, r.bottom - 8.0),
                &self.brush(if active {
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0)
                } else {
                    color(INK().0, INK().1, INK().2, 1.0)
                }),
            );
            self.hit(r, Action::SetLanguage(i), None);
        }
    }

    /// Menu dropdown Streaming Settings (revisi Resona 0.1.47):
    /// Hemat/Standar/Tinggi + tanda aktif, pola yang sama.
    fn draw_quality_menu(&mut self, w: f32, ch: f32) {
        let opts = [
            (self.tr(T::QualityLow), self.tr(T::QualityLowDesc)),
            (self.tr(T::QualityStd), self.tr(T::QualityStdDesc)),
            (self.tr(T::QualityHigh), self.tr(T::QualityHighDesc)),
        ];
        let panel_w = 280.0;
        // fix22: dropdown dipadatkan — header 28 (dulu 40),
        // baris 36 (dulu 48), bawah 8; panel 192 -> 144.
        // Isi, pilihan, centang + fungsi tetap.
        let panel_h = oasis::dropdown_panel_h(28.0, 36.0, 3.0, 8.0);
        let (ax, ay) = self.quality_menu_xy;
        let px = ax.clamp(8.0, (w - panel_w - 8.0).max(8.0));
        let py = (ay + 6.0).clamp(8.0, (ch - panel_h - 8.0).max(8.0));
        let panel = rect(px, py, px + panel_w, py + panel_h);
        self.floating(w, ch, panel, Action::QualityMenu);
        self.rr(
            panel,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)),
        );
        unsafe {
            let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: panel,
                    radiusX: RADIUS_LG * self.radius_factor,
                    radiusY: RADIUS_LG * self.radius_factor,
                },
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.25)),
                1.0,
                None,
            );
        }
        self.text(
            self.tr(T::Streaming),
            &self.f13b.clone(),
            rect(
                panel.left + 16.0,
                panel.top + 4.0,
                panel.right - 16.0,
                panel.top + 24.0,
            ),
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
        );
        for i in 0..3u8 {
            let r = rect(
                panel.left + 6.0,
                panel.top + 28.0 + i as f32 * 36.0,
                panel.right - 6.0,
                panel.top + 28.0 + (i as f32 + 1.0) * 36.0,
            );
            let active = self.quality_stream == i;
            if active {
                // Batch 13 W2: check menu kualitas = pop scale
                // 0.5->1 + fade (SEBAGIAN situs).
                self.icon_hover_at(
                    "check",
                    "check",
                    r.right - 20.0,
                    (r.top + r.bottom) / 2.0,
                    16.0,
                    color(SAND().0, SAND().1, SAND().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(r),
                );
            } else if self.hov(r) {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.08)),
                );
            }
            // Judul + deskripsi dua baris dalam baris 36px
            // (dulu 48px) — judul tengah ~12px, deskripsi
            // tengah ~26px dari atas baris.
            self.text(
                opts[i as usize].0,
                &self.f13b.clone(),
                rect(r.left + 14.0, r.top + 4.0, r.right - 36.0, r.top + 20.0),
                &self.brush(if active {
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0)
                } else {
                    color(INK().0, INK().1, INK().2, 1.0)
                }),
            );
            self.text(
                opts[i as usize].1,
                &self.f12.clone(),
                rect(r.left + 14.0, r.top + 20.0, r.right - 36.0, r.bottom - 4.0),
                &self.dim(1.0),
            );
            self.hit(r, Action::SetQuality(i), None);
        }
    }

    /// Settings (revisi Resona 0.1.47): 11 seksi berkelompok
    /// NOTIFICATIONS / APPEARANCE / PLAYBACK / AUDIO QUALITY /
    /// EQUALIZER / CONTENT / LYRICS / WINDOWS / STORAGE /
    /// ACCOUNT / ABOUT (+ REKOMENDASI khas Oasis). Toggle
    /// tetap TURQ (hijau Oasis, bukan hijau Resona); semua
    /// kontrol beneran jalan + persisten, bukan pajangan.
    fn draw_settings(&mut self, x: f32, w: f32, h: f32) {
        self.text(
            self.tr(T::SettingsTitle),
            &self.f20b.clone(),
            rect(x + PAD, 16.0, x + w - PAD, 46.0),
            &self.ink(1.0),
        );
        let top = 58.0;
        let bottom = h - NOWBAR_H - 16.0;
        // Total 3388 = 3328 lama + 60 (1 baris baru "Bahasa",
        // fix21) + seksi Rekomendasi (68 +
        // 60/baris item) — lebih besar sedikit tidak apa,
        // kurang besar bikin About tidak bisa di-scroll.
        let rec_rows = (self.hidden_tracks.len() + self.hidden_artists.len()).max(1) as f32;
        let total_h = 3388.0 + rec_rows * 60.0;
        self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
            // NOTIFICATIONS (1 baris): desktop tidak punya
            // notifikasi Android — overlay media Windows
            // (SMTC). Jujur, bukan toggle palsu.
            let (ry, next_y) = app.set_section(x, w, y, "NOTIFICATIONS", 1.0);
            app.text(
                "Media overlay (SMTC)",
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0),
                &app.ink(1.0),
            );
            app.text(
                app.tr(T::NotifSmtcDesc),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 20.0, ry + 50.0),
                &app.dim(1.0),
            );
            y = next_y;
            // APPEARANCE (8 baris): Theme DROPDOWN (bukan
            // swatch lagi) + Bahasa DROPDOWN (fix21) +
            // rounded + hero + keep screen +
            // kurangi animasi (batch 14) + timeline.
            let (mut ry, next_y) = app.set_section(x, w, y, "APPEARANCE", 8.0);
            app.text(
                app.tr(T::Theme),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 260.0, ry + 30.0),
                &app.ink(1.0),
            );
            app.text(
                app.tr(T::ThemeDesc),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 260.0, ry + 50.0),
                &app.dim(1.0),
            );
            {
                let cur = theme_names(app.ui_lang)[app.theme as usize];
                let br = rect(
                    x + w - PAD - 240.0,
                    ry + 10.0,
                    x + w - PAD - 20.0,
                    ry + 50.0,
                );
                app.rr(
                    br,
                    RADIUS,
                    &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
                );
                if app.hov(br) {
                    app.rr(
                        br,
                        RADIUS,
                        &app.brush(color(INK().0, INK().1, INK().2, 0.12)),
                    );
                }
                app.text(
                    cur,
                    &app.f12.clone(),
                    rect(br.left + 16.0, br.top, br.right - 28.0, br.bottom),
                    &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
                );
                // 0.1.56 fix batch 4 (ITEM C): ▾ teks ganti
                // ikon Lucide chevron-down (tofu di Wine).
                // Batch 13 W2: chevron dropdown turun 2px situs.
                app.icon_hover_at(
                    "chevron-down",
                    "chevron-down",
                    br.right - 17.0,
                    (br.top + br.bottom) / 2.0,
                    16.0,
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    app.hov(br),
                );
                app.hit(br, Action::ThemeMenu, Some(app.tr(T::ChooseTheme)));
            }
            ry += 60.0;
            // fix21: Bahasa UI — dropdown pola Theme di atas;
            // ganti langsung berlaku tanpa restart.
            app.text(
                app.tr(T::Language),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 260.0, ry + 30.0),
                &app.ink(1.0),
            );
            app.text(
                app.tr(T::LanguageDesc),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 260.0, ry + 50.0),
                &app.dim(1.0),
            );
            {
                let cur = app.ui_lang.label();
                let br = rect(
                    x + w - PAD - 240.0,
                    ry + 10.0,
                    x + w - PAD - 20.0,
                    ry + 50.0,
                );
                app.rr(
                    br,
                    RADIUS,
                    &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
                );
                if app.hov(br) {
                    app.rr(
                        br,
                        RADIUS,
                        &app.brush(color(INK().0, INK().1, INK().2, 0.12)),
                    );
                }
                app.text(
                    cur,
                    &app.f12.clone(),
                    rect(br.left + 16.0, br.top, br.right - 28.0, br.bottom),
                    &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
                );
                app.icon_hover_at(
                    "chevron-down",
                    "chevron-down",
                    br.right - 17.0,
                    (br.top + br.bottom) / 2.0,
                    16.0,
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    app.hov(br),
                );
                app.hit(br, Action::LanguageMenu, Some(app.tr(T::ChooseLanguage)));
            }
            ry += 60.0;
            app.text(
                app.tr(T::Rounded),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0),
                &app.ink(1.0),
            );
            app.text(
                app.tr(T::RoundedDesc),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 20.0, ry + 50.0),
                &app.dim(1.0),
            );
            ry += 60.0;
            let labels = [
                app.tr(T::RoundedCompact),
                app.tr(T::RoundedStandard),
                app.tr(T::RoundedMore),
            ];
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
            app.set_toggle(
                x + PAD,
                w - PAD * 2.0,
                ry,
                app.tr(T::HeroAuto),
                app.tr(T::HeroAutoDesc),
                app.hero_auto,
                Action::SetToggle(1),
            );
            ry += 60.0;
            app.set_toggle(
                x + PAD,
                w - PAD * 2.0,
                ry,
                app.tr(T::KeepScreen),
                app.tr(T::KeepScreenDesc),
                app.keep_screen,
                Action::SetToggle(5),
            );
            ry += 60.0;
            // Batch 14 (port Space): toggle "Kurangi animasi"
            // — mematikan semua motion ikon (hover + klik).
            app.set_toggle(
                x + PAD,
                w - PAD * 2.0,
                ry,
                app.tr(T::ReduceMotion),
                app.tr(T::ReduceMotionDesc),
                app.reduce_motion,
                Action::SetToggle(11),
            );
            ry += 60.0;
            app.text(
                app.tr(T::TimelineSeek),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 260.0, ry + 30.0),
                &app.ink(1.0),
            );
            app.text(
                app.tr(T::TimelineSeekDesc),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 260.0, ry + 50.0),
                &app.dim(1.0),
            );
            {
                let cur = [
                    app.tr(T::TimelineLine),
                    app.tr(T::TimelineWave),
                    app.tr(T::TimelineBars),
                    app.tr(T::TimelineFlow),
                ][app.timeline_style as usize];
                let br = rect(
                    x + w - PAD - 240.0,
                    ry + 10.0,
                    x + w - PAD - 20.0,
                    ry + 50.0,
                );
                app.rr(
                    br,
                    RADIUS,
                    &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
                );
                if app.hov(br) {
                    app.rr(
                        br,
                        RADIUS,
                        &app.brush(color(INK().0, INK().1, INK().2, 0.12)),
                    );
                }
                app.text(
                    cur,
                    &app.f12.clone(),
                    rect(br.left + 16.0, br.top, br.right - 28.0, br.bottom),
                    &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
                );
                // 0.1.56 fix batch 4 (ITEM C): ▾ teks ganti
                // ikon Lucide chevron-down (tofu di Wine).
                // Batch 13 W2: chevron dropdown turun 2px situs.
                app.icon_hover_at(
                    "chevron-down",
                    "chevron-down",
                    br.right - 17.0,
                    (br.top + br.bottom) / 2.0,
                    16.0,
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    app.hov(br),
                );
                app.hit(br, Action::TimelineMenu, Some(app.tr(T::ChooseTimeline)));
            }
            // fix27: lanjut seksi berikut dari set_section
            // (dulu `y += 44.0 + 7.0 * 60.0 + 24.0` — 7.0 sisa
            // fix21, APPEARANCE sudah 8 baris, PLAYBACK naik
            // 60px lalu menumpuk deskripsi Timeline seek).
            y = next_y;
            // PLAYBACK (7 baris): Crossfade toggle + slider,
            // Shuffle, Repeat, Autoplay, Hide explicit/video.
            let (mut ry, next_y) = app.set_section(x, w, y, "PLAYBACK", 7.0);
            app.set_toggle(
                x + PAD,
                w - PAD * 2.0,
                ry,
                app.tr(T::Crossfade),
                app.tr(T::CrossfadeDesc),
                app.crossfade,
                Action::SetToggle(7),
            );
            ry += 60.0;
            // Slider Crossfade (revisi Resona 0.1.47): 0-12 dtk,
            // drag kayak slider Volume; 0 = tanpa fade.
            app.text(
                app.tr(T::CrossfadeSecs),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0),
                &app.ink(1.0),
            );
            let cf = rect(x + PAD + 20.0, ry + 36.0, x + w - PAD - 80.0, ry + 48.0);
            app.rr(
                cf,
                6.0,
                &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
            );
            app.rr(
                rect(
                    cf.left,
                    cf.top,
                    cf.left + (cf.right - cf.left) * (app.crossfade_secs / 12.0),
                    cf.bottom,
                ),
                6.0,
                &app.brush(color(
                    TURQ().0,
                    TURQ().1,
                    TURQ().2,
                    if app.crossfade { 1.0 } else { 0.35 },
                )),
            );
            app.circle(
                cf.left + (cf.right - cf.left) * (app.crossfade_secs / 12.0),
                (cf.top + cf.bottom) / 2.0,
                9.0,
                &app.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
            );
            app.text(
                &format!("{:.1} {}", app.crossfade_secs, app.tr(T::SecsAbbr)),
                &app.f12.clone(),
                rect(cf.right + 12.0, ry + 30.0, x + w - PAD - 20.0, ry + 54.0),
                &app.dim(1.0),
            );
            app.hit(
                rect(cf.left, cf.top - 10.0, cf.right, cf.bottom + 10.0),
                Action::Crossfade,
                None,
            );
            ry += 60.0;
            app.set_toggle(
                x + PAD,
                w - PAD * 2.0,
                ry,
                app.tr(T::Shuffle),
                app.tr(T::ShuffleDesc),
                app.queue.shuffle,
                Action::Shuffle,
            );
            ry += 60.0;
            app.text(
                app.tr(T::Repeat),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0),
                &app.ink(1.0),
            );
            app.text(
                match app.queue.repeat {
                    oasis::queue::Repeat::Off => app.tr(T::Off),
                    oasis::queue::Repeat::All => app.tr(T::RepeatAll),
                    oasis::queue::Repeat::One => app.tr(T::RepeatOne),
                },
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0),
                &app.dim(1.0),
            );
            let bw = app.pill_w(false, app.tr(T::Change));
            let br = rect(
                x + w - PAD - 20.0 - bw,
                ry + 10.0,
                x + w - PAD - 20.0,
                ry + 50.0,
            );
            app.pill_btn(
                br,
                None,
                app.tr(T::Change),
                color(CARD().0, CARD().1, CARD().2, 1.0),
                color(INK().0, INK().1, INK().2, 1.0),
                Action::Repeat,
            );
            ry += 60.0;
            app.set_toggle(
                x + PAD,
                w - PAD * 2.0,
                ry,
                app.tr(T::Autoplay),
                app.tr(T::AutoplayDesc),
                app.autoplay,
                Action::SetToggle(10),
            );
            ry += 60.0;
            app.set_toggle(
                x + PAD,
                w - PAD * 2.0,
                ry,
                app.tr(T::HideExplicit),
                app.tr(T::HideExplicitDesc),
                app.hide_explicit,
                Action::SetToggle(8),
            );
            ry += 60.0;
            app.set_toggle(
                x + PAD,
                w - PAD * 2.0,
                ry,
                app.tr(T::HideVideo),
                app.tr(T::HideVideoDesc),
                app.hide_video,
                Action::SetToggle(9),
            );
            y = next_y;
            // AUDIO QUALITY (5 baris): Streaming DROPDOWN +
            // Download + Video MV + Output + Volume.
            let (mut ry, next_y) = app.set_section(x, w, y, "AUDIO QUALITY", 5.0);
            app.text(
                app.tr(T::Streaming),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 260.0, ry + 30.0),
                &app.ink(1.0),
            );
            app.text(
                app.tr(T::StreamingDesc),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 260.0, ry + 50.0),
                &app.dim(1.0),
            );
            {
                let cur = [
                    app.tr(T::QualityLow),
                    app.tr(T::QualityStd),
                    app.tr(T::QualityHigh),
                ][app.quality_stream as usize];
                let br = rect(
                    x + w - PAD - 240.0,
                    ry + 10.0,
                    x + w - PAD - 20.0,
                    ry + 50.0,
                );
                app.rr(
                    br,
                    RADIUS,
                    &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
                );
                if app.hov(br) {
                    app.rr(
                        br,
                        RADIUS,
                        &app.brush(color(INK().0, INK().1, INK().2, 0.12)),
                    );
                }
                app.text(
                    cur,
                    &app.f12.clone(),
                    rect(br.left + 16.0, br.top, br.right - 28.0, br.bottom),
                    &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
                );
                // 0.1.56 fix batch 4 (ITEM C): ▾ teks ganti
                // ikon Lucide chevron-down (tofu di Wine).
                // Batch 13 W2: chevron dropdown turun 2px situs.
                app.icon_hover_at(
                    "chevron-down",
                    "chevron-down",
                    br.right - 17.0,
                    (br.top + br.bottom) / 2.0,
                    16.0,
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    app.hov(br),
                );
                app.hit(br, Action::QualityMenu, Some(app.tr(T::ChooseQuality)));
            }
            ry += 60.0;
            app.text(
                app.tr(T::Download),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0),
                &app.ink(1.0),
            );
            // v0.1.47: download offline ADA — kualitas download =
            // kualitas stream, file audio asli YouTube (m4a/opus).
            let dl_total = oasis::downloads::total_bytes(&app.downloads);
            let dl_desc = if app.downloads.is_empty() {
                app.tr(T::DownloadEmpty).to_string()
            } else {
                oasis::locale::tr2(
                    app.ui_lang,
                    T::DownloadCount,
                    &(app.downloads.len()),
                    &(oasis::downloads::fmt_bytes(dl_total)),
                )
            };
            app.text(
                &dl_desc,
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 20.0, ry + 50.0),
                &app.dim(0.8),
            );
            ry += 60.0;
            app.text(
                app.tr(T::MvQuality),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0),
                &app.ink(1.0),
            );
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
            ry += 60.0;
            // Output suara (Mr Wan 2026-12-11: speaker/TWS/
            // headset): nama pilihan sekarang + tombol buka
            // picker device nyata. Pilihan hilang dari daftar
            // ditampilkan apa adanya, bukan pura-pura default.
            app.text(
                app.tr(T::AudioOutput),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 300.0, ry + 30.0),
                &app.ink(1.0),
            );
            let out_name = match &app.audio_output {
                None => app.tr(T::OutputDefault).to_string(),
                Some(id) => app
                    .output_devices
                    .iter()
                    .find(|d| &d.id == id)
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| app.tr(T::OutputMissing).into()),
            };
            app.text(
                &out_name,
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 300.0, ry + 50.0),
                &app.dim(1.0),
            );
            let br = rect(
                x + w - PAD - 280.0,
                ry + 10.0,
                x + w - PAD - 20.0,
                ry + 50.0,
            );
            app.rr(
                br,
                RADIUS,
                &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
            );
            if app.hov(br) {
                app.rr(
                    br,
                    RADIUS,
                    &app.brush(color(INK().0, INK().1, INK().2, 0.12)),
                );
            }
            app.icon(
                "volume-2",
                br.left + 24.0,
                (br.top + br.bottom) / 2.0,
                18.0,
                color(TURQ().0, TURQ().1, TURQ().2, 1.0),
            );
            app.text(
                &out_name,
                &app.f12.clone(),
                rect(br.left + 44.0, br.top, br.right - 12.0, br.bottom),
                &app.ink(0.95),
            );
            app.hit(br, Action::OutputMenu, Some(app.tr(T::ChooseOutput)));
            ry += 60.0;
            app.text(
                app.tr(T::Volume),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0),
                &app.ink(1.0),
            );
            let vol = rect(x + PAD + 20.0, ry + 36.0, x + w - PAD - 80.0, ry + 48.0);
            app.rr(
                vol,
                6.0,
                &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
            );
            app.rr(
                rect(
                    vol.left,
                    vol.top,
                    vol.left + (vol.right - vol.left) * app.volume,
                    vol.bottom,
                ),
                6.0,
                &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
            );
            app.circle(
                vol.left + (vol.right - vol.left) * app.volume,
                (vol.top + vol.bottom) / 2.0,
                9.0,
                &app.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
            );
            app.text(
                &format!("{}%", (app.volume * 100.0).round() as i32),
                &app.f12.clone(),
                rect(vol.right + 12.0, ry + 30.0, x + w - PAD - 20.0, ry + 54.0),
                &app.dim(1.0),
            );
            app.hit(
                rect(vol.left, vol.top - 10.0, vol.right, vol.bottom + 10.0),
                Action::Volume,
                None,
            );
            y = next_y;
            // EQUALIZER (1 baris): jujur belum bisa, bukan
            // slider palsu.
            let (ry, next_y) = app.set_section(x, w, y, "EQUALIZER", 1.0);
            app.text(
                app.tr(T::Equalizer),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0),
                &app.dim(1.0),
            );
            app.text(
                app.tr(T::EqualizerDesc),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 20.0, ry + 50.0),
                &app.dim(0.8),
            );
            y = next_y;
            // CONTENT (1 baris): Library tabs.
            let (ry, next_y) = app.set_section(x, w, y, "CONTENT", 1.0);
            app.text(
                app.tr(T::LibraryTabs),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0),
                &app.ink(1.0),
            );
            app.text(
                app.tr(T::LibraryTabsDesc),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0),
                &app.dim(1.0),
            );
            let bw = app.pill_w(false, app.tr(T::OpenLibrary));
            let br = rect(
                x + w - PAD - 20.0 - bw,
                ry + 10.0,
                x + w - PAD - 20.0,
                ry + 50.0,
            );
            app.pill_btn(
                br,
                None,
                app.tr(T::OpenLibrary),
                color(CARD().0, CARD().1, CARD().2, 1.0),
                color(INK().0, INK().1, INK().2, 1.0),
                Action::LibTabs,
            );
            y = next_y;
            // REKOMENDASI (v0.1.47, port APK v21): daftar
            // "Tidak tertarik" + undo per item. 1 baris 60px
            // per item; kosong = 1 baris info.
            let (mut ry, next_y) = app.set_section(x, w, y, "REKOMENDASI", rec_rows);
            if app.hidden_tracks.is_empty() && app.hidden_artists.is_empty() {
                app.text(
                    app.tr(T::RecEmpty),
                    &app.f12.clone(),
                    rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0),
                    &app.dim(1.0),
                );
            } else {
                let track_names = app.hidden_track_names.clone();
                let tracks = app.hidden_tracks.clone();
                for (i, k) in tracks.iter().enumerate() {
                    let name = track_names.get(k).cloned().unwrap_or_else(|| k.clone());
                    app.text(
                        &name,
                        &app.f13b.clone(),
                        rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0),
                        &app.ink(1.0),
                    );
                    app.text(
                        app.tr(T::RecHiddenTrack),
                        &app.f12.clone(),
                        rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0),
                        &app.dim(1.0),
                    );
                    let bw = app.pill_w(false, app.tr(T::ShowAgain));
                    let br = rect(
                        x + w - PAD - 20.0 - bw,
                        ry + 10.0,
                        x + w - PAD - 20.0,
                        ry + 50.0,
                    );
                    app.pill_btn(
                        br,
                        None,
                        app.tr(T::ShowAgain),
                        color(CARD().0, CARD().1, CARD().2, 1.0),
                        color(INK().0, INK().1, INK().2, 1.0),
                        Action::UnhideTrack(i),
                    );
                    ry += 60.0;
                }
                let artists = app.hidden_artists.clone();
                for (i, a) in artists.iter().enumerate() {
                    app.text(
                        a,
                        &app.f13b.clone(),
                        rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0),
                        &app.ink(1.0),
                    );
                    app.text(
                        app.tr(T::RecHiddenArtist),
                        &app.f12.clone(),
                        rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0),
                        &app.dim(1.0),
                    );
                    let bw = app.pill_w(false, app.tr(T::ShowAgain));
                    let br = rect(
                        x + w - PAD - 20.0 - bw,
                        ry + 10.0,
                        x + w - PAD - 20.0,
                        ry + 50.0,
                    );
                    app.pill_btn(
                        br,
                        None,
                        app.tr(T::ShowAgain),
                        color(CARD().0, CARD().1, CARD().2, 1.0),
                        color(INK().0, INK().1, INK().2, 1.0),
                        Action::UnhideArtist(i),
                    );
                    ry += 60.0;
                }
            }
            y = next_y;
            // LYRICS (8 baris): sama seperti sebelumnya.
            let (mut ry, next_y) = app.set_section(x, w, y, "LYRICS", 8.0);
            app.set_toggle(
                x + PAD,
                w - PAD * 2.0,
                ry,
                app.tr(T::LyricsAuto),
                app.tr(T::LyricsAutoDesc),
                app.lyrics_auto,
                Action::SetToggle(2),
            );
            ry += 60.0;
            app.text(
                app.tr(T::LyricsHighlight),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0),
                &app.ink(1.0),
            );
            let hl_labels = [app.tr(T::HlMarker), app.tr(T::HlContrast), app.tr(T::Off)];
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
            app.text(
                app.tr(T::LyricsPanel),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0),
                &app.ink(1.0),
            );
            app.text(
                app.tr(T::LyricsPanelDesc),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0),
                &app.dim(1.0),
            );
            let bw = app.pill_w(
                false,
                if app.lyrics_open {
                    app.tr(T::CloseLyrics)
                } else {
                    app.tr(T::OpenLyrics)
                },
            );
            let br = rect(
                x + w - PAD - 20.0 - bw,
                ry + 10.0,
                x + w - PAD - 20.0,
                ry + 50.0,
            );
            app.pill_btn(
                br,
                None,
                if app.lyrics_open {
                    app.tr(T::CloseLyrics)
                } else {
                    app.tr(T::OpenLyrics)
                },
                color(CARD().0, CARD().1, CARD().2, 1.0),
                color(INK().0, INK().1, INK().2, 1.0),
                Action::LyricsToggle,
            );
            ry += 60.0;
            // Terjemahan lirik APK v28: toggle + bahasa
            // segmented inline (Settings tanpa dropdown) +
            // hapus cache. Mati default.
            app.set_toggle(
                x + PAD,
                w - PAD * 2.0,
                ry,
                app.tr(T::Romanization),
                app.tr(T::RomanizationDesc),
                app.romanization,
                Action::SetToggle(6),
            );
            ry += 60.0;
            app.set_toggle(
                x + PAD,
                w - PAD * 2.0,
                ry,
                app.tr(T::LyricTranslate),
                app.tr(T::LyricTranslateDesc),
                app.lyric_translate,
                Action::SetToggle(4),
            );
            ry += 60.0;
            app.text(
                app.tr(T::TranslateLang),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 20.0, ry + 30.0),
                &app.ink(1.0),
            );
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
            app.text(
                app.tr(T::TranslateCache),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0),
                &app.ink(1.0),
            );
            app.text(
                app.tr(T::TranslateCacheDesc),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0),
                &app.dim(1.0),
            );
            let bw = app.pill_w(false, app.tr(T::ClearCache));
            let br = rect(
                x + w - PAD - 20.0 - bw,
                ry + 10.0,
                x + w - PAD - 20.0,
                ry + 50.0,
            );
            app.pill_btn(
                br,
                None,
                app.tr(T::ClearCache),
                color(CARD().0, CARD().1, CARD().2, 1.0),
                color(INK().0, INK().1, INK().2, 1.0),
                Action::TranslateClearCache,
            );
            y = next_y;
            // WINDOWS (3 baris): rail + lebar panel + tray.
            let (mut ry, next_y) = app.set_section(x, w, y, "WINDOWS", 3.0);
            app.set_toggle(
                x + PAD,
                w - PAD * 2.0,
                ry,
                app.tr(T::RailCompact),
                app.tr(T::RailCompactDesc),
                app.layout_collapsed,
                Action::SetToggle(3),
            );
            ry += 60.0;
            app.text(
                app.tr(T::PanelWidth),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0),
                &app.ink(1.0),
            );
            app.text(
                &oasis::locale::tr2(
                    app.ui_lang,
                    T::PanelWidthDesc,
                    &(app.layout_rail as i32),
                    &(app.layout_now as i32),
                ),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0),
                &app.dim(1.0),
            );
            let bw = app.pill_w(false, app.tr(T::ResetLayout));
            let br = rect(
                x + w - PAD - 20.0 - bw,
                ry + 10.0,
                x + w - PAD - 20.0,
                ry + 50.0,
            );
            app.pill_btn(
                br,
                None,
                app.tr(T::ResetLayout),
                color(CARD().0, CARD().1, CARD().2, 1.0),
                color(INK().0, INK().1, INK().2, 1.0),
                Action::LayoutReset,
            );
            ry += 60.0;
            app.set_toggle(
                x + PAD,
                w - PAD * 2.0,
                ry,
                app.tr(T::CloseToTray),
                app.tr(T::CloseToTrayDesc),
                app.close_to_tray,
                Action::SetToggle(0),
            );
            y = next_y;
            // STORAGE (2 baris): sama seperti sebelumnya.
            let (mut ry, next_y) = app.set_section(x, w, y, "STORAGE", 2.0);
            app.text(
                app.tr(T::ClearCacheTitle),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0),
                &app.ink(1.0),
            );
            app.text(
                if app.cache_status.is_empty() {
                    app.tr(T::CacheDesc)
                } else {
                    &app.cache_status
                },
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0),
                &app.dim(1.0),
            );
            let bw = app.pill_w(false, app.tr(T::Clean));
            let br = rect(
                x + w - PAD - 20.0 - bw,
                ry + 10.0,
                x + w - PAD - 20.0,
                ry + 50.0,
            );
            app.pill_btn(
                br,
                None,
                app.tr(T::Clean),
                color(CARD().0, CARD().1, CARD().2, 1.0),
                color(INK().0, INK().1, INK().2, 1.0),
                Action::ClearCache,
            );
            ry += 60.0;
            // v0.1.47: tombol HAPUS beneran (DownloadsClear),
            // jumlah + ukuran nyata, bukan "0 lagu" palsu.
            let dl_total = oasis::downloads::total_bytes(&app.downloads);
            let dl_desc = if app.downloads.is_empty() {
                app.tr(T::DownloadsEmpty).to_string()
            } else {
                oasis::locale::tr2(
                    app.ui_lang,
                    T::DownloadsCount,
                    &(app.downloads.len()),
                    &(oasis::downloads::fmt_bytes(dl_total)),
                )
            };
            app.text(
                app.tr(T::RemoveDownloads),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0),
                &app.ink(1.0),
            );
            app.text(
                &dl_desc,
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 50.0),
                &app.dim(1.0),
            );
            if !app.downloads.is_empty() {
                let bw = app.pill_w(false, app.tr(T::RemoveAll));
                let br = rect(
                    x + w - PAD - 20.0 - bw,
                    ry + 10.0,
                    x + w - PAD - 20.0,
                    ry + 50.0,
                );
                app.pill_btn(
                    br,
                    None,
                    app.tr(T::RemoveAll),
                    color(CARD().0, CARD().1, CARD().2, 1.0),
                    color(INK().0, INK().1, INK().2, 1.0),
                    Action::DownloadsClear,
                );
            }
            y = next_y;
            // ACCOUNT (3 baris): akun + foto + update.
            let (mut ry, next_y) = app.set_section(x, w, y, "ACCOUNT", 3.0);
            let (acc_label, acc_desc, acc_btn, acc_act) = match &app.auth {
                Some(s) => (
                    app.tr(T::LoggedIn).to_string(),
                    if s.account_name.is_empty() {
                        app.tr(T::HomePersonalActive).to_string()
                    } else {
                        oasis::locale::tr1(app.ui_lang, T::AccountName, &(s.account_name))
                    },
                    app.tr(T::Logout),
                    Action::AuthLogout,
                ),
                None => (
                    app.tr(T::GuestMode).to_string(),
                    app.tr(T::GuestDesc).to_string(),
                    app.tr(T::Login),
                    Action::AuthOpen,
                ),
            };
            // Foto akun (v0.1.47, port APK v31): 44px lingkaran
            // di kiri label; tanpa foto = inisial di lingkaran
            // CARD (bukan karangan, bukan headphones).
            let acc_x = x + PAD + 20.0;
            let mut label_x = acc_x;
            if app.auth.is_some() {
                let photo = rect(acc_x, ry + 8.0, acc_x + 44.0, ry + 52.0);
                match &app.account_bmp {
                    Some(bmp) => app.cover_rounded(&bmp, photo, 1.0, 22.0),
                    None => {
                        app.circle(acc_x + 22.0, ry + 30.0, 22.0, &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
                        let initial = app.auth.as_ref()
                            .map(|s| s.account_name.chars().next().map(|c| c.to_string()).unwrap_or_default())
                            .unwrap_or_default();
                        app.text(&initial, &app.f15bc.clone(), photo, &app.ink(1.0));
                    }
                }
                label_x = acc_x + 56.0;
            }
            app.text(&acc_label, &app.f13b.clone(), rect(label_x, ry + 8.0, x + w - PAD - 180.0, ry + 30.0), &app.ink(1.0));
            app.text(&acc_desc, &app.f12.clone(), rect(label_x, ry + 30.0, x + w - PAD - 180.0, ry + 50.0), &app.dim(1.0));
            let bw = app.pill_w(false, acc_btn);
            let br = rect(x + w - PAD - 20.0 - bw, ry + 10.0, x + w - PAD - 20.0, ry + 50.0);
            app.pill_btn(br, None, acc_btn, color(SAND().0, SAND().1, SAND().2, 1.0),
                         on_fill_c(SAND(), 1.0), acc_act);
            ry += 60.0;
            // In-app update desktop (v0.1.45): status NYATA,
            // bukan lagi "Updater desktop belum ada". Baris ini
            // 2x60: judul + tombol di baris pertama, versi
            // terinstall + cek terakhir di bawahnya, hasil
            // terakhir di baris kedua. Tombol beneran jalan
            // (Action::CheckUpdate -> worker -> Msg).
            let upd_label = if app.update_checking {
                app.tr(T::Checking)
            } else if app.update_downloading {
                app.tr(T::Downloading)
            } else {
                app.tr(T::CheckForUpdates)
            };
            app.text(
                app.tr(T::UpdateApp),
                &app.f13b.clone(),
                rect(x + PAD + 20.0, ry + 8.0, x + w - PAD - 180.0, ry + 30.0),
                &app.ink(1.0),
            );
            let ubw = app.pill_w(false, upd_label);
            let ubr = rect(
                x + w - PAD - 20.0 - ubw,
                ry + 10.0,
                x + w - PAD - 20.0,
                ry + 50.0,
            );
            app.pill_btn(
                ubr,
                None,
                upd_label,
                color(CARD().0, CARD().1, CARD().2, 1.0),
                color(INK().0, INK().1, INK().2, 1.0),
                Action::CheckUpdate,
            );
            let last_check = if app.update_last_check.is_empty() {
                app.tr(T::NeverChecked).to_string()
            } else {
                oasis::locale::tr1(app.ui_lang, T::LastCheck, &(app.update_last_check))
            };
            app.text(
                &oasis::locale::tr2(
                    app.ui_lang,
                    T::InstalledVersion,
                    &(env!("CARGO_PKG_VERSION")),
                    &(last_check),
                ),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 30.0, x + w - PAD - 180.0, ry + 52.0),
                &app.dim(1.0),
            );
            let last_result = if app.update_last_result.is_empty() {
                app.tr(T::NoUpdateResult).to_string()
            } else {
                app.update_last_result.clone()
            };
            app.text(&last_result, &app.f12.clone(),
                     rect(x + PAD + 20.0, ry + 56.0, x + w - PAD - 20.0, ry + 78.0), &app.dim(0.8));
            if !app.update_note.is_empty() {
                app.text(&app.update_note, &app.f12.clone(),
                         rect(x + PAD + 20.0, ry + 78.0, x + w - PAD - 20.0, ry + 100.0),
                         &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
            }
            // fix27: `ry += 120.0` lama di sini dihapus — baris
            // update memang 2x60, tapi ry sesudahnya tidak pernah
            // dibaca lagi (seksi berikut pakai `next_y`); dulunya
            // mati diam-diam, refactor ini yang memunculkan warning.
            y = next_y;
            // ABOUT (3 baris): sama seperti sebelumnya.
            let (ry, _) = app.set_section(x, w, y, "ABOUT", 3.0);
            if app.logo_bmp.is_none() {
                app.logo_bmp = cover::decode_to(logo_bytes(), 96)
                    .and_then(|c| app.bitmap_from_cover(&c));
            }
            if let Some(bmp) = &app.logo_bmp {
                let lr = rect(x + PAD + 20.0, ry + 8.0, x + PAD + 92.0, ry + 80.0);
                unsafe {
                    app.target.DrawBitmap(
                        bmp,
                        Some(&lr),
                        1.0,
                        D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                        None,
                    );
                }
            }
            app.text(
                "Oasis",
                &app.f20b.clone(),
                rect(x + PAD + 108.0, ry + 10.0, x + w - PAD - 20.0, ry + 42.0),
                &app.ink(1.0),
            );
            app.text(
                "Open Audio Streaming & Internal Songs",
                &app.f13.clone(),
                rect(x + PAD + 108.0, ry + 42.0, x + w - PAD - 20.0, ry + 64.0),
                &app.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
            );
            app.text(
                &app.tr(T::AboutVersion)
                    .replace("{v}", env!("CARGO_PKG_VERSION")),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 92.0, x + w - PAD - 20.0, ry + 114.0),
                &app.dim(1.0),
            );
            app.text(
                app.tr(T::AboutLicenses),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 114.0, x + w - PAD - 20.0, ry + 136.0),
                &app.dim(1.0),
            );
            app.text(
                app.tr(T::SettingsSavedNote),
                &app.f12.clone(),
                rect(x + PAD + 20.0, ry + 136.0, x + w - PAD - 20.0, ry + 158.0),
                &app.dim(1.0),
            );
        });
    }

    fn draw_history(&mut self, x: f32, w: f32, h: f32) {
        self.text(
            self.tr(T::HistoryTitle),
            &self.f20b.clone(),
            rect(x + PAD, 16.0, x + w - PAD, 46.0),
            &self.ink(1.0),
        );
        let sec = self
            .home_sections
            .iter()
            .position(|s| s.title.contains("Riwayat"));
        match sec {
            Some(si) => {
                let songs = self.home_sections[si].songs.clone();
                let top = 58.0;
                let bottom = h - NOWBAR_H - 16.0;
                let total_h = songs.len() as f32 * ROW_H;
                self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
                    for (i, t) in songs.iter().enumerate() {
                        if y + ROW_H > top && y < bottom {
                            app.song_row(
                                x,
                                w,
                                y,
                                t,
                                Action::HomeSong(si, i),
                                Some(Action::AddMenu(2, si, i)),
None,
                                None,
                                false,
                            );
                        }
                        y += ROW_H;
                    }
                });
            }
            None => {
                if self.auth.is_some() {
                    self.empty_msg(
                        x,
                        w,
                        58.0,
                        h - NOWBAR_H - 16.0,
                        self.tr(T::HistoryEmptyTitle),
                        self.tr(T::HistoryEmptyHint),
                        Some((self.tr(T::GoHome), Action::TabHome)),
                    );
                } else {
                    self.empty_msg(
                        x,
                        w,
                        58.0,
                        h - NOWBAR_H - 16.0,
                        self.tr(T::HistoryEmptyTitle),
                        self.tr(T::HistoryEmptyLoginHint),
                        None,
                    );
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
        // Sapaan Resona (revisi 0.1.47): "Good afternoon,
        // Alwan" — jam WIB + nama depan akun. v0.1.56
        // (revisi Mr Wan 04:23 WIB): mode TAMU sapaan TANPA
        // nama ("Good evening" saja) — jangan hardcode nama
        // karangan; login tetap "{greet}, {nama depan}".
        let greet = match hour {
            5..=11 => "Good morning",
            12..=17 => "Good afternoon",
            _ => "Good evening",
        };
        let greeting =
            match oasis::greeting_first_name(self.auth.as_ref().map(|s| s.account_name.as_str())) {
                Some(first) => format!("{greet}, {first}"),
                None => greet.to_string(),
            };
        self.text(
            &greeting,
            &self.f20b.clone(),
            rect(x + PAD, 16.0, x + w - PAD, 46.0),
            &self.ink(1.0),
        );
        // 0.1.56: dropdown Card/List PINDAH ke baris cari
        // (tombol view ikon + ▾ di sebelah tombol cari pasir,
        // persis mock OASIS-REFIX.svg) — bukan lagi di baris
        // sapaan. SATU detail_view persisten yang sama.
        // Label mode Home (batch 38): user harus bisa bedakan
        // Home personal vs rekomendasi umum tamu sekilas pandang.
        // Dim, satu baris di bawah sapaan, hero/scroll geser ke 72.
        let home_mode = match &self.auth {
            Some(s) => {
                let who = if s.account_name.is_empty() {
                    self.tr(T::YtAccountFallback).to_string()
                } else {
                    s.account_name.clone()
                };
                format!("Home personal · {who}")
            }
            None => self.tr(T::HomeGuestSubtitle).to_string(),
        };
        self.text(
            &home_mode,
            &self.f12.clone(),
            rect(x + PAD, 46.0, x + w - PAD, 68.0),
            &self.dim(1.0),
        );
        // Kotak cari KONTEN (v0.1.46, audit §32): input beneran
        // lebar penuh di bawah titlebar, sejajar sapaan Home —
        // pill Nomad yang menutup strip atas tidak bisa lagi
        // menutup jalan masuk search. Enter = cari (pindah ke
        // Jelajah sesudah Enter, hasil tampil di sana);
        // Ctrl+K fokus ke sini dari tab mana pun.
        // 0.1.56: baris cari persis mock OASIS-REFIX.svg —
        // [input][tombol cari pasir][tombol view ikon + ▾].
        // Tombol view 68x44, ikon 18px = mode aktif sekarang
        // (Card = view-card custom mock, List = Lucide
        // layout-list), ▾ teks. Popup di bawahnya rata kanan
        // (draw_detail_menu), auto-hide klik luar + Esc.
        let view_r = x + w - PAD;
        let go = rect(view_r - 120.0, 72.0, view_r - 76.0, 116.0);
        let sbox = rect(x + PAD, 72.0, view_r - 128.0, 116.0);
        self.rr(
            sbox,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        if self.search_focus {
            unsafe {
                let _ = self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: sbox,
                        radiusX: RADIUS * self.radius_factor,
                        radiusY: RADIUS * self.radius_factor,
                    },
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.9)),
                    1.4,
                    None,
                );
            }
        }
        // Batch 13 W2: search kotak cari Home lompat kecil
        // situs (x [0,0,-3,0], y [0,-4,0,0], 1000ms).
        self.icon_hover_at(
            "search",
            "search",
            sbox.left + 24.0,
            (sbox.top + sbox.bottom) / 2.0,
            20.0,
            color(DIM().0, DIM().1, DIM().2, 1.0),
            1.0,
            1.0,
            1.0,
            self.hov(sbox),
        );
        let shown = if self.search_text.is_empty() {
            self.tr(T::SearchHint).to_string()
        } else {
            self.search_text.clone()
        };
        let brush = if self.search_text.is_empty() {
            self.dim(0.8)
        } else {
            self.ink(1.0)
        };
        self.text(
            &shown,
            &self.f13.clone(),
            rect(sbox.left + 44.0, sbox.top, sbox.right - 12.0, sbox.bottom),
            &brush,
        );
        if self.search_focus && self.caret_on {
            let tw = self.text_w(&self.search_text.clone(), &self.f13.clone());
            let cx = (sbox.left + 44.0 + tw + 2.0).min(sbox.right - 10.0);
            self.fill(
                rect(cx, sbox.top + 10.0, cx + 1.6, sbox.bottom - 10.0),
                &self.ink(1.0),
            );
        }
        self.hit(sbox, Action::SearchBox, Some(self.tr(T::SearchTip)));
        self.rr(
            go,
            RADIUS,
            &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
        );
        // Batch 13 W2: tombol Cari (search) lompat kecil situs.
        self.icon_hover_at(
            "search",
            "search",
            (go.left + go.right) / 2.0,
            (go.top + go.bottom) / 2.0,
            20.0,
            on_fill_c(SAND(), 1.0),
            1.0,
            1.0,
            1.0,
            self.hov(go),
        );
        self.hit(go, Action::SearchGo, Some(self.tr(T::SearchGo)));
        // Tombol view (0.1.56): ikon mode aktif + ▾, hit
        // DetailViewMenu — panelnya draw_detail_menu().
        let vb = rect(view_r - 68.0, 72.0, view_r, 116.0);
        self.rr(
            vb,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        if self.hov(vb) {
            self.rr(
                vb,
                RADIUS,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)),
            );
        }
        let vic = if self.detail_view == 1 {
            "view-card"
        } else {
            "layout-list"
        };
        self.icon(
            vic,
            vb.left + 24.0,
            (vb.top + vb.bottom) / 2.0,
            18.0,
            color(INK().0, INK().1, INK().2, 1.0),
        );
        // ▾ geometri terisi (bukan teks U+25BE — tofu di Wine).
        self.chev_down(
            vb.right - 15.0,
            (vb.top + vb.bottom) / 2.0,
            5.0,
            color(TURQ().0, TURQ().1, TURQ().2, 1.0),
        );
        self.hit(vb, Action::DetailViewMenu, Some(self.tr(T::DetailViewTip)));
        self.detail_menu_xy = (view_r, 72.0);
        if self.home_sections.is_empty() {
            if self.loading {
                self.empty_msg(
                    x,
                    w,
                    128.0,
                    h - NOWBAR_H - 16.0,
                    self.tr(T::LoadingTitle),
                    self.tr(T::LoadingRecommendations),
                    None,
                );
            } else {
                self.empty_msg(
                    x,
                    w,
                    128.0,
                    h - NOWBAR_H - 16.0,
                    "Mata airnya lagi kering",
                    "Rekomendasi belum kebuka. Cek koneksi, lalu coba lagi.",
                    Some(("Coba lagi", Action::TabHome)),
                );
            }
            return;
        }
        // "Tidak tertarik" (v0.1.46, port APK v21): lagu/artis
        // yang disembunyikan TIDAK tampil di permukaan Home.
        // Indeks HomeSong tetap posisi di daftar TAMPIL ini —
        // handler on_action memakai filter yang sama, jadi klik
        // selalu memutar lagu yang kelihatan, bukan yang lain.
        let mut sections = self.home_sections.clone();
        for sec in sections.iter_mut() {
            sec.songs.retain(|t| {
                !oasis::hidden::is_hidden(t, &self.hidden_tracks, &self.hidden_artists)
            });
        }
        let top = 128.0;
        let bottom = h - NOWBAR_H - 16.0;
        // Tinggi: chips 44 + grid 4 baris*64 + featured 196 +
        // quick picks + seksi playlist kartu.
        // Seksi pertama YANG ADA LAGUNYA buat hero/grid/quick:
        // Home personal seksi pertamanya kadang playlist saja,
        // hero hilang kalau maksa sections[0].
        let first_idx = sections
            .iter()
            .position(|s| !s.songs.is_empty())
            .unwrap_or(0);
        // Batch 12 W1: indeks seksi Riwayat server — sumber
        // seksi "Dengarkan lagi". Seksi Riwayat TIDAK dirender
        // lagi di bawah judul servernya (loop di bawah
        // melewatinya), diganti strip "Dengarkan lagi".
        let replay_idx = oasis::replay_section_index(&sections);
        let first = &sections[first_idx];
        let grid_n = first.songs.len().min(8);
        let quick_n = first.songs.len().saturating_sub(8).min(10);
        // v0.1.46 Card: grid lagu kotak 1:1 (kolom ikut lebar
        // konten, kartu min 180 — rumus lib card_cols, sama
        // kayak detail Card). 0.1.56: Home CAP 4 KOLOM (mock
        // OASIS-REFIX.svg: 4 kartu di S1/S2/S3) — detail tetap
        // maks 5, cuma Home yang di-cap. Kartu fluid ikut
        // konten: S1 ~172, S2 ~242, S3 ~270 di window 1312
        // (v0.1.56 fix batch 9, item 7: peek 16 -> 64).
        // v0.1.56 fix batch 7 (R2-a) + batch 8 (R2: peek 48 ->
        // 16) + batch 9 (item 7: 16 -> 64): lebar kartu strip
        // pakai strip_card_w — selalu sisakan peek ~64px kartu
        // berikutnya di tepi kanan (dulu 4 kartu penuh mengisi
        // view persis, tidak ada kartu terpotong saat diam).
        // v0.1.56 fix batch 7 (R1-a): seksi lagu Home SELALU
        // strip, lepas dari detail_view — `card_mode` dihapus;
        // total_h di bawah selalu pakai tinggi strip.
        let card_cols = oasis::card_cols(w, 180.0, 4);
        let card_w = oasis::strip_card_w(w - PAD * 2.0, card_cols);
        // 0.1.56: judul seksi pertama server di atas strip
        // (36px, sama kayak judul seksi lain) — teks judul
        // server, BUKAN "LaguCard" (itu label kerja mock).
        let first_title_h = if grid_n > 0 { 36.0 } else { 0.0 };
        // Kartu Featured (revisi Resona 0.1.47): 212 kalau ada
        // playlist server, 0 kalau tidak ada.
        let featured_h = if sections.iter().any(|s| !s.playlists.is_empty()) {
            212.0
        } else {
            0.0
        };
        // v0.1.51: tinggi strip lagu = card_w + GAP (satu
        // baris), BUKAN grid penuh — total_h WAJIB sama persis
        // dengan y yang digambar di bawah, kalau tidak scroll
        // kepotong/kelebihan satu strip.
        let song_strip_h = |n: usize| if n > 0 { card_w + GAP } else { 0.0 };
        let mut total_h = 44.0 + first_title_h
            + song_strip_h(grid_n)
            + 16.0
            + 212.0
            + 16.0
            + 40.0
            + song_strip_h(quick_n)
            + featured_h;
        for (si, sec) in sections.iter().enumerate() {
            if si == first_idx {
                continue;
            }
            // Batch 12 W1: seksi Riwayat dirender sebagai
            // "Dengarkan lagi" (blok sendiri di bawah), bukan
            // di loop ini — total_h-nya dihitung di sana.
            if Some(si) == replay_idx {
                continue;
            }
            // Grid kartu playlist seksi (sudah kartu sejak dulu,
            // tidak berubah di kedua mode): kolom min 250, maks 4.
            let pcols = (((w - PAD * 2.0 + GAP) / (250.0 + GAP)).floor() as usize).clamp(2, 4);
            // v0.1.56 fix batch 7 (R2-a) + batch 8 (R2) +
            // batch 9 (item 7: 16 -> 64): kartu playlist juga
            // pakai strip_card_w — peek ~64px di tepi kanan.
            let pcard_w = oasis::strip_card_w(w - PAD * 2.0, pcols);
            // v0.1.50: playlist seksi = SATU baris strip
            // horizontal (bukan grid pgrid baris) — kartu bisa
            // di-slide kayak APK (StripDrag HomeSec).
            let strip_h = if sec.playlists.is_empty() {
                0.0
            } else {
                pcard_w + GAP
            };
            // Batch 10, W4: baris lingkaran artis seksi
            // (112 = lingkaran 84 + nama 28) + GAP sesudah
            // baris + GAP sesudah seksi — rumus SAMA kayak
            // baris "Recommended artists" di bawah.
            let artists_h = if sec.artists.is_empty() {
                0.0
            } else {
                112.0 + GAP + GAP
            };
            total_h += 36.0 + song_strip_h(sec.songs.len()) + strip_h + artists_h + GAP;
        }
        // v0.1.52: artis rekomendasi dihitung dari seksi yang
        // TAMPIL (sesudah filter "tidak tertarik") — dipakai
        // total_h + strip di bawah. Disematkan: judul 36 +
        // strip + GAP (Card = strip, List = baris).
        self.home_artists = self.home_artists_ranked(&sections);
        // Batch 12 W1: "Dengarkan lagi" — judul 36 + strip +
        // GAP, sama kayak seksi lain. Riwayat kosong (tidak
        // ada seksi / lagunya habis difilter) = 0, seksi
        // tidak tampil sama sekali.
        let replay_n = replay_idx.map_or(0, |ri| sections[ri].songs.len());
        if replay_n > 0 {
            total_h += 36.0 + song_strip_h(replay_n) + GAP;
        }
        // Foto artis (fix batch 5 item 2): resolve nama yang
        // belum ada di cache — sekali per nama, worker
        // sekuensial, gagal = dead sesi ini.
        self.maybe_fetch_artist_thumbs();
        if !self.pinned_home.is_empty() {
            total_h +=
                36.0 + card_w + GAP + GAP;
        }
        if !self.home_artists.is_empty() {
            total_h += 36.0 + (112.0 + GAP) + GAP;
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
                    // fix16 (isu 6, algoritma Space coverRGB
                    // verbatim): baca hero_colors (rata-rata
                    // aritmetik + clamp luminance 92), BUKAN
                    // cover_colors (dominant + jepit value) —
                    // itu yang bikin hero Negoro Angin abu-abu
                    // generik. Fallback = (102,86,85) Space,
                    // bukan PANEL() (itu yang dikeluhkan).
                    let col_of = |app: &App, i: usize| first.songs.get(i)
                        .and_then(|t| app.hero_colors.iter().find(|(k,_)| k==&t.key()).map(|(_,c)| *c))
                        .unwrap_or((oasis::HERO_FALLBACK_RGB.0 as f32 / 255.0,
                                    oasis::HERO_FALLBACK_RGB.1 as f32 / 255.0,
                                    oasis::HERO_FALLBACK_RGB.2 as f32 / 255.0));
                    let hero_col = if items.len() > 1 {
                        let a = col_of(app, items[0].0);
                        let b = col_of(app, idx);
                        (a.0 + (b.0-a.0)*ease, a.1 + (b.1-a.1)*ease, a.2 + (b.2-a.2)*ease)
                    } else { col_of(app, idx) };
                    // Panel: warna cover PENUH (rgb(hero-cc)
                    // Space). Overlay diagonal BG batch 32
                    // (0.72 -> 0) DIHAPUS fix16: Space tidak
                    // punya overlay itu — latar hero = warna
                    // cover murni, fade-nya yang kerja.
                    app.rr(r, RADIUS_LG, &app.brush(color(hero_col.0, hero_col.1, hero_col.2, 1.0)));
                    if app.is_glass() {
                        app.glass_edge(r, RADIUS_LG, 0.08, 0.0);
                    }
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
                            None => {
                                // fix17: hero DULU tidak pernah minta
                                // cover sendiri — cuma nunggu batch
                                // fetch_home_thumbs, yang cover
                                // besarnya dipotong take(24) (hero
                                // di belakang 49 playlist). Sekali
                                // gagal/dipotong = placeholder
                                // selamanya. Sekarang minta sendiri
                                // (throttle 10 dtk di request_thumb).
                                if let Some(url) = &t.cover_url {
                                    app.request_thumb(
                                        t.key(),
                                        oasis::cover_url_sized(url, 544),
                                        true,
                                    );
                                }
                                app.icon(
                                    "music",
                                    (cov.left + cov.right) / 2.0,
                                    (cov.top + cov.bottom) / 2.0,
                                    40.0,
                                    color(TURQ().0, TURQ().1, TURQ().2, *alpha),
                                )
                            }
                        }
                    }
                    // Fade cover Space (#heroFade verbatim):
                    // pita selebar 2x cover, berpusat di tepi
                    // kiri cover: alpha 0 di ujung kiri pita,
                    // naik ke 1 TEPAT di tepi kiri cover, turun
                    // ke 0 di tepi kanan cover. 9 stop, warna
                    // = hero_col. Kiri pita = warna panel murni
                    // (sama kayak bg hero) jadi tidak ada seam.
                    let fade_stops: &[(f32, (f32, f32, f32), f32)] = &[
                        (0.0, hero_col, 0.0),
                        (0.125, hero_col, 0.16),
                        (0.25, hero_col, 0.5),
                        (0.375, hero_col, 0.84),
                        (0.5, hero_col, 1.0),
                        (0.625, hero_col, 0.84),
                        (0.75, hero_col, 0.5),
                        (0.875, hero_col, 0.16),
                        (1.0, hero_col, 0.0),
                    ];
                    let fade_r = rect(cov.left - cov_side, r.top, cov.right, r.bottom);
                    app.grad_diag(fade_r, 0.0, (fade_r.left, r.top), (fade_r.right, r.top), fade_stops);
                    // Teks hero: latar di bawah judul = hero_col
                    // MURNI (Space tidak pakai campuran BG 0.72
                    // lagi). hero_col selalu gelap (luminance
                    // dijepit <= 92) jadi on_fill_c memilih
                    // tinta terang — terbaca di semua tema,
                    // termasuk Pasir terang.
                    let hero_ink = on_fill_c(hero_col, 1.0);
                    for (i, dx, alpha) in &items {
                        let t = &first.songs[*i];
                        app.text(&t.title, &app.f20b.clone(),
                                 rect(r.left + 20.0 + dx, r.top + 24.0, cov.left - 24.0 + dx, r.top + 58.0),
                                 &app.brush(color(hero_ink.r, hero_ink.g, hero_ink.b, *alpha)));
                        app.text(&t.artist, &app.f13.clone(),
                                 rect(r.left + 20.0 + dx, r.top + 60.0, cov.left - 24.0 + dx, r.top + 84.0),
                                 &app.brush(color(hero_ink.r, hero_ink.g, hero_ink.b, *alpha*0.75)));
                        // Nama artis hero bisa diklik -> halaman
                        // artis (v0.1.47, port APK v8). Hit didaftar
                        // sesudah hit swipe hero, jadi menang.
                        // 0.1.56 fix batch 3: tooltip "Lihat artis"
                        // DIBUANG — tooltip digambar 32px di atas
                        // hit, jadi menimpa judul hero di atasnya
                        // (sama kayak tooltip kartu artis menimpa
                        // "Recommended artists", Mr Wan 04:35 WIB).
                        app.hit(rect(r.left + 20.0 + dx, r.top + 60.0, cov.left - 24.0 + dx, r.top + 84.0),
                                Action::OpenArtistHero, None);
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
                    // Eye-off "Tidak tertarik" (v0.1.47, port APK
                    // v21): sembunyikan lagu hero dari Home.
                    // Batch 14 (port Space): tombol IKON SAJA
                    // 40px eye-off, TANPA label (dulu pill
                    // berlabel "Tidak tertarik").
                    let notint = rect(shuf.right + 12.0, play.top, shuf.right + 12.0 + 40.0, play.bottom);
                    if notint.right < cov.left - 8.0 {
                        app.icon_btn(
                            (notint.left + notint.right) / 2.0,
                            (notint.top + notint.bottom) / 2.0,
                            40.0,
                            "eye-off",
                            20.0,
                            color(INK().0, INK().1, INK().2, 1.0),
                            Action::HideHero,
                            app.tr(T::NotInterested),
                        );
                    }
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
            // Chips mood -> pencarian mood itu (revisi Resona
            // 0.1.47: 7 label referensi, query cari yang sama).
            let moods: [(&'static str, &'static str); 7] = [("Feel good", "feel good happy"), ("Relax", "relax chill"), ("Commute", "commute road trip"), ("Energize", "energize morning"), ("Sad", "sad songs"), ("Romance", "romantic songs"), ("Party", "party")];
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
            // 0.1.56: judul seksi pertama server di atas
            // strip/baris (bukan "LaguCard").
            if grid_n > 0 {
                if y + 36.0 > top && y < bottom {
                    app.text(&first.title, &app.f15b.clone(), rect(x + PAD, y, x + w - PAD, y + 32.0), &app.ink(1.0));
                }
                y += 36.0;
            }
            // Grid lagu pertama (v0.1.51): STRIP horizontal
            // (bukan grid diam) — kartu lagu bisa di-slide
            // kayak APK, perintah Mr Wan 21:44 WIB.
            // v0.1.56 fix batch 7 (R1-a): SELALU strip, lepas
            // dari detail_view — di mode List (default) Mix
            // lagu dulu grid 2 kolom statis yang TIDAK BISA
            // digeser sama sekali (akar #1 investigasi: efek
            // sliding "belum kerasa" karena harfiah tidak ada).
            // detail_view tetap mengatur halaman detail/
            // playlist (tempat ia memang dirancang).
            // KONSEKUENSI yang wajib dicatat: tombol toggle
            // Card/List di baris cari Home sesudah ini TIDAK
            // LAGI mengubah tampilan seksi lagu Home (tetap
            // strip); toggle tetap jalan buat halaman detail.
            // Tombol + (AddMenu) baris lagu List juga hilang
            // di Home — di strip, klik kartu langsung play
            // (pola APK v10); tambah ke playlist tetap lewat
            // menu lagu di halaman detail / player bar.
            if grid_n > 0 {
                y = app.draw_song_strip(x, w, y, top, bottom, &first.songs[..grid_n], 1000, card_w, |i| Action::HomeSong(first_idx, i));
            }
            y += 16.0;
            // Quick picks.
            app.text("Quick picks", &app.f15b.clone(), rect(x + PAD, y, x + w - PAD - 90.0, y + 32.0), &app.ink(1.0));
            let pa = rect(x + w - PAD - 84.0, y, x + w - PAD, y + 32.0);
            app.text(app.tr(T::PlayAll), &app.f12c.clone(), pa, &app.dim(1.0));
            app.hit(pa, Action::QuickPlayAll, None);
            y += 40.0;
            // Quick picks (v0.1.51): strip horizontal, sama
            // kayak grid pertama.
            // v0.1.56 fix batch 7 (R1-a): SELALU strip, lepas
            // dari detail_view (alasan sama kayak Mix lagu).
            // Tombol + (AddMenu) cuma ada di List — di strip
            // klik kartu langsung play, sesuai APK v10.
            if quick_n > 0 {
                y = app.draw_song_strip(x, w, y, top, bottom, &first.songs[8..8 + quick_n], 1001, card_w, |i| Action::HomeSong(first_idx, 8 + i));
            }
            // Kartu Featured besar (revisi Resona 0.1.47):
            // playlist pertama server (judul/cover asli) +
            // Play/Shuffle. Tidak ada playlist = dilewati,
            // bukan kartu karangan.
            if let Some(card) = app.featured_playlist() {
                let fr = rect(x + PAD, y, x + w - PAD, y + 196.0);
                if fr.bottom > top && fr.top < bottom {
                    app.rr(fr, RADIUS_LG, &app.brush(color(CARD().0, CARD().1, CARD().2, 0.65)));
                    let cov = rect(fr.left + 12.0, fr.top + 12.0, fr.left + 184.0, fr.bottom - 12.0);
                    app.rr(cov, RADIUS, &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)));
                    if let Some(url) = &card.cover_url {
                        let key = card.key();
                        if let Some(bmp) = app.thumbs_big.get(&key).flatten().or_else(|| app.thumbs.get(&key).flatten()) {
                            app.cover_rounded(&bmp, cov, 1.0, RADIUS);
                        } else {
                            // fix17: throttle 10 dtk (request_thumb).
                            app.request_thumb(key, oasis::cover_url_sized(url, 544), true);
                        }
                    } else {
                        app.icon("music", (cov.left + cov.right) / 2.0, (cov.top + cov.bottom) / 2.0,
                                 40.0, color(DIM().0, DIM().1, DIM().2, 0.8));
                    }
                    app.text("Featured", &app.f12.clone(), rect(cov.right + 16.0, fr.top + 16.0, fr.right - 16.0, fr.top + 36.0), &app.dim(1.0));
                    app.text(&card.title, &app.f20b.clone(), rect(cov.right + 16.0, fr.top + 38.0, fr.right - 16.0, fr.top + 74.0), &app.ink(1.0));
                    app.text(&card.subtitle, &app.f12.clone(), rect(cov.right + 16.0, fr.top + 76.0, fr.right - 16.0, fr.top + 96.0), &app.dim(1.0));
                    let pw = app.pill_w(true, "Play");
                    let play = rect(cov.right + 16.0, fr.bottom - 56.0, cov.right + 16.0 + pw, fr.bottom - 16.0);
                    app.pill_btn(play, Some("play"), "Play",
                                 color(SAND().0, SAND().1, SAND().2, 1.0),
                                 on_fill_c(SAND(), 1.0), Action::FeatCardPlay);
                    let sw = app.pill_w(true, "Shuffle");
                    let shuf = rect(play.right + 12.0, play.top, play.right + 12.0 + sw, play.bottom);
                    app.pill_btn(shuf, Some("shuffle"), "Shuffle",
                                 color(CARD().0, CARD().1, CARD().2, 1.0),
                                 color(INK().0, INK().1, INK().2, 1.0), Action::FeatCardShuffle);
                }
                y += 212.0;
            }
            // v0.1.52: "Disematkan" — lagu yang di-pin dari
            // menu lagu (Pin to Home), klik = putar.
            // v0.1.56 fix batch 7 (R1-a): SELALU strip
            // (id 1002), lepas dari detail_view.
            if !app.pinned_home.is_empty() {
                if y + 36.0 > top && y < bottom {
                    app.text(
                        app.tr(T::Pinned),
                        &app.f15b.clone(),
                        rect(x + PAD, y, x + w - PAD, y + 32.0),
                        &app.ink(1.0),
                    );
                }
                y += 36.0;
                let pinned = app.pinned_home.clone();
                y = app.draw_song_strip(x, w, y, top, bottom, &pinned, 1002, card_w, |i| Action::PinnedSong(i));
                y += GAP;
            }
            // v0.1.52: "Recommended artists" — artis yang
            // musiknya sering didengar (disukai + antrean +
            // rekomendasi), kartu bulat klik = halaman artis.
            if !app.home_artists.is_empty() {
                if y + 36.0 > top && y < bottom {
                    // 0.1.56 fix batch 4: judul kiri + link
                    // "Lihat artis" kanan — lebar DIUKUR
                    // (text_w f15b/f13b), judul dijepit di
                    // link_left - GAP oleh artists_header_rects
                    // (teks DirectWrite ter-clip rect-nya),
                    // jadi tidak menimpa link (akar tabrakan
                    // batch 3: tooltip 32px di atas hit strip
                    // + judul selebar konten). Link = teks
                    // turquoise, underline pas hover; tooltip
                    // None (tooltip di atas hit = menimpa
                    // baris di atasnya, itu akar batch 3).
                    let title_w = app.text_w("Recommended artists", &app.f15b.clone());
                    let link_w = app.text_w(app.tr(T::ViewArtist), &app.f13b.clone());
                    let (tr, lr) = oasis::artists_header_rects(x, w, y, title_w, link_w);
                    app.text(
                        "Recommended artists",
                        &app.f15b.clone(),
                        rect(tr.0, tr.1, tr.2, tr.3),
                        &app.ink(1.0),
                    );
                    let link_r = rect(lr.0, lr.1, lr.2, lr.3);
                    app.text(
                        app.tr(T::ViewArtist),
                        &app.f13b.clone(),
                        link_r,
                        &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
                    );
                    if app.hov(link_r) {
                        app.fill(
                            rect(lr.0, y + 24.0, lr.2, y + 25.0),
                            &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
                        );
                    }
                    app.hit(link_r, Action::AllArtists, None);
                }
                y += 36.0;
                y = app.draw_artist_strip(x, w, y, top, bottom);
                y += GAP;
            }
            // Batch 12 W1: "Dengarkan lagi" — strip lagu dari
            // seksi Riwayat server (sudah difilter "tidak
            // tertarik" kayak seksi lain). Strip id 1003
            // (1000 grid pertama, 1001 quick picks, 1002
            // Disematkan). Klik kartu = putar (HomeSong
            // indeks seksi Riwayat asli). Riwayat kosong =
            // seksi tidak tampil sama sekali.
            if let Some(ri) = replay_idx {
                let songs = sections[ri].songs.clone();
                if !songs.is_empty() {
                    if y + 36.0 > top && y < bottom {
                        app.text(
                            app.tr(T::ListenAgain),
                            &app.f15b.clone(),
                            rect(x + PAD, y, x + w - PAD, y + 32.0),
                            &app.ink(1.0),
                        );
                    }
                    y += 36.0;
                    y = app.draw_song_strip(x, w, y, top, bottom, &songs, 1003, card_w, |i| {
                        Action::HomeSong(ri, i)
                    });
                    y += GAP;
                }
            }
            // Seksi lain (playlist rekomendasi / personal) apa adanya.
            for (si, section) in sections.iter().enumerate() {
                if si == first_idx { continue; }
                // Batch 12 W1: seksi Riwayat sudah tampil
                // sebagai "Dengarkan lagi" di atas.
                if Some(si) == replay_idx { continue; }
                if y + 36.0 > top && y < bottom {
                    app.text(&section.title, &app.f15b.clone(), rect(x + PAD, y, x + w - PAD, y + 32.0), &app.ink(1.0));
                }
                y += 36.0;
                // Lagu seksi (v0.1.51): strip horizontal,
                // sama kayak grid pertama.
                // v0.1.56 fix batch 7 (R1-a): SELALU strip,
                // lepas dari detail_view.
                if !section.songs.is_empty() {
                    y = app.draw_song_strip(x, w, y, top, bottom, &section.songs, si, card_w, |i| Action::HomeSong(si, i));
                }
                // Strip horizontal playlist (v0.1.50, Mr Wan
                // 21:44 WIB): SATU baris, kartu bisa di-drag/
                // swipe kayak APK — peel: kartu masuk melebar
                // dari celah, cover CENTER_CROP ke rect
                // kelihatan (v0.1.56 fix batch 9, spek §27),
                // tanpa parallax, tanpa fade, bukan lompatan.
                // Kartu ukuran sama persis (revisi 15:26 WIB),
                // cover kotak utuh + teks di dalam. Lagu seksi
                // di atas tetap grid/baris vertikal (bukan
                // kartu cover).
                let cols = (((w - PAD * 2.0 + GAP) / (250.0 + GAP)).floor() as usize).clamp(2, 4);
                // v0.1.56 fix batch 7 (R2-a) + batch 9 (item 7:
                // 16 -> 64): kartu playlist juga pakai
                // strip_card_w — peek ~64px kartu berikutnya
                // di tepi kanan (rumus SAMA dengan pcard_w di
                // total_h di atas, supaya scroll tidak
                // kepotong/kelebihan satu strip).
                let card_w = oasis::strip_card_w(w - PAD * 2.0, cols);
                let card_h = card_w; // cover kotak utuh + teks di dalam
                if !section.playlists.is_empty() {
                    let kind = StripKind::HomeSec(si);
                    let total = section.playlists.len() as f32 * (card_w + GAP) - GAP;
                    let view = w - PAD * 2.0;
                    app.home_strip_geom.insert(si, (total, view, card_w + GAP));
                    let max = (total - view).max(0.0);
                    let scroll = app.strip_scroll(kind).clamp(0.0, max);
                    let strip_r = rect(x + PAD, y, x + w - PAD, y + card_h);
                    let clipped = if strip_r.bottom > top && strip_r.top < bottom {
                        // fix16: clip strip ROUNDED (RADIUS) —
                        // lihat draw_song_strip buat alasan 14 vs 16.
                        app.push_rounded_clip(strip_r, RADIUS)
                    } else { false };
                    for (i, card) in section.playlists.iter().enumerate() {
                        let cx0 = x + PAD + i as f32 * (card_w + GAP) - scroll;
                        if cx0 + card_w < x + PAD || cx0 > x + w - PAD { continue; }
                        // v0.1.56 fix batch 4 (spek §10 + APK
                        // v6/v7): peel NYINGKAP berbasis lebar —
                        // rect layout penuh, tinggi/gap tetap,
                        // TIDAK di-scale, TIDAK turun; lebar
                        // kelihatan dipotong clip strip. Hit
                        // tetap selebar kartu penuh.
                        // v0.1.56 fix batch 9 (spek §27): cover
                        // CENTER_CROP ke rect kelihatan
                        // (peel_rects) — tanpa parallax, alpha
                        // tepi 1,0.
                        let cy0 = y;
                        let (rt, cvt, vis_w, alpha) = oasis::peel_rects(cx0, cy0, card_w, x + PAD, x + w - PAD);
                        if vis_w <= 0.0 { continue; }
                        if cy0 + card_h > top && cy0 < bottom {
                            let r = rect(rt.0, rt.1, rt.2, rt.3);
                            app.rr(r, RADIUS, &app.brush(color(CARD().0, CARD().1, CARD().2, 0.65 * alpha)));
                            if app.hov(r) {
                                app.rr(r, RADIUS_SM, &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10 * alpha)));
                            }
                            // Cover FULL-BLEED (v0.1.52): cover =
                            // kartu itu sendiri (r), tanpa inset
                            // 8px / frame di dalam kartu. Judul/
                            // subjudul di atas fade gelap bawah.
                            // v0.1.56 fix batch 9 (spek §27):
                            // cover CENTER_CROP ke rect kelihatan
                            // (peel_rects), tanpa parallax.
                            let cov = rect(cvt.0, cvt.1, cvt.2, cvt.3);
                            let cc = app.push_rounded_clip(r, RADIUS);
                            app.rr(cov, RADIUS, &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0 * alpha)));
                            match app.thumbs_big.get(&card.key()).flatten().or_else(|| app.thumbs.get(&card.key()).flatten()) {
                                Some(bmp) => app.cover_rounded(&bmp, cov, alpha, RADIUS),
                                None => {
                                    // fix17: kartu playlist seksi
                                    // juga minta cover sendiri (tier
                                    // besar 544) — dulu cuma nunggu
                                    // batch, yang cap thumbs_big 15
                                    // men-evict 9 cover pertama dari
                                    // 24 yang di-fetch, tanpa minta
                                    // ulang. Throttle 10 dtk.
                                    if let Some(url) = &card.cover_url {
                                        app.request_thumb(
                                            card.key(),
                                            oasis::cover_url_sized(url, 544),
                                            true,
                                        );
                                    }
                                    app.icon(
                                        "library",
                                        (cov.left + cov.right) / 2.0,
                                        (cov.top + cov.bottom) / 2.0,
                                        28.0,
                                        color(PALM().0, PALM().1, PALM().2, 1.0 * alpha),
                                    )
                                }
                            }
                            if cc { unsafe { app.target.PopLayer() }; }
                            // Gradasi DIAGONAL (17:59): gelap pekat
                            // kiri-bawah (teks) memudar ke kanan-atas,
                            // glow pasir tipis sudut kiri-bawah.
                            app.grad_diag(r, RADIUS, (r.left, r.bottom), (r.right, r.top),
                                &[(0.0, BG(), 0.94 * alpha), (0.35, BG(), 0.62 * alpha), (0.60, BG(), 0.30 * alpha),
                                  (0.82, BG(), 0.10 * alpha), (1.0, BG(), 0.0)]);
                            app.glow_corner(r, RADIUS, r.left, r.bottom,
                                (r.right - r.left) * 0.7, SAND(), 0.10 * alpha);
                            // v0.1.56 fix batch 5 ITEM 7: scrim bawah
                            // zona label (56px) — diagonal saja
                            // meninggalkan kanan-bawah terlalu
                            // terang, teks cover tabrakan sama label.
                            app.grad_diag(r, RADIUS, (r.left, r.bottom), (r.left, r.bottom - 56.0),
                                &[(0.0, BG(), 0.70 * alpha), (0.55, BG(), 0.22 * alpha), (1.0, BG(), 0.0)]);
                            // v0.1.46 (APK v10): ikon play di kartu
                            // DIBUANG — klik kartu = buka detail
                            // (HomeCard). Judul dilebarkan penuh
                            // (dulu cov.right-52 buat lingkaran play).
                            // Label (v0.1.56 fix batch 9, spek §27):
                            // TANPA fade, alpha 1,0 — rect layout
                            // tetap rect kartu penuh, potongan ke
                            // rect kelihatan dikerjakan DrawText
                            // CLIP + clip strip (lihat draw_song_strip).
                            let (title_r, artist_r) = oasis::peel_label_rects(rt);
                            app.text(&card.title, &app.f13b.clone(), rect(title_r.0, title_r.1, title_r.2, title_r.3), &app.brush(color(INK().0, INK().1, INK().2, alpha)));
                            app.text(&card.subtitle, &app.f12.clone(), rect(artist_r.0, artist_r.1, artist_r.2, artist_r.3), &app.brush(color(DIM().0, DIM().1, DIM().2, alpha)));
                            // 0.1.56 fix batch 4 (ITEM C, audit
                            // tooltip): TANPA tooltip "Lihat isi
                            // playlist" — strip kartu satu baris di
                            // bawah judul seksi (judul y..y+32,
                            // strip y+36), tooltip 32px di atas
                            // kartu = menimpa judul seksi; pola
                            // yang sama kayak kartu artis batch 3
                            // (draw_artist_strip, hit None).
                            // Klik kartu tetap buka detail.
                            // fix16 Glass: tepi kartu strip .10.
                            app.glass_edge(r, RADIUS, 0.10, 0.0);
                            app.hit(r, Action::HomeCard(si, i), None);
                        }
                    }
                    if clipped { unsafe { app.target.PopLayer() }; }
                    // Rect strip (koordinat window) buat scroll
                    // trackpad WM_MOUSEHWHEEL / Shift+wheel (v0.1.52).
                    app.strip_rects.push((kind, rect(strip_r.left, strip_r.top + TITLEBAR_H, strip_r.right, strip_r.bottom + TITLEBAR_H)));
                    // Drag strip didaftar sesudah kartu (menang
                    // pas tekan), pill slide sesudah drag (menang
                    // di zona pill). Klik (|dx|<6) diteruskan ke
                    // hit kartu di strip_drag_end.
                    app.hit(strip_r, Action::StripDrag(kind), None);
                    if max > 0.0 {
                        let (pl, pr) = (
                            oasis::slide_pill_rect(x + PAD, x + w - PAD, y, card_h, true),
                            oasis::slide_pill_rect(x + PAD, x + w - PAD, y, card_h, false),
                        );
                        if scroll > 0.0 {
                            app.draw_slide_pill(
                                rect(pl.0, pl.1, pl.2, pl.3),
                                strip_r,
                                true,
                                Action::StripLeft(kind),
                            );
                        }
                        if scroll < max {
                            app.draw_slide_pill(
                                rect(pr.0, pr.1, pr.2, pr.3),
                                strip_r,
                                false,
                                Action::StripRight(kind),
                            );
                        }
                    }
                    y += card_h + GAP;
                }
                // Batch 10, W4: baris lingkaran artis seksi
                // ("Artis teratas" Charts, 40 UC) — pola baris
                // artis Home yang sudah ada (draw_artist_strip).
                if !section.artists.is_empty() {
                    let artists = section.artists.clone();
                    y = app.draw_section_artist_strip(x, w, y, top, bottom, si, &artists);
                    y += GAP;
                }
                y += GAP;
            }
        });
    }

    /// Dropdown List/Card (APK v31, bukan pill) — dipakai
    /// Home (v0.1.46) + detail playlist/album + playlist
    /// lokal: SATU pilihan persisten detail_view.
    fn detail_view_dropdown(&mut self, right: f32, y: f32) {
        let label = if self.detail_view == 1 {
            "Card"
        } else {
            "List"
        };
        let dd = rect(right - 104.0, y, right, y + 40.0);
        self.rr(
            dd,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        // v0.1.50: hover wash (dropdown "tidak berfungsi" di
        // laporan Mr Wan — tombolnya jalan, tapi tanpa umpan
        // visual hover jadi terasa mati; sekarang nyala 0,10).
        if self.hov(dd) {
            self.rr(
                dd,
                RADIUS,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)),
            );
        }
        self.text(
            label,
            &self.f13b.clone(),
            rect(dd.left + 14.0, dd.top, dd.right - 26.0, dd.bottom),
            &self.ink(1.0),
        );
        // ▾ geometri terisi (0.1.56 — teks U+25BE tofu di Wine).
        self.chev_down(
            dd.right - 14.0,
            (dd.top + dd.bottom) / 2.0,
            5.0,
            color(TURQ().0, TURQ().1, TURQ().2, 1.0),
        );
        self.hit(dd, Action::DetailViewMenu, Some(self.tr(T::DetailViewTip)));
        // Panelnya digambar draw_detail_menu() di akhir draw()
        // supaya backdrop auto-hide tidak ketimpa hit konten.
        self.detail_menu_xy = (right, y);
    }

    fn draw_detail_menu(&mut self, w: f32, ch: f32) {
        let (right, y) = self.detail_menu_xy;
        // 0.1.56: panel 120x100 (dulu 150), rata kanan trigger,
        // di bawah tombol — persis mock OASIS-REFIX.svg: baris
        // Card/List = titik pasir aktif + ikon 18px + label.
        // Card = view-card (custom mock), List = Lucide
        // layout-list. Dipakai Home (tombol view ikon) + detail
        // (dropdown teks) — SATU panel, SATU detail_view.
        // Panel = CARD() (bukan PANEL()): panel PANEL() di atas
        // panel konten PANEL() tidak kelihatan tepinya —
        // popup jadi baris melayang tanpa wadah. Pola yang
        // sama dipakai tooltip (CARD 0.97) biar elemen
        // melayang kebaca; tanpa stroke (aturan 0.1.43).
        let panel = rect(right - 120.0, y + 46.0, right, y + 46.0 + 96.0);
        self.floating(w, ch, panel, Action::DetailViewMenu);
        self.rr(
            panel,
            RADIUS_LG,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 0.98)),
        );
        for (i, m) in ["Card", "List"].iter().enumerate() {
            // Batch 14 (port Space, popup dirapatkan): padding
            // 4 (dulu 6) — panel 96 = 4 + 2*44 + 4.
            let r = rect(
                panel.left + 4.0,
                panel.top + 4.0 + i as f32 * 44.0,
                panel.right - 4.0,
                panel.top + 48.0 + i as f32 * 44.0,
            );
            // v0.1.43: aktif TANPA blok (sama kayak nav rail) —
            // titik pasir + label turquoise; hover 0.08 hanya
            // pas tidak aktif.
            let active = (i == 0 && self.detail_view == 1) || (i == 1 && self.detail_view == 0);
            if !active && self.hov(r) {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.08)),
                );
            }
            let mid = (r.top + r.bottom) / 2.0;
            if active {
                self.rr(
                    rect(r.left + 10.0, mid - 3.0, r.left + 16.0, mid + 3.0),
                    3.0,
                    &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
                );
            }
            let mic = if i == 0 { "view-card" } else { "layout-list" };
            self.icon(
                mic,
                r.left + 32.0,
                mid,
                18.0,
                color(INK().0, INK().1, INK().2, 1.0),
            );
            self.text(
                m,
                &self.f13b.clone(),
                rect(r.left + 46.0, r.top, r.right - 8.0, r.bottom),
                &self.brush(if active {
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0)
                } else {
                    color(INK().0, INK().1, INK().2, 1.0)
                }),
            );
            self.hit(r, Action::DetailView(if i == 0 { 1 } else { 0 }), None);
        }
    }

    /// Halaman artis dari server (v0.1.47, port APK v8): hero
    /// cover + nama besar + statistik server saja (jangan
    /// karang plays/followers) + deskripsi + Putar/Acak/Radio
    /// + Lagu Teratas + strip Album. Data nyata innertube
    /// artistPage; kosong = bagian itu tidak digambar.
    fn draw_artist(&mut self, x: f32, w: f32, h: f32) {
        let Some(page) = self.artist_page.clone() else {
            return;
        };
        // 0.1.56 fix batch 6 ITEM 1 (keputusan Mr Wan
        // 2026-12-16 19:46 WIB): pill "← Kembali" DIHAPUS —
        // duplikat window back (pill titlebar arrow-left,
        // Action::NavBack); fallback tutup-halamannya sudah
        // pindah ke `go_back()` (tutup overlay kalau history
        // kosong). Hero + konten naik ke y=14 (tempat pill
        // lama), bukan 72 — pola yang sama kayak
        // draw_all_artists batch 5.
        let top = 14.0;
        let bottom = h - NOWBAR_H - 16.0;
        // Hero: cover 160 kotak kiri.
        let cov = rect(x + PAD, top, x + PAD + 160.0, top + 160.0);
        self.rr(
            cov,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        if let Some(url) = page.cover_url.clone() {
            if let Some(bmp) = self
                .thumbs_big
                .get(&url)
                .flatten()
                .or_else(|| self.thumbs.get(&url).flatten())
            {
                self.cover_rounded(&bmp, cov, 1.0, RADIUS);
            } else {
                // fix17: throttle 10 dtk (request_thumb).
                self.request_thumb(url.clone(), url, true);
            }
        } else {
            self.icon(
                "music",
                (cov.left + cov.right) / 2.0,
                (cov.top + cov.bottom) / 2.0,
                40.0,
                color(DIM().0, DIM().1, DIM().2, 0.8),
            );
        }
        let tx0 = cov.right + 16.0;
        let tx1 = x + w - PAD;
        self.text(
            &page.name,
            &self.f20b.clone(),
            rect(tx0, top + 4.0, tx1, top + 40.0),
            &self.ink(1.0),
        );
        if !page.stats.is_empty() {
            self.text(
                &page.stats.join(" • "),
                &self.f12.clone(),
                rect(tx0, top + 42.0, tx1, top + 62.0),
                &self.dim(1.0),
            );
        }
        // Deskripsi server, bungkus manual maks 3 baris.
        if !page.description.is_empty() {
            let avail = tx1 - tx0;
            let mut lines: Vec<String> = Vec::new();
            let mut cur = String::new();
            let mut words = page.description.split_whitespace().peekable();
            while let Some(word) = words.next() {
                let cand = if cur.is_empty() {
                    word.to_string()
                } else {
                    format!("{cur} {word}")
                };
                if self.text_w(&cand, &self.f12.clone()) > avail && !cur.is_empty() {
                    lines.push(std::mem::take(&mut cur));
                    cur = word.to_string();
                    if lines.len() == 3 {
                        break;
                    }
                } else {
                    cur = cand;
                }
            }
            if !cur.is_empty() && lines.len() < 3 {
                lines.push(cur);
            }
            if lines.len() == 3 && words.peek().is_some() {
                if let Some(last) = lines.last_mut() {
                    last.push('…');
                }
            }
            for (i, ln) in lines.iter().enumerate() {
                self.text(
                    ln,
                    &self.f12.clone(),
                    rect(
                        tx0,
                        top + 66.0 + i as f32 * 20.0,
                        tx1,
                        top + 86.0 + i as f32 * 20.0,
                    ),
                    &self.dim(1.0),
                );
            }
        }
        // Putar / Acak / Radio.
        let mut bx = tx0;
        let by = top + 128.0;
        let pw = self.pill_w(true, self.tr(T::Play));
        let play = rect(bx, by, bx + pw, by + 40.0);
        self.pill_btn(
            play,
            Some("play"),
            self.tr(T::Play),
            color(SAND().0, SAND().1, SAND().2, 1.0),
            on_fill_c(SAND(), 1.0),
            Action::ArtistPlay,
        );
        bx = play.right + 12.0;
        let sw = self.pill_w(true, self.tr(T::ShuffleBtn));
        let shuf = rect(bx, by, bx + sw, by + 40.0);
        self.pill_btn(
            shuf,
            Some("shuffle"),
            self.tr(T::ShuffleBtn),
            color(CARD().0, CARD().1, CARD().2, 1.0),
            color(INK().0, INK().1, INK().2, 1.0),
            Action::ArtistShuffle,
        );
        bx = shuf.right + 12.0;
        let rw = self.pill_w(true, "Radio");
        let radio = rect(bx, by, bx + rw, by + 40.0);
        self.pill_btn(
            radio,
            Some("volume-2"),
            "Radio",
            color(CARD().0, CARD().1, CARD().2, 1.0),
            color(INK().0, INK().1, INK().2, 1.0),
            Action::ArtistRadio,
        );
        // Lagu Teratas + strip Album dalam satu scroll.
        let list_top = top + 184.0;
        let album_h = if page.albums.is_empty() { 0.0 } else { 196.0 };
        let total_h = 32.0 + page.top_songs.len() as f32 * ROW_H + album_h;
        let songs = page.top_songs.clone();
        let albums = page.albums.clone();
        self.scroll_list(x, w, list_top, bottom, total_h, &mut |app, mut y| {
            app.text(
                app.tr(T::TopSongs),
                &app.f15b.clone(),
                rect(x + PAD, y, x + w - PAD, y + 32.0),
                &app.ink(1.0),
            );
            y += 32.0;
            for (i, t) in songs.iter().enumerate() {
                if y + ROW_H > list_top && y < bottom {
                    app.song_row(
                        x,
                        w,
                        y,
                        t,
                        Action::ArtistSong(i),
                        Some(Action::AddMenu(4, i, 0)),
None,
                        None,
                        false,
                    );
                }
                y += ROW_H;
            }
            if !albums.is_empty() {
                app.text(
                    app.tr(T::AlbumWord),
                    &app.f15b.clone(),
                    rect(x + PAD, y + 8.0, x + w - PAD, y + 40.0),
                    &app.ink(1.0),
                );
                // Strip horizontal + pill slide (revisi Resona
                // 0.1.47 + 17:41/17:42): geser per viewport,
                // pill cuma pas bisa scroll, redup default.
                // v0.1.50: + drag/swipe, animasi chevron 1400ms
                // tanpa snap (fix batch 9, item 5/6), peel
                // kayak APK. v0.1.56 fix batch 9 (spek §27):
                // parallax cover DIHAPUS — cover nempel ke kartu.
                let kind = StripKind::ArtistAlbums;
                let card = 132.0f32;
                let total = albums.len() as f32 * card - 12.0;
                let view = w - PAD * 2.0;
                app.artist_albums_total = total;
                app.artist_albums_view = view;
                let max = (total - view).max(0.0);
                app.artist_albums_scroll = app.artist_albums_scroll.clamp(0.0, max);
                // Batch 14: baca lewat strip_scroll (posisi
                // diam setengah langkah kalau belum disentuh),
                // bukan field mentah 0.0.
                let scroll = app.strip_scroll(kind);
                let strip_r = rect(x + PAD, y + 44.0, x + w - PAD, y + 204.0);
                let clipped = if strip_r.bottom > list_top && strip_r.top < bottom {
                    // fix22: clip viewport strip ROUNDED (RADIUS) —
                    // pola fix16 di 4 strip Home; strip ini + strip
                    // kategori Browse masih pakai PushAxisAlignedClip
                    // (kotak), jadi kartu yang tersingkap di tepi
                    // viewport ketemu sudut 90° (screenshot Mr Wan
                    // 11:00 WIB: kartu Asake + Arab). peel_rects
                    // mengembalikan rect kartu PENUH, jadi clip
                    // kartu sendiri membulatkan sudut yang di luar
                    // layar — sudut yang kelihatan di tepi viewport
                    // ditentukan clip strip ini.
                    app.push_rounded_clip(strip_r, RADIUS)
                } else {
                    false
                };
                let mut ax = x + PAD - scroll;
                for (i, a) in albums.iter().enumerate() {
                    let cx0 = ax;
                    ax += card;
                    if cx0 + 120.0 < x + PAD || cx0 > x + w - PAD {
                        continue;
                    }
                    let (vis_w, _) = oasis::strip_card_reveal(cx0, 120.0, x + PAD, x + w - PAD);
                    if vis_w <= 0.0 {
                        continue;
                    }
                    // v0.1.54 ScrollCraft: cover di tepi
                    // mengecil + turun + meredup (bukan cuma
                    // fade); label ikut kartu yang mengecil.
                    let (escale, edy, alpha) =
                        oasis::scrollcraft(cx0 + 60.0, x + PAD, x + w - PAD, vis_w / 120.0);
                    let ehalf = (1.0 - escale) * 120.0 / 2.0;
                    let cr = rect(
                        cx0 + ehalf,
                        y + 44.0 + ehalf + edy,
                        cx0 + 120.0 - ehalf,
                        y + 44.0 + 120.0 - ehalf + edy,
                    );
                    // v0.1.56 fix batch 9 (spek §27): parallax
                    // DIHAPUS — cover nempel 1:1 ke kartu (cov = cr).
                    let cov = cr;
                    let cc = app.push_rounded_clip(cr, RADIUS);
                    app.rr(
                        cr,
                        RADIUS,
                        &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0 * alpha)),
                    );
                    if let Some(url) = &a.cover_url {
                        if let Some(bmp) = app
                            .thumbs_big
                            .get(url)
                            .flatten()
                            .or_else(|| app.thumbs.get(url).flatten())
                        {
                            app.cover_rounded(&bmp, cov, alpha, RADIUS);
                        } else {
                            // fix17: throttle 10 dtk (request_thumb).
                            app.request_thumb(url.clone(), url.clone(), true);
                        }
                    }
                    if cc {
                        unsafe { app.target.PopLayer() };
                    }
                    app.text(
                        &a.title,
                        &app.f13b.clone(),
                        rect(cr.left, cr.bottom + 4.0, cr.right, cr.bottom + 22.0),
                        &app.brush(color(INK().0, INK().1, INK().2, alpha)),
                    );
                    app.text(
                        &a.subtitle,
                        &app.f12.clone(),
                        rect(cr.left, cr.bottom + 22.0, cr.right, cr.bottom + 40.0),
                        &app.brush(color(DIM().0, DIM().1, DIM().2, alpha)),
                    );
                    app.hit(
                        rect(cx0, y + 44.0, cx0 + 120.0, y + 204.0),
                        Action::ArtistAlbum(i),
                        None,
                    );
                }
                if clipped {
                    unsafe { app.target.PopLayer() };
                }
                // Rect strip (koordinat window) buat scroll
                // trackpad WM_MOUSEHWHEEL / Shift+wheel (v0.1.52).
                app.strip_rects.push((
                    kind,
                    rect(
                        strip_r.left,
                        strip_r.top + TITLEBAR_H,
                        strip_r.right,
                        strip_r.bottom + TITLEBAR_H,
                    ),
                ));
                app.hit(strip_r, Action::StripDrag(kind), None);
                if max > 0.0 {
                    // v0.1.48: pill NEMPEL di tepi strip
                    // (slide_pill_rect, tanpa inset 4px).
                    // v0.1.56 (revisi Mr Wan 04:23-04:24 WIB):
                    // pill SETINGGI PENUH kartu 160 (cover
                    // 120 + label 40 di bawah cover), mulai
                    // y+44.0 — bukan cuma setinggi cover.
                    let (pl, pr) = (
                        oasis::slide_pill_rect(x + PAD, x + w - PAD, y + 44.0, 160.0, true),
                        oasis::slide_pill_rect(x + PAD, x + w - PAD, y + 44.0, 160.0, false),
                    );
                    if scroll > 0.0 {
                        app.draw_slide_pill(
                            rect(pl.0, pl.1, pl.2, pl.3),
                            strip_r,
                            true,
                            Action::ArtistAlbumsLeft,
                        );
                    }
                    if scroll < max {
                        app.draw_slide_pill(
                            rect(pr.0, pr.1, pr.2, pr.3),
                            strip_r,
                            false,
                            Action::ArtistAlbumsRight,
                        );
                    }
                }
            }
        });
    }

    /// Daftar semua artis rekomendasi (v0.1.56 fix batch 4,
    /// link "Lihat artis" header Home): baris lingkaran +
    /// nama, pola baris artis Library
    /// (draw_library_albums_artists). Isi = home_artists
    /// yang sudah ada (maks 8 nama); foto dari
    /// `artist_thumbs` yang sama kayak strip Home (fix
    /// batch 5 item 2), inisial huruf fallback kalau foto
    /// belum ke-load / tidak ada. Klik baris
    /// = ArtistCard(i) SAMA PERSIS kayak lingkaran strip
    /// Home (nama saja -> open_artist_by_name). Tanpa
    /// hitungan lagu per artis: datanya tidak ada, jangan
    /// karang angka — subjudul cuma jumlah artis (nyata).
    fn draw_all_artists(&mut self, x: f32, w: f32, h: f32) {
        let names = self.home_artists.clone();
        // 0.1.56 fix batch 5 ITEM 3 (Mr Wan 14:01 WIB,
        // gambar image-559ad015.png): pill "← Kembali" DIHAPUS
        // — duplikat window back (pill titlebar arrow-left,
        // Action::NavBack). Halaman ini selalu masuk lewat
        // nav.push(Route::AllArtists), jadi history back
        // selalu ada (tes nav: semua_artis_punya_history_back).
        // Judul naik ke y=14 (tempat pill lama), bukan 72.
        let top = 14.0;
        let bottom = h - NOWBAR_H - 16.0;
        self.text(
            self.tr(T::AllArtists),
            &self.f20b.clone(),
            rect(x + PAD, top, x + w - PAD, top + 36.0),
            &self.ink(1.0),
        );
        self.text(
            &oasis::locale::tr1(self.ui_lang, T::ArtistsRecCount, &(names.len())),
            &self.f12.clone(),
            rect(x + PAD, top + 38.0, x + w - PAD, top + 58.0),
            &self.dim(1.0),
        );
        if names.is_empty() {
            self.empty_msg(
                x,
                w,
                top + 72.0,
                bottom,
                self.tr(T::NoArtistsYet),
                self.tr(T::ArtistsHint),
                None,
            );
            return;
        }
        let list_top = top + 72.0;
        let total_h = names.len() as f32 * ROW_H;
        self.scroll_list(x, w, list_top, bottom, total_h, &mut |app, mut y| {
            for (i, name) in names.iter().enumerate() {
                if y + ROW_H > list_top && y < bottom {
                    let r = rect(x + PAD, y + 2.0, x + w - PAD, y + ROW_H - 2.0);
                    if app.hov(r) {
                        app.rr(
                            r,
                            RADIUS,
                            &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)),
                        );
                    }
                    let cx = r.left + 28.0;
                    let cy = (r.top + r.bottom) / 2.0;
                    app.circle(
                        cx,
                        cy,
                        20.0,
                        &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
                    );
                    // Foto artis (fix batch 5 item 2); kalau
                    // belum ke-load / tidak ada, inisial huruf.
                    if !app.artist_photo(name, cx, cy, 20.0, 1.0) {
                        let initial: String =
                            name.chars().take(1).collect::<String>().to_uppercase();
                        app.text(
                            &initial,
                            &app.f13bc.clone(),
                            rect(cx - 20.0, cy - 14.0, cx + 20.0, cy + 14.0),
                            &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
                        );
                    }
                    app.text(
                        name,
                        &app.f13b.clone(),
                        rect(r.left + 60.0, r.top, r.right - 16.0, r.bottom),
                        &app.ink(1.0),
                    );
                    // Klik baris = ArtistCard(i), SAMA PERSIS
                    // kayak lingkaran strip Home.
                    app.hit(r, Action::ArtistCard(i), None);
                }
                y += ROW_H;
            }
        });
    }

    fn draw_detail(&mut self, x: f32, w: f32, h: f32) {
        let (title, tracks) = match &self.detail {
            Some(d) => (d.title.clone(), d.tracks.clone()),
            None => return,
        };
        // 0.1.56 fix batch 6 ITEM 1 (keputusan Mr Wan
        // 2026-12-16 19:46 WIB): pill "← Kembali" DIHAPUS —
        // duplikat window back (pill titlebar arrow-left,
        // Action::NavBack); fallback tutup-halamannya sudah
        // pindah ke `go_back()`. Judul ke x+PAD (tempat pill
        // lama); "Putar semua"/dropdown/menu dihitung dari
        // kanan, jangan digeser.
        // Header: judul + Putar semua.
        // v0.1.50: lebar "Putar semua" DIUKUR dulu (pw2) —
        // judul + dropdown dihitung dari pw2 ASLI, bukan
        // asumsi 148px: kalau pill >148 dropdown lama menimpa
        // tombol Putar semua (klik "Putar semua" mendarat di
        // dropdown = "ikon preview tidak berfungsi"), kalau
        // <148 ada celah. Dropdown = kiri pill - 8.
        let pw2 = self.pill_w(true, self.tr(T::PlayAll));
        self.text(
            &title,
            &self.f15b.clone(),
            rect(
                x + PAD,
                14.0,
                x + w - PAD - pw2 - 8.0 - 104.0 - 8.0 - 36.0 - 8.0,
                50.0,
            ),
            &self.ink(1.0),
        );
        // v0.1.52: tombol ⋮ menu playlist (Download / Add to
        // playlist / Add songs / Edit details / Copy link /
        // Delete playlist) — di antara judul dan dropdown.
        self.icon_btn(
            x + w - PAD - pw2 - 8.0 - 104.0 - 8.0 - 18.0,
            34.0,
            36.0,
            "ellipsis",
            20.0,
            color(INK().0, INK().1, INK().2, 0.9),
            Action::PlMenu,
            self.tr(T::PlaylistMenu),
        );
        let play_all = rect(x + w - PAD - pw2, 14.0, x + w - PAD, 54.0);
        self.pill_btn(
            play_all,
            Some("play"),
            self.tr(T::PlayAll),
            color(SAND().0, SAND().1, SAND().2, 1.0),
            on_fill_c(SAND(), 1.0),
            Action::DetailPlayAll,
        );
        // Header ikut warna cover lagu pertama, fade no seam.
        // fix16 (isu 6): baca hero_colors (coverRGB Space),
        // bukan cover_colors (dominant) — satu sistem
        // CoverColor buat semua permukaan ikut-cover.
        if let Some(t0) = tracks.first() {
            if let Some((_, c)) = self.hero_colors.iter().find(|(k, _)| k == &t0.key()) {
                let c = *c;
                self.grad_diag(
                    rect(x + PAD, 58.0, x + w - PAD, 66.0),
                    4.0,
                    (x + PAD, 62.0),
                    (x + w - PAD, 62.0),
                    &[(0.0, c, 0.0), (0.5, c, 0.9), (1.0, c, 0.0)],
                );
            }
        }
        self.detail_view_dropdown(x + w - PAD - pw2 - 8.0, 14.0);
        let top = 72.0;
        let bottom = h - NOWBAR_H - 16.0;
        if self.detail_view == 1 {
            // Card (v0.1.46): grid kartu kotak 1:1 lewat
            // song_card yang sama kayak Home Card (klik = play,
            // tanpa ikon play). Kolom/tinggi dari lib biar
            // tidak drift dari Home.
            let cols = oasis::card_cols(w, 180.0, 5);
            let card_w = oasis::card_w(w, cols);
            let total_h = oasis::card_grid_h(tracks.len(), cols, card_w);
            self.scroll_list(x, w, top, bottom, total_h, &mut |app, y0| {
                for (i, t) in tracks.iter().enumerate() {
                    let cx0 = x + PAD + (i % cols) as f32 * (card_w + GAP);
                    let cy0 = y0 + (i / cols) as f32 * (card_w + GAP);
                    if cy0 + card_w > top && cy0 < bottom {
                        app.song_card(
                            rect(cx0, cy0, cx0 + card_w, cy0 + card_w),
                            t,
                            Action::DetailRow(i),
                        );
                    }
                }
            });
            return;
        }
        let total_h = tracks.len() as f32 * ROW_H;
        self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
            for (i, t) in tracks.iter().enumerate() {
                if y + ROW_H > top && y < bottom {
                    app.song_row(
                        x,
                        w,
                        y,
                        t,
                        Action::DetailRow(i),
                        Some(Action::AddMenu(3, i, 0)),
None,
                        None,
                        false,
                    );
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
        self.text(
            "Library",
            &self.f20b.clone(),
            rect(x + PAD, 16.0, x + 160.0, 44.0),
            &self.ink(1.0),
        );
        self.text(
            self.tr(T::LibrarySubtitle),
            &self.f12.clone(),
            rect(x + 150.0, 22.0, x + w - PAD, 44.0),
            &self.dim(1.0),
        );
        // Filter Library adaptasi Resona (20:28 WIB):
        // Semua / Playlist / Album / Artis, data asli saja.
        let filters = [
            self.tr(T::FilterAll),
            "Playlist",
            self.tr(T::AlbumWord),
            self.tr(T::ArtistLabel),
        ];
        let mut fx = x + PAD;
        for (i, label) in filters.iter().enumerate() {
            let cw = self.text_w(label, &self.f12.clone()) + 32.0;
            let r = rect(fx, 48.0, fx + cw, 80.0);
            let active = self.lib_filter == i as u8;
            self.rr(
                r,
                RADIUS,
                &self.brush(if active {
                    color(TURQ().0, TURQ().1, TURQ().2, 0.85)
                } else {
                    color(CARD().0, CARD().1, CARD().2, 1.0)
                }),
            );
            self.text(
                label,
                &self.f12c.clone(),
                r,
                &self.brush(if active {
                    color(BG().0, BG().1, BG().2, 1.0)
                } else {
                    color(INK().0, INK().1, INK().2, 0.9)
                }),
            );
            self.hit(r, Action::LibFilter(i as u8), None);
            fx += cw + 8.0;
        }
        // Kartu Liked + Downloads jujur.
        let liked_local = self
            .playlists
            .iter()
            .find(|p| p.name == "Lagu Disukai")
            .map_or(0, |p| p.tracks.len());
        let liked_yt = self
            .home_sections
            .iter()
            .find(|s| s.title.to_lowercase().contains("disukai"))
            .map_or(0, |s| s.songs.len());
        let card_w = (w - PAD * 2.0 - GAP) / 2.0;
        let liked_r = rect(x + PAD, 92.0, x + PAD + card_w, 156.0);
        self.rr(
            liked_r,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 0.75)),
        );
        self.grad_card(
            rect(
                liked_r.left + 2.0,
                liked_r.top + 2.0,
                liked_r.right - 2.0,
                liked_r.bottom - 2.0,
            ),
            RADIUS,
            0.3,
        );
        self.circle(
            liked_r.left + 34.0,
            liked_r.top + 32.0,
            20.0,
            &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
        );
        // Batch 13 W2: heart kartu Liked = pulse situs.
        self.icon_hover_at(
            "heart",
            "heart",
            liked_r.left + 34.0,
            liked_r.top + 32.0,
            20.0,
            on_fill_c(SAND(), 1.0),
            1.0,
            1.0,
            1.0,
            self.hov(liked_r),
        );
        self.text(
            self.tr(T::LikedSongs),
            &self.f13b.clone(),
            rect(
                liked_r.left + 66.0,
                liked_r.top + 14.0,
                liked_r.right - 12.0,
                liked_r.top + 38.0,
            ),
            &self.ink(1.0),
        );
        self.text(
            &oasis::locale::tr2(self.ui_lang, T::LikedCount, &(liked_local), &(liked_yt)),
            &self.f12.clone(),
            rect(
                liked_r.left + 66.0,
                liked_r.top + 38.0,
                liked_r.right - 12.0,
                liked_r.bottom - 8.0,
            ),
            &self.dim(1.0),
        );
        self.hit(liked_r, Action::LikedSongs, Some(self.tr(T::LikedSongsTip)));
        let dl_r = rect(x + PAD + card_w + GAP, 92.0, x + w - PAD, 156.0);
        self.rr(
            dl_r,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 0.75)),
        );
        self.circle(
            dl_r.left + 34.0,
            dl_r.top + 32.0,
            20.0,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        // Batch 13 W2: download kartu Downloads = y +2
        // (adaptasi whole-mask, baki ikut turun).
        self.icon_hover_at(
            "download",
            "download",
            dl_r.left + 34.0,
            dl_r.top + 32.0,
            20.0,
            color(DIM().0, DIM().1, DIM().2, 1.0),
            1.0,
            1.0,
            1.0,
            self.hov(dl_r),
        );
        self.text(
            "Downloads",
            &self.f13b.clone(),
            rect(
                dl_r.left + 66.0,
                dl_r.top + 14.0,
                dl_r.right - 12.0,
                dl_r.top + 38.0,
            ),
            &self.ink(1.0),
        );
        // v0.1.47: jumlah + ukuran NYATA (bukan "0 lagu" palsu).
        let dl_total = oasis::downloads::total_bytes(&self.downloads);
        let dl_sub = if self.downloads.is_empty() {
            self.tr(T::NoOfflineSongs).to_string()
        } else {
            oasis::locale::tr2(
                self.ui_lang,
                T::SongsCount,
                &(self.downloads.len()),
                &(oasis::downloads::fmt_bytes(dl_total)),
            )
        };
        self.text(
            &dl_sub,
            &self.f12.clone(),
            rect(
                dl_r.left + 66.0,
                dl_r.top + 38.0,
                dl_r.right - 12.0,
                dl_r.bottom - 8.0,
            ),
            &self.dim(1.0),
        );
        self.hit(dl_r, Action::Downloads, Some(self.tr(T::DownloadsTip)));
        if self.lib_filter >= 2 {
            self.draw_library_albums_artists(x, w, h);
            return;
        }
        // Buat playlist: nama + tombol berlabel + Playlist Builder.
        let buat_w = self.pill_w(true, self.tr(T::CreatePlaylist));
        let builder_w = self.pill_w(true, self.tr(T::PlaylistBuilder));
        let box_r = rect(
            x + PAD,
            168.0,
            (x + w - PAD - buat_w - 8.0 - builder_w - 8.0).max(x + PAD + 96.0),
            212.0,
        );
        self.rr(
            box_r,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        if self.pl_focus {
            unsafe {
                let _ = self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: box_r,
                        radiusX: RADIUS * self.radius_factor,
                        radiusY: RADIUS * self.radius_factor,
                    },
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.9)),
                    1.4,
                    None,
                );
            }
        }
        let shown = if self.pl_name_text.is_empty() {
            self.tr(T::NewPlaylistNamePh).to_string()
        } else {
            self.pl_name_text.clone()
        };
        let brush = if self.pl_name_text.is_empty() {
            self.dim(0.8)
        } else {
            self.ink(1.0)
        };
        self.text(
            &shown,
            &self.f13.clone(),
            rect(
                box_r.left + 16.0,
                box_r.top,
                box_r.right - 12.0,
                box_r.bottom,
            ),
            &brush,
        );
        if self.pl_focus && self.caret_on {
            let tw = self.text_w(&self.pl_name_text.clone(), &self.f13.clone());
            let cx = (box_r.left + 16.0 + tw + 2.0).min(box_r.right - 10.0);
            self.fill(
                rect(cx, box_r.top + 10.0, cx + 1.6, box_r.bottom - 10.0),
                &self.ink(1.0),
            );
        }
        self.hit(box_r, Action::PlNameBox, None);
        let create = rect(box_r.right + 8.0, 168.0, box_r.right + 8.0 + buat_w, 212.0);
        self.pill_btn(
            create,
            Some("plus"),
            self.tr(T::CreatePlaylist),
            color(SAND().0, SAND().1, SAND().2, 1.0),
            on_fill_c(SAND(), 1.0),
            Action::PlCreate,
        );
        let builder = rect(
            create.right + 8.0,
            168.0,
            create.right + 8.0 + builder_w,
            212.0,
        );
        self.pill_btn(
            builder,
            Some("music"),
            self.tr(T::PlaylistBuilder),
            color(CARD().0, CARD().1, CARD().2, 1.0),
            color(TURQ().0, TURQ().1, TURQ().2, 1.0),
            Action::BuilderOpen,
        );
        let top = 224.0;
        let bottom = h - NOWBAR_H - 16.0;
        // Seksi playlist akun (batch 38, port APK v31 Library):
        // kartu "Playlist YouTube Music kamu" dari home_sections
        // (home_personal). Tamu / seksi kosong = seksi tidak tampil
        // sama sekali, bukan seksi kosong. Filter Album/Artis sudah
        // return lebih awal ke draw_library_albums_artists di atas.
        let yt_sec = self
            .home_sections
            .iter()
            .position(|s| s.title == "Playlist YouTube Music kamu" && !s.playlists.is_empty());
        let yt_cards = yt_sec
            .map(|si| self.home_sections[si].playlists.clone())
            .unwrap_or_default();
        let yt_cols = (((w - PAD * 2.0 + GAP) / (250.0 + GAP)).floor() as usize).clamp(2, 4);
        let yt_card_w = (w - PAD * 2.0 - (yt_cols - 1) as f32 * GAP) / yt_cols as f32;
        let yt_rows = (yt_cards.len() + yt_cols - 1) / yt_cols;
        let yt_h = if yt_cards.is_empty() {
            0.0
        } else {
            36.0 + yt_rows as f32 * (yt_card_w + GAP) + GAP
        };
        if self.playlists.is_empty() && yt_cards.is_empty() {
            self.empty_msg(
                x,
                w,
                top,
                bottom,
                self.tr(T::NoPlaylistsYet),
                self.tr(T::NoPlaylistsHint),
                None,
            );
            return;
        }
        let playlists = self.playlists.clone();
        let total_h = yt_h + playlists.len() as f32 * ROW_H;
        self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
            // Kartu playlist akun dulu (personal-first), lalu lokal.
            // Klik kartu = Action::HomeCard yang sama seperti di Home
            // (auth dulu playlist_tracks_auth, fallback tamu).
            if !yt_cards.is_empty() {
                if y + 36.0 > top && y < bottom {
                    app.text(
                        app.tr(T::PlaylistYtTitle),
                        &app.f15b.clone(),
                        rect(x + PAD, y, x + w - PAD, y + 32.0),
                        &app.ink(1.0),
                    );
                }
                y += 36.0;
                for (i, card) in yt_cards.iter().enumerate() {
                    let cx0 = x + PAD + (i % yt_cols) as f32 * (yt_card_w + GAP);
                    let cy0 = y + (i / yt_cols) as f32 * (yt_card_w + GAP);
                    if cy0 + yt_card_w > top && cy0 < bottom {
                        let r = rect(cx0, cy0, cx0 + yt_card_w, cy0 + yt_card_w);
                        app.rr(
                            r,
                            RADIUS,
                            &app.brush(color(CARD().0, CARD().1, CARD().2, 0.65)),
                        );
                        if app.hov(r) {
                            app.rr(
                                r,
                                RADIUS_SM,
                                &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)),
                            );
                        }
                        let cov = rect(r.left + 8.0, r.top + 8.0, r.right - 8.0, r.bottom - 8.0);
                        app.rr(
                            cov,
                            6.0,
                            &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
                        );
                        match app
                            .thumbs_big
                            .get(&card.key())
                            .flatten()
                            .or_else(|| app.thumbs.get(&card.key()).flatten())
                        {
                            Some(bmp) => app.cover_rounded(&bmp, cov, 1.0, 6.0),
                            None => app.icon(
                                "library",
                                (cov.left + cov.right) / 2.0,
                                (cov.top + cov.bottom) / 2.0,
                                28.0,
                                color(PALM().0, PALM().1, PALM().2, 1.0),
                            ),
                        }
                        app.grad_diag(
                            cov,
                            6.0,
                            (cov.left, cov.bottom),
                            (cov.right, cov.top),
                            &[
                                (0.0, BG(), 0.94),
                                (0.35, BG(), 0.62),
                                (0.60, BG(), 0.30),
                                (0.82, BG(), 0.10),
                                (1.0, BG(), 0.0),
                            ],
                        );
                        app.glow_corner(
                            cov,
                            6.0,
                            cov.left,
                            cov.bottom,
                            (cov.right - cov.left) * 0.7,
                            SAND(),
                            0.10,
                        );
                        // v0.1.46 (APK v10): ikon play di kartu
                        // DIBUANG — klik kartu = buka detail.
                        app.text(
                            &card.title,
                            &app.f13b.clone(),
                            rect(
                                cov.left + 12.0,
                                cov.bottom - 56.0,
                                cov.right - 12.0,
                                cov.bottom - 32.0,
                            ),
                            &app.ink(1.0),
                        );
                        app.text(
                            &card.subtitle,
                            &app.f12.clone(),
                            rect(
                                cov.left + 12.0,
                                cov.bottom - 32.0,
                                cov.right - 12.0,
                                cov.bottom - 12.0,
                            ),
                            &app.dim(1.0),
                        );
                        app.hit(
                            r,
                            Action::HomeCard(yt_sec.unwrap_or(0), i),
                            Some(app.tr(T::ViewPlaylistContent)),
                        );
                    }
                }
                y += yt_rows as f32 * (yt_card_w + GAP) + GAP;
            }
            for (i, p) in playlists.iter().enumerate() {
                if y + ROW_H > top && y < bottom {
                    let r = rect(x + PAD, y + 2.0, x + w - PAD, y + ROW_H - 2.0);
                    if app.hov(r) {
                        app.rr(
                            r,
                            RADIUS,
                            &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)),
                        );
                    }
                    let th = rect(r.left + 8.0, r.top + 6.0, r.left + 48.0, r.bottom - 6.0);
                    app.rr(
                        th,
                        6.0,
                        &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
                    );
                    app.icon(
                        "library",
                        (th.left + th.right) / 2.0,
                        (th.top + th.bottom) / 2.0,
                        20.0,
                        color(PALM().0, PALM().1, PALM().2, 1.0),
                    );
                    app.text(
                        &p.name,
                        &app.f13b.clone(),
                        rect(th.right + 12.0, r.top + 4.0, r.right - 96.0, r.top + 28.0),
                        &app.ink(1.0),
                    );
                    app.text(
                        &oasis::locale::tr1(app.ui_lang, T::SongsN, &(p.tracks.len())),
                        &app.f12.clone(),
                        rect(
                            th.right + 12.0,
                            r.top + 26.0,
                            r.right - 96.0,
                            r.bottom - 2.0,
                        ),
                        &app.dim(1.0),
                    );
                    app.hit(r, Action::PlOpen(i), Some(app.tr(T::ViewPlaylistContent)));
                    let cy = (r.top + r.bottom) / 2.0;
                    app.icon_btn(
                        r.right - 64.0,
                        cy,
                        36.0,
                        "play",
                        18.0,
                        color(SAND().0, SAND().1, SAND().2, 1.0),
                        Action::PlPlay(i),
                        app.tr(T::PlayPlaylist),
                    );
                    app.icon_btn(
                        r.right - 24.0,
                        cy,
                        36.0,
                        "trash-2",
                        18.0,
                        color(INK().0, INK().1, INK().2, 0.85),
                        Action::PlDelete(i),
                        app.tr(T::DeletePlaylist),
                    );
                }
                y += ROW_H;
            }
        });
    }

    /// Kartu satu langkah wizard Playlist Builder: lingkaran
    /// nomor pasir + judul + subjudul. Balik y konten di dalam
    /// kartu.
    fn builder_panel(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        num: &str,
        title: &str,
        sub: &str,
    ) -> f32 {
        let r = rect(x, y, x + w, y + h);
        self.rr(
            r,
            RADIUS_LG,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 0.75)),
        );
        self.grad_card(
            rect(r.left + 2.0, r.top + 2.0, r.right - 2.0, r.bottom - 2.0),
            RADIUS_LG,
            0.3,
        );
        self.circle(
            r.left + 28.0,
            r.top + 30.0,
            13.0,
            &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
        );
        self.text(
            num,
            &self.f13bc.clone(),
            rect(r.left + 15.0, r.top + 16.0, r.left + 41.0, r.top + 44.0),
            &self.brush(on_fill_c(SAND(), 1.0)),
        );
        self.text(
            title,
            &self.f15b.clone(),
            rect(r.left + 48.0, r.top + 12.0, r.right - 12.0, r.top + 40.0),
            &self.ink(1.0),
        );
        self.text(
            sub,
            &self.f12.clone(),
            rect(r.left + 48.0, r.top + 38.0, r.right - 12.0, r.top + 58.0),
            &self.dim(1.0),
        );
        r.top + 66.0
    }

    /// Chip pilihan wizard: aktif = turquoise isi (teks gelap),
    /// nonaktif = kartu + teks turquoise, sesuai mock.
    fn builder_chip(&mut self, r: D2D_RECT_F, label: &str, active: bool, action: Action) {
        self.rr(
            r,
            RADIUS,
            &self.brush(if active {
                color(SAND().0, SAND().1, SAND().2, 1.0)
            } else {
                color(CARD().0, CARD().1, CARD().2, 1.0)
            }),
        );
        if !active && self.hov(r) {
            self.rr(
                r,
                RADIUS,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14)),
            );
        }
        self.text(
            label,
            &self.f12c.clone(),
            r,
            &self.brush(if active {
                on_fill_c(SAND(), 1.0)
            } else {
                color(TURQ().0, TURQ().1, TURQ().2, 1.0)
            }),
        );
        self.hit(r, action, None);
    }

    /// Baris opsi wizard (energi/jumlah): aktif = turquoise isi
    /// + centang, sesuai mock.
    fn builder_opt(
        &mut self,
        r: D2D_RECT_F,
        title: &str,
        desc: &str,
        active: bool,
        action: Action,
    ) {
        self.rr(
            r,
            RADIUS,
            &self.brush(if active {
                color(TURQ().0, TURQ().1, TURQ().2, 0.9)
            } else {
                color(CARD().0, CARD().1, CARD().2, 1.0)
            }),
        );
        if !active && self.hov(r) {
            self.rr(
                r,
                RADIUS,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)),
            );
        }
        let title_b = if active {
            self.brush(color(BG().0, BG().1, BG().2, 1.0))
        } else {
            self.ink(1.0)
        };
        let desc_b = if active {
            self.brush(color(BG().0, BG().1, BG().2, 0.85))
        } else {
            self.dim(1.0)
        };
        self.text(
            title,
            &self.f13b.clone(),
            rect(r.left + 16.0, r.top + 6.0, r.right - 40.0, r.top + 30.0),
            &title_b,
        );
        self.text(
            desc,
            &self.f12.clone(),
            rect(r.left + 16.0, r.top + 28.0, r.right - 40.0, r.bottom - 4.0),
            &desc_b,
        );
        if active {
            // Batch 13 W2: check baris Settings = pop scale
            // 0.5->1 + fade (SEBAGIAN situs).
            self.icon_hover_at(
                "check",
                "check",
                r.right - 22.0,
                (r.top + r.bottom) / 2.0,
                18.0,
                color(BG().0, BG().1, BG().2, 1.0),
                1.0,
                1.0,
                1.0,
                self.hov(r),
            );
        }
        self.hit(r, action, None);
    }

    /// Playlist Builder: wizard 6 langkah sesuai mock
    /// (mood → genre/artis → energi → bahasa/era → jumlah →
    /// hasil). Dua kolom kalau konten cukup lebar, satu kolom
    /// kalau sempit. Semua lagu hasil dari innertube asli;
    /// panel hasil menampilkan angka jujur (dapat X dari Y).
    fn draw_builder(&mut self, x: f32, w: f32, h: f32) {
        let bw = self.pill_w(true, self.tr(T::Back));
        let back = rect(x + PAD, 14.0, x + PAD + bw, 54.0);
        self.pill_btn(
            back,
            Some("arrow-left"),
            self.tr(T::Back),
            color(CARD().0, CARD().1, CARD().2, 1.0),
            color(INK().0, INK().1, INK().2, 1.0),
            Action::BuilderBack,
        );
        self.text(
            self.tr(T::PlaylistBuilder),
            &self.f20b.clone(),
            rect(back.right + 12.0, 14.0, x + w - PAD, 50.0),
            &self.ink(1.0),
        );
        self.text(
            self.tr(T::BuilderIntro),
            &self.f12.clone(),
            rect(x + PAD, 56.0, x + w - PAD, 78.0),
            &self.dim(1.0),
        );
        let top = 84.0;
        let bottom = h - NOWBAR_H - 16.0;
        // Tinggi panel (konten di dalamnya dihitung pas).
        let ph: [f32; 6] = [252.0, 264.0, 266.0, 236.0, 266.0, 440.0];
        let two_col = w >= 720.0;
        let col_w = if two_col {
            (w - PAD * 2.0 - GAP) / 2.0
        } else {
            w - PAD * 2.0
        };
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
        let summary = choices.summary_lang(self.ui_lang);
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
            let cy = app.builder_panel(
                x + px,
                y0 + py,
                pw,
                ph[0],
                "1",
                app.tr(T::BuilderMoodQ),
                app.tr(T::BuilderPickOne),
            );
            let chip_w = (pw - PAD * 2.0 - 8.0) / 2.0;
            for (i, m) in oasis::builder::moods(app.ui_lang).iter().enumerate() {
                let cx = x + px + PAD + (i % 2) as f32 * (chip_w + 8.0);
                let cy2 = cy + (i / 2) as f32 * 44.0;
                app.builder_chip(
                    rect(cx, cy2, cx + chip_w, cy2 + 36.0),
                    m,
                    mood as usize == i,
                    Action::BuilderMood(i as u8),
                );
            }
            // Langkah 2: genre/artis acuan, boleh skip.
            let (px, py, pw, _) = pos[1];
            let mut cy = app.builder_panel(
                x + px,
                y0 + py,
                pw,
                ph[1],
                "2",
                app.tr(T::BuilderGenreRef),
                app.tr(T::BuilderGenreSkip),
            );
            let seed_r = rect(x + px + PAD, cy, x + px + pw - PAD, cy + 44.0);
            app.rr(
                seed_r,
                RADIUS,
                &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
            );
            if seed_focus {
                unsafe {
                    let _ = app.target.DrawRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: seed_r,
                            radiusX: RADIUS * app.radius_factor,
                            radiusY: RADIUS * app.radius_factor,
                        },
                        &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.9)),
                        1.4,
                        None,
                    );
                }
            }
            let shown = if seed.is_empty() {
                "Tulus, Hindia, Bruno Mars…".to_string()
            } else {
                seed.clone()
            };
            let brush = if seed.is_empty() {
                app.dim(0.8)
            } else {
                app.ink(1.0)
            };
            app.text(
                &shown,
                &app.f13.clone(),
                rect(
                    seed_r.left + 16.0,
                    seed_r.top,
                    seed_r.right - 12.0,
                    seed_r.bottom,
                ),
                &brush,
            );
            if seed_focus && caret {
                let tw = app.text_w(&seed.clone(), &app.f13.clone());
                let cxp = (seed_r.left + 16.0 + tw + 2.0).min(seed_r.right - 10.0);
                app.fill(
                    rect(cxp, seed_r.top + 10.0, cxp + 1.6, seed_r.bottom - 10.0),
                    &app.ink(1.0),
                );
            }
            app.hit(seed_r, Action::BuilderSeedBox, None);
            cy += 52.0;
            let mut gx = x + px + PAD;
            for (i, g) in oasis::builder::GENRES.iter().enumerate() {
                let cw = app.text_w(g, &app.f12.clone()) + 28.0;
                app.builder_chip(
                    rect(gx, cy, gx + cw, cy + 36.0),
                    g,
                    genre == Some(i as u8),
                    Action::BuilderGenre(i as u8),
                );
                gx += cw + 8.0;
            }
            cy += 44.0;
            app.text(
                app.tr(T::BuilderSeedHint),
                &app.f12.clone(),
                rect(x + px + PAD, cy, x + px + pw - PAD, cy + 20.0),
                &app.dim(1.0),
            );
            app.text(
                "bukan batas kaku.",
                &app.f12.clone(),
                rect(x + px + PAD, cy + 20.0, x + px + pw - PAD, cy + 40.0),
                &app.dim(1.0),
            );
            let skip_w = app.pill_w(false, "Skip →");
            let skip_r = rect(x + px + PAD, cy + 44.0, x + px + PAD + skip_w, cy + 84.0);
            app.pill_btn(
                skip_r,
                None,
                "Skip →",
                color(CARD().0, CARD().1, CARD().2, 1.0),
                color(TURQ().0, TURQ().1, TURQ().2, 1.0),
                Action::BuilderSkipSeed,
            );
            // Langkah 3: energi.
            let (px, py, pw, _) = pos[2];
            let mut cy = app.builder_panel(
                x + px,
                y0 + py,
                pw,
                ph[2],
                "3",
                app.tr(T::BuilderEnergyQ),
                app.tr(T::BuilderEnergyHint),
            );
            for (i, (label, desc)) in oasis::builder::energies(app.ui_lang).iter().enumerate() {
                app.builder_opt(
                    rect(x + px + PAD, cy, x + px + pw - PAD, cy + 56.0),
                    label,
                    desc,
                    energy as usize == i,
                    Action::BuilderEnergy(i as u8),
                );
                cy += 64.0;
            }
            // Langkah 4: bahasa / era.
            let (px, py, pw, _) = pos[3];
            let mut cy = app.builder_panel(
                x + px,
                y0 + py,
                pw,
                ph[3],
                "4",
                app.tr(T::BuilderLangEra),
                app.tr(T::BuilderLangEraHint),
            );
            app.text(
                app.tr(T::Language),
                &app.f13b.clone(),
                rect(x + px + PAD, cy, x + px + pw - PAD, cy + 22.0),
                &app.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
            );
            cy += 24.0;
            let mut gx = x + px + PAD;
            for (i, l) in oasis::builder::langs(app.ui_lang).iter().enumerate() {
                let cw = app.text_w(l, &app.f12.clone()) + 28.0;
                app.builder_chip(
                    rect(gx, cy, gx + cw, cy + 36.0),
                    l,
                    lang as usize == i,
                    Action::BuilderLang(i as u8),
                );
                gx += cw + 8.0;
            }
            cy += 48.0;
            app.text(
                "Era",
                &app.f13b.clone(),
                rect(x + px + PAD, cy, x + px + pw - PAD, cy + 22.0),
                &app.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
            );
            cy += 24.0;
            let mut gx = x + px + PAD;
            for (i, e) in oasis::builder::eras(app.ui_lang).iter().enumerate() {
                let cw = app.text_w(e, &app.f12.clone()) + 28.0;
                app.builder_chip(
                    rect(gx, cy, gx + cw, cy + 36.0),
                    e,
                    era as usize == i,
                    Action::BuilderEra(i as u8),
                );
                gx += cw + 8.0;
            }
            cy += 48.0;
            app.text(
                app.tr(T::BuilderMixHint),
                &app.f12.clone(),
                rect(x + px + PAD, cy, x + px + pw - PAD, cy + 20.0),
                &app.dim(1.0),
            );
            // Langkah 5: jumlah.
            let (px, py, pw, _) = pos[4];
            let mut cy = app.builder_panel(
                x + px,
                y0 + py,
                pw,
                ph[4],
                "5",
                app.tr(T::BuilderCountQ),
                app.tr(T::BuilderCountHint),
            );
            for i in 0..3 {
                let label =
                    oasis::locale::tr1(app.ui_lang, T::SongsN, &(oasis::builder::COUNTS[i]));
                app.builder_opt(
                    rect(x + px + PAD, cy, x + px + pw - PAD, cy + 56.0),
                    &label,
                    oasis::builder::count_estimates(app.ui_lang)[i],
                    count_idx as usize == i,
                    Action::BuilderCount(i as u8),
                );
                cy += 64.0;
            }
            // Langkah 6: hasil.
            let (px, py, pw, _) = pos[5];
            let cy = app.builder_panel(
                x + px,
                y0 + py,
                pw,
                ph[5],
                "6",
                app.tr(T::BuilderResult),
                &summary,
            );
            if busy {
                app.text(
                    app.tr(T::BuilderMaking),
                    &app.f13b.clone(),
                    rect(x + px + PAD, cy, x + px + pw - PAD, cy + 26.0),
                    &app.ink(1.0),
                );
                app.text(
                    "Search + radio + kategori YouTube Music lagi jalan.",
                    &app.f12.clone(),
                    rect(x + px + PAD, cy + 26.0, x + px + pw - PAD, cy + 48.0),
                    &app.dim(1.0),
                );
            } else if results.is_empty() {
                app.text(
                    app.tr(T::BuilderNoResult),
                    &app.f13b.clone(),
                    rect(x + px + PAD, cy, x + px + pw - PAD, cy + 26.0),
                    &app.ink(1.0),
                );
                app.text(
                    app.tr(T::BuilderPickSteps),
                    &app.f12.clone(),
                    rect(x + px + PAD, cy + 26.0, x + px + pw - PAD, cy + 48.0),
                    &app.dim(1.0),
                );
                let bw2 = app.pill_w(true, app.tr(T::CreatePlaylistBtn));
                let br = rect(x + px + PAD, cy + 56.0, x + px + PAD + bw2, cy + 96.0);
                app.pill_btn(
                    br,
                    Some("play"),
                    app.tr(T::CreatePlaylistBtn),
                    color(SAND().0, SAND().1, SAND().2, 1.0),
                    on_fill_c(SAND(), 1.0),
                    Action::BuilderGenerate,
                );
            } else {
                let shown_n = results.len().min(4);
                let mut ry = cy;
                for (i, t) in results.iter().take(4).enumerate() {
                    app.song_row(x + px, pw, ry, t, Action::BuilderRow(i), None, None, None, false);
                    ry += ROW_H;
                }
                let total = oasis::builder::total_duration(&results);
                let rest = results.len() - shown_n;
                let more = if rest > 0 {
                    oasis::locale::tr2(
                        app.ui_lang,
                        T::BuilderMoreSongs,
                        &(rest),
                        &(oasis::builder::format_total(total, results.len())),
                    )
                } else {
                    format!(
                        "total {}",
                        oasis::builder::format_total(total, results.len())
                    )
                };
                app.text(
                    &more,
                    &app.f12.clone(),
                    rect(x + px + PAD, ry + 4.0, x + px + pw - PAD, ry + 26.0),
                    &app.dim(1.0),
                );
                ry += 32.0;
                if !note.is_empty() {
                    app.text(
                        &note,
                        &app.f11wrap.clone(),
                        rect(x + px + PAD, ry, x + px + pw - PAD, ry + 34.0),
                        &app.dim(1.0),
                    );
                    ry += 40.0;
                }
                let play_w = app.pill_w(true, app.tr(T::Play));
                let save_label = if saved {
                    app.tr(T::ViewPlaylist)
                } else {
                    app.tr(T::Save)
                };
                let save_w = app.pill_w(false, save_label);
                let regen_w = app.pill_w(false, app.tr(T::SearchAgain));
                let mut bx = x + px + PAD;
                let br = rect(bx, ry, bx + play_w, ry + 40.0);
                app.pill_btn(
                    br,
                    Some("play"),
                    app.tr(T::Play),
                    color(SAND().0, SAND().1, SAND().2, 1.0),
                    on_fill_c(SAND(), 1.0),
                    Action::BuilderPlay,
                );
                bx += play_w + 8.0;
                let br = rect(bx, ry, bx + save_w, ry + 40.0);
                app.pill_btn(
                    br,
                    None,
                    save_label,
                    color(CARD().0, CARD().1, CARD().2, 1.0),
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0),
                    Action::BuilderSave,
                );
                bx += save_w + 8.0;
                let br = rect(bx, ry, bx + regen_w, ry + 40.0);
                app.pill_btn(
                    br,
                    None,
                    app.tr(T::SearchAgain),
                    color(CARD().0, CARD().1, CARD().2, 1.0),
                    color(INK().0, INK().1, INK().2, 1.0),
                    Action::BuilderRegen,
                );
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
                self.empty_msg(
                    x,
                    w,
                    top,
                    bottom,
                    self.tr(T::NoAlbumsYet),
                    self.tr(T::AlbumsHint),
                    None,
                );
                return;
            }
            let total_h = albums.len() as f32 * ROW_H;
            self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
                for (i, (album, artist, n)) in albums.iter().enumerate() {
                    if y + ROW_H > top && y < bottom {
                        let r = rect(x + PAD, y + 2.0, x + w - PAD, y + ROW_H - 2.0);
                        if app.hov(r) {
                            app.rr(
                                r,
                                RADIUS,
                                &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)),
                            );
                        }
                        let th = rect(r.left + 8.0, r.top + 6.0, r.left + 48.0, r.bottom - 6.0);
                        app.rr(
                            th,
                            6.0,
                            &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
                        );
                        app.icon(
                            "music",
                            (th.left + th.right) / 2.0,
                            (th.top + th.bottom) / 2.0,
                            20.0,
                            color(TURQ().0, TURQ().1, TURQ().2, 1.0),
                        );
                        app.text(
                            album,
                            &app.f13b.clone(),
                            rect(th.right + 12.0, r.top + 4.0, r.right - 16.0, r.top + 28.0),
                            &app.ink(1.0),
                        );
                        app.text(
                            &oasis::locale::tr2(app.ui_lang, T::ArtistSongs, &(artist), &(n)),
                            &app.f12.clone(),
                            rect(
                                th.right + 12.0,
                                r.top + 26.0,
                                r.right - 16.0,
                                r.bottom - 2.0,
                            ),
                            &app.dim(1.0),
                        );
                        app.hit(r, Action::LibAlbum(i), Some(app.tr(T::ViewAlbumSongs)));
                    }
                    y += ROW_H;
                }
            });
        } else {
            let artists = self.library_artists();
            if artists.is_empty() {
                self.empty_msg(
                    x,
                    w,
                    top,
                    bottom,
                    self.tr(T::NoArtistsYet),
                    self.tr(T::ArtistsFromLocalHint),
                    None,
                );
                return;
            }
            let total_h = artists.len() as f32 * ROW_H;
            self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
                for (i, (artist, n)) in artists.iter().enumerate() {
                    if y + ROW_H > top && y < bottom {
                        let r = rect(x + PAD, y + 2.0, x + w - PAD, y + ROW_H - 2.0);
                        if app.hov(r) {
                            app.rr(
                                r,
                                RADIUS,
                                &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)),
                            );
                        }
                        let cx = r.left + 28.0;
                        let cy = (r.top + r.bottom) / 2.0;
                        app.circle(
                            cx,
                            cy,
                            20.0,
                            &app.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
                        );
                        let initial: String =
                            artist.chars().take(1).collect::<String>().to_uppercase();
                        app.text(
                            &initial,
                            &app.f13bc.clone(),
                            rect(cx - 20.0, cy - 14.0, cx + 20.0, cy + 14.0),
                            &app.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
                        );
                        app.text(
                            artist,
                            &app.f13b.clone(),
                            rect(r.left + 60.0, r.top + 4.0, r.right - 16.0, r.top + 28.0),
                            &app.ink(1.0),
                        );
                        app.text(
                            &oasis::locale::tr1(app.ui_lang, T::SongsN, &(n)),
                            &app.f12.clone(),
                            rect(r.left + 60.0, r.top + 26.0, r.right - 16.0, r.bottom - 2.0),
                            &app.dim(1.0),
                        );
                        app.hit(r, Action::LibArtist(i), Some(app.tr(T::ViewArtistSongs)));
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
        let bw = self.pill_w(true, self.tr(T::Back));
        let back = rect(x + PAD, 14.0, x + PAD + bw, 54.0);
        self.pill_btn(
            back,
            Some("arrow-left"),
            self.tr(T::Back),
            color(CARD().0, CARD().1, CARD().2, 1.0),
            color(INK().0, INK().1, INK().2, 1.0),
            Action::PlBack,
        );
        // v0.1.50: sama kayak draw_detail — dropdown dari
        // lebar pill "Putar semua" ASLI (bukan asumsi 148px).
        let pw2 = self.pill_w(true, self.tr(T::PlayAll));
        self.text(
            &name,
            &self.f15b.clone(),
            rect(
                back.right + 12.0,
                14.0,
                x + w - PAD - pw2 - 8.0 - 104.0 - 8.0 - 36.0 - 8.0,
                50.0,
            ),
            &self.ink(1.0),
        );
        // v0.1.52: tombol ⋮ menu playlist (sama kayak header
        // detail server) — di antara judul dan dropdown.
        self.icon_btn(
            x + w - PAD - pw2 - 8.0 - 104.0 - 8.0 - 18.0,
            34.0,
            36.0,
            "ellipsis",
            20.0,
            color(INK().0, INK().1, INK().2, 0.9),
            Action::PlMenu,
            self.tr(T::PlaylistMenu),
        );
        let play_all = rect(x + w - PAD - pw2, 14.0, x + w - PAD, 54.0);
        self.pill_btn(
            play_all,
            Some("play"),
            self.tr(T::PlayAll),
            color(SAND().0, SAND().1, SAND().2, 1.0),
            on_fill_c(SAND(), 1.0),
            Action::PlPlayAll,
        );
        self.detail_view_dropdown(x + w - PAD - pw2 - 8.0, 14.0);
        let top = 72.0;
        let bottom = h - NOWBAR_H - 16.0;
        if tracks.is_empty() {
            self.empty_msg(
                x,
                w,
                top,
                bottom,
                self.tr(T::EmptyPlaylistTitle),
                self.tr(T::SearchAddHint),
                Some((self.tr(T::SearchSongs), Action::TabYt)),
            );
            return;
        }
        // v0.1.46: dropdown List/Card di atas SUDAH ada sejak
        // batch 31 tapi Card tidak pernah dirender di sini
        // (selalu List) — sekarang Card beneran jalan lewat
        // song_card yang sama kayak Home/detail, klik = play.
        if self.detail_view == 1 {
            let cols = oasis::card_cols(w, 180.0, 5);
            let card_w = oasis::card_w(w, cols);
            let total_h = oasis::card_grid_h(tracks.len(), cols, card_w);
            self.scroll_list(x, w, top, bottom, total_h, &mut |app, y0| {
                for (i, t) in tracks.iter().enumerate() {
                    let cx0 = x + PAD + (i % cols) as f32 * (card_w + GAP);
                    let cy0 = y0 + (i / cols) as f32 * (card_w + GAP);
                    if cy0 + card_w > top && cy0 < bottom {
                        app.song_card(
                            rect(cx0, cy0, cx0 + card_w, cy0 + card_w),
                            t,
                            Action::PlRow(i),
                        );
                    }
                }
            });
            return;
        }
        let total_h = tracks.len() as f32 * ROW_H;
        self.scroll_list(x, w, top, bottom, total_h, &mut |app, mut y| {
            // Geometri drag 6-titik (koordinat window): baris
            // pertama = y, pitch ROW_H (v0.1.47, port APK v27).
            // Card mode tidak ada gagang (urut ulang di List).
            app.drag_geom_pl = Some((y + TITLEBAR_H, ROW_H));
            // FEEL drag (fix11 W1): baris yang di-drag TIDAK
            // digambar di slotnya — digambar TERANGKAT sesudah
            // loop (di atas baris lain, di DALAM clip list);
            // baris lain digeser halus via drag_row_cur.
            let drag_from = app.pl_drag.map(|(from, _)| from);
            let mut dragged: Option<usize> = None;
            for (i, t) in tracks.iter().enumerate() {
                if drag_from == Some(i) {
                    dragged = Some(i);
                    y += ROW_H;
                    continue;
                }
                let off = if drag_from.is_some() {
                    app.drag_row_cur.get(i).copied().unwrap_or(0.0)
                } else {
                    0.0
                };
                let ry = y + off;
                if ry + ROW_H > top && ry < bottom {
                    app.song_row(
                        x,
                        w,
                        ry,
                        t,
                        Action::PlRow(i),
                        None,
                        Some(Action::PlRowRemove(i)),
                        Some(Action::PlDrag(i)),
                        false,
                    );
                }
                y += ROW_H;
            }
            // Garis putus-putus drop + baris terangkat.
            if let Some(from) = drag_from {
                if let Some(di) = dragged {
                    if let Some(line_y) = app.drag_line_y {
                        if line_y > top && line_y < bottom {
                            app.dashed_line(x + PAD + 8.0, x + w - PAD - 8.0, line_y);
                        }
                    }
                    app.song_row(
                        x,
                        w,
                        app.drag_lift_top,
                        &tracks[di],
                        Action::PlRow(from),
                        None,
                        Some(Action::PlRowRemove(from)),
                        Some(Action::PlDrag(from)),
                        true,
                    );
                }
            }
        });
    }

    /// Popup pilih playlist tujuan buat tombol + di baris lagu.
    fn draw_add_menu(&mut self, w: f32, h: f32) {
        // Mode bulk (menu playlist "Add to playlist", v0.1.52):
        // tidak ada satu lagu — judul = label sumber, baris
        // aksi lagu disembunyikan (cuma picker playlist).
        let bulk = self.bulk_add.clone();
        if self.add_menu.is_none() && bulk.is_none() {
            return;
        }
        let (title_line, sub_line, acts): (
            String,
            String,
            Vec<(Option<&'static str>, &'static str, Action)>,
        ) = match (&self.add_menu, &bulk) {
            (Some(t), _) => {
                let liked = self.is_liked(t);
                let pinned = self.pinned_home.iter().any(|p| p.key() == t.key());
                // Menu lagu lengkap (v0.1.52, port Resona):
                // Play next / Add to queue / Radio / Add to
                // Liked songs / Pin to Home / Download / Go
                // to artist / Go to album / Copy link + 2
                // baris "tidak tertarik" lama. "Add to
                // playlist" TIDAK ada baris sendiri — picker
                // playlist di atas SUDAH itu. Ikon push-pin /
                // disc belum ada mask-nya di assets/icons —
                // label yang membawa makna (pola lama),
                // jangan gambar manual.
                let acts = vec![
                    (Some("play"), "Play next", Action::TrackPlayNext),
                    (Some("list-plus"), "Add to queue", Action::TrackAddQueue),
                    (Some("volume-2"), self.tr(T::PlayRadio), Action::TrackRadio),
                    (
                        Some("heart"),
                        if liked {
                            "Remove from Liked songs"
                        } else {
                            "Add to Liked songs"
                        },
                        Action::TrackLike,
                    ),
                    (
                        None,
                        if pinned {
                            "Unpin from Home"
                        } else {
                            "Pin to Home"
                        },
                        Action::TrackPin,
                    ),
                    (
                        Some("download"),
                        self.tr(T::Download),
                        Action::TrackDownload,
                    ),
                    (Some("music"), self.tr(T::ViewArtist), Action::TrackArtist),
                    (None, "Go to album", Action::TrackAlbum),
                    (Some("share"), "Copy link", Action::TrackCopyLink),
                    (Some("x"), self.tr(T::HideTrack), Action::TrackHide),
                    (Some("x"), self.tr(T::HideArtist), Action::TrackHideArtist),
                ];
                (self.tr(T::AddToPlaylist).to_string(), t.title.clone(), acts)
            }
            (None, Some((tracks, label))) => (
                oasis::locale::tr1(self.ui_lang, T::AddTracksToPlaylist, &(tracks.len())),
                label.clone(),
                Vec::new(),
            ),
            _ => return,
        };
        self.fill(
            rect(0.0, 0.0, w, h),
            &self.brush(color(BG().0, BG().1, BG().2, 0.72)),
        );
        self.hit(rect(0.0, -TITLEBAR_H, w, h), Action::AddMenuClose, None);
        let rows = self.playlists.len() + 1;
        let pw = 360.0f32.min(w - 32.0);
        // Panel bisa lebih tinggi dari window (banyak playlist
        // + 11 baris aksi) — tinggi dijepit, isi di-scroll
        // wheel (add_menu_scroll), header tetap di tempat.
        let content_h = 84.0 + rows as f32 * 44.0 + 16.0 + acts.len() as f32 * 44.0;
        let ph = content_h.min(h - 32.0);
        let px = (w - pw) / 2.0;
        let py = ((h - ph) / 2.0).max(16.0);
        let panel = rect(px, py, px + pw, py + ph);
        self.hit(panel, Action::Noop, None);
        self.floating_rects.push(rect(
            panel.left,
            panel.top + TITLEBAR_H,
            panel.right,
            panel.bottom + TITLEBAR_H,
        ));
        self.add_menu_max_scroll = (content_h - ph).max(0.0);
        self.add_menu_scroll = self.add_menu_scroll.clamp(0.0, self.add_menu_max_scroll);
        self.rr(
            panel,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)),
        );
        self.text(
            &title_line,
            &self.f15b.clone(),
            rect(px + PAD, py + 12.0, px + pw - PAD, py + 40.0),
            &self.ink(1.0),
        );
        self.text(
            &sub_line,
            &self.f12.clone(),
            rect(px + PAD, py + 38.0, px + pw - PAD, py + 60.0),
            &self.dim(1.0),
        );
        // Isi (picker + pemisah + aksi) di-scroll di bawah
        // header 68px, di-clip ke panel.
        let view_top = py + 68.0;
        let view_bot = py + ph;
        let clipped = if view_bot > view_top {
            unsafe {
                self.target.PushAxisAlignedClip(
                    &rect(px, view_top, px + pw, view_bot),
                    windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                );
            }
            true
        } else {
            false
        };
        let mut y = py + 68.0 - self.add_menu_scroll;
        let playlists = self.playlists.clone();
        for (i, p) in playlists.iter().enumerate() {
            let r = rect(px + 12.0, y, px + pw - 12.0, y + 40.0);
            if self.hov(r) {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)),
                );
            }
            self.icon(
                "library",
                r.left + 23.0,
                (r.top + r.bottom) / 2.0,
                18.0,
                color(INK().0, INK().1, INK().2, 0.85),
            );
            self.text(
                &p.name,
                &self.f13b.clone(),
                rect(r.left + 40.0, r.top, r.right - 72.0, r.bottom),
                &self.ink(1.0),
            );
            self.text(
                &oasis::locale::tr1(self.ui_lang, T::SongsN, &(p.tracks.len())),
                &self.f12r.clone(),
                rect(r.right - 68.0, r.top, r.right - 14.0, r.bottom),
                &self.dim(1.0),
            );
            self.hit(r, Action::AddTo(i), None);
            y += 44.0;
        }
        let r = rect(px + 12.0, y, px + pw - 12.0, y + 40.0);
        if self.hov(r) {
            self.rr(
                r,
                RADIUS,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.14)),
            );
        }
        // Batch 13 W2: plus "Playlist baru" putar 180
        // spring situs.
        self.icon_hover_at(
            "plus",
            "plus",
            r.left + 23.0,
            (r.top + r.bottom) / 2.0,
            18.0,
            color(TURQ().0, TURQ().1, TURQ().2, 1.0),
            1.0,
            1.0,
            1.0,
            self.hov(r),
        );
        self.text(
            self.tr(T::NewPlaylist),
            &self.f13b.clone(),
            rect(r.left + 40.0, r.top, r.right - 14.0, r.bottom),
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
        );
        self.hit(r, Action::AddToNew, None);
        y += 44.0;
        // Pemisah + aksi lagu (v0.1.47, port APK v21/v27/v28):
        // baris berlabel, ikon Phosphor yang ada (mask radio/
        // user/eye-slash belum ada di assets/icons — jangan
        // gambar manual; label yang membawa makna).
        self.fill(
            rect(px + 12.0, y + 7.0, px + pw - 12.0, y + 9.0),
            &self.brush(color(DIM().0, DIM().1, DIM().2, 0.35)),
        );
        y += 16.0;
        for (icon, label, act) in acts {
            let r = rect(px + 12.0, y, px + pw - 12.0, y + 40.0);
            if self.hov(r) {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)),
                );
            }
            if let Some(ic) = icon {
                // Batch 13 W2: ikon baris menu lagu — play
                // wiggle, heart pulse, download y+2 (adaptasi),
                // plus putar 180; sisanya diam.
                self.icon_hover_at(
                    ic,
                    ic,
                    r.left + 23.0,
                    (r.top + r.bottom) / 2.0,
                    18.0,
                    color(INK().0, INK().1, INK().2, 0.85),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(r),
                );
            }
            self.text(
                label,
                &self.f13b.clone(),
                rect(r.left + 40.0, r.top, r.right - 14.0, r.bottom),
                &self.ink(1.0),
            );
            self.hit(r, act, None);
            y += 44.0;
        }
        if clipped {
            unsafe { self.target.PopAxisAlignedClip() };
        }
    }

    /// Menu "+" Your Library (v0.1.52, Mr Wan 02:29 WIB):
    /// "New playlist" + "Import a playlist from a link".
    /// Panel kecil tengah, backdrop auto-hide (klik luar /
    /// Esc — close = LibPlusMenu toggle).
    fn draw_lib_plus_menu(&mut self, w: f32, h: f32) {
        if !self.lib_plus_menu {
            return;
        }
        let pw = 320.0f32.min(w - 32.0);
        let ph = 68.0 + 2.0 * 44.0;
        let px = (w - pw) / 2.0;
        let py = ((h - ph) / 2.0).max(16.0);
        let panel = rect(px, py, px + pw, py + ph);
        self.floating(w, h, panel, Action::LibPlusMenu);
        self.rr(
            panel,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)),
        );
        self.text(
            "Playlist",
            &self.f15b.clone(),
            rect(px + PAD, py + 12.0, px + pw - PAD, py + 40.0),
            &self.ink(1.0),
        );
        let rows: [(&str, &str, Action); 2] = [
            ("plus", "New playlist", Action::LibPlusNew),
            (
                "download",
                "Import a playlist from a link",
                Action::LibPlusImport,
            ),
        ];
        let mut y = py + 52.0;
        for (icon, label, act) in rows {
            let r = rect(px + 12.0, y, px + pw - 12.0, y + 40.0);
            if self.hov(r) {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)),
                );
            }
            // Batch 13 W2: plus putar 180 spring situs,
            // download y+2 (adaptasi).
            self.icon_hover_at(
                icon,
                icon,
                r.left + 23.0,
                (r.top + r.bottom) / 2.0,
                18.0,
                color(INK().0, INK().1, INK().2, 0.85),
                1.0,
                1.0,
                1.0,
                self.hov(r),
            );
            self.text(
                label,
                &self.f13b.clone(),
                rect(r.left + 40.0, r.top, r.right - 14.0, r.bottom),
                &self.ink(1.0),
            );
            self.hit(r, act, None);
            y += 44.0;
        }
    }

    /// Panel impor playlist dari link (v0.1.52): kotak link
    /// (tempel Ctrl+V) + kotak nama (opsional) + tombol
    /// Impor. YouTube saja yang diimpor; Spotify ditolak
    /// jujur di status (lihat submit_import).
    fn draw_import_panel(&mut self, w: f32, h: f32) {
        if !self.import_open {
            return;
        }
        self.fill(
            rect(0.0, 0.0, w, h),
            &self.brush(color(BG().0, BG().1, BG().2, 0.72)),
        );
        self.hit(rect(0.0, -TITLEBAR_H, w, h), Action::ImportClose, None);
        let pw = 440.0f32.min(w - 32.0);
        let ph = 276.0f32.min(h - 32.0);
        let px = (w - pw) / 2.0;
        let py = ((h - ph) / 2.0).max(16.0);
        let panel = rect(px, py, px + pw, py + ph);
        self.hit(panel, Action::Noop, None);
        self.floating_rects.push(rect(
            panel.left,
            panel.top + TITLEBAR_H,
            panel.right,
            panel.bottom + TITLEBAR_H,
        ));
        self.rr(
            panel,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)),
        );
        self.text(
            "Import a playlist from a link",
            &self.f15b.clone(),
            rect(px + PAD, py + 12.0, px + pw - PAD, py + 40.0),
            &self.ink(1.0),
        );
        // Kotak link.
        let link_r = rect(px + PAD, py + 52.0, px + pw - PAD, py + 96.0);
        self.rr(
            link_r,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        if self.import_link_focus {
            unsafe {
                let _ = self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: link_r,
                        radiusX: RADIUS * self.radius_factor,
                        radiusY: RADIUS * self.radius_factor,
                    },
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.9)),
                    1.4,
                    None,
                );
            }
        }
        let shown_link = if self.import_link_text.is_empty() {
            self.tr(T::PastePlaylistLinkPh).to_string()
        } else {
            self.import_link_text.clone()
        };
        let brush = if self.import_link_text.is_empty() {
            self.dim(0.8)
        } else {
            self.ink(1.0)
        };
        self.text(
            &shown_link,
            &self.f13.clone(),
            rect(
                link_r.left + 16.0,
                link_r.top,
                link_r.right - 12.0,
                link_r.bottom,
            ),
            &brush,
        );
        if self.import_link_focus && self.caret_on {
            let tw = self.text_w(&self.import_link_text.clone(), &self.f13.clone());
            let cx = (link_r.left + 16.0 + tw + 2.0).min(link_r.right - 10.0);
            self.fill(
                rect(cx, link_r.top + 10.0, cx + 1.6, link_r.bottom - 10.0),
                &self.ink(1.0),
            );
        }
        self.hit(link_r, Action::ImportLinkBox, None);
        // Kotak nama (opsional).
        let name_r = rect(px + PAD, py + 108.0, px + pw - PAD, py + 152.0);
        self.rr(
            name_r,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        if self.import_name_focus {
            unsafe {
                let _ = self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: name_r,
                        radiusX: RADIUS * self.radius_factor,
                        radiusY: RADIUS * self.radius_factor,
                    },
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.9)),
                    1.4,
                    None,
                );
            }
        }
        let shown_name = if self.import_name_text.is_empty() {
            self.tr(T::PlaylistNamePh).to_string()
        } else {
            self.import_name_text.clone()
        };
        let brush = if self.import_name_text.is_empty() {
            self.dim(0.8)
        } else {
            self.ink(1.0)
        };
        self.text(
            &shown_name,
            &self.f13.clone(),
            rect(
                name_r.left + 16.0,
                name_r.top,
                name_r.right - 12.0,
                name_r.bottom,
            ),
            &brush,
        );
        if self.import_name_focus && self.caret_on {
            let tw = self.text_w(&self.import_name_text.clone(), &self.f13.clone());
            let cx = (name_r.left + 16.0 + tw + 2.0).min(name_r.right - 10.0);
            self.fill(
                rect(cx, name_r.top + 10.0, cx + 1.6, name_r.bottom - 10.0),
                &self.ink(1.0),
            );
        }
        self.hit(name_r, Action::ImportNameBox, None);
        self.text(
            self.tr(T::PlaylistLinkHint),
            &self.f12.clone(),
            rect(px + PAD, py + 164.0, px + pw - PAD, py + 186.0),
            &self.dim(1.0),
        );
        let imp_w = self.pill_w(
            true,
            if self.import_busy {
                "Mengimpor…"
            } else {
                "Impor"
            },
        );
        let imp = rect(px + pw - PAD - imp_w, py + 196.0, px + pw - PAD, py + 236.0);
        self.pill_btn(
            imp,
            Some("download"),
            if self.import_busy {
                "Mengimpor…"
            } else {
                "Impor"
            },
            color(SAND().0, SAND().1, SAND().2, 1.0),
            on_fill_c(SAND(), 1.0),
            Action::ImportSubmit,
        );
        let can_w = self.pill_w(false, self.tr(T::Cancel));
        let can = rect(
            imp.left - 8.0 - can_w,
            py + 196.0,
            imp.left - 8.0,
            py + 236.0,
        );
        self.pill_btn(
            can,
            None,
            self.tr(T::Cancel),
            color(CARD().0, CARD().1, CARD().2, 1.0),
            color(INK().0, INK().1, INK().2, 1.0),
            Action::ImportClose,
        );
    }

    /// Menu ⋮ playlist (v0.1.52, port Resona): Download /
    /// Add to playlist / Add songs / Edit details / Copy
    /// link / Delete playlist. Konteks di pl_menu (judul +
    /// browse_id / indeks lokal + lagu).
    fn draw_pl_menu(&mut self, w: f32, h: f32) {
        let Some(ctx) = self.pl_menu.clone() else {
            return;
        };
        let pw = 360.0f32.min(w - 32.0);
        let ph = 84.0 + 6.0 * 44.0;
        let px = (w - pw) / 2.0;
        let py = ((h - ph) / 2.0).max(16.0);
        let panel = rect(px, py, px + pw, py + ph);
        self.floating(w, h, panel, Action::PlMenuClose);
        self.rr(
            panel,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)),
        );
        self.text(
            &ctx.title,
            &self.f15b.clone(),
            rect(px + PAD, py + 12.0, px + pw - PAD, py + 40.0),
            &self.ink(1.0),
        );
        self.text(
            &oasis::locale::tr1(self.ui_lang, T::SongsN, &(ctx.tracks.len())),
            &self.f12.clone(),
            rect(px + PAD, py + 38.0, px + pw - PAD, py + 60.0),
            &self.dim(1.0),
        );
        // Ikon "pencil" Edit details belum ada mask-nya di
        // assets/icons — label yang membawa makna (pola lama),
        // jangan gambar manual.
        let rows: [(Option<&'static str>, &'static str, Action); 6] = [
            (
                Some("download"),
                self.tr(T::Download),
                Action::PlMenuDownload,
            ),
            (
                Some("library"),
                "Add to playlist",
                Action::PlMenuAddToPlaylist,
            ),
            (Some("plus"), "Add songs", Action::PlMenuAddSongs),
            (None, "Edit details", Action::PlMenuEdit),
            (Some("share"), "Copy link", Action::PlMenuCopyLink),
            (Some("trash-2"), "Delete playlist", Action::PlMenuDelete),
        ];
        let mut y = py + 68.0;
        for (icon, label, act) in rows {
            let r = rect(px + 12.0, y, px + pw - 12.0, y + 40.0);
            if self.hov(r) {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)),
                );
            }
            if let Some(ic) = icon {
                // Batch 13 W2: ikon baris menu playlist —
                // download y+2 (adaptasi), plus putar 180;
                // sisanya diam.
                self.icon_hover_at(
                    ic,
                    ic,
                    r.left + 23.0,
                    (r.top + r.bottom) / 2.0,
                    18.0,
                    color(INK().0, INK().1, INK().2, 0.85),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(r),
                );
            }
            self.text(
                label,
                &self.f13b.clone(),
                rect(r.left + 40.0, r.top, r.right - 14.0, r.bottom),
                &self.ink(1.0),
            );
            self.hit(r, act, None);
            y += 44.0;
        }
    }

    /// Rename playlist ("Edit details", v0.1.52): kotak nama
    /// (teks pl_name_text) + Simpan / Batal. Hanya playlist
    /// lokal yang bisa di-rename (server ditolak di handler).
    fn draw_pl_rename(&mut self, w: f32, h: f32) {
        if self.pl_rename_idx.is_none() {
            return;
        }
        let pw = 360.0f32.min(w - 32.0);
        let ph = 180.0f32.min(h - 32.0);
        let px = (w - pw) / 2.0;
        let py = ((h - ph) / 2.0).max(16.0);
        let panel = rect(px, py, px + pw, py + ph);
        self.floating(w, h, panel, Action::PlRenameClose);
        self.rr(
            panel,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)),
        );
        self.text(
            "Edit details",
            &self.f15b.clone(),
            rect(px + PAD, py + 12.0, px + pw - PAD, py + 40.0),
            &self.ink(1.0),
        );
        let box_r = rect(px + PAD, py + 52.0, px + pw - PAD, py + 96.0);
        self.rr(
            box_r,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        if self.pl_rename_focus {
            unsafe {
                let _ = self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: box_r,
                        radiusX: RADIUS * self.radius_factor,
                        radiusY: RADIUS * self.radius_factor,
                    },
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.9)),
                    1.4,
                    None,
                );
            }
        }
        let shown = if self.pl_name_text.is_empty() {
            self.tr(T::RenamePlaylistPh).to_string()
        } else {
            self.pl_name_text.clone()
        };
        let brush = if self.pl_name_text.is_empty() {
            self.dim(0.8)
        } else {
            self.ink(1.0)
        };
        self.text(
            &shown,
            &self.f13.clone(),
            rect(
                box_r.left + 16.0,
                box_r.top,
                box_r.right - 12.0,
                box_r.bottom,
            ),
            &brush,
        );
        if self.pl_rename_focus && self.caret_on {
            let tw = self.text_w(&self.pl_name_text.clone(), &self.f13.clone());
            let cx = (box_r.left + 16.0 + tw + 2.0).min(box_r.right - 10.0);
            self.fill(
                rect(cx, box_r.top + 10.0, cx + 1.6, box_r.bottom - 10.0),
                &self.ink(1.0),
            );
        }
        self.hit(box_r, Action::PlRenameBox, None);
        let save_w = self.pill_w(true, self.tr(T::Save));
        let save = rect(
            px + pw - PAD - save_w,
            py + 112.0,
            px + pw - PAD,
            py + 152.0,
        );
        self.pill_btn(
            save,
            Some("check"),
            self.tr(T::Save),
            color(SAND().0, SAND().1, SAND().2, 1.0),
            on_fill_c(SAND(), 1.0),
            Action::PlRenameSave,
        );
        let can_w = self.pill_w(false, self.tr(T::Cancel));
        let can = rect(
            save.left - 8.0 - can_w,
            py + 112.0,
            save.left - 8.0,
            py + 152.0,
        );
        self.pill_btn(
            can,
            None,
            self.tr(T::Cancel),
            color(CARD().0, CARD().1, CARD().2, 1.0),
            color(INK().0, INK().1, INK().2, 1.0),
            Action::PlRenameClose,
        );
    }

    /// Dialog kandidat lirik manual LRCLIB (v0.1.47, port APK
    /// v28): judul/artis/album/durasi/Sinkron-Polos + preview
    /// 2 baris; ketuk = mapping id kesimpan per lagu.
    /// Dipanggil dari draw() sesudah draw_add_menu (satu
    /// floating dalam satu waktu — buka ini menutup yang lain).
    fn draw_lyric_candidates(&mut self, w: f32, h: f32) {
        if !self.lyric_cand_open {
            return;
        }
        let Some(track) = self.current_track() else {
            return;
        };
        self.fill(
            rect(0.0, 0.0, w, h),
            &self.brush(color(BG().0, BG().1, BG().2, 0.72)),
        );
        self.hit(rect(0.0, -TITLEBAR_H, w, h), Action::LyricCandClose, None);
        let cands = self.lyric_candidates.clone();
        let has_map = self.lyric_mappings.contains_key(&track.key());
        let rows = cands.len() + if has_map { 1 } else { 0 };
        let pw = 560.0f32.min(w - 32.0);
        let ph =
            (84.0 + rows as f32 * 64.0 + if cands.is_empty() { 44.0 } else { 0.0 }).min(h - 32.0);
        let px = (w - pw) / 2.0;
        let py = ((h - ph) / 2.0).max(16.0);
        let panel = rect(px, py, px + pw, py + ph);
        self.hit(panel, Action::Noop, None);
        self.floating_rects.push(rect(
            panel.left,
            panel.top + TITLEBAR_H,
            panel.right,
            panel.bottom + TITLEBAR_H,
        ));
        self.rr(
            panel,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)),
        );
        self.text(
            self.tr(T::FindLyricsManually),
            &self.f15b.clone(),
            rect(px + PAD, py + 12.0, px + pw - PAD, py + 40.0),
            &self.ink(1.0),
        );
        self.text(
            &format!("{} — {}", track.title, track.artist),
            &self.f12.clone(),
            rect(px + PAD, py + 38.0, px + pw - PAD, py + 60.0),
            &self.dim(1.0),
        );
        let mut y = py + 68.0;
        if has_map {
            let r = rect(px + 12.0, y, px + pw - 12.0, y + 60.0);
            if self.hov(r) {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)),
                );
            }
            self.icon(
                "x",
                r.left + 23.0,
                (r.top + r.bottom) / 2.0,
                18.0,
                color(INK().0, INK().1, INK().2, 0.85),
            );
            self.text(
                self.tr(T::ClearManualLyrics),
                &self.f13b.clone(),
                rect(r.left + 40.0, r.top + 6.0, r.right - 14.0, r.top + 30.0),
                &self.ink(1.0),
            );
            self.text(
                self.tr(T::BackToAutoLyrics),
                &self.f12.clone(),
                rect(r.left + 40.0, r.top + 30.0, r.right - 14.0, r.bottom - 6.0),
                &self.dim(1.0),
            );
            self.hit(r, Action::LyricPickClear, None);
            y += 64.0;
        }
        if cands.is_empty() {
            let msg = if self.lyric_cand_busy {
                self.tr(T::SearchingLrclib)
            } else {
                self.tr(T::NoCandidates)
            };
            self.text(
                msg,
                &self.f12.clone(),
                rect(px + PAD, y + 10.0, px + pw - PAD, y + 34.0),
                &self.dim(1.0),
            );
            return;
        }
        for (i, c) in cands.iter().enumerate() {
            let r = rect(px + 12.0, y, px + pw - 12.0, y + 60.0);
            if self.hov(r) {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.10)),
                );
            }
            let kind = if c.synced { "Sinkron" } else { "Polos" };
            self.text(
                &format!("{} — {}", c.title, c.artist),
                &self.f13b.clone(),
                rect(r.left + 12.0, r.top + 4.0, r.right - 12.0, r.top + 26.0),
                &self.ink(1.0),
            );
            let meta = format!(
                "{} • {} • {}",
                if c.album.is_empty() {
                    "—".into()
                } else {
                    c.album.clone()
                },
                oasis::fmt_dur(c.duration),
                kind
            );
            self.text(
                &meta,
                &self.f12.clone(),
                rect(r.left + 12.0, r.top + 26.0, r.right - 12.0, r.top + 44.0),
                &self.dim(1.0),
            );
            self.text(
                &c.preview,
                &self.f12.clone(),
                rect(r.left + 12.0, r.top + 44.0, r.right - 12.0, r.bottom - 2.0),
                &self.dim(0.8),
            );
            self.hit(r, Action::LyricPick(i), None);
            y += 64.0;
        }
    }

    /// Panel CADANGAN login (muncul kalau jendela Google ditutup
    /// sebelum login / WebView2 tidak ada): login di browser biasa
    /// lalu tempel cookie sesi. Login utama tetap jendela Google
    /// langsung dari tombol sidebar, tanpa Client ID.
    fn draw_auth_panel(&mut self, w: f32, h: f32) {
        if !self.auth_panel {
            return;
        }
        self.fill(
            rect(0.0, 0.0, w, h),
            &self.brush(color(BG().0, BG().1, BG().2, 0.78)),
        );
        self.hit(rect(0.0, -TITLEBAR_H, w, h), Action::AuthClose, None);
        let pw = 520.0f32.min(w - 32.0);
        let ph = 380.0f32.min(h - 32.0);
        let px = (w - pw) / 2.0;
        let py = ((h - ph) / 2.0).max(16.0);
        let panel = rect(px, py, px + pw, py + ph);
        self.rr(
            panel,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)),
        );
        self.hit(panel, Action::Noop, None);
        self.floating_rects.push(rect(
            panel.left,
            panel.top + TITLEBAR_H,
            panel.right,
            panel.bottom + TITLEBAR_H,
        ));
        self.text(
            self.tr(T::LoginYtOptional),
            &self.f15b.clone(),
            rect(px + PAD, py + 14.0, px + pw - PAD, py + 42.0),
            &self.ink(1.0),
        );
        let info = self.tr(T::AuthInfo);
        self.text(
            info,
            &self.f11wrap.clone(),
            rect(px + PAD, py + 44.0, px + pw - PAD, py + 170.0),
            &self.dim(1.0),
        );
        let google_r = rect(px + PAD, py + 178.0, px + pw - PAD, py + 222.0);
        self.rr(
            google_r,
            RADIUS,
            &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
        );
        self.text(
            if self.auth_busy {
                self.tr(T::LoginWindowOpening)
            } else {
                self.tr(T::LoginWithGoogle)
            },
            &self.f13bc.clone(),
            google_r,
            &self.brush(on_fill_c(SAND(), 1.0)),
        );
        self.hit(google_r, Action::AuthOpen, None);
        let y = py + 238.0;
        self.text(
            "Cookie sesi (cadangan)",
            &self.f12.clone(),
            rect(px + PAD, y, px + pw - PAD, y + 18.0),
            &self.dim(1.0),
        );
        let box_r = rect(px + PAD, y + 20.0, px + pw - PAD, y + 60.0);
        self.rr(
            box_r,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        if self.auth_focus {
            unsafe {
                let _ = self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: box_r,
                        radiusX: RADIUS * self.radius_factor,
                        radiusY: RADIUS * self.radius_factor,
                    },
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.9)),
                    1.4,
                    None,
                );
            }
        }
        let shown = if self.auth_cookie_text.is_empty() {
            "Klik lalu Ctrl+V cookie-nya".to_string()
        } else {
            format!(
                "{} karakter tertempel",
                self.auth_cookie_text.chars().count()
            )
        };
        let brush = if self.auth_cookie_text.is_empty() {
            self.dim(0.8)
        } else {
            self.ink(1.0)
        };
        self.text(
            &shown,
            &self.f12.clone(),
            rect(
                box_r.left + 12.0,
                box_r.top,
                box_r.right - 12.0,
                box_r.bottom,
            ),
            &brush,
        );
        self.hit(box_r, Action::AuthCookieBox, None);
        let save_r = rect(px + PAD, py + ph - 60.0, px + 176.0, py + ph - 16.0);
        self.rr(
            save_r,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        self.text(
            self.tr(T::SaveCookie),
            &self.f13bc.clone(),
            save_r,
            &self.ink(1.0),
        );
        self.hit(save_r, Action::AuthCookieSave, None);
        let browser_r = rect(
            save_r.right + 12.0,
            py + ph - 60.0,
            px + pw - PAD - 116.0,
            py + ph - 16.0,
        );
        self.rr(
            browser_r,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        self.text(
            self.tr(T::OpenInBrowser),
            &self.f13bc.clone(),
            browser_r,
            &self.ink(1.0),
        );
        self.hit(browser_r, Action::AuthBrowser, None);
        let close_r = rect(
            browser_r.right + 12.0,
            py + ph - 60.0,
            px + pw - PAD,
            py + ph - 16.0,
        );
        self.rr(
            close_r,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        self.text("Nanti saja", &self.f13bc.clone(), close_r, &self.ink(1.0));
        self.hit(close_r, Action::AuthClose, None);
    }

    /// Satu kartu kategori Explore: cover asli server (lazy
    /// + cache per params), gradient jujur kalau kosong,
    /// klik = buka kategori. Dipakai strip horizontal Browse
    /// + grid Show all (revisi Resona 0.1.47).
    /// Kartu kategori Browse (v0.1.48): `r` = rect COVER saja
    /// (kotak 1:1). Label kategori DI BAWAH kartu (teks INK
    /// di panel, y = cover.bottom + 6, tinggi 28) — dulu
    /// label putih di atas cover, menumpuk teks bawaan cover
    /// ("Romantis" nimpa "Sweetheart Pop", "Semangat!" nimpa
    /// "pump-up pop", Mr Wan 19:19 WIB). Grad gelap atas
    /// cover ikut DIBUANG (tidak ada teks di atas cover lagi,
    /// cover tampil utuh). Hit mencakup cover + label.
    /// Kartu kategori Browse. `alpha` = efek peel
    /// strip (v0.1.50): alpha dari strip_card_reveal (sejak
    /// v0.1.56 fix batch 9 selalu 1,0 — alpha tepi dihapus,
    /// spek §27). Parallax DIHAPUS batch 9: cover nempel 1:1
    /// ke kartu (cov = r). Label TANPA fade batch 9, alpha
    /// 1,0, kepotong clip strip di tepi. Grid Show-all
    /// panggil (1.0) = tanpa efek.
    fn draw_category_card(
        &mut self,
        r: D2D_RECT_F,
        cat: &oasis::innertube::Category,
        idx: usize,
        alpha: f32,
    ) {
        let cov = r;
        let cc = self.push_rounded_clip(r, RADIUS);
        self.rr(
            r,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0 * alpha)),
        );
        match self.explore_covers.get(&cat.params).cloned().flatten() {
            Some(url) => {
                if let Some(bmp) = self
                    .thumbs_big
                    .get(&url)
                    .flatten()
                    .or_else(|| self.thumbs.get(&url).flatten())
                {
                    self.cover_rounded(&bmp, cov, alpha, RADIUS);
                } else {
                    // fix17: throttle 10 dtk (request_thumb).
                    self.request_thumb(url.clone(), url, true);
                }
            }
            None => {
                self.load_category_cover(cat.params.clone());
            }
        }
        if cc {
            unsafe { self.target.PopLayer() };
        }
        if self.hov(r) {
            self.rr(
                r,
                RADIUS,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.12 * alpha)),
            );
        }
        // v0.1.56 fix batch 5 ITEM 7: label di bawah cover
        // (bukan di atas cover, jadi tidak butuh scrim).
        // v0.1.56 fix batch 9 (spek §27): TANPA fade — alpha
        // 1,0 selalu, kepotong biasa oleh clip strip di tepi
        // (DrawText CLIP ke rect label + clip strip = view).
        self.text(
            &cat.title,
            &self.f13b.clone(),
            rect(
                r.left,
                r.bottom + 6.0,
                r.right,
                r.bottom + oasis::CATEGORY_LABEL_H,
            ),
            &self.brush(color(INK().0, INK().1, INK().2, alpha)),
        );
        self.hit(
            rect(r.left, r.top, r.right, r.bottom + oasis::CATEGORY_LABEL_H),
            Action::CatOpen(idx),
            None,
        );
    }

    fn draw_search_local(&mut self, x: f32, w: f32, h: f32) {
        let top = PAD;
        match self.tab {
            Tab::YouTube => {
                let box_r = rect(x + PAD, top, x + w - PAD - 52.0, top + 44.0);
                self.rr(
                    box_r,
                    RADIUS,
                    &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
                );
                if self.search_focus {
                    unsafe {
                        let _ = self.target.DrawRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: box_r,
                                radiusX: RADIUS * self.radius_factor,
                                radiusY: RADIUS * self.radius_factor,
                            },
                            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.9)),
                            1.4,
                            None,
                        );
                    }
                }
                // Batch 13 W2: search kotak cari Lokal lompat
                // kecil situs.
                self.icon_hover_at(
                    "search",
                    "search",
                    box_r.left + 24.0,
                    (box_r.top + box_r.bottom) / 2.0,
                    20.0,
                    color(DIM().0, DIM().1, DIM().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(box_r),
                );
                let shown = if self.search_text.is_empty() {
                    self.tr(T::SearchHint).to_string()
                } else {
                    self.search_text.clone()
                };
                let brush = if self.search_text.is_empty() {
                    self.dim(0.8)
                } else {
                    self.ink(1.0)
                };
                self.text(
                    &shown,
                    &self.f13.clone(),
                    rect(
                        box_r.left + 44.0,
                        box_r.top,
                        box_r.right - 12.0,
                        box_r.bottom,
                    ),
                    &brush,
                );
                if self.search_focus && self.caret_on {
                    let tw = self.text_w(&self.search_text.clone(), &self.f13.clone());
                    let cx = (box_r.left + 44.0 + tw + 2.0).min(box_r.right - 10.0);
                    self.fill(
                        rect(cx, box_r.top + 10.0, cx + 1.6, box_r.bottom - 10.0),
                        &self.ink(1.0),
                    );
                }
                self.hit(box_r, Action::SearchBox, None);
                let go = rect(box_r.right + 8.0, top, x + w - PAD, top + 44.0);
                self.rr(
                    go,
                    RADIUS,
                    &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
                );
                // Batch 13 W2: tombol Cari (search) lompat
                // kecil situs.
                self.icon_hover_at(
                    "search",
                    "search",
                    (go.left + go.right) / 2.0,
                    (go.top + go.bottom) / 2.0,
                    20.0,
                    on_fill_c(SAND(), 1.0),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(go),
                );
                self.hit(go, Action::SearchGo, Some(self.tr(T::SearchGo)));
            }
            _ => {
                let label = self
                    .local_folder
                    .clone()
                    .unwrap_or_else(|| self.tr(T::NoFolderChosen).into());
                let box_r = rect(x + PAD, top, x + w - PAD - 104.0, top + 44.0);
                self.rr(
                    box_r,
                    RADIUS,
                    &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
                );
                // Batch 13 W2: folder-open kotak folder Lokal
                // goyang rotate situs.
                self.icon_hover_at(
                    "folder-open",
                    "folder-open",
                    box_r.left + 24.0,
                    (box_r.top + box_r.bottom) / 2.0,
                    20.0,
                    color(DIM().0, DIM().1, DIM().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(box_r),
                );
                self.text(
                    &label,
                    &self.f13.clone(),
                    rect(
                        box_r.left + 44.0,
                        box_r.top,
                        box_r.right - 12.0,
                        box_r.bottom,
                    ),
                    &self.ink(0.95),
                );
                let b1 = rect(box_r.right + 8.0, top, box_r.right + 52.0, top + 44.0);
                self.rr(
                    b1,
                    RADIUS,
                    &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
                );
                // Batch 13 W2: folder-open tombol Buka folder
                // goyang rotate situs.
                self.icon_hover_at(
                    "folder-open",
                    "folder-open",
                    (b1.left + b1.right) / 2.0,
                    (b1.top + b1.bottom) / 2.0,
                    20.0,
                    on_fill_c(SAND(), 1.0),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(b1),
                );
                self.hit(b1, Action::PickFolder, Some(self.tr(T::OpenFolder)));
                let b2 = rect(b1.right + 8.0, top, x + w - PAD, top + 44.0);
                self.rr(
                    b2,
                    RADIUS,
                    &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
                );
                // Batch 13 W2: plus tombol Tambah file putar
                // 180 spring situs.
                self.icon_hover_at(
                    "plus",
                    "plus",
                    (b2.left + b2.right) / 2.0,
                    (b2.top + b2.bottom) / 2.0,
                    20.0,
                    color(INK().0, INK().1, INK().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(b2),
                );
                self.hit(b2, Action::PickFiles, Some(self.tr(T::AddFilesTip)));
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
                self.empty_msg(
                    x,
                    w,
                    list_top,
                    list_bottom,
                    self.tr(T::LoadingTitle),
                    self.tr(T::SearchingSongs),
                    None,
                );
            } else if self.tab == Tab::YouTube {
                // Browse seksi horizontal (revisi Resona 0.1.47):
                // strip kategori server + pill slide < > di tepi
                // + Show all (grid penuh). Kartu SQUARE 1:1,
                // cover asli server, bukan pinjam Home.
                let sa_label = if self.browse_show_all {
                    "Show less"
                } else {
                    "Show all"
                };
                self.text(
                    "Browse",
                    &self.f15b.clone(),
                    rect(x + PAD, list_top, x + w - PAD - 120.0, list_top + 32.0),
                    &self.ink(1.0),
                );
                let sa_w = self.text_w(sa_label, &self.f12.clone()) + 16.0;
                let sa = rect(x + w - PAD - sa_w, list_top, x + w - PAD, list_top + 32.0);
                self.text(sa_label, &self.f12c.clone(), sa, &self.dim(1.0));
                self.hit(sa, Action::BrowseShowAll, Some(sa_label));
                if self.explore_categories.is_empty() {
                    let msg = if self.explore_cats_requested {
                        "Kategori gagal dimuat. Cek koneksi, lalu buka tab lain dan balik lagi."
                    } else {
                        self.tr(T::LoadingCategories)
                    };
                    self.text(
                        msg,
                        &self.f12.clone(),
                        rect(x + PAD, list_top + 40.0, x + w - PAD, list_top + 64.0),
                        &self.dim(1.0),
                    );
                } else if self.browse_show_all {
                    let cats = self.explore_categories.clone();
                    let cols = 4usize;
                    let card_w = (w - PAD * 2.0 - (cols - 1) as f32 * GAP) / cols as f32;
                    // v0.1.48: cover tetap kotak 1:1 (APK v9),
                    // baris setinggi cover + label 28 di bawah.
                    let card_h = oasis::category_card_h(card_w);
                    for (i, cat) in cats.iter().enumerate() {
                        let cx0 = x + PAD + (i % cols) as f32 * (card_w + GAP);
                        let cy0 = list_top + 40.0 + (i / cols) as f32 * (card_h + GAP);
                        if cy0 + card_h > list_bottom {
                            break;
                        }
                        self.draw_category_card(
                            rect(cx0, cy0, cx0 + card_w, cy0 + card_w),
                            cat,
                            i,
                            1.0,
                        );
                    }
                } else {
                    // Strip kategori (v0.1.50): drag/swipe +
                    // animasi chevron 1400ms tanpa snap
                    // (fix batch 9) + peel
                    // kayak APK — bukan lompatan instan lagi.
                    // v0.1.56 fix batch 9 (spek §27): parallax
                    // + fade label DIHAPUS.
                    // Drag hit didaftar sesudah kartu (menang pas
                    // tekan), pill sesudah drag (menang di zona
                    // pill). Klik (|dx|<6) diteruskan ke CatOpen
                    // di strip_drag_end.
                    let cats = self.explore_categories.clone();
                    let card = 180.0f32;
                    let strip_y = list_top + 40.0;
                    let total = cats.len() as f32 * (card + GAP) - GAP;
                    let view = w - PAD * 2.0;
                    self.browse_cat_total = total;
                    self.browse_cat_view = view;
                    let max = (total - view).max(0.0);
                    self.browse_cat_scroll = self.browse_cat_scroll.clamp(0.0, max);
                    let kind = StripKind::BrowseCat;
                    // Batch 14: baca lewat strip_scroll (posisi
                    // diam setengah langkah kalau belum disentuh),
                    // bukan field mentah 0.0.
                    let cat_scroll = self.strip_scroll(kind);
                    let strip_r = rect(
                        x + PAD,
                        strip_y,
                        x + w - PAD,
                        strip_y + oasis::category_card_h(card),
                    );
                    // fix22: clip viewport strip ROUNDED (RADIUS) —
                    // pola fix16; lihat strip album di atas buat
                    // alasan (kartu tersingkap di tepi viewport
                    // masih kotak karena clip kotak — screenshot
                    // Mr Wan 11:00 WIB: kartu Asake + Arab).
                    let clipped = self.push_rounded_clip(strip_r, RADIUS);
                    for (i, cat) in cats.iter().enumerate() {
                        let cx0 = x + PAD + i as f32 * (card + GAP) - cat_scroll;
                        if cx0 + card < x + PAD || cx0 > x + w - PAD {
                            continue;
                        }
                        // v0.1.56 fix batch 4 (spek §10 + APK
                        // v6/v7): peel NYINGKAP berbasis lebar —
                        // rect layout penuh, tinggi/gap tetap,
                        // TIDAK di-scale, TIDAK turun; lebar
                        // kelihatan dipotong clip strip. Cover
                        // di draw_category_card CENTER_CROP ke
                        // rect kelihatan (v0.1.56 fix batch 9,
                        // spek §27), tanpa parallax.
                        let (rt, _, vis_w, alpha) =
                            oasis::peel_rects(cx0, strip_y, card, x + PAD, x + w - PAD);
                        if vis_w <= 0.0 {
                            continue;
                        }
                        self.draw_category_card(rect(rt.0, rt.1, rt.2, rt.3), cat, i, alpha);
                        // Hit tetap selebar kartu penuh (didaftar
                        // sesudah, menang atas hit kecil di dalam
                        // draw_category_card).
                        self.hit(
                            rect(
                                cx0,
                                strip_y,
                                cx0 + card,
                                strip_y + card + oasis::CATEGORY_LABEL_H,
                            ),
                            Action::CatOpen(i),
                            None,
                        );
                    }
                    if clipped {
                        unsafe { self.target.PopLayer() };
                    }
                    // Rect strip (koordinat window) buat scroll
                    // trackpad WM_MOUSEHWHEEL / Shift+wheel (v0.1.52).
                    self.strip_rects.push((
                        kind,
                        rect(
                            strip_r.left,
                            strip_r.top + TITLEBAR_H,
                            strip_r.right,
                            strip_r.bottom + TITLEBAR_H,
                        ),
                    ));
                    self.hit(strip_r, Action::StripDrag(kind), None);
                    // Pill slide di tepi strip (17:41 + 17:42,
                    // diperbaiki 0.1.48, dibesarin 0.1.50):
                    // cuma pas BISA scroll ke arah itu; NEMPEL
                    // di tepi strip (slide_pill_rect, tanpa
                    // inset 4px). v0.1.56 (revisi Mr Wan
                    // 04:23-04:24 WIB): pill SETINGGI PENUH
                    // kartu (cover + label 28 di bawah cover
                    // = category_card_h), bukan cuma cover.
                    // fix18: sembunyi di luar strip, pudar pas
                    // hover strip, naik sedikit pas hover pill.
                    if max > 0.0 {
                        let (pl, pr) = (
                            oasis::slide_pill_rect(
                                x + PAD,
                                x + w - PAD,
                                strip_y,
                                oasis::category_card_h(card),
                                true,
                            ),
                            oasis::slide_pill_rect(
                                x + PAD,
                                x + w - PAD,
                                strip_y,
                                oasis::category_card_h(card),
                                false,
                            ),
                        );
                        // Batch 14: pill kiri tampil juga di
                        // posisi diam setengah langkah (scroll
                        // > 0) — baca strip_scroll, bukan field.
                        if cat_scroll > 0.0 {
                            self.draw_slide_pill(
                                rect(pl.0, pl.1, pl.2, pl.3),
                                strip_r,
                                true,
                                Action::BrowseCatLeft,
                            );
                        }
                        if cat_scroll < max {
                            self.draw_slide_pill(
                                rect(pr.0, pr.1, pr.2, pr.3),
                                strip_r,
                                false,
                                Action::BrowseCatRight,
                            );
                        }
                    }
                }
            } else {
                self.empty_msg(
                    x,
                    w,
                    list_top,
                    list_bottom,
                    self.tr(T::LocalCollection),
                    self.tr(T::LocalEmptyHint),
                    None,
                );
            }
            return;
        }
        let kind: u8 = if self.tab == Tab::YouTube { 0 } else { 1 };
        let total_h = tracks.len() as f32 * ROW_H;
        self.scroll_list(x, w, list_top, list_bottom, total_h, &mut |app, mut y| {
            for (i, t) in tracks.iter().enumerate() {
                if y + ROW_H > list_top && y < list_bottom {
                    app.song_row(
                        x,
                        w,
                        y,
                        t,
                        Action::Row(i),
                        Some(Action::AddMenu(kind, i, 0)),
None,
                        None,
                        false,
                    );
                }
                y += ROW_H;
            }
        });
    }

    fn draw_now_playing(&mut self, x: f32, w: f32, h: f32) {
        // v0.1.50 (Mr Wan 21:44 + 21:53 WIB): panel kanan
        // SEKARANG BISA DISCROLL. Dulu isi yang tidak muat
        // cuma disembunyikan guard `if y+.. < bottom` (panel
        // "TIDAK BISA DISCROLL") dan antrean cuma popout
        // melayang. 0.1.56 fix batch (Mr Wan 02:47 WIB):
        // daftar Queue KELUAR dari NP normal — isinya HANYA
        // cover, judul, artis, aksi, Next in queue + Open
        // queue, Credits. About the artist JUGA dihapus
        // (SVG: teks "About" 0x, "Details" 0x). SATU-SATUNYA
        // tampilan daftar antrean = mode Queue expand penuh
        // (Option B): header "Antrean", Queue dapat seluruh
        // viewport. Isi penuh digeser -np_scroll di dalam
        // clip, wheel di atas panel menggeser np_scroll
        // (WM_MOUSEWHEEL).
        let bottom = h - NOWBAR_H - 16.0;
        // Geometri drag antrean dicatat ulang di seksi Queue;
        // kalau seksi tidak digambar, jangan pakai geom basi.
        self.drag_geom_queue = None;
        // v0.1.55 Opsi B: mode Queue expand penuh — header
        // panel jadi "Antrean", cover/Next/Credits/About
        // disembunyikan sementara, Queue dapat seluruh
        // viewport. NP normal tidak berubah sama sekali.
        let expanded = self.queue_expanded && self.queue_open;
        // Header tetap: "Now Playing" + tombol hide di kanan
        // (0.1.56: Lucide panel-right-close — rect + garis
        // x=15 + chevron, persis mock — bukan ◨ lagi).
        // v0.1.51: hit 44x44 (dulu 28x28) — verifikasi 0.1.50
        // klik (1273,69) meleset 3px dari tepi hit, hide
        // "gagal" di video padahal tombolnya benar.
        let hide_r = rect(x + w - PAD - 44.0, 8.0, x + w - PAD, 52.0);
        self.text(
            if expanded {
                self.tr(T::Queue)
            } else {
                "Now Playing"
            },
            &self.f13b.clone(),
            rect(x + PAD, 20.0, hide_r.left - 8.0, 44.0),
            &self.ink(1.0),
        );
        let (hcx, hcy) = (
            (hide_r.left + hide_r.right) / 2.0,
            (hide_r.top + hide_r.bottom) / 2.0,
        );
        self.icon(
            "panel-right-close",
            hcx,
            hcy,
            18.0,
            color(DIM().0, DIM().1, DIM().2, 1.0),
        );
        self.hit(hide_r, Action::NpToggle, Some(self.tr(T::HideNowPlaying)));
        let track = self.current_track();
        // Cover SKALA dengan lebar panel (v0.1.50): selebar isi
        // panel penuh (panel - PAD*2), tanpa cap anggaran
        // tinggi lagi — panel bisa discroll, jadi cover boleh
        // setinggi apa pun, sisanya menggeser ke bawah.
        let cov_w = oasis::np_cover_w(w);
        let n_queue = self.queue.tracks.len();
        // Tinggi kartu Queue = SATU rumus lib (dipakai juga
        // draw_np_queue buat gambar — jangan drift): ciut 44 /
        // kosong 80 / 44 + n*pitch (pitch 52 normal, 44 expand).
        // 0.1.56 fix batch: queue_h cuma dihitung buat mode
        // expand — NP normal tidak lagi punya seksi Queue
        // (tidak ada ruang kosong bekasnya).
        let queue_h = if expanded {
            oasis::np_queue_section_h(n_queue, self.queue_collapsed, expanded)
        } else {
            0.0
        };
        // Batch 12 W1: kartu Audio Pipeline di bawah Credits
        // (kartu 140 + celah 16), hanya kalau ada lagu — tanpa
        // lagu panel tidak tampil (bukan kartu penuh "—").
        let pipeline_h = if !expanded && track.is_some() {
            oasis::np_pipeline_card_h() + 16.0
        } else {
            0.0
        };
        // Tinggi isi (dari y=52): normal = cover + judul/artis
        // 78 + Next 108 + Credits 140 + Pipeline + pad 16; expand =
        // Queue saja + pad 16.
        let content_h = if expanded {
            queue_h + 16.0
        } else {
            cov_w + 78.0 + 108.0 + 140.0 + pipeline_h + 16.0
        };
        let view_top = 52.0;
        let view_h = (bottom - view_top).max(0.0);
        let max_scroll = oasis::np_scroll_max(content_h, view_h);
        // v0.1.52: TIDAK ADA lagi scroll-lompat ke antrean —
        // np_scroll HANYA berubah lewat wheel. Lompatan lama
        // (np_scroll_to_queue, 0.1.50/51) mendorong kartu NP
        // keluar clip pas "Open queue" diklik: antrean MENIMPA
        // card Now Playing (Mr Wan 02:20 WIB, queue2-51.png).
        // 0.1.56 fix batch: tidak ada lagi seksi Queue di
        // bawah kartu Next — Open queue langsung masuk mode
        // expand penuh (QueueOpen), tanpa scroll lompat.
        self.np_scroll = self.np_scroll.clamp(0.0, max_scroll);
        // Clip isi ke viewport panel (header + scrollbar di luar).
        let clipped = if view_h > 0.0 {
            unsafe {
                self.target.PushAxisAlignedClip(
                    &rect(x, view_top, x + w, bottom),
                    windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                );
            }
            true
        } else {
            false
        };
        // y() = posisi gambar baris konten (sudah dikurangi scroll).
        let y0 = view_top - self.np_scroll;
        let vis = |top: f32, bot: f32| bot > view_top && top < bottom;
        // --- Cover (selebar panel) ---
        // v0.1.55 expand: cover disembunyikan sementara.
        let cov_x = x + (w - cov_w) / 2.0;
        let cov = rect(cov_x, y0, cov_x + cov_w, y0 + cov_w);
        if !expanded && vis(cov.top, cov.bottom) {
            self.rr(
                cov,
                RADIUS,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
            );
            match &self.cover_bmp {
                Some(bmp) => self.cover_rounded(bmp, cov, 1.0, RADIUS),
                None => self.icon(
                    "music",
                    (cov.left + cov.right) / 2.0,
                    (cov.top + cov.bottom) / 2.0,
                    48.0,
                    color(DIM().0, DIM().1, DIM().2, 0.8),
                ),
            }
        }
        let (title, artist, album) = match &track {
            Some(t) => (t.title.clone(), t.artist.clone(), t.album.clone()),
            None => (
                self.tr(T::FlyoutNoSong).into(),
                self.tr(T::PickFromHome).into(),
                String::new(),
            ),
        };
        // --- Judul + heart/tambah/share ---
        // v0.1.51: panel sempit (<300) = ikon pindah ke baris
        // artis — judul "Negoro Angin" kepotong "Negor…" di
        // 0.1.50 (railhide50.png) karena 124px dicadangkan
        // buat 3 ikon di baris judul. Panel lebar tetap
        // seperti 0.1.48 (ikon di baris judul).
        let narrow = w < 300.0;
        let mut y = if expanded { y0 } else { y0 + cov_w + 16.0 };
        let liked = track.as_ref().map_or(false, |t| self.is_liked(t));
        if !expanded && vis(y, y + 26.0) {
            let title_right = if narrow {
                x + w - PAD
            } else {
                x + w - PAD - 124.0
            };
            self.text(
                &title,
                &self.f15b.clone(),
                rect(x + PAD, y, title_right, y + 26.0),
                &self.ink(1.0),
            );
            if !narrow {
                // v0.1.56 fix batch 11 W2: heart pop beranimasi.
                self.icon_btn_heart(
                    x + w - PAD - 98.0,
                    y + 13.0,
                    36.0,
                    20.0,
                    liked,
                    Action::LikeCurrent,
                    if liked {
                        self.tr(T::RemoveFromLiked)
                    } else {
                        self.tr(T::LikeThisSong)
                    },
                );
                self.icon_btn(
                    x + w - PAD - 58.0,
                    y + 13.0,
                    36.0,
                    "plus",
                    20.0,
                    color(INK().0, INK().1, INK().2, 0.9),
                    Action::AddCurrent,
                    self.tr(T::AddToPlaylist),
                );
                self.icon_btn(
                    x + w - PAD - 18.0,
                    y + 13.0,
                    36.0,
                    "share",
                    20.0,
                    color(INK().0, INK().1, INK().2, 0.9),
                    Action::ShareCurrent,
                    "Bagikan link",
                );
            }
        }
        if !expanded {
            y += 26.0;
        }
        if !expanded && vis(y, y + 22.0) {
            let artist_right = if narrow {
                x + w - PAD - 124.0
            } else {
                x + w - PAD
            };
            self.text(
                &artist,
                &self.f12.clone(),
                rect(x + PAD, y, artist_right, y + 22.0),
                &self.dim(1.0),
            );
            if narrow {
                // v0.1.56 fix batch 11 W2: heart pop beranimasi.
                self.icon_btn_heart(
                    x + w - PAD - 98.0,
                    y + 11.0,
                    36.0,
                    20.0,
                    liked,
                    Action::LikeCurrent,
                    if liked {
                        self.tr(T::RemoveFromLiked)
                    } else {
                        self.tr(T::LikeThisSong)
                    },
                );
                self.icon_btn(
                    x + w - PAD - 58.0,
                    y + 11.0,
                    36.0,
                    "plus",
                    20.0,
                    color(INK().0, INK().1, INK().2, 0.9),
                    Action::AddCurrent,
                    self.tr(T::AddToPlaylist),
                );
                self.icon_btn(
                    x + w - PAD - 18.0,
                    y + 11.0,
                    36.0,
                    "share",
                    20.0,
                    color(INK().0, INK().1, INK().2, 0.9),
                    Action::ShareCurrent,
                    "Bagikan link",
                );
            }
        }
        if !expanded {
            y += 36.0;
        }
        // --- Next in queue ---
        let next = self
            .queue
            .current_index()
            .and_then(|i| self.queue.tracks.get(i + 1))
            .cloned();
        let card = rect(x + PAD, y, x + w - PAD, y + 84.0);
        if !expanded && vis(card.top, card.bottom) {
            self.rr(
                card,
                RADIUS,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 0.65)),
            );
            // Open queue dulu: label "Next in queue" dipangkas
            // sampai pill (v0.1.51) — di 0.1.50 label selebar
            // kartu penuh, pill "Open queue" menimpa teksnya
            // pas panel sempit (railhide50.png: "Next in
            // queu[e]" ketutup pill).
            let oq = rect(
                card.right - 108.0,
                card.top + 12.0,
                card.right - 16.0,
                card.top + 40.0,
            );
            self.text(
                "Next in queue",
                &self.f13b.clone(),
                rect(
                    card.left + 16.0,
                    card.top + 12.0,
                    oq.left - 8.0,
                    card.top + 34.0,
                ),
                &self.ink(1.0),
            );
            match &next {
                Some(t) => {
                    self.text(
                        &t.title,
                        &self.f13b.clone(),
                        rect(
                            card.left + 16.0,
                            card.top + 36.0,
                            card.right - 16.0,
                            card.top + 56.0,
                        ),
                        &self.ink(0.95),
                    );
                    self.text(
                        &t.artist,
                        &self.f12.clone(),
                        rect(
                            card.left + 16.0,
                            card.top + 56.0,
                            card.right - 16.0,
                            card.bottom - 8.0,
                        ),
                        &self.dim(1.0),
                    );
                }
                None => {
                    self.text(
                        self.tr(T::QueueEndsAfterSong),
                        &self.f12.clone(),
                        rect(
                            card.left + 16.0,
                            card.top + 40.0,
                            card.right - 16.0,
                            card.bottom - 8.0,
                        ),
                        &self.dim(1.0),
                    );
                }
            }
            // Open queue (v0.1.52, 0.1.56 fix batch):
            // QueueOpen, BUKAN toggle — selalu buka mode Queue
            // expand penuh (SATU-SATUNYA tampilan daftar
            // antrean). Pill lama pakai QueueToggle: klik
            // pertama malah menutup seksi (queue_open default
            // true) + lompat scroll bikin antrean MENIMPA card
            // NP (Mr Wan 02:20 WIB).
            self.rr(
                oq,
                RADIUS_SM,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.16)),
            );
            self.text(
                "Open queue",
                &self.f12c.clone(),
                oq,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
            );
            self.hit(oq, Action::QueueOpen, Some(self.tr(T::ViewFullQueue)));
        }
        // v0.1.54 (Mr Wan 04:29 WIB, "ANTRIAN MASIH
        // NYEMPIL"): celah kartu Next -> Credits 16 -> 24px
        // (kartu 84 + celah 24 = 108). v0.1.55 expand: y
        // sudah y0, jangan tambah 108.
        if !expanded {
            y += 108.0;
        }
        // --- Queue (0.1.56 fix batch): HANYA mode expand
        // penuh yang menggambar daftar antrean di sini.
        // NP normal tidak lagi memanggil draw_np_queue.
        if expanded {
            y = self.draw_np_queue(x, w, y, view_top, bottom, expanded);
        }
        // --- Credits: HANYA data asli track ---
        // v0.1.55 expand: Credits disembunyikan sementara.
        if !expanded && vis(y, y + 124.0) {
            let card = rect(x + PAD, y, x + w - PAD, y + 124.0);
            self.rr(
                card,
                RADIUS,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 0.65)),
            );
            self.text(
                "Credits",
                &self.f13b.clone(),
                rect(
                    card.left + 16.0,
                    card.top + 12.0,
                    card.right - 16.0,
                    card.top + 34.0,
                ),
                &self.ink(1.0),
            );
            let (dur_s, src_s) = match &track {
                Some(t) => (
                    oasis::fmt_dur(t.duration_sec),
                    match &t.source {
                        Source::YouTube { .. } => "YouTube Music",
                        Source::Local { .. } => "File lokal",
                    },
                ),
                None => ("--:--".into(), "-"),
            };
            let rows = [
                (self.tr(T::TitleLabel), title.clone()),
                (self.tr(T::ArtistLabel), artist.clone()),
                (
                    self.tr(T::AlbumWord),
                    if album.is_empty() {
                        "-".into()
                    } else {
                        album.clone()
                    },
                ),
                (self.tr(T::DurationLabel), dur_s),
                (self.tr(T::SourceLabel), src_s.into()),
            ];
            for (i, (k, v)) in rows.iter().enumerate() {
                let ry = card.top + 38.0 + i as f32 * 17.0;
                self.text(
                    k,
                    &self.f12.clone(),
                    rect(card.left + 16.0, ry, card.left + 76.0, ry + 17.0),
                    &self.dim(1.0),
                );
                self.text(
                    v,
                    &self.f12.clone(),
                    rect(card.left + 80.0, ry, card.right - 16.0, ry + 17.0),
                    &self.ink(0.95),
                );
            }
        }
        // --- Audio Pipeline (batch 12, W1): info stream yang
        // lagi jalan, read-only. Datum yang tidak tersedia =
        // "—" (stream_rows di lib). Hanya kalau ada lagu;
        // mode expand (Queue penuh) menyembunyikan kartu ini
        // sama kayak Credits. y masih di atas kartu Credits:
        // Pipeline mulai sesudah Credits 124 + celah 16.
        if !expanded && track.is_some() {
            y += 140.0;
            let card_h = oasis::np_pipeline_card_h();
            let card = rect(x + PAD, y, x + w - PAD, y + card_h);
            if vis(card.top, card.bottom) {
                self.rr(
                    card,
                    RADIUS,
                    &self.brush(color(CARD().0, CARD().1, CARD().2, 0.65)),
                );
                self.text(
                    "Audio Pipeline",
                    &self.f13b.clone(),
                    rect(
                        card.left + 16.0,
                        card.top + 12.0,
                        card.right - 16.0,
                        card.top + 34.0,
                    ),
                    &self.ink(1.0),
                );
                let snap = self.engine.snapshot();
                let (codec, br, sr, bd) = match &snap.stream {
                    Some(f) => (
                        f.codec.as_deref(),
                        f.bitrate_bps,
                        f.sample_rate_hz,
                        f.bit_depth,
                    ),
                    None => (None, None, None, None),
                };
                let rows = oasis::stream_rows(codec, br, sr, bd, snap.output_device.as_deref());
                debug_assert_eq!(rows.len(), oasis::NP_PIPELINE_ROWS);
                for (i, (k, v)) in rows.iter().enumerate() {
                    let ry = card.top + 36.0 + i as f32 * 17.0;
                    self.text(
                        k,
                        &self.f12.clone(),
                        rect(card.left + 16.0, ry, card.left + 96.0, ry + 17.0),
                        &self.dim(1.0),
                    );
                    self.text(
                        v,
                        &self.f12.clone(),
                        rect(card.left + 100.0, ry, card.right - 16.0, ry + 17.0),
                        &self.ink(0.95),
                    );
                }
            }
            // y tidak dimajukan: tidak ada seksi lagi di bawah
            // Pipeline di NP normal (pola yang sama kayak kartu
            // Credits di atas yang juga tidak memajukan y).
        }
        // 0.1.56 fix batch: seksi About the artist DIHAPUS
        // dari NP normal (SVG OASIS-REFIX: teks "About" 0x,
        // "Details" 0x — NP isinya cuma cover, judul, artis,
        // aksi, Next + Open queue, Credits).
        if clipped {
            unsafe { self.target.PopAxisAlignedClip() };
        }
        // Scrollbar tipis (visual saja, wheel yang menggeser;
        // thumb drag tidak dipakai biar tidak bentrok sb_geom
        // list konten utama).
        if max_scroll > 0.0 && view_h > 0.0 {
            let track_h = view_h;
            let thumb_h = (track_h * track_h / content_h).max(32.0);
            let thumb_y = view_top + (track_h - thumb_h) * (self.np_scroll / max_scroll);
            self.rr(
                rect(x + w - 5.0, thumb_y, x + w - 2.0, thumb_y + thumb_h),
                1.5,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.45)),
            );
        }
    }

    /// Seksi Queue di panel kanan (v0.1.50, Mr Wan 21:53 WIB,
    /// screenshot Queue Resona) — 0.1.56 fix batch: HANYA
    /// mode expand penuh yang memanggil ini (draw_now_playing
    /// normal tidak lagi). Header "Queue" + ikon
    /// hapus semua (trash) + toggle ciut (chevron-down /
    /// chevron-right Lucide, dulu glyph teks ▾/▸) + close (×);
    /// tiap baris: grip drag "=" + cover + judul/artis +
    /// tombol hapus (×); lagu diputar di-highlight (bg TURQ
    /// 0,16 + judul TURQ). `y` = posisi gambar (sudah
    /// dikurangi np_scroll); `view_top`/`bottom` = viewport
    /// clip buat guard gambar+hit. Kembalian: y sesudah seksi.
    /// `expanded` (v0.1.55 Opsi B): mode Queue penuh — baris
    /// dirapatkan pitch 44 (12 baris tanpa scroll di viewport
    /// live), header dapat pill "‹ Kembali" (bukan toggle
    /// ciut — expand sudah terbuka penuh), tombol "Penuh"
    /// di mode normal adalah pintu masuknya.
    fn draw_np_queue(
        &mut self,
        x: f32,
        w: f32,
        y: f32,
        view_top: f32,
        bottom: f32,
        expanded: bool,
    ) -> f32 {
        let vis = |top: f32, bot: f32| bot > view_top && top < bottom;
        // v0.1.54 (Mr Wan 04:29 WIB, "ANTRIAN MASIH
        // NYEMPIL"): seksi Queue dibungkus KARTU sendiri
        // (bg CARD 0,65, sama kayak kartu Next/Credits) —
        // antrean JELAS terpisah dari kartu Now Playing,
        // bukan baris telanjang yang nempel di bawahnya.
        // Tinggi kartu = SATU rumus lib (dipakai juga
        // draw_now_playing buat content_h — jangan drift).
        let total = self.queue.tracks.len();
        let section_h = oasis::np_queue_section_h(total, self.queue_collapsed, expanded);
        let pitch = oasis::np_queue_pitch(expanded);
        let card = rect(x + PAD, y, x + w - PAD, y + section_h);
        if vis(card.top, card.bottom) {
            self.rr(
                card,
                RADIUS,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 0.65)),
            );
        }
        let head = rect(x + PAD + 8.0, y, x + w - PAD - 8.0, y + 36.0);
        if vis(head.top, head.bottom) {
            let total = self.queue.tracks.len();
            let cur = self.queue.current_index();
            // Label ringkas ("20 lagu" / "Queue"): header kini
            // punya 4 kontrol (tutup + ciut + hapus + pill
            // Penuh/Kembali), jadi "Queue · 20 lagu" lama
            // (~110px) tidak muat lagi di panel 272 tanpa
            // kepotong ("Que…" di uji Wine 0.1.55). Angka +
            // konteks kartu Queue sudah cukup jelas.
            let label = if total == 0 {
                "Queue".to_string()
            } else {
                oasis::locale::tr1(self.ui_lang, T::SongsN, &(total))
            };
            let label_right = head.right - 156.0;
            self.text(
                &label,
                &self.f13b.clone(),
                rect(head.left, head.top + 4.0, label_right, head.bottom),
                &self.ink(1.0),
            );
            // Tombol header (kanan -> kiri: close, [toggle],
            // trash, [pill Penuh / Kembali]).
            let cy = (head.top + head.bottom) / 2.0;
            let close_r = rect(
                head.right - 32.0,
                head.top + 2.0,
                head.right,
                head.bottom - 2.0,
            );
            self.icon(
                "x",
                (close_r.left + close_r.right) / 2.0,
                cy,
                16.0,
                color(INK().0, INK().1, INK().2, 0.9),
            );
            self.hit(close_r, Action::QueueToggle, Some(self.tr(T::CloseQueue)));
            if !expanded {
                let tog_r = rect(
                    head.right - 64.0,
                    head.top + 2.0,
                    head.right - 32.0,
                    head.bottom - 2.0,
                );
                // 0.1.56 fix batch 4 (ITEM C): ciut/expand
                // pakai ikon Lucide chevron-right/down — glyph
                // teks ▸/▾ tampil kotak kosong di Wine (font
                // tidak ada, catatan batch 3).
                let icon = if self.queue_collapsed {
                    "chevron-right"
                } else {
                    "chevron-down"
                };
                // Batch 13 W2: chevron ciut/expand antrean
                // geser +/-2px situs.
                self.icon_hover_at(
                    icon,
                    icon,
                    (tog_r.left + tog_r.right) / 2.0,
                    cy,
                    18.0,
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(tog_r),
                );
                self.hit(
                    tog_r,
                    Action::QueueCollapse,
                    Some(if self.queue_collapsed {
                        "Bentangkan antrean"
                    } else {
                        "Ciutkan antrean"
                    }),
                );
                let clr_r = rect(
                    head.right - 96.0,
                    head.top + 2.0,
                    head.right - 64.0,
                    head.bottom - 2.0,
                );
                self.icon(
                    "trash-2",
                    (clr_r.left + clr_r.right) / 2.0,
                    cy,
                    17.0,
                    color(DIM().0, DIM().1, DIM().2, 1.0),
                );
                self.hit(clr_r, Action::QueueClear, Some(self.tr(T::ClearQueue)));
            } else {
                // Mode expand tidak punya toggle ciut (sudah
                // terbuka penuh) — trash geser ke slot toggle
                // supaya tidak ada celah kosong 32px.
                let clr_r = rect(
                    head.right - 64.0,
                    head.top + 2.0,
                    head.right - 32.0,
                    head.bottom - 2.0,
                );
                self.icon(
                    "trash-2",
                    (clr_r.left + clr_r.right) / 2.0,
                    cy,
                    17.0,
                    color(DIM().0, DIM().1, DIM().2, 1.0),
                );
                self.hit(clr_r, Action::QueueClear, Some(self.tr(T::ClearQueue)));
            }
            // Pill masuk/keluar mode expand — SATU tombol,
            // berlabel jelas (bukan ikon baru yang dobel makna
            // dengan toggle ciut chevron atau fullscreen): normal
            // = "Penuh", expand = "‹ Kembali" (Esc juga bisa).
            let pill_r = if expanded {
                rect(
                    head.right - 152.0,
                    head.top + 4.0,
                    head.right - 68.0,
                    head.bottom - 4.0,
                )
            } else {
                rect(
                    head.right - 152.0,
                    head.top + 4.0,
                    head.right - 100.0,
                    head.bottom - 4.0,
                )
            };
            self.rr(
                pill_r,
                RADIUS_SM,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.16)),
            );
            // 0.1.56 fix batch 3 (Mr Wan 04:35 WIB, §6 back/
            // forward WAJIB Lucide arrow-left): expand = ikon
            // arrow-left 16 + teks "Kembali", grup tengah di
            // pill 84px (ikon 16 + gap 6 + teks f12c ~46);
            // "Penuh" (bukan aksi kembali) tetap teks saja.
            // Karakter teks "‹" DIBUANG — bukan ikon.
            if expanded {
                let tw = self.text_w(self.tr(T::Back), &self.f12c.clone());
                let group = 16.0 + 6.0 + tw;
                let gx = (pill_r.left + pill_r.right - group) / 2.0;
                let cy2 = (pill_r.top + pill_r.bottom) / 2.0;
                // Batch 13 W2: arrow-left fullscreen geser
                // x [0,3,0] (adaptasi, batang tidak memendek).
                self.icon_hover_at(
                    "arrow-left",
                    "arrow-left",
                    gx + 8.0,
                    cy2,
                    16.0,
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(pill_r),
                );
                self.text(
                    self.tr(T::Back),
                    &self.f12c.clone(),
                    rect(gx + 22.0, pill_r.top, gx + 22.0 + tw, pill_r.bottom),
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
                );
            } else {
                self.text(
                    "Penuh",
                    &self.f12c.clone(),
                    pill_r,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
                );
            }
            self.hit(
                pill_r,
                Action::QueueExpand,
                Some(if expanded {
                    self.tr(T::BackToNowPlaying)
                } else {
                    self.tr(T::QueueFullExpand)
                }),
            );
            let _ = cur;
        }
        let mut y = y + 44.0;
        if self.queue_collapsed {
            return y;
        }
        if total == 0 {
            if vis(y, y + 36.0) {
                self.text(
                    self.tr(T::QueueEmpty),
                    &self.f12.clone(),
                    rect(x + PAD + 8.0, y, x + w - PAD - 8.0, y + 36.0),
                    &self.dim(1.0),
                );
            }
            return y + 36.0;
        }
        let cur = self.queue.current_index().unwrap_or(0);
        // Geometri drag: baris pertama yang TAMPIL (indeks +
        // y gambarnya) — update_drag_target menghitung tujuan
        // dari posisi mouse window (y + TITLEBAR_H). Dicatat
        // dari SLOT (tanpa geser animasi): slot grid-nya tetap
        // walau baris bergeser membuka celah.
        let mut first_visible: Option<(f32, usize)> = None;
        // FEEL drag (fix11 W1): baris yang di-drag TIDAK
        // digambar di slotnya — digambar TERANGKAT sesudah
        // loop (di atas baris lain); baris lain digeser halus
        // via drag_row_cur (animasi di tick, bukan lompat).
        let drag_from = self.queue_drag.map(|(from, _)| from);
        let mut dragged: Option<Track> = None;
        for i in 0..total {
            let t = self.queue.tracks[i].clone();
            // Baris setinggi pitch-4 (normal 48, expand 40).
            let slot = rect(x + PAD + 8.0, y, x + w - PAD - 8.0, y + pitch - 4.0);
            if vis(slot.top, slot.bottom) && first_visible.is_none() {
                first_visible = Some((y, i));
            }
            if drag_from == Some(i) {
                dragged = Some(t);
                y += pitch;
                continue;
            }
            let off = if drag_from.is_some() {
                self.drag_row_cur.get(i).copied().unwrap_or(0.0)
            } else {
                0.0
            };
            let row = rect(slot.left, slot.top + off, slot.right, slot.bottom + off);
            if vis(row.top, row.bottom) {
                self.draw_queue_row(i, &t, row, pitch, cur, expanded, false);
            }
            y += pitch;
        }
        if let Some((fy, fi)) = first_visible {
            // Geometri drag ikut pitch mode (44 expand /
            // 52 normal) — pitch paten 52 bikin tujuan drag
            // meleset satu baris di mode expand.
            self.drag_geom_queue = Some((fy + TITLEBAR_H, pitch, fi));
        }
        // Garis putus-putus drop + baris terangkat (di atas
        // semua baris lain; garis dulu supaya baris bisa
        // menutupinya pas duduk pas di slotnya, kayak f_030).
        if let Some((from, _)) = self.queue_drag {
            if let Some(t) = dragged {
                if let Some(line_y) = self.drag_line_y {
                    if vis(line_y - 2.0, line_y + 2.0) {
                        self.dashed_line(x + PAD + 16.0, x + w - PAD - 16.0, line_y);
                    }
                }
                let lift = rect(
                    x + PAD + 8.0,
                    self.drag_lift_top,
                    x + w - PAD - 8.0,
                    self.drag_lift_top + pitch - 4.0,
                );
                self.draw_queue_row(from, &t, lift, pitch, cur, expanded, true);
            }
        }
        y
    }

    /// Satu baris antrean (grip + cover + judul/artis + ×).
    /// `lifted` = baris yang sedang di-drag: bg CARD 0.92 +
    /// outline SAND, TANPA hit (klik tidak jalan selama drag)
    /// dan tanpa tint hover; kontrol (cover, judul, ×, grip)
    /// tetap digambar lengkap — baris terangkat itu satu unit
    /// utuh, bukan cuma teksnya (video Nomad: toggle ikut
    /// baris yang di-drag).
    fn draw_queue_row(
        &mut self,
        i: usize,
        t: &Track,
        row: D2D_RECT_F,
        pitch: f32,
        cur: usize,
        expanded: bool,
        lifted: bool,
    ) {
        if lifted {
            self.rr(
                row,
                RADIUS,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 0.92)),
            );
        } else if i == cur {
            self.rr(
                row,
                RADIUS,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.16)),
            );
        } else if self.hov(row) {
            self.rr(
                row,
                RADIUS,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.07)),
            );
        }
        // Gagang drag Lucide grip-vertical (6 titik 2x3,
        // 0.1.56 fix batch 3, Mr Wan 04:35 WIB) — ganti
        // "=" gambar tangan (2 bar persegi). Zona hit
        // drag tetap row.left..+28 (QueueDrag).
        let gy = (row.top + row.bottom) / 2.0;
        self.icon(
            "grip-vertical",
            row.left + 14.0,
            gy,
            20.0,
            color(DIM().0, DIM().1, DIM().2, 0.9),
        );
        // Cover 36. v0.1.51: fallback thumbs_big lalu
        // cover_bmp lagu yang diputar — di 0.1.50 baris
        // antrean cuma pakai thumbs kecil, lagu yang
        // diputar tampil ikon ♪ padahal cover besarnya
        // sudah ada di panel (npwide50.png).
        let th = rect(
            row.left + 28.0,
            row.top + 6.0,
            row.left + 64.0,
            row.bottom - 6.0,
        );
        self.rr(
            th,
            RADIUS_SM,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        let bmp_opt = self
            .thumbs
            .get(&t.key())
            .flatten()
            .or_else(|| self.thumbs_big.get(&t.key()).flatten())
            .or_else(|| {
                if i == cur {
                    self.cover_bmp.clone()
                } else {
                    None
                }
            });
        match bmp_opt.as_ref() {
            Some(bmp) => self.cover_rounded(bmp, th, 1.0, RADIUS_SM),
            None => {
                // v0.1.54: lazy fetch — thumb antrean
                // cuma di-fetch buat lagu Home
                // (fetch_thumbs_for, cap 24), jadi
                // baris antrean dari tempat lain cuma
                // ♪ (regresi live 0.1.52: baris 2-7).
                // Pola sama kayak foto artis: fetch
                // sekali (thumb_fetching), cover muncul
                // pas Msg::Thumb datang.
                // fix17: throttle 10 dtk (request_thumb).
                if let Some(url) = &t.cover_url {
                    self.request_thumb(t.key(), oasis::cover_url_sized(url, 160), false);
                }
                self.icon(
                    "music",
                    (th.left + th.right) / 2.0,
                    (th.top + th.bottom) / 2.0,
                    16.0,
                    color(DIM().0, DIM().1, DIM().2, 0.8),
                );
            }
        }
        let tc = if i == cur {
            color(TURQ().0, TURQ().1, TURQ().2, 1.0)
        } else {
            color(INK().0, INK().1, INK().2, 1.0)
        };
        // Belah judul/artis di tengah baris (normal
        // 26, expand 22) — dua baris tetap muat di
        // baris rapat 40px.
        let mid = row.top + pitch * 0.5;
        self.text(
            &t.title,
            &self.f13b.clone(),
            rect(th.right + 8.0, row.top + 4.0, row.right - 36.0, mid),
            &self.brush(tc),
        );
        self.text(
            &t.artist,
            &self.f12.clone(),
            rect(th.right + 8.0, mid, row.right - 36.0, row.bottom - 4.0),
            &self.dim(1.0),
        );
        if !lifted {
            self.hit(row, Action::QueueJump(i), Some(self.tr(T::PlayThis)));
            // Gagang drag didaftar sesudah hit baris (menang
            // di zona grip); hapus × sesudah gagang.
            self.hit(
                rect(row.left, row.top, row.left + 28.0, row.bottom),
                Action::QueueDrag(i),
                Some(self.tr(T::DragReorderQueue)),
            );
        }
        let dpad = if expanded { 6.0 } else { 8.0 };
        let del = rect(
            row.right - 32.0,
            row.top + dpad,
            row.right - 4.0,
            row.bottom - dpad,
        );
        self.icon(
            "x",
            (del.left + del.right) / 2.0,
            (row.top + row.bottom) / 2.0,
            15.0,
            color(DIM().0, DIM().1, DIM().2, 1.0),
        );
        if !lifted {
            self.hit(
                del,
                Action::QueueRemove(i),
                Some(self.tr(T::RemoveFromQueue)),
            );
        }
        if lifted {
            self.drag_outline(row, RADIUS);
        }
    }

    /// Pill bahasa terjemahan (APK v28 header lirik): label
    /// bahasa/Mati + chevron, bukan ikon universal jadi label
    /// terlihat memang wajib. Klik buka menu floating.
    /// Balik lebar pill buat penempatan kanan.
    fn translate_pill_w(&self) -> f32 {
        let label = if self.lyric_translate {
            self.lyric_translate_lang.as_str()
        } else {
            self.tr(T::Off)
        };
        self.text_w(label, &self.f13b.clone()) + 48.0
    }
    fn draw_translate_pill(&mut self, x: f32, y: f32) {
        let label = if self.lyric_translate {
            self.lyric_translate_lang.clone()
        } else {
            self.tr(T::Off).to_string()
        };
        let pw = self.translate_pill_w();
        let r = rect(x, y, x + pw, y + 36.0);
        self.rr(
            r,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 0.92)),
        );
        if self.hov(r) {
            self.rr(
                r,
                RADIUS,
                &self.brush(color(INK().0, INK().1, INK().2, 0.10)),
            );
        }
        let col = if self.lyric_translate {
            color(TURQ().0, TURQ().1, TURQ().2, 1.0)
        } else {
            color(DIM().0, DIM().1, DIM().2, 1.0)
        };
        self.text(
            &label,
            &self.f13b.clone(),
            rect(r.left + 14.0, r.top, r.right - 26.0, r.bottom),
            &self.brush(col),
        );
        // 0.1.56 fix batch 4 (ITEM C): ▾ teks ganti ikon
        // Lucide chevron-down (tofu di Wine).
        // Batch 13 W2: chevron dropdown terjemahan turun 2px.
        self.icon_hover_at(
            "chevron-down",
            "chevron-down",
            r.right - 15.0,
            (r.top + r.bottom) / 2.0,
            16.0,
            color(TURQ().0, TURQ().1, TURQ().2, 1.0),
            1.0,
            1.0,
            1.0,
            self.hov(r),
        );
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
        self.rr(
            panel,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)),
        );
        unsafe {
            let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: panel,
                    radiusX: RADIUS_LG * self.radius_factor,
                    radiusY: RADIUS_LG * self.radius_factor,
                },
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.25)),
                1.0,
                None,
            );
        }
        self.text(
            self.tr(T::LyricTranslate),
            &self.f13b.clone(),
            rect(
                panel.left + 16.0,
                panel.top + 6.0,
                panel.right - 16.0,
                panel.top + 38.0,
            ),
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
        );
        for i in 0..10u8 {
            let (label, desc, active) = if i == 0 {
                (
                    self.tr(T::Off),
                    self.tr(T::TranslateOffDesc),
                    !self.lyric_translate,
                )
            } else {
                let (l, _) = oasis::translate::LANGS[(i - 1) as usize];
                (
                    l,
                    "",
                    self.lyric_translate && self.lyric_translate_lang == l,
                )
            };
            let r = rect(
                panel.left + 6.0,
                panel.top + 40.0 + i as f32 * row_h,
                panel.right - 6.0,
                panel.top + 40.0 + (i as f32 + 1.0) * row_h,
            );
            // v0.1.43: aktif TANPA blok (sama kayak nav rail) —
            // centang pasir + label turquoise; hover 0.08 hanya
            // pas tidak aktif.
            if active {
                // Batch 13 W2: check menu terjemahan = pop
                // scale 0.5->1 + fade (SEBAGIAN situs).
                self.icon_hover_at(
                    "check",
                    "check",
                    r.right - 20.0,
                    (r.top + r.bottom) / 2.0,
                    16.0,
                    color(SAND().0, SAND().1, SAND().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(r),
                );
            } else if self.hov(r) {
                self.rr(
                    r,
                    RADIUS,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.08)),
                );
            }
            self.text(
                label,
                &self.f13b.clone(),
                rect(r.left + 14.0, r.top, r.right - 36.0, r.bottom),
                &self.brush(if active {
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0)
                } else {
                    color(INK().0, INK().1, INK().2, 1.0)
                }),
            );
            if !desc.is_empty() {
                let dw = self.text_w(label, &self.f13b.clone());
                self.text(
                    desc,
                    &self.f12.clone(),
                    rect(r.left + 22.0 + dw, r.top, r.right - 36.0, r.bottom),
                    &self.dim(1.0),
                );
            }
            self.hit(r, Action::TranslatePick(i), None);
        }
    }

    fn draw_lyrics(&mut self, x: f32, w: f32, h: f32) {
        self.fill(
            rect(x, 0.0, x + w, h - NOWBAR_H),
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)),
        );
        let pill_w = self.translate_pill_w();
        // Cari lirik manual (v0.1.47, port APK v28): tombol di
        // header, kiri pill bahasa — selalu ada, bukan cuma pas
        // lirik kosong. 0.1.56 fix batch 3 (Mr Wan 04:35 WIB,
        // header "padat"): layout baris 1 dihitung helper lib
        // (lyrics_header_layout, dites unit) dari lebar runtime
        // — dulu pill manual mulai di luar panel (x-21 di panel
        // 272) dan judul "Lirik" ke-clip/hilang total (DrawText
        // CLIP, rect judul terbalik). 0.1.57 fix batch 13
        // (Mr Wan 2026-12-19 01:17 WIB, dobel "Cari lirik"):
        // kontrol manual SELALU tombol ikon search 40x40
        // (jalur manual_icon_only yang dulu cuma pas panel
        // sempit) — pill teks "Cari lirik manual" dihapus,
        // kotak "Cari di lirik…" baris 2 jadi satu-satunya
        // kotak cari penuh. Tooltip tetap.
        let lay = oasis::lyrics_header_layout(w, pill_w);
        self.icon_btn(
            x + (lay.manual_left + lay.manual_right) / 2.0,
            30.0,
            40.0,
            "search",
            20.0,
            color(INK().0, INK().1, INK().2, 0.9),
            Action::LyricSearchManual,
            self.tr(T::FindLyricsManually),
        );
        self.text(
            self.tr(T::Lyrics),
            &self.f15b.clone(),
            rect(x + PAD, 16.0, x + lay.title_right, 44.0),
            &self.ink(1.0),
        );
        self.draw_translate_pill(x + w - PAD - pill_w, 10.0);
        // Search di dalam lirik (Mr Wan 17:58 WIB): kotak cari +
        // hitungan hasil + lompat prev/next + bersihkan.
        // 0.1.56 fix batch 3: geometri baris 2 dihitung helper
        // lib (lyrics_search_row, dites unit) — gap GAP (12)
        // satu token antara kotak/hitungan/tombol; dulu hitungan
        // ke tombol gap 0 (tombol 32px nempel) dan kotak ke
        // hitungan cuma 4.
        let srow = oasis::lyrics_search_row(w);
        let matches = self.lyrics_matches();
        let box_r = rect(x + PAD, 48.0, x + srow.box_right, 88.0);
        self.rr(
            box_r,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        if self.lyrics_search_focus {
            unsafe {
                let _ = self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: box_r,
                        radiusX: RADIUS * self.radius_factor,
                        radiusY: RADIUS * self.radius_factor,
                    },
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.9)),
                    1.4,
                    None,
                );
            }
        }
        // Batch 13 W2: search kotak cari lirik lompat kecil
        // situs (x [0,0,-3,0], y [0,-4,0,0], 1000ms).
        self.icon_hover_at(
            "search",
            "search",
            box_r.left + 22.0,
            (box_r.top + box_r.bottom) / 2.0,
            18.0,
            color(DIM().0, DIM().1, DIM().2, 1.0),
            1.0,
            1.0,
            1.0,
            self.hov(box_r),
        );
        let shown = if self.lyrics_query.is_empty() {
            self.tr(T::SearchInLyricsPh).to_string()
        } else {
            self.lyrics_query.clone()
        };
        let brush = if self.lyrics_query.is_empty() {
            self.dim(0.8)
        } else {
            self.ink(1.0)
        };
        self.text(
            &shown,
            &self.f13.clone(),
            rect(
                box_r.left + 40.0,
                box_r.top,
                box_r.right - 30.0,
                box_r.bottom,
            ),
            &brush,
        );
        if self.lyrics_search_focus && self.caret_on {
            let tw = self.text_w(&self.lyrics_query.clone(), &self.f13.clone());
            let cx = (box_r.left + 40.0 + tw + 2.0).min(box_r.right - 28.0);
            self.fill(
                rect(cx, box_r.top + 10.0, cx + 1.6, box_r.bottom - 10.0),
                &self.ink(1.0),
            );
        }
        self.hit(
            box_r,
            Action::LyricsSearchBox,
            Some(self.tr(T::SearchInLyrics)),
        );
        if !self.lyrics_query.is_empty() {
            let clr = rect(
                box_r.right - 30.0,
                box_r.top + 5.0,
                box_r.right - 2.0,
                box_r.bottom - 5.0,
            );
            self.icon(
                "x",
                (clr.left + clr.right) / 2.0,
                (clr.top + clr.bottom) / 2.0,
                14.0,
                color(DIM().0, DIM().1, DIM().2, 1.0),
            );
            self.hit(
                clr,
                Action::LyricsSearchClear,
                Some(self.tr(T::ClearSearch)),
            );
        }
        // Hitungan + prev/next (ikon Lucide chevron, tooltip
        // jelas). 0.1.56 fix batch 4 (ITEM C): glyph teks
        // ↑/↓ tampil kotak kosong di Wine (font tidak ada,
        // catatan batch 3) — ganti chevron-up/down Lucide.
        let count = if self.lyrics_query.trim().is_empty() {
            String::new()
        } else if matches.is_empty() {
            "0 hasil".to_string()
        } else {
            format!(
                "{}/{}",
                self.lyrics_match.min(matches.len() - 1) + 1,
                matches.len()
            )
        };
        self.text(
            &count,
            &self.f12c.clone(),
            rect(x + srow.count_left, 48.0, x + srow.count_right, 88.0),
            &self.dim(1.0),
        );
        for (i, (icon, act, tip)) in [
            ("chevron-up", Action::LyricsSearchPrev, "Hasil sebelumnya"),
            ("chevron-down", Action::LyricsSearchNext, "Hasil berikutnya"),
        ]
        .iter()
        .enumerate()
        {
            // Tombol 32px, gap GAP (12) — kiri dari helper.
            let (bl, br) = if i == 0 {
                (srow.prev_left, srow.prev_right)
            } else {
                (srow.next_left, srow.next_right)
            };
            let br = rect(x + bl, 52.0, x + br, 84.0);
            self.rr(
                br,
                RADIUS_SM,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
            );
            // Batch 13 W2: chevron prev/next lirik geser
            // +/-2px situs (500ms).
            self.icon_hover_at(
                icon,
                icon,
                (br.left + br.right) / 2.0,
                (br.top + br.bottom) / 2.0,
                18.0,
                color(INK().0, INK().1, INK().2, 0.95),
                1.0,
                1.0,
                1.0,
                self.hov(br),
            );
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
                // Catatan per provider dari hasil fetch nyata
                // (batch 12 W2); masih fetching = attempts kosong,
                // pesannya tetap umum, jangan klaim sudah dicari.
                let note = oasis::lyrics::lyrics_empty_note(&self.lyric_attempts);
                self.empty_msg(
                    x,
                    w,
                    top,
                    bottom,
                    self.tr(T::LyricsNotFound),
                    &note,
                    Some((self.tr(T::FindLyricsManually), Action::LyricSearchManual)),
                );
            } else {
                self.empty_msg(
                    x,
                    w,
                    top,
                    bottom,
                    self.tr(T::Lyrics),
                    self.tr(T::LyricsEmptyHint),
                    None,
                );
            }
            return;
        };
        let (synced, line_count, provider) = {
            let l = self.lyrics.as_ref().unwrap();
            (l.synced, l.lines.len(), l.provider)
        };
        // Status terjemahan jujur (loading/aktif/gagal/sudah
        // bahasa tujuan) di strip yang sama dengan catatan
        // provider lirik; status terjemahan menang kalau ada.
        // Tanpa terjemahan: provider yang berhasil + status sync
        // (batch 12 W2, dari hasil fetch nyata — bukan karangan).
        if !self.translation_status.is_empty() {
            let st = self.translation_status.clone();
            let col = if st.starts_with("Terjemahan aktif") {
                color(TURQ().0, TURQ().1, TURQ().2, 0.95)
            } else {
                color(DIM().0, DIM().1, DIM().2, 0.95)
            };
            self.text(
                &st,
                &self.f12c.clone(),
                rect(x + PAD, 88.0, x + w - PAD, 104.0),
                &self.brush(col),
            );
        } else if synced {
            self.text(
                &oasis::locale::tr1(self.ui_lang, T::LyricsSyncProvider, &(provider)),
                &self.f12c.clone(),
                rect(x + PAD, 88.0, x + w - PAD, 104.0),
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.95)),
            );
        } else {
            self.text(
                &oasis::locale::tr1(self.ui_lang, T::LyricsPlainProvider, &(provider)),
                &self.f12c.clone(),
                rect(x + PAD, 88.0, x + w - PAD, 104.0),
                &self.dim(0.9),
            );
        }
        let active = oasis::lrc::active_line(&self.lyrics.as_ref().unwrap().lines, self.pos_sec);
        // Tinggi per baris: wrap 2-3 baris dapat tinggi dobel,
        // pill tidak motong teks (screenshot 20:29 WIB).
        let heights = self.lyric_heights(w);
        let offsets: Vec<f32> = heights
            .iter()
            .scan(0.0, |acc, hh| {
                let o = *acc;
                *acc += hh;
                Some(o)
            })
            .collect();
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
        self.lyrics_scroll = self
            .lyrics_scroll
            .clamp(min_scroll, max_scroll.max(min_scroll));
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
            let line_text = if self.romanization {
                oasis::romanize::romanize(&raw_text)
            } else {
                raw_text
            };
            let is_active = active == Some(i);
            let is_match = matches.contains(&i);
            let is_cur_match = cur_match_line == Some(i);
            // Highlight RATA TENGAH (Mr Wan 20:11 WIB): pill
            // memeluk teks, padding kiri=kanan 16, pusat pill
            // = pusat panel = pusat teks. Dulu pill lebar
            // penuh, teks pendek di tengah kelihatan tidak rata.
            let hl_text = if line_text.is_empty() {
                "♪"
            } else {
                &line_text
            };
            let hl_fmt = if is_active {
                self.f16bcwrap.clone()
            } else {
                self.f14cwrap.clone()
            };
            let hl_w = (self.text_w(hl_text, &hl_fmt) + 32.0).min(w - PAD * 2.0);
            let hl_cx = x + w / 2.0;
            // Pill MEMELUK teks (Mr Wan 21:37 WIB): tinggi dari
            // jumlah baris wrap terukur + padding atas=bawah 6,
            // teks tengah vertikal pill. Dulu pill setinggi
            // slot baris, teks nempel atas (format wrap NEAR).
            let avail = (w - PAD * 2.0 - 16.0).max(80.0);
            let rows = (self.text_w(hl_text, &hl_fmt) / avail)
                .ceil()
                .clamp(1.0, 3.0);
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
            let hl_r = rect(
                hl_cx - hl_w / 2.0,
                pill_y,
                hl_cx + hl_w / 2.0,
                pill_y + pill_h,
            );
            if is_match {
                self.rr(
                    hl_r,
                    RADIUS_SM,
                    &self.brush(color(
                        TURQ().0,
                        TURQ().1,
                        TURQ().2,
                        if is_cur_match { 0.30 } else { 0.15 },
                    )),
                );
            }
            // Gaya highlight dari Settings: 0 stabilo pill
            // pasir, 1 huruf kontras tanpa blok, 2 mati
            // (baris aktif sama kayak baris lain).
            if is_active && self.lyrics_highlight == 0 {
                self.rr(
                    hl_r,
                    RADIUS_SM,
                    &self.brush(color(SAND().0, SAND().1, SAND().2, 0.14)),
                );
            }
            if is_cur_match {
                unsafe {
                    let _ = self.target.DrawRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: hl_r,
                            radiusX: RADIUS_SM * self.radius_factor,
                            radiusY: RADIUS_SM * self.radius_factor,
                        },
                        &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.95)),
                        1.4,
                        None,
                    );
                }
            }
            // Teks RATA TENGAH horizontal (17:58 WIB).
            let (fmt, brush) = if is_active && self.lyrics_highlight != 2 {
                (
                    self.f16bcwrap.clone(),
                    self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
                )
            } else if is_match {
                (
                    self.f14cwrap.clone(),
                    self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
                )
            } else if active.map(|a| i < a).unwrap_or(false) {
                (self.f14cwrap.clone(), self.dim(0.45))
            } else {
                (self.f14cwrap.clone(), self.dim(0.85))
            };
            let text = if line_text.is_empty() {
                "♪"
            } else {
                &line_text
            };
            self.text(
                text,
                &fmt,
                rect(
                    x + PAD + 8.0,
                    pill_y + 6.0,
                    x + w - PAD - 8.0,
                    pill_y + pill_h - 6.0,
                ),
                &brush,
            );
            if show_trans {
                // Turquoise di bawah asli, rata tengah sama
                // (APK: aktif TURQ(), lain abu-turquoise).
                let tcol = if is_active {
                    color(TURQ().0, TURQ().1, TURQ().2, 1.0)
                } else {
                    color(0.37, 0.49, 0.52, 1.0)
                };
                self.text(
                    trans.as_deref().unwrap_or(""),
                    &self.f12cwrap.clone(),
                    rect(
                        x + PAD + 8.0,
                        y + line_h - extra,
                        x + w - PAD - 8.0,
                        y + line_h,
                    ),
                    &self.brush(tcol),
                );
            }
            if synced {
                self.hit(
                    rect(x + PAD, y, x + w - PAD, y + line_h),
                    Action::LyricsLine(i),
                    Some("Lompat ke baris ini"),
                );
            }
        }
        unsafe { self.target.PopAxisAlignedClip() };
        if !self.lyrics_query.trim().is_empty() && matches.is_empty() {
            self.text(
                self.tr(T::NotFoundInLyrics),
                &self.f12c.clone(),
                rect(x + PAD, bottom - 28.0, x + w - PAD, bottom),
                &self.dim(1.0),
            );
        }
    }

    fn draw_nowbar(&mut self, w: f32, h: f32) {
        // 0.1.56 fix batch (Mr Wan 02:53 WIB): SATU BARIS
        // persis mock (layer player-bar SVG + close-up
        // image-7fd74398.png) — cover -> judul/artis -> hati
        // -> list-plus -> 0:00 -> timeline -> 4:23 ->
        // skip-back -> play -> skip-forward -> mode-cycle ->
        // list-music (queue) -> lirik -> speaker -> slider
        // volume -> titik-tiga -> fullscreen. Layout dua baris
        // lama (kontrol di atas, seek di bawah) DIBUANG total.
        // Geometri dari oasis::nowbar_row(w) — satu rumus lib,
        // dites unit (urutan + tidak tumpang + timeline >= 48).
        // Semua ikon Lucide hasil agen ikon (nama tidak diubah).
        // "Memuat…" lama di bawah grup kanan DIBUANG — di satu
        // baris tidak ada ruang baris kedua; status loading
        // tetap ada di status bar konten.
        let y = h - NOWBAR_H - 8.0;
        let cy = y + NOWBAR_H / 2.0;
        self.rr(
            rect(8.0, y, w - 8.0, h - 8.0),
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 1.0)),
        );
        // fix16 Glass: tepi hairline .08 + kilap atas .09
        // (Space #player: border-top .09).
        self.glass_edge(rect(8.0, y, w - 8.0, h - 8.0), RADIUS_LG, 0.08, 0.09);
        let track = self.current_track();
        let row = oasis::nowbar_row(w);
        // Cover 60x60 (mock SVG: 60x60 rx 8, inset ~10 dari
        // tepi bar) di x24, tengah vertikal bar.
        let cov = rect(24.0, y + 12.0, 84.0, y + 72.0);
        self.rr(
            cov,
            RADIUS_SM,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        match &self.cover_bmp {
            Some(bmp) => self.cover_rounded(bmp, cov, 1.0, RADIUS_SM),
            None => {
                self.icon(
                    "music",
                    (cov.left + cov.right) / 2.0,
                    (cov.top + cov.bottom) / 2.0,
                    26.0,
                    color(DIM().0, DIM().1, DIM().2, 0.75),
                );
            }
        }
        let (title, artist) = match &track {
            Some(t) => (t.title.clone(), t.artist.clone()),
            None => (
                self.tr(T::FlyoutNoSong).into(),
                self.tr(T::PickFromList).into(),
            ),
        };
        // Judul/artis: blok 44px (judul 24 + artis 20) tengah
        // vertikal bar; lebar dari nowbar_row (0 = disembunyikan
        // di window sempit, demi timeline).
        if row.text_w > 0.0 {
            let tr = 96.0 + row.text_w;
            self.text(
                &title,
                &self.f13b.clone(),
                rect(96.0, y + 20.0, tr, y + 44.0),
                &self.ink(1.0),
            );
            self.text(
                &artist,
                &self.f12.clone(),
                rect(96.0, y + 44.0, tr, y + 64.0),
                &self.dim(1.0),
            );
        }
        let liked = track.as_ref().map_or(false, |t| self.is_liked(t));
        // Batch 14 (port Space): hati + list-plus cuma
        // digambar kalau masih di bar — kalau sudah masuk
        // menu titik-tiga (row.show_like/show_add false),
        // aksinya jalan dari menu, bukan dari bar.
        if row.show_like {
            // Hati OUTLINE saat belum disukai, FILL penuh pasir
            // saat disukai (Mr Wan 22:39 WIB). Toggle masuk/
            // keluar Lagu Disukai persisten.
            // v0.1.56 fix batch 11 W2: heart pop beranimasi.
            self.icon_btn_heart(
                row.heart_cx,
                cy,
                40.0,
                21.0,
                liked,
                Action::LikeCurrent,
                if liked {
                    self.tr(T::RemoveFromLiked)
                } else {
                    self.tr(T::LikeThisSong)
                },
            );
        }
        if row.show_add {
            // list-plus = tambah lagu yang diputar ke playlist
            // (Action::AddCurrent, alur add_menu yang sudah ada;
            // fungsi DIKONFIRMASI Mr Wan 02:56 WIB: klik muncul
            // menu/modal milih playlist atau buat baru).
            self.icon_btn(
                row.listplus_cx,
                cy,
                40.0,
                "list-plus",
                20.0,
                color(INK().0, INK().1, INK().2, 0.9),
                Action::AddCurrent,
                self.tr(T::AddToPlaylist),
            );
        }
        // Timeline: slot 40px (cy +- 20) — ruang BERSIH atas
        // dan bawah garis tengah supaya keempat gaya muat
        // (Gelombang batang sampai +-18, Gelombang mengalir
        // amplitudo maks ~17, garis playhead setinggi slot).
        // Label waktu di luar slot, kiri-kanan timeline.
        let dur = self.duration();
        let ratio = if dur > 0.0 {
            (self.pos_sec / dur).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        if row.show_times {
            self.text(
                &oasis::fmt_dur(self.pos_sec),
                &self.f11.clone(),
                rect(
                    row.seek_left - 44.0,
                    cy - 8.0,
                    row.seek_left - 8.0,
                    cy + 8.0,
                ),
                &self.dim(1.0),
            );
            self.text(
                &oasis::fmt_dur(dur),
                &self.f11.clone(),
                rect(
                    row.seek_right + 8.0,
                    cy - 8.0,
                    row.seek_right + 44.0,
                    cy + 8.0,
                ),
                &self.dim(1.0),
            );
        }
        self.draw_seek(
            rect(row.seek_left, cy - 20.0, row.seek_right, cy + 20.0),
            ratio,
        );
        self.hit(
            rect(row.seek_left, cy - 20.0, row.seek_right, cy + 20.0),
            Action::Seek,
            None,
        );
        // Transport tengah: play TANPA lingkaran (v0.1.54,
        // Mr Wan 04:28 WIB: "hilangin lingkaran ... clean") —
        // ikon play/pause 28px INK langsung, hover wash dari
        // icon_btn.
        // fix16: prev/next pakai icon_btn_slide (iaSlide
        // Space .5s pas diklik).
        self.icon_btn_slide(
            row.prev_cx,
            cy,
            40.0,
            "skip-back",
            24.0,
            color(INK().0, INK().1, INK().2, 1.0),
            Action::Prev,
            "Sebelumnya",
            false,
        );
        // v0.1.56 fix batch 11 W2: morph play<->pause.
        self.icon_btn_play(
            row.play_cx,
            cy,
            48.0,
            28.0,
            color(INK().0, INK().1, INK().2, 1.0),
        );
        self.icon_btn_slide(
            row.next_cx,
            cy,
            40.0,
            "skip-forward",
            24.0,
            color(INK().0, INK().1, INK().2, 1.0),
            Action::Next,
            "Berikutnya",
            true,
        );
        // SATU tombol mode-cycle (pola Nomad, Mr Wan 02:56 WIB):
        // Off -> Shuffle -> Repeat All -> Repeat One, ikon ikut
        // mode (PlayMode::icon() di queue.rs: shuffle / repeat /
        // repeat-1), TURQ kalau aktif, DIM kalau mati. JANGAN
        // bikin dua tombol shuffle + repeat terpisah, jangan
        // tambah repeat sebagai tombol sendiri.
        let mode = self.queue.play_mode();
        let mode_c = if mode == PlayMode::Off {
            color(DIM().0, DIM().1, DIM().2, 1.0)
        } else {
            color(TURQ().0, TURQ().1, TURQ().2, 1.0)
        };
        // v0.1.56 fix batch 11 W2: flip tombol mode.
        self.icon_btn_mode(row.mode_cx, cy, 36.0, 20.0, mode_c);
        // Kanan: queue (list-music = QueueToggle, buka expanded
        // queue), lirik (quote, ukuran optik 20 SAMA kayak
        // ikon bar lain — fix batch 5 ITEM 9, Mr Wan 14:09 WIB:
        // dulu 24, kelihatan lebih besar dari shuffle /
        // list-music / speaker di sebelahnya), speaker +
        // slider volume, titik-tiga, fullscreen.
        // Batch 14 (port Space): queue + lirik cuma digambar
        // kalau masih di bar — kalau sudah masuk menu
        // titik-tiga, aksinya jalan dari menu.
        if row.show_queue {
            let queue_c = if self.queue_expanded {
                color(TURQ().0, TURQ().1, TURQ().2, 1.0)
            } else {
                color(INK().0, INK().1, INK().2, 0.9)
            };
            self.icon_btn(
                row.queue_cx,
                cy,
                40.0,
                "list-music",
                20.0,
                queue_c,
                Action::QueueToggle,
                self.tr(T::Queue),
            );
        }
        if row.show_lyrics {
            let lyrics_c = if self.lyrics_open {
                color(TURQ().0, TURQ().1, TURQ().2, 1.0)
            } else {
                color(INK().0, INK().1, INK().2, 0.9)
            };
            self.icon_btn(
                row.lyrics_cx,
                cy,
                40.0,
                "quote",
                20.0,
                lyrics_c,
                Action::LyricsToggle,
                self.tr(T::Lyrics),
            );
        }
        let vol_icon = if self.volume <= 0.01 {
            "volume-x"
        } else {
            "volume-2"
        };
        // fix16: tombol mute pakai icon_btn_vol (pop iaVol
        // Space .55s pas diklik).
        self.icon_btn_vol(
            row.speaker_cx,
            cy,
            36.0,
            vol_icon,
            20.0,
            color(INK().0, INK().1, INK().2, 1.0),
            Action::Mute,
            self.tr(T::Volume),
        );
        if row.slider_left < row.slider_right {
            let vol = rect(
                row.slider_left + 6.0,
                cy - 6.0,
                row.slider_right - 6.0,
                cy + 6.0,
            );
            self.rr(
                rect(vol.left, vol.top + 4.0, vol.right, vol.top + 8.0),
                2.0,
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.20)),
            );
            self.rr(
                rect(
                    vol.left,
                    vol.top + 4.0,
                    vol.left + (vol.right - vol.left) * self.volume,
                    vol.top + 8.0,
                ),
                2.0,
                &self.ink(0.95),
            );
            self.circle(
                vol.left + (vol.right - vol.left) * self.volume,
                vol.top + 6.0,
                6.0,
                &self.ink(1.0),
            );
            self.hit(vol, Action::Volume, None);
        }
        let dots_c = if self.more_menu {
            color(TURQ().0, TURQ().1, TURQ().2, 1.0)
        } else {
            color(INK().0, INK().1, INK().2, 0.9)
        };
        self.icon_btn(
            row.dots_cx,
            cy,
            40.0,
            "ellipsis",
            22.0,
            dots_c,
            Action::MoreMenu,
            "Menu lainnya",
        );
        // Batch 14 (port Space): fullscreen cuma digambar
        // kalau masih di bar — kalau sudah masuk menu
        // titik-tiga, aksinya jalan dari menu.
        if row.show_fs {
            self.icon_btn(
                row.fs_cx,
                cy,
                40.0,
                "maximize",
                20.0,
                color(INK().0, INK().1, INK().2, 0.9),
                Action::FullscreenToggle,
                "Fullscreen",
            );
        }
    }

    /// Pembatas panel bisa didrag langsung (Mr Wan 16:52 WIB,
    /// video drag garis antar panel): hover terang, kursor
    /// resize (WM_SETCURSOR), klik dua kali reset. Hit 12px
    /// di celah 8px antar panel.
    /// Pembatas rail (v0.1.40): GARIS DIBUANG TOTAL (Mr Wan
    /// 2026-12-13) — sidebar dan konten tanpa garis pemisah
    /// yang kelihatan; resize tetap lewat area tepi yang
    /// tidak terlihat (hit yang sama, kursor resize tetap
    /// muncul pas hover). Toggle half-square ◧/◨ di pembatas
    /// juga dibuang: SATU toggle saja, yang di baris titlebar
    /// sebaris logo (v0.1.43, draw_titlebar). Klik pembatas bukan lagi toggle
    /// (perilaku 0.1.39 dibuang; klik tanpa geser tidak
    /// berbuat apa-apa, cuma drag resize / klik dua kali
    /// reset). Pengecualian: pas sidebar sembunyi total,
    /// edge handle ◨ di tepi kiri TETAP ada — itu
    /// satu-satunya cara buka, bukan duplikat (klik di situ
    /// = buka, geser = atur lebar). Pembatas Now Playing
    /// (v0.1.43): GARIS + 3 TITIK GRIP DIBUANG TOTAL (Mr Wan
    /// 2026-12-13, "satu-satu ngilanginnya") — garis vertikal
    /// konten|Now Playing itu yang dia protes di screenshot
    /// 0.1.42. Sama kayak rail: resize tetap lewat area tepi
    /// tak terlihat (hit yang sama, kursor resize + tooltip
    /// tetap muncul pas hover, tanpa cat apa pun). v0.1.43
    /// juga membuang stroke tepi 3 panel utama di draw() +
    /// player bar di draw_nowbar — audit draw.rs: tidak ada
    /// lagi DrawLine/stroke yang memisahkan wilayah layout
    /// (sisa stroke cuma outline kartu melayang, input
    /// fokus, seleksi lirik, dan glyph ikon — bukan divider).
    fn draw_dividers(&mut self, w: f32, ch: f32, rail_w: f32, right_w: f32, _main_x: f32) {
        let top = 8.0;
        let bottom = ch - NOWBAR_H - 16.0;
        // --- Pembatas rail: TIDAK ADA garis, TIDAK ADA glyph
        // (kecuali edge handle pas sembunyi). Hit tak terlihat
        // buat drag resize + klik dua kali reset. ---
        let rcx = 12.0 + rail_w;
        let r = rect(rcx - 10.0, top, rcx + 10.0, bottom);
        if self.layout_hidden {
            // Batch 14 (port Space): strip/chevron tepi kiri
            // DIHAPUS TOTAL (0 referensi visual tersisa) —
            // Space tidak punya chevron/tab di tepi rail;
            // sidebar dibuka dari toggle di topbar. Yang
            // tersisa cuma hit tak terlihat di pembatas
            // (drag resize + klik = buka, pola lama) supaya
            // drag dari keadaan sembunyi tetap jalan.
            self.hit(r, Action::DividerRail, Some(self.tr(T::DividerTipRail)));
        } else {
            self.hit(r, Action::DividerRail, Some(self.tr(T::DividerTipRail2)));
            // Batch 14 (port Space): strip setinggi penuh +
            // chevron › di tepi rail ciut DIHAPUS TOTAL —
            // buka rail dari toggle di topbar. Hit pembatas
            // tak terlihat di atas tetap jalan (klik tanpa
            // geser = lebarkan rail, geser = atur lebar).
        }
        // --- Pembatas Now Playing: TIDAK ADA garis, TIDAK ADA
        // grip (v0.1.43, lihat komentar fn di atas). Hit tak
        // terlihat buat drag resize + klik dua kali reset. ---
        if right_w > 0.0 {
            let cx = w - right_w - 4.0;
            let r = rect(cx - 6.0, top, cx + 6.0, bottom);
            self.hit(r, Action::DividerNow, Some(self.tr(T::DividerTipNp)));
        }
    }

    /// Panel antrean penuh (queue): lagu sekarang + berikutnya,
    /// klik = lompat putar. Overlay kanan di atas panel.
    /// Popup update desktop (v0.1.45): pola draw::floating yang
    /// sudah ada (backdrop + klik luar/Esc tutup), BUKAN dialog
    /// abu-abu Windows. Panel tengah: versi terinstall vs live,
    /// notes, peringatan musik berhenti sebentar, tombol
    /// "Update sekarang" + "Nanti".
    fn draw_update_popup(&mut self, w: f32, ch: f32) {
        let Some(manifest) = self.update_manifest.clone() else {
            return;
        };
        let pw = 520.0f32.min(w - 32.0);
        let notes_h = if manifest.notes.trim().is_empty() {
            0.0
        } else {
            54.0
        };
        let ph = 166.0 + notes_h;
        let r = rect(
            (w - pw) / 2.0,
            (ch - ph) / 2.0,
            (w + pw) / 2.0,
            (ch + ph) / 2.0,
        );
        self.floating(w, ch, r, Action::UpdatePopupClose);
        self.rr(
            r,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)),
        );
        unsafe {
            let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: RADIUS_LG * self.radius_factor,
                    radiusY: RADIUS_LG * self.radius_factor,
                },
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.35)),
                1.2,
                None,
            );
        }
        self.text(
            &format!("Update Oasis {}", manifest.version_name),
            &self.f15bc.clone(),
            rect(r.left + PAD, r.top + 14.0, r.right - 56.0, r.top + 42.0),
            &self.ink(1.0),
        );
        self.icon_btn(
            r.right - 28.0,
            r.top + 28.0,
            36.0,
            "x",
            18.0,
            color(INK().0, INK().1, INK().2, 0.9),
            Action::UpdatePopupClose,
            self.tr(T::Close),
        );
        self.text(
            &oasis::locale::tr2(
                self.ui_lang,
                T::UpdateAvailable,
                &(env!("CARGO_PKG_VERSION")),
                &(manifest.version_name),
            ),
            &self.f12c.clone(),
            rect(r.left + PAD, r.top + 46.0, r.right - PAD, r.top + 68.0),
            &self.dim(1.0),
        );
        if !manifest.notes.trim().is_empty() {
            self.text(
                &manifest.notes,
                &self.f12cwrap.clone(),
                rect(
                    r.left + PAD + 8.0,
                    r.top + 72.0,
                    r.right - PAD - 8.0,
                    r.top + 72.0 + notes_h,
                ),
                &self.dim(1.0),
            );
        }
        let warn_y = r.top + 72.0 + notes_h;
        self.text(
            self.tr(T::UpdateRestartNote),
            &self.f12c.clone(),
            rect(r.left + PAD, warn_y, r.right - PAD, warn_y + 22.0),
            &self.dim(0.8),
        );
        let bw1 = self.pill_w(false, self.tr(T::UpdateNow));
        let bw2 = self.pill_w(false, "Nanti");
        let total = bw1 + 12.0 + bw2;
        let bx = (r.left + r.right - total) / 2.0;
        let by = r.bottom - 56.0;
        self.pill_btn(
            rect(bx, by, bx + bw1, by + 40.0),
            None,
            self.tr(T::UpdateNow),
            color(SAND().0, SAND().1, SAND().2, 1.0),
            on_fill_c(SAND(), 1.0),
            Action::UpdateNow,
        );
        self.pill_btn(
            rect(bx + bw1 + 12.0, by, bx + bw1 + 12.0 + bw2, by + 40.0),
            None,
            "Nanti",
            color(CARD().0, CARD().1, CARD().2, 1.0),
            color(INK().0, INK().1, INK().2, 1.0),
            Action::UpdateLater,
        );
    }

    fn draw_more_menu(&mut self, w: f32, ch: f32) {
        // Batch 14 (port Space): isi menu titik-tiga = kontrol
        // player bar yang masuk menu di lebar ini + Sleep
        // timer + Mini player. Urutan seksi Kontrol persis
        // Space: Suka -> Tambah ke playlist -> Antrean ->
        // Lirik -> Mini player -> Fullscreen, lalu slider
        // volume (kalau masuk menu), lalu Sleep timer.
        // Kontrol yang masih tampil di bar TIDAK ada di menu
        // (bukan duplikat — aturan batch 3/5 dulu cuma berlaku
        // pas kontrolnya memang ada di bar).
        let bar = oasis::nowbar_row(w);
        let liked = self
            .current_track()
            .as_ref()
            .map_or(false, |t| self.is_liked(t));
        let like_icon: &'static str = if liked { "heart-fill" } else { "heart-outline" };
        let mut rows: Vec<(&'static str, &'static str, Action)> = Vec::new();
        if !bar.show_like {
            rows.push((like_icon, self.tr(T::Like), Action::LikeCurrent));
        }
        if !bar.show_add {
            rows.push(("list-plus", self.tr(T::AddToPlaylist), Action::AddCurrent));
        }
        if !bar.show_queue {
            rows.push(("list-music", self.tr(T::Queue), Action::QueueToggle));
        }
        if !bar.show_lyrics {
            rows.push(("quote", self.tr(T::Lyrics), Action::LyricsToggle));
        }
        rows.push((
            "picture-in-picture-2",
            self.tr(T::MiniPlayer),
            Action::MiniToggle,
        ));
        if !bar.show_fs {
            rows.push(("maximize", self.tr(T::Fullscreen), Action::FullscreenToggle));
        }
        // Slider volume masuk menu (Space: slider jadi di
        // dalam menu) — baris khusus, digambar sebagai
        // track + thumb, hit Action::Volume.
        let show_vol_slider = bar.slider_left >= bar.slider_right;
        if show_vol_slider {
            rows.push(("volume-2", self.tr(T::Volume), Action::Volume));
        }
        rows.push(("moon", "Sleep timer", Action::SleepMenu));
        let mw = 240.0;
        let mh = oasis::more_menu_h(rows.len());
        let r = rect(
            w - mw - 16.0,
            ch - NOWBAR_H - 16.0 - mh,
            w - 16.0,
            ch - NOWBAR_H - 16.0,
        );
        self.floating(w, ch, r, Action::MoreMenu);
        self.rr(
            r,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)),
        );
        unsafe {
            let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: RADIUS_LG * self.radius_factor,
                    radiusY: RADIUS_LG * self.radius_factor,
                },
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.35)),
                1.2,
                None,
            );
        }
        for (i, (icon, label, action)) in rows.iter().enumerate() {
            let row = rect(
                r.left + 4.0,
                r.top + 4.0 + i as f32 * 44.0,
                r.right - 4.0,
                r.top + 4.0 + (i as f32 + 1.0) * 44.0,
            );
            if self.hov(row) {
                self.rr(
                    row,
                    RADIUS_SM,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.12)),
                );
            }
            let active = (*action == Action::QueueToggle && self.queue_open)
                || (*action == Action::SleepMenu && self.sleep_until.is_some())
                || (*action == Action::LikeCurrent && liked)
                || (*action == Action::MiniToggle && self.mini_flyout);
            let c = if active {
                color(SAND().0, SAND().1, SAND().2, 1.0)
            } else {
                color(INK().0, INK().1, INK().2, 0.92)
            };
            if *action == Action::Volume {
                // Baris slider volume di dalam menu.
                self.icon_hover_at(
                    "volume-2",
                    "volume-2",
                    row.left + 24.0,
                    (row.top + row.bottom) / 2.0,
                    20.0,
                    c,
                    1.0,
                    1.0,
                    1.0,
                    self.hov(row),
                );
                let vol = rect(
                    row.left + 48.0,
                    (row.top + row.bottom) / 2.0 - 6.0,
                    row.right - 12.0,
                    (row.top + row.bottom) / 2.0 + 6.0,
                );
                self.rr(
                    rect(vol.left, vol.top + 4.0, vol.right, vol.top + 8.0),
                    2.0,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.20)),
                );
                self.rr(
                    rect(
                        vol.left,
                        vol.top + 4.0,
                        vol.left + (vol.right - vol.left) * self.volume,
                        vol.top + 8.0,
                    ),
                    2.0,
                    &self.ink(0.95),
                );
                self.circle(
                    vol.left + (vol.right - vol.left) * self.volume,
                    vol.top + 6.0,
                    6.0,
                    &self.ink(1.0),
                );
                self.hit(vol, Action::Volume, Some(self.tr(T::Volume)));
                continue;
            }
            // Batch 13 W2: moon menu Sleep timer goyang
            // rotate situs; picture-in-picture-2 diam.
            self.icon_hover_at(
                icon,
                icon,
                row.left + 24.0,
                (row.top + row.bottom) / 2.0,
                20.0,
                c,
                1.0,
                1.0,
                1.0,
                self.hov(row),
            );
            self.text(
                label,
                &self.f13.clone(),
                rect(row.left + 48.0, row.top, row.right - 12.0, row.bottom),
                &self.brush(c),
            );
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
        self.rr(
            r,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)),
        );
        unsafe {
            let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: RADIUS_LG * self.radius_factor,
                    radiusY: RADIUS_LG * self.radius_factor,
                },
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.35)),
                1.2,
                None,
            );
        }
        self.icon(
            "volume-2",
            r.left + 28.0,
            r.top + 26.0,
            18.0,
            color(SAND().0, SAND().1, SAND().2, 1.0),
        );
        self.text(
            "Output suara",
            &self.f13b.clone(),
            rect(r.left + 46.0, r.top + 10.0, r.right - 12.0, r.top + 42.0),
            &self.ink(1.0),
        );
        // Baris 0: default sistem. Berikutnya device nyata.
        for i in 0..rows {
            let row = rect(
                r.left + 8.0,
                r.top + 52.0 + i as f32 * 44.0,
                r.right - 8.0,
                r.top + 52.0 + (i as f32 + 1.0) * 44.0,
            );
            let (label, sub, active, pick) = if i == 0 {
                (
                    "Default sistem".to_string(),
                    "Ikut pengaturan Windows".to_string(),
                    self.audio_output.is_none(),
                    -1i32,
                )
            } else {
                let d = &devices[i - 1];
                (
                    d.name.clone(),
                    if d.is_default {
                        "Default Windows sekarang".into()
                    } else {
                        String::new()
                    },
                    self.audio_output.as_deref() == Some(d.id.as_str()),
                    (i - 1) as i32,
                )
            };
            if self.hov(row) || active {
                self.rr(
                    row,
                    RADIUS_SM,
                    &self.brush(color(
                        TURQ().0,
                        TURQ().1,
                        TURQ().2,
                        if active { 0.16 } else { 0.10 },
                    )),
                );
            }
            if active {
                // Batch 13 W2: check menu output audio = pop
                // scale 0.5->1 + fade (SEBAGIAN situs).
                self.icon_hover_at(
                    "check",
                    "check",
                    row.left + 22.0,
                    (row.top + row.bottom) / 2.0,
                    16.0,
                    color(SAND().0, SAND().1, SAND().2, 1.0),
                    1.0,
                    1.0,
                    1.0,
                    self.hov(row),
                );
            }
            self.text(
                &label,
                &self.f13.clone(),
                rect(
                    row.left + 44.0,
                    row.top + 4.0,
                    row.right - 12.0,
                    row.top + 26.0,
                ),
                &self.ink(0.95),
            );
            if !sub.is_empty() {
                self.text(
                    &sub,
                    &self.f12.clone(),
                    rect(
                        row.left + 44.0,
                        row.top + 24.0,
                        row.right - 12.0,
                        row.bottom - 2.0,
                    ),
                    &self.dim(1.0),
                );
            }
            self.hit(row, Action::OutputPick(pick), None);
        }
        if devices.is_empty() {
            self.text(
                self.tr(T::NoOutputDevices),
                &self.f12.clone(),
                rect(
                    r.left + 16.0,
                    r.bottom - 30.0,
                    r.right - 12.0,
                    r.bottom - 6.0,
                ),
                &self.dim(1.0),
            );
        }
    }

    /// Menu sleep timer di atas player bar kanan.
    fn draw_sleep_menu(&mut self, w: f32, ch: f32) {
        let opts: [(u16, String); 5] = [
            (0, self.tr(T::Off).to_string()),
            (15, oasis::locale::tr1(self.ui_lang, T::SleepMinutes, &(15))),
            (30, oasis::locale::tr1(self.ui_lang, T::SleepMinutes, &(30))),
            (45, oasis::locale::tr1(self.ui_lang, T::SleepMinutes, &(45))),
            (60, oasis::locale::tr1(self.ui_lang, T::SleepMinutes, &(60))),
        ];
        let mw = 200.0;
        let mh = 44.0 + opts.len() as f32 * 40.0 + 8.0;
        let r = rect(
            w - mw - 16.0,
            ch - NOWBAR_H - 16.0 - mh,
            w - 16.0,
            ch - NOWBAR_H - 16.0,
        );
        self.floating(w, ch, r, Action::SleepMenu);
        self.rr(
            r,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)),
        );
        unsafe {
            let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: RADIUS_LG * self.radius_factor,
                    radiusY: RADIUS_LG * self.radius_factor,
                },
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.35)),
                1.2,
                None,
            );
        }
        // Batch 13 W2: moon sleep timer goyang rotate
        // situs ([0,-10,10,-5,5,0], 1200ms, easeInOut).
        self.icon_hover_at(
            "moon",
            "moon",
            r.left + 28.0,
            r.top + 24.0,
            18.0,
            color(SAND().0, SAND().1, SAND().2, 1.0),
            1.0,
            1.0,
            1.0,
            self.hov(r),
        );
        self.text(
            "Sleep timer",
            &self.f13b.clone(),
            rect(r.left + 46.0, r.top + 8.0, r.right - 12.0, r.top + 40.0),
            &self.ink(1.0),
        );
        if let Some(until) = self.sleep_until {
            let left = until
                .saturating_duration_since(std::time::Instant::now())
                .as_secs();
            self.text(
                &oasis::locale::tr2(
                    self.ui_lang,
                    T::SleepRemaining,
                    &(left / 60),
                    &(format!("{:02}", left % 60)),
                ),
                &self.f12r.clone(),
                rect(r.right - 76.0, r.top + 8.0, r.right - 14.0, r.top + 40.0),
                &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
            );
        }
        for (i, (min, label)) in opts.iter().enumerate() {
            let row = rect(
                r.left + 8.0,
                r.top + 44.0 + i as f32 * 40.0,
                r.right - 8.0,
                r.top + 82.0 + i as f32 * 40.0,
            );
            if self.hov(row) {
                self.rr(
                    row,
                    RADIUS_SM,
                    &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.12)),
                );
            }
            self.text(
                label,
                &self.f13.clone(),
                rect(row.left + 14.0, row.top, row.right - 14.0, row.bottom),
                &self.ink(0.95),
            );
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
    fn wavy_ring(
        &mut self,
        cx: f32,
        cy: f32,
        base: f32,
        phase: f32,
        seed: f32,
        col: D2D1_COLOR_F,
        width: f32,
    ) {
        use windows::Win32::Graphics::Direct2D::Common::{
            D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED,
        };
        let amp = 3.0 + phase * 7.0;
        let pt = |t: f32| {
            let r = base
                + amp
                    * (0.55 * (3.0 * t + seed + phase * 6.283).sin()
                        + 0.30 * (5.0 * t - seed * 1.3 - phase * 4.0).sin()
                        + 0.15 * (8.0 * t + seed * 2.1 + phase * 9.0).sin());
            D2D_POINT_2F {
                x: cx + r * t.cos(),
                y: cy + r * t.sin(),
            }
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
                    self.target
                        .DrawGeometry(&geom, &self.brush(col), width, None);
                }
            }
        }
    }

    fn draw_fullscreen(&mut self, w: f32, ch: f32) {
        let full = rect(0.0, -TITLEBAR_H, w, ch);
        let fs_col = self
            .current_track()
            .and_then(|t| {
                self.cover_colors
                    .iter()
                    .find(|(k, _)| k == &t.key())
                    .map(|(_, c)| *c)
            })
            .unwrap_or(PANEL());
        self.fill(
            full,
            &self.brush(color(
                fs_col.0 * 0.55,
                fs_col.1 * 0.55,
                fs_col.2 * 0.55,
                1.0,
            )),
        );
        if self.np_mode == 3 {
            // Video: MV samar belum decode di desktop; latar
            // cover samar + status jujur, bukan MV palsu.
            if let Some(bmp) = &self.cover_bmp {
                self.cover_fill(bmp, full, 0.20);
            }
            self.fill(full, &self.brush(color(BG().0, BG().1, BG().2, 0.55)));
        }
        self.grad_diag(
            full,
            0.0,
            (0.0, ch),
            (w, -TITLEBAR_H),
            &[(0.0, fs_col, 0.55), (0.55, BG(), 0.0), (1.0, TURQ(), 0.10)],
        );
        self.glow_corner(full, 0.0, w, -TITLEBAR_H, w * 0.5, TURQ(), 0.14);
        let track = self.current_track();
        let (title, artist) = match &track {
            Some(t) => (t.title.clone(), t.artist.clone()),
            None => (
                self.tr(T::FlyoutNoSong).into(),
                self.tr(T::PickFromHome).into(),
            ),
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
        // Batch 12 W1: mode Poster (4) juga tanpa vinyl —
        // cover-nya digambar kotak besar di tengah (blok
        // Poster di bawah), bukan lingkaran.
        let show_vinyl = self.np_mode != 2 && self.np_mode != 4;
        // Judul/artis/lirik/kontrol fullscreen ADAPTIF: latar =
        // warna cover digelapkan 0.55 (bukan PANEL/BG theme) ->
        // cover gelap = INK gelap tidak terbaca di theme apa pun.
        // on_fill_c pilih terang/gelap dari latar itu. Didefinisi
        // di sini (luar if show_vinyl) biar cabang else + lirik +
        // kontrol di bawah juga bisa pakai.
        let fs_bg = (fs_col.0 * 0.55, fs_col.1 * 0.55, fs_col.2 * 0.55);
        let fs_ink = on_fill_c(fs_bg, 1.0);
        let fs_dim = on_fill_c(fs_bg, 0.78);
        let ripple_live = show_vinyl && !self.reduced_motion && self.playing;
        if show_vinyl {
            for i in 0..3 {
                let (base, a, seed) = if ripple_live {
                    let phase = (self.vinyl_ripple + i as f32 / 3.0) % 1.0;
                    (rad + 12.0 + phase * 58.0, (1.0 - phase) * 0.38, phase)
                } else {
                    (
                        rad + 18.0 + i as f32 * 16.0,
                        [0.10, 0.16, 0.24][i],
                        i as f32 / 3.0,
                    )
                };
                self.wavy_ring(
                    cx,
                    cy,
                    base,
                    seed,
                    i as f32 * 1.7,
                    color(TURQ().0, TURQ().1, TURQ().2, a),
                    1.8,
                );
            }
            self.circle(
                cx,
                cy,
                rad + 6.0,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
            );
            // Cover + alur vinyl + penanda pasir berputar bareng
            // (transform rotasi di pusat vinyl). Clip lingkaran
            // tetap diam, isinya yang muter.
            let spin = if self.reduced_motion {
                0.0
            } else {
                self.vinyl_angle
            };
            unsafe {
                // Rotasi di koordinat konten: offset titlebar
                // (M32) wajib dipertahankan, identity polos
                // menggeser semua gambar sesudah vinyl naik 40px.
                // D2D1MakeRotateMatrix angle = DERAJAT, bukan
                // radian (bug 21:22 WIB: to_radians bikin vinyl
                // cuma goyang 0-6,28 derajat, tidak muter 360).
                let mut m = windows::Foundation::Numerics::Matrix3x2::rotation(spin, cx, cy);
                m.M32 += TITLEBAR_H;
                self.target.SetTransform(&m);
            }
            match &self.cover_bmp {
                Some(bmp) => {
                    // Clip lingkaran vinyl.
                    let clipped = {
                        use windows::Win32::Graphics::Direct2D::{
                            D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_LAYER_OPTIONS_NONE,
                            D2D1_LAYER_PARAMETERS,
                        };
                        unsafe {
                            match self.factory.CreateEllipseGeometry(&D2D1_ELLIPSE {
                                point: windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F {
                                    x: cx,
                                    y: cy,
                                },
                                radiusX: rad,
                                radiusY: rad,
                            }) {
                                Ok(geom) => {
                                    match self.target.CreateLayer(None) {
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
                                    }
                                }
                                Err(_) => false,
                            }
                        }
                    };
                    self.cover_fill(bmp, rect(cx - rad, cy - rad, cx + rad, cy + rad), 1.0);
                    if clipped {
                        unsafe { self.target.PopLayer() };
                    }
                }
                None => self.icon(
                    "music",
                    cx,
                    cy,
                    64.0,
                    color(TURQ().0, TURQ().1, TURQ().2, 0.8),
                ),
            }
            // Alur vinyl + penanda pasir di tepi: ikut berputar,
            // jadi putarannya kebaca walau cover-nya simetris.
            for gr in [0.55, 0.72, 0.88] {
                unsafe {
                    self.target.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F { x: cx, y: cy },
                            radiusX: rad * gr,
                            radiusY: rad * gr,
                        },
                        &self.brush(color(BG().0, BG().1, BG().2, 0.28)),
                        1.2,
                        None,
                    );
                }
            }
            self.circle(
                cx + rad * 0.88,
                cy,
                5.0,
                &self.brush(color(SAND().0, SAND().1, SAND().2, 0.95)),
            );
            unsafe {
                self.target
                    .SetTransform(&windows::Foundation::Numerics::Matrix3x2 {
                        M11: 1.0,
                        M12: 0.0,
                        M21: 0.0,
                        M22: 1.0,
                        M31: 0.0,
                        M32: TITLEBAR_H,
                    });
            }
            self.circle(
                cx,
                cy,
                14.0,
                &self.brush(color(BG().0, BG().1, BG().2, 1.0)),
            );
            self.circle(
                cx,
                cy,
                5.0,
                &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)),
            );
            self.text(
                &title,
                &self.f15bc.clone(),
                rect(
                    cx - rad - 40.0,
                    cy + rad + 34.0,
                    cx + rad + 40.0,
                    cy + rad + 66.0,
                ),
                &self.brush(fs_ink),
            );
            self.text(
                &artist,
                &self.f12c.clone(),
                rect(
                    cx - rad - 40.0,
                    cy + rad + 66.0,
                    cx + rad + 40.0,
                    cy + rad + 92.0,
                ),
                &self.brush(fs_dim),
            );
        } else if self.np_mode != 4 {
            // Judul/artis kecil di atas (mode Lirik). Mode
            // Poster menggambar judul gedenya sendiri di
            // bawah, jadi cabang ini dilewati buat mode 4.
            self.text(
                &title,
                &self.f15bc.clone(),
                rect(w * 0.2, 56.0, w * 0.8, 88.0),
                &self.brush(fs_ink),
            );
            self.text(
                &artist,
                &self.f12c.clone(),
                rect(w * 0.2, 88.0, w * 0.8, 112.0),
                &self.brush(fs_dim),
            );
        }
        // Poster (batch 12, W1): cover gede di tengah +
        // judul gede + artis, minimal — tanpa vinyl, tanpa
        // lirik. Seek/kontrol/volume di bawah tetap jalan
        // (digambar sesudah blok ini, sama kayak mode lain).
        if self.np_mode == 4 {
            let (ct, side, tt, at) = oasis::poster_layout(w, ch);
            let cov = rect((w - side) / 2.0, ct, (w + side) / 2.0, ct + side);
            self.rr(
                cov,
                RADIUS,
                &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
            );
            match &self.cover_bmp {
                Some(bmp) => self.cover_rounded(bmp, cov, 1.0, RADIUS),
                None => self.icon(
                    "music",
                    (cov.left + cov.right) / 2.0,
                    (cov.top + cov.bottom) / 2.0,
                    64.0,
                    color(TURQ().0, TURQ().1, TURQ().2, 0.8),
                ),
            }
            self.text(
                &title,
                &self.f28bcwrap.clone(),
                rect(16.0, tt, w - 16.0, tt + 40.0),
                &self.brush(fs_ink),
            );
            self.text(
                &artist,
                &self.f15bc.clone(),
                rect(16.0, at, w - 16.0, at + 28.0),
                &self.brush(fs_dim),
            );
        }
        // Kanan: lirik gede, baris aktif center + middle.
        let (lx, lw) = if self.np_mode == 2 {
            (w * 0.16, w * 0.68)
        } else {
            (w * 0.50, w * 0.46)
        };
        let mid_y = ch * 0.44;
        match &self.lyrics {
            _ if self.np_mode == 1 || self.np_mode == 4 => {}
            Some(l) if !l.lines.is_empty() => {
                let active = oasis::lrc::active_line(&l.lines, self.pos_sec).unwrap_or(0);
                // Slot melebar kalau terjemahan tampil biar
                // baris terjemahan di bawah asli tidak nabrak
                // baris berikut; grup aktif tetap center+middle.
                let has_trans = self.lyric_translate && self.translation.is_some();
                let slot = if has_trans { 84.0 } else { 64.0 };
                for d in -3i32..=3 {
                    let i = active as i32 + d;
                    if i < 0 || i as usize >= l.lines.len() {
                        continue;
                    }
                    let text = &l.lines[i as usize].text;
                    let shown_owned = if self.romanization {
                        oasis::romanize::romanize(text)
                    } else {
                        text.clone()
                    };
                    let shown = if shown_owned.is_empty() {
                        "♪"
                    } else {
                        shown_owned.as_str()
                    };
                    let trans = self.translation_line(i as usize).map(|s| s.to_string());
                    let show_trans = oasis::translate::show_line(text, trans.as_deref());
                    let y = mid_y + d as f32 * slot - slot / 2.0;
                    if d == 0 {
                        let hl_w = (self.text_w(shown, &self.f28bcwrap.clone()) + 48.0).min(lw);
                        let rows = (self.text_w(shown, &self.f28bcwrap.clone())
                            / (lw - 48.0).max(80.0))
                        .ceil()
                        .clamp(1.0, 3.0);
                        let pill_h = rows * 34.0 + 16.0;
                        let group_h = pill_h + if show_trans { 28.0 } else { 0.0 };
                        let pill_y = mid_y - group_h / 2.0;
                        let hl = rect(
                            lx + (lw - hl_w) / 2.0,
                            pill_y,
                            lx + (lw + hl_w) / 2.0,
                            pill_y + pill_h,
                        );
                        if self.lyrics_highlight == 0 {
                            self.rr(
                                hl,
                                RADIUS,
                                &self.brush(color(SAND().0, SAND().1, SAND().2, 0.14)),
                            );
                        }
                        let brush = if self.lyrics_highlight == 2 {
                            self.brush(color(fs_ink.r, fs_ink.g, fs_ink.b, 0.85))
                        } else {
                            self.brush(color(SAND().0, SAND().1, SAND().2, 1.0))
                        };
                        self.text(
                            shown,
                            &self.f28bcwrap.clone(),
                            rect(lx, pill_y + 8.0, lx + lw, pill_y + pill_h - 8.0),
                            &brush,
                        );
                        if show_trans {
                            self.text(
                                trans.as_deref().unwrap_or(""),
                                &self.f14cwrap.clone(),
                                rect(lx, pill_y + pill_h + 2.0, lx + lw, pill_y + pill_h + 28.0),
                                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
                            );
                        }
                    } else {
                        let a = 0.75 - (d.abs() as f32) * 0.18;
                        let orig_h = if show_trans { slot - 26.0 } else { slot };
                        self.text(
                            shown,
                            &self.f18cwrap.clone(),
                            rect(lx, y + 6.0, lx + lw, y + orig_h - 2.0),
                            &self.brush(color(fs_ink.r, fs_ink.g, fs_ink.b, a.max(0.2) * 0.75)),
                        );
                        if show_trans {
                            self.text(
                                trans.as_deref().unwrap_or(""),
                                &self.f12cwrap.clone(),
                                rect(lx, y + slot - 26.0, lx + lw, y + slot),
                                &self.brush(color(0.37, 0.49, 0.52, 1.0)),
                            );
                        }
                    }
                }
            }
            _ => {
                self.text(
                    self.tr(T::LyricsNotFoundSong),
                    &self.f18cwrap.clone(),
                    rect(lx, mid_y - 24.0, lx + lw, mid_y + 24.0),
                    &self.brush(fs_dim),
                );
            }
        }
        // Bawah: seek + kontrol + volume satu grup tengah.
        let by = ch - 92.0;
        let dur = self.duration();
        let seek = rect(w * 0.18, by, w * 0.82, by + 14.0);
        let ratio = if dur > 0.0 {
            (self.pos_sec / dur).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        self.draw_seek(
            rect(seek.left, seek.top - 10.0, seek.right, seek.bottom + 10.0),
            ratio,
        );
        // v0.1.49: hit setinggi visual (by-8..by+22, garis
        // playhead fix24 di cy by+7 + pita sampai by-10) — hit lama cuma
        // 14px (by..by+14), klik tepi track meleset. Kontrol
        // mulai by+22, didaftar sesudah seek = menang di
        // garis batas itu. Gaya tetap, Garis 1 kapsul 4px.
        self.hit(
            rect(seek.left, by - 8.0, seek.right, by + 22.0),
            Action::Seek,
            None,
        );
        self.text(
            &oasis::fmt_dur(self.pos_sec),
            &self.f11.clone(),
            rect(
                seek.left - 52.0,
                seek.top - 2.0,
                seek.left - 8.0,
                seek.bottom + 2.0,
            ),
            &self.brush(fs_dim),
        );
        self.text(
            &oasis::fmt_dur(dur),
            &self.f11.clone(),
            rect(
                seek.right + 8.0,
                seek.top - 2.0,
                seek.right + 52.0,
                seek.bottom + 2.0,
            ),
            &self.brush(fs_dim),
        );
        let ccx = w / 2.0;
        let ccy = by + 44.0;
        self.icon_btn(
            ccx - 112.0,
            ccy,
            40.0,
            "shuffle",
            22.0,
            if self.queue.shuffle {
                color(TURQ().0, TURQ().1, TURQ().2, 1.0)
            } else {
                color(fs_dim.r, fs_dim.g, fs_dim.b, 1.0)
            },
            Action::Shuffle,
            "Shuffle",
        );
        // fix16: prev/next pakai icon_btn_slide (iaSlide
        // Space .5s pas diklik).
        self.icon_btn_slide(
            ccx - 60.0,
            ccy,
            44.0,
            "skip-back",
            26.0,
            color(fs_ink.r, fs_ink.g, fs_ink.b, 1.0),
            Action::Prev,
            "Sebelumnya",
            false,
        );
        // Play TANPA lingkaran (v0.1.54, Mr Wan 04:28 WIB) —
        // ikon 32px fs_ink langsung, hover wash icon_btn.
        // v0.1.56 fix batch 11 W2: morph play<->pause.
        self.icon_btn_play(
            ccx,
            ccy,
            56.0,
            32.0,
            color(fs_ink.r, fs_ink.g, fs_ink.b, 1.0),
        );
        self.icon_btn_slide(
            ccx + 60.0,
            ccy,
            44.0,
            "skip-forward",
            26.0,
            color(fs_ink.r, fs_ink.g, fs_ink.b, 1.0),
            Action::Next,
            "Berikutnya",
            true,
        );
        // Repeat-one (v0.1.42): ikon repeat-1 Lucide
        // sendiri, angka "1" polos di tengah, TANPA lingkaran.
        // Fullscreen sebelumnya tidak punya penanda "1".
        self.icon_btn(
            ccx + 112.0,
            ccy,
            40.0,
            self.queue.repeat.icon(),
            22.0,
            if self.queue.repeat != Repeat::Off {
                color(TURQ().0, TURQ().1, TURQ().2, 1.0)
            } else {
                color(fs_dim.r, fs_dim.g, fs_dim.b, 1.0)
            },
            Action::Repeat,
            "Repeat",
        );
        // Volume kanan bawah.
        // fix16: tombol mute pakai icon_btn_vol (pop iaVol
        // Space .55s pas diklik).
        let vol = rect(w - 190.0, ccy - 6.0, w - 64.0, ccy + 6.0);
        self.icon_btn_vol(
            w - 216.0,
            ccy,
            36.0,
            if self.volume <= 0.01 {
                "volume-x"
            } else {
                "volume-2"
            },
            20.0,
            color(fs_ink.r, fs_ink.g, fs_ink.b, 1.0),
            Action::Mute,
            self.tr(T::Volume),
        );
        self.rr(
            rect(vol.left, vol.top + 4.0, vol.right, vol.top + 8.0),
            2.0,
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.20)),
        );
        self.rr(
            rect(
                vol.left,
                vol.top + 4.0,
                vol.left + (vol.right - vol.left) * self.volume,
                vol.top + 8.0,
            ),
            2.0,
            &self.ink(0.95),
        );
        self.circle(
            vol.left + (vol.right - vol.left) * self.volume,
            vol.top + 6.0,
            6.0,
            &self.ink(1.0),
        );
        self.hit(vol, Action::Volume, None);
        self.icon_btn(
            w - 36.0,
            8.0,
            40.0,
            "x",
            20.0,
            color(fs_ink.r, fs_ink.g, fs_ink.b, 0.9),
            Action::FullscreenToggle,
            "Keluar fullscreen (Esc)",
        );
        // Dropdown mode Both/Cover/Lirik/Video/Poster (bukan pill).
        // Batch 12, W1: + Poster.
        let modes = ["Both", "Cover", self.tr(T::Lyrics), "Video", "Poster"];
        let dd = rect(20.0, 8.0, 150.0, 48.0);
        self.rr(
            dd,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 0.92)),
        );
        self.text(
            modes[self.np_mode.min(4) as usize],
            &self.f13b.clone(),
            rect(dd.left + 16.0, dd.top, dd.right - 28.0, dd.bottom),
            &self.ink(1.0),
        );
        // 0.1.56 fix batch 4 (ITEM C): ▾ teks ganti ikon
        // Lucide chevron-down (tofu di Wine).
        // Batch 13 W2: chevron dropdown mode fullscreen
        // turun 2px situs.
        self.icon_hover_at(
            "chevron-down",
            "chevron-down",
            dd.right - 16.0,
            (dd.top + dd.bottom) / 2.0,
            16.0,
            color(TURQ().0, TURQ().1, TURQ().2, 1.0),
            1.0,
            1.0,
            1.0,
            self.hov(dd),
        );
        self.hit(dd, Action::NpMenu, Some(self.tr(T::ViewModeTip)));
        // Pill bahasa terjemahan di samping dropdown mode
        // (kontrol cepat APK v28, layout desktop tetap).
        self.draw_translate_pill(158.0, 10.0);
        if !self.translation_status.is_empty() && self.np_mode != 3 {
            let st = self.translation_status.clone();
            self.text(
                &st,
                &self.f12c.clone(),
                rect(w * 0.32, 14.0, w * 0.72, 42.0),
                &self.brush(fs_dim),
            );
        }
        if self.np_menu {
            let panel = rect(20.0, 54.0, 190.0, 54.0 + 5.0 * 44.0 + 12.0);
            // Backdrop auto-hide klik luar (audit batch 32:
            // menu mode batch 31 stay kebuka klik luar).
            self.floating(w, ch, panel, Action::NpMenu);
            self.rr(
                panel,
                RADIUS_LG,
                &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)),
            );
            for (i, m) in modes.iter().enumerate() {
                let r = rect(
                    panel.left + 6.0,
                    panel.top + 6.0 + i as f32 * 44.0,
                    panel.right - 6.0,
                    panel.top + 50.0 + i as f32 * 44.0,
                );
                // v0.1.43: aktif TANPA blok (sama kayak nav rail) —
                // centang pasir + label turquoise; hover 0.08 hanya
                // pas tidak aktif.
                let active = i as u8 == self.np_mode;
                if active {
                    // Batch 13 W2: check dropdown mode NP = pop
                    // scale 0.5->1 + fade (SEBAGIAN situs).
                    self.icon_hover_at(
                        "check",
                        "check",
                        r.right - 20.0,
                        (r.top + r.bottom) / 2.0,
                        16.0,
                        color(SAND().0, SAND().1, SAND().2, 1.0),
                        1.0,
                        1.0,
                        1.0,
                        self.hov(r),
                    );
                } else if self.hov(r) {
                    self.rr(
                        r,
                        RADIUS,
                        &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.08)),
                    );
                }
                self.text(
                    m,
                    &self.f13b.clone(),
                    rect(r.left + 14.0, r.top, r.right - 36.0, r.bottom),
                    &self.brush(if active {
                        color(TURQ().0, TURQ().1, TURQ().2, 1.0)
                    } else {
                        color(INK().0, INK().1, INK().2, 1.0)
                    }),
                );
                self.hit(r, Action::NpMode(i as u8), None);
            }
        }
        if self.np_mode == 3 && !self.mv_status.is_empty() {
            self.text(
                &self.mv_status.clone(),
                &self.f12c.clone(),
                rect(w * 0.2, 14.0, w * 0.8, 42.0),
                &self.brush(fs_dim),
            );
        }
    }

    /// Mini player FLYOUT 400x232 (batch 14, port Space):
    /// panel melayang di atas player bar, pojok kanan bawah
    /// (bottom 84px) — BUKAN lagi window mini terpisah
    /// 460x168. Isi Space: cover 88x88, judul 16px + artis +
    /// album, timeline sendiri + waktu, transport prev / play
    /// besar 54px lingkaran turq / next. Tutup: tombol expand
    /// (maximize) kanan atas, klik luar, atau Esc. TIDAK ADA
    /// tombol X. Koordinat konten (ch = h - TITLEBAR_H).
    /// Batch 14 R1: panel MENEMPEL tepi atas player bar
    /// (bottom = ch - NOWBAR_H, = 84px dari bawah window)
    /// — dulu ada gap 16px, tidak sama kayak Space.
    fn draw_mini_flyout(&mut self, w: f32, ch: f32) {
        let panel = rect(w - 416.0, ch - NOWBAR_H - 232.0, w - 16.0, ch - NOWBAR_H);
        // Backdrop klik-luar nutup + panel Noop swallow
        // (pola floating menu — satu floating saja).
        self.floating(w, ch, panel, Action::MiniToggle);
        self.rr(
            panel,
            RADIUS_LG,
            &self.brush(color(PANEL().0, PANEL().1, PANEL().2, 0.98)),
        );
        unsafe {
            let _ = self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: panel,
                    radiusX: RADIUS_LG * self.radius_factor,
                    radiusY: RADIUS_LG * self.radius_factor,
                },
                &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 0.35)),
                1.2,
                None,
            );
        }
        let track = self.current_track();
        let cov = rect(
            panel.left + 16.0,
            panel.top + 16.0,
            panel.left + 104.0,
            panel.top + 104.0,
        );
        self.rr(
            cov,
            RADIUS,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 1.0)),
        );
        match &self.cover_bmp {
            Some(bmp) => self.cover_rounded(bmp, cov, 1.0, RADIUS),
            None => self.icon(
                "music",
                (cov.left + cov.right) / 2.0,
                (cov.top + cov.bottom) / 2.0,
                36.0,
                color(TURQ().0, TURQ().1, TURQ().2, 0.8),
            ),
        }
        let (title, artist, album) = match &track {
            Some(t) => (t.title.clone(), t.artist.clone(), t.album.clone()),
            None => (
                self.tr(T::FlyoutNoSong).into(),
                "Oasis".into(),
                String::new(),
            ),
        };
        let tx = cov.right + 12.0;
        self.text(
            &title,
            &self.f15b.clone(),
            rect(tx, panel.top + 20.0, panel.right - 56.0, panel.top + 48.0),
            &self.ink(1.0),
        );
        self.text(
            &artist,
            &self.f12.clone(),
            rect(tx, panel.top + 48.0, panel.right - 56.0, panel.top + 72.0),
            &self.dim(1.0),
        );
        if !album.is_empty() {
            self.text(
                &album,
                &self.f12.clone(),
                rect(tx, panel.top + 72.0, panel.right - 56.0, panel.top + 96.0),
                &self.dim(1.0),
            );
        }
        // Tombol expand (maximize) kanan atas = tutup flyout.
        // TIDAK ADA tombol X (Space).
        self.glyph_btn(
            panel.right - 28.0,
            panel.top + 30.0,
            "maximize",
            color(INK().0, INK().1, INK().2, 0.9),
            Action::MiniToggle,
            "Balik ukuran penuh",
        );
        // Timeline sendiri + waktu (bisa di-seek).
        let dur = self.duration();
        let ratio = if dur > 0.0 {
            (self.pos_sec / dur).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let seek = rect(
            panel.left + 16.0,
            panel.top + 128.0,
            panel.right - 16.0,
            panel.top + 140.0,
        );
        self.draw_seek(
            rect(seek.left, seek.top - 6.0, seek.right, seek.bottom + 6.0),
            ratio,
        );
        self.hit(
            rect(seek.left, seek.top - 2.0, seek.right, seek.bottom + 2.0),
            Action::Seek,
            None,
        );
        self.text(
            &format!("{} / {}", oasis::fmt_dur(self.pos_sec), oasis::fmt_dur(dur)),
            &self.f11.clone(),
            rect(
                panel.left + 16.0,
                panel.top + 144.0,
                panel.right - 16.0,
                panel.top + 164.0,
            ),
            &self.dim(1.0),
        );
        // Transport: prev / play 54 lingkaran turq / next.
        // fix16: prev/next pakai icon_btn_slide (iaSlide
        // Space .5s pas diklik).
        let ccx = (panel.left + panel.right) / 2.0;
        let ccy = panel.top + 196.0;
        self.icon_btn_slide(
            ccx - 64.0,
            ccy,
            40.0,
            "skip-back",
            22.0,
            color(INK().0, INK().1, INK().2, 1.0),
            Action::Prev,
            "Sebelumnya",
            false,
        );
        self.circle(
            ccx,
            ccy,
            27.0,
            &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)),
        );
        // v0.1.56 fix batch 11 W2: morph play<->pause.
        // Glyph gelap di atas lingkaran turq (on_fill).
        self.icon_btn_play(ccx, ccy, 54.0, 26.0, on_fill_c(TURQ(), 1.0));
        self.icon_btn_slide(
            ccx + 64.0,
            ccy,
            40.0,
            "skip-forward",
            22.0,
            color(INK().0, INK().1, INK().2, 1.0),
            Action::Next,
            "Berikutnya",
            true,
        );
    }

    fn draw_tooltip(&mut self) {
        let Some(hit) = self
            .hits
            .iter()
            .rev()
            .find(|h| h.tip.is_some() && self.hov_raw(h.r))
        else {
            return;
        };
        let tip = hit.tip.unwrap();
        let tw = self.text_w(tip, &self.f11.clone()) + 16.0;
        // 0.1.56 fix batch 4 (ITEM C): posisi lewat
        // oasis::tooltip_place — di atas hit kalau muat,
        // balik ke BAWAH hit kalau posisi atas masuk zona
        // header atas window (titlebar + 32px pertama
        // konten): tooltip lama selalu di atas, jadi menimpa
        // judul/sapaan/titlebar (akar batch 3). x tetap
        // dijepit di dalam window.
        let (x, y, _below) = oasis::tooltip_place(
            hit.r.top,
            hit.r.bottom,
            tw,
            self.mouse.0,
            self.w,
            self.h,
            TITLEBAR_H,
        );
        let r = rect(x, y, x + tw, y + 24.0);
        self.rr(
            r,
            6.0,
            &self.brush(color(CARD().0, CARD().1, CARD().2, 0.97)),
        );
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
        let Some(bmp) = self.splash_bmp.clone() else {
            return;
        };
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
