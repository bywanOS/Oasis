use super::*;
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ELLIPSE, D2D1_ROUNDED_RECT,
};

impl App {
    fn rr(&self, r: D2D_RECT_F, rad: f32, b: &ID2D1SolidColorBrush) {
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
    fn hov(&self, r: D2D_RECT_F) -> bool {
        self.mouse.0 >= r.left && self.mouse.0 <= r.right && self.mouse.1 >= r.top && self.mouse.1 <= r.bottom
    }
    fn hit(&mut self, r: D2D_RECT_F, action: Action, tip: Option<&'static str>) {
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
            self.rr(r, 8.0, &self.brush(color(1.0, 1.0, 1.0, 0.08)));
        }
        self.icon(icon, cx, cy, icon_size, c);
        self.hit(r, action, Some(tip));
    }

    pub fn draw(&mut self) {
        self.hits.clear();
        let (w, h) = (self.w.max(640.0), self.h.max(420.0));
        unsafe {
            self.target.BeginDraw();
            self.target.Clear(Some(&color(BG.0, BG.1, BG.2, 1.0)));
        }
        self.draw_sidebar(h);
        let main_x = SIDEBAR_W;
        let lyrics_w = if self.lyrics_open { 340.0 } else { 0.0 };
        let list_w = (w - main_x - lyrics_w).max(280.0);
        self.draw_main(main_x, list_w, h);
        if self.lyrics_open {
            self.draw_lyrics(w - lyrics_w, lyrics_w, h);
        }
        self.draw_nowbar(w, h);
        self.draw_tooltip();
        unsafe {
            let _ = self.target.EndDraw(None, None);
        }
    }

    fn draw_sidebar(&mut self, h: f32) {
        self.fill(rect(0.0, 0.0, SIDEBAR_W, h - NOWBAR_H), &self.brush(color(PANEL.0, PANEL.1, PANEL.2, 1.0)));
        self.text("Music Player", &self.f20b.clone(), rect(PAD, 20.0, SIDEBAR_W - PAD, 48.0), &self.ink(1.0));
        self.text("Bywan", &self.f15b.clone(), rect(PAD, 46.0, SIDEBAR_W - PAD, 68.0), &self.brush(color(RED.0, RED.1, RED.2, 1.0)));
        let nav = [
            (Tab::YouTube, "headphones", "YouTube Music", Action::TabYt),
            (Tab::Local, "folder-open", "File Lokal", Action::TabLocal),
        ];
        for (i, (tab, icon, label, action)) in nav.iter().enumerate() {
            let y = 92.0 + i as f32 * 48.0;
            let r = rect(12.0, y, SIDEBAR_W - 12.0, y + 40.0);
            let active = self.tab == *tab;
            if active {
                self.rr(r, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
                self.fill(rect(r.left, r.top + 8.0, r.left + 3.0, r.bottom - 8.0), &self.brush(color(RED.0, RED.1, RED.2, 1.0)));
            } else if self.hov(r) {
                self.rr(r, RADIUS, &self.brush(color(1.0, 1.0, 1.0, 0.05)));
            }
            let c = if active { color(0.96, 0.96, 0.97, 1.0) } else { color(0.64, 0.64, 0.68, 1.0) };
            self.icon(icon, r.left + 24.0, (r.top + r.bottom) / 2.0, 20.0, c);
            self.text(label, &self.f13b.clone(), rect(r.left + 44.0, r.top, r.right - 8.0, r.bottom), &self.brush(c));
            self.hit(r, *action, None);
        }
        // Info antrean + status di bawah sidebar.
        let qy = h - NOWBAR_H - 92.0;
        let qlabel = format!("Antrean: {} lagu", self.queue.len());
        self.icon("list-bullets", PAD + 10.0, qy + 10.0, 18.0, color(0.64, 0.64, 0.68, 1.0));
        self.text(&qlabel, &self.f12.clone(), rect(PAD + 28.0, qy, SIDEBAR_W - PAD, qy + 20.0), &self.dim(1.0));
        // Status wajib wrap: pesan error panjang tidak boleh kepotong
        // jadi "Stream tidak bisa diputar: The f..." (kejadian 2026-12-10).
        self.text(&self.status.clone(), &self.f11wrap.clone(), rect(PAD, qy + 26.0, SIDEBAR_W - PAD, qy + 84.0), &self.dim(0.9));
    }

    fn draw_main(&mut self, x: f32, w: f32, h: f32) {
        let top = PAD;
        match self.tab {
            Tab::YouTube => {
                let box_r = rect(x + PAD, top, x + w - PAD - 52.0, top + 44.0);
                self.rr(box_r, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
                if self.search_focus {
                    unsafe {
                        let _ = self.target.DrawRoundedRectangle(
                            &D2D1_ROUNDED_RECT { rect: box_r, radiusX: RADIUS, radiusY: RADIUS },
                            &self.brush(color(RED.0, RED.1, RED.2, 0.9)),
                            1.4,
                            None,
                        );
                    }
                }
                self.icon("magnifying-glass", box_r.left + 24.0, (box_r.top + box_r.bottom) / 2.0, 20.0, color(0.64, 0.64, 0.68, 1.0));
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
                self.rr(go, RADIUS, &self.brush(color(RED.0, RED.1, RED.2, 1.0)));
                self.icon("magnifying-glass", (go.left + go.right) / 2.0, (go.top + go.bottom) / 2.0, 20.0, color(1.0, 1.0, 1.0, 1.0));
                self.hit(go, Action::SearchGo, Some("Cari"));
            }
            Tab::Local => {
                let label = self
                    .local_folder
                    .clone()
                    .unwrap_or_else(|| "Belum ada folder dipilih".into());
                let box_r = rect(x + PAD, top, x + w - PAD - 104.0, top + 44.0);
                self.rr(box_r, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
                self.icon("folder-open", box_r.left + 24.0, (box_r.top + box_r.bottom) / 2.0, 20.0, color(0.64, 0.64, 0.68, 1.0));
                self.text(&label, &self.f13.clone(), rect(box_r.left + 44.0, box_r.top, box_r.right - 12.0, box_r.bottom), &self.ink(0.95));
                let b1 = rect(box_r.right + 8.0, top, box_r.right + 52.0, top + 44.0);
                self.rr(b1, RADIUS, &self.brush(color(RED.0, RED.1, RED.2, 1.0)));
                self.icon("folder-open", (b1.left + b1.right) / 2.0, (b1.top + b1.bottom) / 2.0, 20.0, color(1.0, 1.0, 1.0, 1.0));
                self.hit(b1, Action::PickFolder, Some("Buka folder"));
                let b2 = rect(b1.right + 8.0, top, x + w - PAD, top + 44.0);
                self.rr(b2, RADIUS, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
                self.icon("plus", (b2.left + b2.right) / 2.0, (b2.top + b2.bottom) / 2.0, 20.0, color(0.96, 0.96, 0.97, 1.0));
                self.hit(b2, Action::PickFiles, Some("Tambah file"));
            }
        }
        // Daftar lagu.
        let list_top = top + 44.0 + GAP;
        let list_bottom = h - NOWBAR_H - 8.0;
        let track_count = match self.tab {
            Tab::YouTube => self.yt_results.len(),
            Tab::Local => self.local_tracks.len(),
        };
        if track_count == 0 {
            let msg = if self.loading {
                "Memuat…"
            } else {
                match self.tab {
                    Tab::YouTube => "Belum ada hasil. Cari lagu dulu di atas.",
                    Tab::Local => "Folder kosong atau belum dipilih. Buka folder, tambah file, atau drag-drop ke jendela ini.",
                }
            };
            // Ikon + teks satu grup center matematis (layout murni di
            // mpb::playback::empty_state_layout, dites unit). Teks pakai
            // format alignment CENTER; format lama leading yang bikin
            // teks rata kiri walau rect-nya di tengah.
            let (cx, icon_cy, tr) =
                mpb::playback::empty_state_layout(x, list_top, x + w, list_bottom);
            self.icon("music-notes", cx, icon_cy, 44.0, color(0.35, 0.35, 0.38, 1.0));
            self.text(msg, &self.f13c.clone(), rect(tr.0, tr.1, tr.2, tr.3), &self.dim(1.0));
            return;
        }
        let max_scroll = (track_count as f32 * ROW_H - (list_bottom - list_top)).max(0.0);
        self.list_scroll = self.list_scroll.clamp(0.0, max_scroll);
        let cur_key = self.current_track().map(|t| t.key());
        unsafe {
            self.target.PushAxisAlignedClip(
                &rect(x, list_top, x + w, list_bottom),
                windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
        }
        for i in 0..track_count {
            let y = list_top + i as f32 * ROW_H - self.list_scroll;
            if y + ROW_H < list_top || y > list_bottom {
                continue;
            }
            // Clone satu baris terlihat saja (dulu: seluruh daftar tiap frame).
            let t = match self.tab {
                Tab::YouTube => self.yt_results[i].clone(),
                Tab::Local => self.local_tracks[i].clone(),
            };
            let r = rect(x + PAD, y + 2.0, x + w - PAD, y + ROW_H - 2.0);
            let is_cur = cur_key.as_deref() == Some(t.key().as_str());
            if is_cur {
                self.rr(r, RADIUS, &self.brush(color(RED.0, RED.1, RED.2, 0.14)));
            } else if self.hov(r) {
                self.rr(r, RADIUS, &self.brush(color(1.0, 1.0, 1.0, 0.05)));
            }
            // Thumb 40x40.
            let th = rect(r.left + 8.0, r.top + 6.0, r.left + 48.0, r.bottom - 6.0);
            self.rr(th, 6.0, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
            let bmp = self.thumbs.get(&t.key()).flatten();
            match bmp {
                Some(bmp) => unsafe {
                    self.target.DrawBitmap(&bmp, Some(&th), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                },
                None => {
                    self.icon("music-notes", (th.left + th.right) / 2.0, (th.top + th.bottom) / 2.0, 20.0, color(0.5, 0.5, 0.54, 1.0));
                }
            }
            let title_brush = if is_cur { self.brush(color(RED.0, RED.1, RED.2, 1.0)) } else { self.ink(1.0) };
            self.text(&t.title, &self.f13b.clone(), rect(th.right + 12.0, r.top + 4.0, r.right - 64.0, r.top + 28.0), &title_brush);
            let sub = if t.album.is_empty() {
                t.artist.clone()
            } else {
                format!("{} • {}", t.artist, t.album)
            };
            self.text(&sub, &self.f12.clone(), rect(th.right + 12.0, r.top + 26.0, r.right - 64.0, r.bottom - 2.0), &self.dim(1.0));
            let dur = mpb::fmt_dur(t.duration_sec);
            // Format trailing di-cache di App; dulu dibuat baru per baris
            // per frame (COM churn).
            self.text(&dur, &self.f12r.clone(), rect(r.right - 60.0, r.top, r.right - 12.0, r.bottom), &self.dim(1.0));
            if is_cur && self.playing {
                self.icon("pause", r.right - 76.0, (r.top + r.bottom) / 2.0, 16.0, color(RED.0, RED.1, RED.2, 1.0));
            }
            self.hit(r, Action::Row(i), None);
        }
        unsafe { self.target.PopAxisAlignedClip() };
        // Scrollbar tipis.
        if max_scroll > 0.0 {
            let track_h = list_bottom - list_top;
            let thumb_h = (track_h * track_h / (track_count as f32 * ROW_H)).max(32.0);
            let thumb_y = list_top + (track_h - thumb_h) * (self.list_scroll / max_scroll);
            self.rr(rect(x + w - 8.0, thumb_y, x + w - 4.0, thumb_y + thumb_h), 2.0, &self.brush(color(1.0, 1.0, 1.0, 0.22)));
        }
    }

    fn draw_lyrics(&mut self, x: f32, w: f32, h: f32) {
        self.fill(rect(x, 0.0, x + w, h - NOWBAR_H), &self.brush(color(PANEL.0, PANEL.1, PANEL.2, 1.0)));
        self.text("Lirik", &self.f15b.clone(), rect(x + PAD, 16.0, x + w - PAD, 44.0), &self.ink(1.0));
        let top = 52.0;
        let bottom = h - NOWBAR_H - 8.0;
        if self.lyrics.is_none() {
            let msg = if self.current_track().is_some() {
                "Lirik tidak ketemu buat lagu ini."
            } else {
                "Putar lagu dulu, liriknya muncul di sini."
            };
            self.text(msg, &self.f13.clone(), rect(x + PAD, top + 12.0, x + w - PAD, top + 60.0), &self.dim(1.0));
            return;
        };
        let (synced, line_count) = {
            let l = self.lyrics.as_ref().unwrap();
            (l.synced, l.lines.len())
        };
        if !synced {
            self.text("Lirik polos (tidak sinkron per baris)", &self.f11.clone(), rect(x + PAD, 40.0, x + w - PAD, 56.0), &self.dim(0.9));
        }
        let active = mpb::lrc::active_line(&self.lyrics.as_ref().unwrap().lines, self.pos_sec);
        // Auto-scroll: baris aktif dijaga di tengah, kecuali user scroll manual baru-baru ini
        // (sederhana: selalu ikut baris aktif saat playing).
        let line_h = 34.0;
        if self.playing {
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
            // teks merah bold, baris lewat jauh lebih redup.
            if is_active {
                self.rr(
                    rect(x + 8.0, y + 1.0, x + w - 8.0, y + line_h - 1.0),
                    8.0,
                    &self.brush(color(RED.0, RED.1, RED.2, 0.14)),
                );
            }
            let (fmt, brush) = if is_active {
                (
                    self.f16bwrap.clone(),
                    self.brush(color(RED.0, RED.1, RED.2, 1.0)),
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
        let y = h - NOWBAR_H;
        self.fill(rect(0.0, y, w, h), &self.brush(color(PANEL.0, PANEL.1, PANEL.2, 1.0)));
        self.fill(rect(0.0, y, w, y + 1.0), &self.brush(color(1.0, 1.0, 1.0, 0.08)));
        let track = self.current_track();
        // Cover + judul kiri.
        let cov = rect(PAD, y + 16.0, PAD + 56.0, y + 72.0);
        self.rr(cov, 8.0, &self.brush(color(CARD.0, CARD.1, CARD.2, 1.0)));
        match &self.cover_bmp {
            Some(bmp) => unsafe {
                self.target.DrawBitmap(bmp, Some(&cov), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            },
            None => {
                self.icon("music-notes", (cov.left + cov.right) / 2.0, (cov.top + cov.bottom) / 2.0, 26.0, color(0.5, 0.5, 0.54, 1.0));
            }
        }
        let (title, artist) = match &track {
            Some(t) => (t.title.clone(), t.artist.clone()),
            None => ("Belum ada lagu".into(), "Pilih dari daftar".into()),
        };
        self.text(&title, &self.f13b.clone(), rect(cov.right + 12.0, y + 18.0, cov.right + 232.0, y + 44.0), &self.ink(1.0));
        self.text(&artist, &self.f12.clone(), rect(cov.right + 12.0, y + 42.0, cov.right + 232.0, y + 66.0), &self.dim(1.0));
        // Kontrol tengah.
        let cx = w / 2.0;
        let cy = y + 34.0;
        let shuffle_c = if self.queue.shuffle { color(RED.0, RED.1, RED.2, 1.0) } else { color(0.64, 0.64, 0.68, 1.0) };
        self.icon_btn(cx - 112.0, cy, 36.0, "shuffle", 20.0, shuffle_c, Action::Shuffle, "Shuffle");
        self.icon_btn(cx - 60.0, cy, 40.0, "skip-back", 24.0, color(0.96, 0.96, 0.97, 1.0), Action::Prev, "Sebelumnya");
        // Play/pause lingkaran merah.
        let play_r = rect(cx - 24.0, cy - 24.0, cx + 24.0, cy + 24.0);
        self.circle(cx, cy, 24.0, &self.brush(color(RED.0, RED.1, RED.2, 1.0)));
        if self.hov(play_r) {
            self.circle(cx, cy, 24.0, &self.brush(color(1.0, 1.0, 1.0, 0.12)));
        }
        self.icon(if self.playing { "pause" } else { "play" }, cx, cy, 24.0, color(1.0, 1.0, 1.0, 1.0));
        self.hit(play_r, Action::PlayPause, Some(if self.playing { "Pause" } else { "Play" }));
        self.icon_btn(cx + 60.0, cy, 40.0, "skip-forward", 24.0, color(0.96, 0.96, 0.97, 1.0), Action::Next, "Berikutnya");
        let repeat_c = if self.queue.repeat != Repeat::Off { color(RED.0, RED.1, RED.2, 1.0) } else { color(0.64, 0.64, 0.68, 1.0) };
        self.icon_btn(cx + 112.0, cy, 36.0, "repeat", 20.0, repeat_c, Action::Repeat, "Repeat");
        if self.queue.repeat == Repeat::One {
            self.circle(cx + 124.0, cy - 12.0, 7.0, &self.brush(color(RED.0, RED.1, RED.2, 1.0)));
            self.text("1", &self.f11.clone(), rect(cx + 117.0, cy - 19.0, cx + 131.0, cy - 5.0), &self.ink(1.0));
        }
        // Seek bar.
        let dur = self.duration();
        let seek = rect(cx - 260.0, y + 72.0, cx + 260.0, y + 84.0);
        let ratio = if dur > 0.0 { (self.pos_sec / dur).clamp(0.0, 1.0) as f32 } else { 0.0 };
        self.rr(rect(seek.left, seek.top + 4.0, seek.right, seek.top + 8.0), 2.0, &self.brush(color(1.0, 1.0, 1.0, 0.16)));
        self.rr(rect(seek.left, seek.top + 4.0, seek.left + (seek.right - seek.left) * ratio, seek.top + 8.0), 2.0, &self.brush(color(RED.0, RED.1, RED.2, 1.0)));
        self.circle(seek.left + (seek.right - seek.left) * ratio, seek.top + 6.0, 6.0, &self.ink(1.0));
        self.hit(seek, Action::Seek, None);
        self.text(&mpb::fmt_dur(self.pos_sec), &self.f11.clone(), rect(seek.left - 52.0, seek.top - 4.0, seek.left - 8.0, seek.bottom + 4.0), &self.dim(1.0));
        self.text(&mpb::fmt_dur(dur), &self.f11.clone(), rect(seek.right + 8.0, seek.top - 4.0, seek.right + 52.0, seek.bottom + 4.0), &self.dim(1.0));
        // Kanan: lirik + volume.
        let lyrics_c = if self.lyrics_open { color(RED.0, RED.1, RED.2, 1.0) } else { color(0.64, 0.64, 0.68, 1.0) };
        self.icon_btn(w - 196.0, cy, 36.0, "quotes", 20.0, lyrics_c, Action::LyricsToggle, "Lirik");
        let vol_icon = if self.volume <= 0.01 { "speaker-slash" } else { "speaker-high" };
        self.icon_btn(w - 152.0, cy, 36.0, vol_icon, 20.0, color(0.96, 0.96, 0.97, 1.0), Action::Mute, "Volume");
        let vol = rect(w - 128.0, cy - 6.0, w - PAD, cy + 6.0);
        self.rr(rect(vol.left, vol.top + 4.0, vol.right, vol.top + 8.0), 2.0, &self.brush(color(1.0, 1.0, 1.0, 0.16)));
        self.rr(rect(vol.left, vol.top + 4.0, vol.left + (vol.right - vol.left) * self.volume, vol.top + 8.0), 2.0, &self.ink(0.95));
        self.circle(vol.left + (vol.right - vol.left) * self.volume, vol.top + 6.0, 6.0, &self.ink(1.0));
        self.hit(vol, Action::Volume, None);
        if self.loading {
            self.text("Memuat…", &self.f11.clone(), rect(w - 196.0, y + 66.0, w - PAD, y + 86.0), &self.dim(1.0));
        }
    }

    fn draw_tooltip(&mut self) {
        let Some(hit) = self.hits.iter().rev().find(|h| h.tip.is_some() && self.hov(h.r)) else {
            return;
        };
        let tip = hit.tip.unwrap();
        let tw = self.text_w(tip, &self.f11.clone()) + 16.0;
        let x = (self.mouse.0 - tw / 2.0).clamp(4.0, (self.w - tw - 4.0).max(4.0));
        let y = (hit.r.top - 32.0).max(4.0);
        let r = rect(x, y, x + tw, y + 24.0);
        self.rr(r, 6.0, &self.brush(color(0.16, 0.16, 0.18, 0.97)));
        self.text(tip, &self.f12c.clone(), r, &self.ink(1.0));
    }
}
