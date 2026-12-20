#![allow(clippy::too_many_arguments)]
pub mod cover;
pub mod engine;
pub mod login;
pub mod smtc;

use engine::{Cmd, Engine};
use oasis::lrclib::Lyrics;
use oasis::model::{HomeSection, Playlist, Source, Track};
use oasis::queue::{PlayMode, Queue, Repeat};
use smtc::{Smtc, SmtcEvent};
use std::sync::mpsc::{channel, Receiver, Sender};
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{D2D1_COLOR_F, D2D_RECT_F, D2D_SIZE_U};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap, ID2D1Factory, ID2D1HwndRenderTarget, ID2D1SolidColorBrush,
    D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1_PRESENT_OPTIONS_NONE, D2D1_RENDER_TARGET_PROPERTIES,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT,
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TRIMMING,
    DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateRoundRectRgn, DeleteObject, EndPaint, EnumDisplayMonitors, GetMonitorInfoW,
    InvalidateRect, MonitorFromPoint, MonitorFromWindow, ScreenToClient, SetWindowRgn, HDC,
    HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST, PAINTSTRUCT,
};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, VK_BACK, VK_CONTROL, VK_DOWN, VK_ESCAPE, VK_LEFT,
    VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_UP,
};
use windows::Win32::UI::Shell::{
    DragAcceptFiles, DragFinish, DragQueryFileW, Shell_NotifyIconW, HDROP, NIF_ICON, NIF_MESSAGE,
    NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::*;

// Token layout: satu skala spacing kelipatan 4.
pub const PAD: f32 = 16.0;
pub const GAP: f32 = 12.0;
pub const RAIL_COLLAPSED_W: f32 = 56.0; // rail ciut ikon doang (batch 14, Space: 56px, dulu 64)
pub const NOWBAR_H: f32 = 84.0;
/// Titlebar custom frameless (revisi Mr Wan 15:09 WIB): window
/// tanpa frame putih Windows, titlebar menyatu warna UI.
pub const TITLEBAR_H: f32 = 40.0;
/// Lebar search pill titlebar (Mr Wan 20:01 WIB: taro tengah
/// beneran, jangan kecil mojok, susah akses/lihat): lebar
/// 640 sejauh muat di antara logo dan tombol window, selalu
/// center window. Satu rumus dipakai gambar + hit-test.
pub fn search_pill_w(w: f32) -> f32 {
    640.0f32.min(w - 380.0).max(240.0)
}
pub const ROW_H: f32 = 56.0;
/// Skala radius satu token: kecil 8, kartu/baris/tombol 14,
/// panel/hero/player bar/modal 18 (Mr Wan 20:02 WIB: skala
/// 12/20/28 kelebihan bulat; tetap kelihatan rounded).
pub const RADIUS_SM: f32 = 8.0;
pub const RADIUS: f32 = 14.0;
pub const RADIUS_LG: f32 = 18.0;

pub fn color(r: f32, g: f32, b: f32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r, g, b, a }
}
pub fn rect(l: f32, t: f32, r: f32, b: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left: l,
        top: t,
        right: r,
        bottom: b,
    }
}
// Palet Oasis sendiri (dari logo v2, koreksi Mr Wan 2026-12-10:
// jangan apa-apa merah hitam branding Bywan). Teal malam = dasar,
// turquoise = aksen aktif, pasir = play + highlight, hijau palem
// secukupnya. Satu token per makna, dipakai konsisten di semua tab.
// Lebih dark atas revisi Mr Wan 2026-12-10 15:09 WIB.
// Hijau sangat gelap mendekati hitam-hijau (Mr Wan 15:16 WIB,
// referensi Resona): panel hampir hitam, aksen cuma aktif/play.
/// Palet tema Settings APK v33: 0 Biru teal Oasis (identitas),
/// 1 Gelap netral, 2 Pasir terang, 3 Glass (batch 14, port
/// Space — sebutan lama yang dilarang tidak boleh muncul
/// di mana pun). Token lama BG/PANEL/... jadi
/// fungsi biar tema beneran ganti semua permukaan.
/// Glass (nilai persis Space, hasil inspect 3b77ba84):
/// BG #1B1B1E + semburat hangat sangat samar, panel
/// rgba(40,40,45,.93), kartu rgba(54,54,60,.95), blur 8px,
/// border rgba(255,255,255,.08), kilap cuma garis tipis
/// tepi atas kartu, radius 16/20, tanpa highlight ngikut
/// kursor. Catatan jujur: panel/kartu desktop TIDAK punya
/// backdrop-blur (Direct2D di sini tidak ada pipeline
/// blur latar) — jadi warna panel/kartu Glass di bawah ini
/// SUDAH di-blend di atas BG (panel .93, kartu .95),
/// tampilannya sama dengan Space di atas latar gelap, tapi
/// TIDAK tembus pandang beneran. Blur 8px belum dibangun.
pub static THEME: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
pub fn set_theme(t: u8) {
    THEME.store(t.min(3), std::sync::atomic::Ordering::Relaxed);
}
/// Nama tema (4 pilihan, urutan = Space): 0 Biru teal Oasis,
/// 1 Gelap netral (default Space), 2 Pasir terang, 3 Glass.
/// Default aplikasi asli TETAP 0 (tidak diubah batch 14).
/// fix21: nama mengikuti bahasa UI.
pub fn theme_names(lang: oasis::locale::Lang) -> [&'static str; 4] {
    oasis::locale::theme_names_lang(lang)
}
/// Sub-label tema di menu (netral, tanpa sebutan lama
/// yang dilarang Mr Wan di mana pun).
pub fn theme_descs(lang: oasis::locale::Lang) -> [&'static str; 4] {
    oasis::locale::theme_descs_lang(lang)
}
fn pal(i: usize) -> (f32, f32, f32) {
    // [BG(), PANEL(), CARD(), TURQ(), SAND(), PALM(), INK(), DIM] per tema,
    // swatch sama persis picker APK.
    const P: [[(f32, f32, f32); 8]; 4] = [
        [
            (0.004, 0.035, 0.047),
            (0.016, 0.078, 0.106),
            (0.035, 0.133, 0.173),
            (0.243, 0.839, 0.773),
            (0.949, 0.753, 0.471),
            (0.247, 0.659, 0.612),
            (0.957, 0.937, 0.902),
            (0.565, 0.710, 0.757),
        ],
        [
            (0.039, 0.039, 0.047),
            (0.071, 0.071, 0.086),
            (0.118, 0.118, 0.141),
            (0.243, 0.839, 0.773),
            (0.949, 0.753, 0.471),
            (0.247, 0.659, 0.612),
            (0.957, 0.937, 0.902),
            (0.620, 0.620, 0.660),
        ],
        [
            (0.957, 0.929, 0.878),
            (1.0, 0.984, 0.949),
            (0.929, 0.886, 0.800),
            (0.055, 0.486, 0.435),
            (0.725, 0.478, 0.118),
            (0.055, 0.486, 0.435),
            (0.110, 0.098, 0.078),
            (0.420, 0.384, 0.322),
        ],
        [
            // Glass (batch 14): BG #1B1B1E, panel rgba(40,40,45,.93)
            // di-blend di atas BG = (0.153,0.153,0.172), kartu
            // rgba(54,54,60,.95) di-blend di atas panel =
            // (0.209,0.209,0.232). TURQ/SAND/INK/DIM ikut tema
            // Gelap netral (teks putih, ikon turquoise, aksen
            // sand tetap, sesuai Space).
            (0.106, 0.106, 0.118),
            (0.153, 0.153, 0.172),
            (0.209, 0.209, 0.232),
            (0.243, 0.839, 0.773),
            (0.949, 0.753, 0.471),
            (0.247, 0.659, 0.612),
            (0.957, 0.937, 0.902),
            (0.620, 0.620, 0.660),
        ],
    ];
    P[THEME.load(std::sync::atomic::Ordering::Relaxed).min(3) as usize][i]
}
/// Logo gelombang per theme (v0.1.37, Mr Wan: logo turquoise terang
/// tidak kontras di theme Pasir terang — 1,37:1 di atas krem). Theme 2
/// (Pasir terang) pakai varian gelap assets/logo-oasis-dark.png
/// (teal gelap 7,16:1 di krem, titik amber gelap); theme gelap tetap
/// gelombang turquoise asli. Ikon launcher/exe TIDAK berubah.
pub fn logo_bytes() -> &'static [u8] {
    if THEME.load(std::sync::atomic::Ordering::Relaxed) == 2 {
        include_bytes!("../../assets/logo-oasis-dark.png")
    } else {
        include_bytes!("../../assets/logo-oasis-transparent.png")
    }
}
#[allow(non_snake_case)]
pub fn BG() -> (f32, f32, f32) {
    pal(0)
}
/// Warna teks/ikon di atas sebuah fill: fill gelap (lum<0.20) =
/// teks terang, fill terang = teks gelap pekat. Satu aturan buat
/// semua permukaan (hero ikut cover, pill pasir, chip aktif,
/// lingkaran ikon) biar kontras terjaga di ketiga theme.
/// Kontras terukur: teks gelap (0.10,0.07,0.02) di pasir terang
/// ~4.7:1, di pasir gelap ~12:1; teks terang di panel gelap >7:1.
pub fn on_fill_c(fill: (f32, f32, f32), a: f32) -> D2D1_COLOR_F {
    let t = oasis::on_fill(fill);
    color(t.0, t.1, t.2, a)
}
#[allow(non_snake_case)]
pub fn PANEL() -> (f32, f32, f32) {
    pal(1)
}
#[allow(non_snake_case)]
pub fn CARD() -> (f32, f32, f32) {
    pal(2)
}
#[allow(non_snake_case)]
pub fn TURQ() -> (f32, f32, f32) {
    pal(3)
}
#[allow(non_snake_case)]
pub fn SAND() -> (f32, f32, f32) {
    pal(4)
}
#[allow(non_snake_case)]
pub fn PALM() -> (f32, f32, f32) {
    pal(5)
}
#[allow(non_snake_case)]
pub fn INK() -> (f32, f32, f32) {
    pal(6)
}
#[allow(non_snake_case)]
pub fn DIM() -> (f32, f32, f32) {
    pal(7)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Home,
    YouTube,
    Playlist,
    Local,
    History,
    Settings,
}

/// Detail playlist rekomendasi yang sedang dibuka dari Home.
pub struct Detail {
    pub title: String,
    pub tracks: Vec<Track>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    TabHome,
    TabYt,
    TabPlaylist,
    /// + Playlist di rail: buka Library + fokus kotak nama
    /// (beda dari Library yg cuma buka tab; dulu aksinya
    /// identik = tombol dobel, audit RP-112 17:05 WIB).
    TabPlaylistCreate,
    TabLocal,
    HomeSong(usize, usize),
    HomeCard(usize, usize),
    DetailRow(usize),
    DetailPlayAll,
    /// Tombol + di baris lagu: (jenis daftar, a, b).
    /// 0=search idx, 1=lokal idx, 2=home seksi+idx, 3=detail idx.
    AddMenu(u8, usize, usize),
    AddTo(usize),
    AddToNew,
    AddMenuClose,
    PlNameBox,
    PlCreate,
    PlOpen(usize),
    PlPlay(usize),
    PlDelete(usize),
    /// Menu ⋮ playlist (v0.1.52, port Resona): dibuka dari
    /// header detail / klik kanan baris playlist sidebar.
    /// Isi menunya: Download / Add to playlist / Add songs /
    /// Edit details / Copy link / Delete playlist.
    PlMenu,
    PlMenuDownload,
    PlMenuAddToPlaylist,
    PlMenuAddSongs,
    PlMenuEdit,
    PlMenuCopyLink,
    PlMenuDelete,
    PlMenuClose,
    /// Menu "+" Your Library (v0.1.52): New playlist /
    /// Import a playlist from a link (bukan langsung buat).
    LibPlusMenu,
    LibPlusNew,
    LibPlusImport,
    /// Panel impor playlist dari link (v0.1.52): kotak link
    /// + kotak nama (opsional) + tombol Impor.
    ImportClose,
    ImportLinkBox,
    ImportNameBox,
    ImportSubmit,
    /// Rename playlist ("Edit details" menu playlist, v0.1.52).
    PlRenameBox,
    PlRenameSave,
    PlRenameClose,
    PlRow(usize),
    PlRowRemove(usize),
    PlPlayAll,
    PlBack,
    SearchBox,
    SearchGo,
    PickFolder,
    PickFiles,
    Row(usize),
    PlayPause,
    Next,
    Prev,
    Shuffle,
    Repeat,
    /// SATU tombol mode putar (v0.1.54, pola Nomad):
    /// Off -> Shuffle -> Repeat All -> Repeat One.
    PlayMode,
    Seek,
    Volume,
    LyricsToggle,
    LyricsSearchBox,
    LyricsSearchPrev,
    LyricsSearchNext,
    LyricsSearchClear,
    LyricsLine(usize),
    Mute,
    AuthOpen,
    AuthClose,
    AuthCookieBox,
    AuthCookieSave,
    AuthBrowser,
    AuthLogout,
    WinMin,
    WinMax,
    WinClose,
    TabHistory,
    Mood(&'static str),
    SearchPill,
    LikedSongs,
    Downloads,
    FeaturedPlay,
    FeaturedShuffle,
    /// Kartu Featured Home (playlist pertama server, revisi
    /// Resona 0.1.47): putar / acak sesudah track playlist
    /// dimuat. BEDA dari FeaturedPlay hero (carousel item).
    FeatCardPlay,
    FeatCardShuffle,
    /// dot klik + swipe drag, auto-slide di tick.
    HeroDot(usize),
    HeroSwipe,
    QuickPlayAll,
    LikeCurrent,
    ShareCurrent,
    Scrollbar,
    LayoutToggleRail,
    /// Drag pembatas panel langsung (Mr Wan 16:52 WIB, ganti
    /// pill/panel slider Atur layout): rail|konten, konten|Now.
    DividerRail,
    DividerNow,
    TabSettings,
    /// 0=ringkas 1=standar 2=lebih rounded.
    SetRadius(u8),
    /// 0=close tray 1=hero auto 2=lirik auto 3=rail ciut.
    SetToggle(u8),
    /// 0 stabilo 1 huruf kontras 2 mati.
    SetLyricsHighlight(u8),
    LayoutReset,
    /// Fitur adaptasi Resona gaya Oasis (Mr Wan 20:28 WIB).
    AddCurrent,
    QueueToggle,
    /// v0.1.52 (Mr Wan 02:20 WIB): pill "Open queue" di
    /// kartu Next — BUKAN toggle. Selalu BUKA + bentangkan
    /// antrean sebagai seksi DI BAWAH kartu Now Playing.
    /// QueueToggle tidak boleh dipakai pill ini: queue_open
    /// default true, jadi klik pertama toggle malah MENUTUP
    /// seksi (batch51 §(e): "header hilang tanpa baris").
    QueueOpen,
    QueueJump(usize),
    SleepMenu,
    MoreMenu,
    /// Menit; 0 = matikan sleep timer.
    SleepSet(u16),
    MiniToggle,
    FullscreenToggle,
    /// 0 semua 1 playlist 2 album 3 artis.
    LibFilter(u8),
    /// Picker output audio Settings (speaker/TWS/headset):
    /// buka/tutup panel, pilih -1 = default sistem,
    /// >=0 = indeks output_devices.
    OutputMenu,
    OutputPick(i32),
    /// Dropdown mode fullscreen Both/Cover/Lirik/Video (APK v31-32).
    NpMenu,
    NpMode(u8),
    /// Dropdown List/Card detail playlist (APK v31).
    DetailViewMenu,
    DetailView(u8),
    /// Terjemahan lirik (APK v28, batch 32): pill bahasa di
    /// panel lirik/fullscreen buka menu floating auto-hide,
    /// pilih 0=Mati, 1..=9 indeks LANGS+1. Settings pakai
    /// toggle SetToggle(4) + pill bahasa TranslatePick juga
    /// (tanpa 0) + hapus cache.
    TranslateMenu,
    TranslatePick(u8),
    TranslateClearCache,
    /// Samakan Settings APK v33 (batch 34).
    SetTheme(u8),
    /// Bahasa UI (fix21): buka menu + pilih bahasa.
    LanguageMenu,
    SetLanguage(u8),
    TimelineMenu,
    TimelinePick(u8),
    SetQuality(u8),
    SetVideoQuality(u8),
    ClearCache,
    LibTabs,
    LibAlbum(usize),
    LibArtist(usize),
    /// Klik di dalam panel melayang (bukan baris/tombol):
    /// ditelan, panel jangan ikut nutup.
    Noop,
    /// Playlist Builder (batch 35): wizard 6 langkah di tab
    /// Library, generate dari innertube asli.
    BuilderOpen,
    BuilderBack,
    BuilderMood(u8),
    BuilderSeedBox,
    BuilderGenre(u8),
    BuilderSkipSeed,
    BuilderEnergy(u8),
    BuilderLang(u8),
    BuilderEra(u8),
    BuilderCount(u8),
    BuilderGenerate,
    BuilderRegen,
    BuilderPlay,
    BuilderSave,
    BuilderRow(usize),
    /// In-app update desktop (v0.1.45): cek manual dari
    /// Settings, popup, dan aksi di dalam popup.
    CheckUpdate,
    /// Popup update: "Update sekarang" = unduh + verifikasi,
    /// lalu pasang otomatis pas unduhan selesai (app keluar,
    /// helper ganti exe). "Nanti" = tutup popup saja.
    UpdateNow,
    UpdateLater,
    UpdatePopupClose,
    /// History navigasi ala browser (v0.1.46, port APK v30):
    /// panah tipis back/forward di titlebar.
    NavBack,
    NavFwd,
    /// "Tidak tertarik" (v0.1.46, port APK v21): eye-off di
    /// hero = sembunyikan lagu hero dari Home.
    HideHero,
    /// Aksi menu lagu (add_menu): radio / unduh / artis /
    /// tidak tertarik buat lagu di menu itu.
    TrackRadio,
    TrackDownload,
    TrackArtist,
    TrackHide,
    TrackHideArtist,
    /// Menu lagu lengkap (v0.1.52, port Resona): Play next /
    /// Add to queue / Add to Liked songs / Pin to Home /
    /// Go to album / Copy link — di samping TrackRadio /
    /// TrackDownload / TrackArtist / TrackHide yang lama.
    TrackPlayNext,
    TrackAddQueue,
    TrackLike,
    TrackPin,
    TrackAlbum,
    TrackCopyLink,
    /// Nama artis di hero -> halaman artis.
    OpenArtistHero,
    /// Kartu artis di strip "Recommended artists" Home
    /// (v0.1.52): indeks di home_artists.
    ArtistCard(usize),
    /// Lingkaran artis di baris artis SATU SEKSI Home
    /// (batch 10, W4): (indeks seksi, indeks di
    /// section.artists). Klik = halaman artis via UC
    /// browse_id (open_artist_by_id) — bukan by-name kayak
    /// ArtistCard, karena kartunya sudah bawa browse_id
    /// eksak dari server.
    HomeArtistCard(usize, usize),
    /// Link "Lihat artis" di header seksi artis Home
    /// (v0.1.56 fix batch 4): buka daftar semua artis
    /// rekomendasi (Route::AllArtists, isi home_artists).
    AllArtists,
    /// Kartu lagu "Disematkan" di Home (v0.1.52, Pin to
    /// Home): indeks di pinned_home.
    PinnedSong(usize),
    /// Batalkan "tidak tertarik" dari Settings > Rekomendasi:
    /// indeks di hidden_tracks / hidden_artists.
    UnhideTrack(usize),
    UnhideArtist(usize),
    /// Drag 6-titik reorder (v0.1.46, port APK v27): gagang
    /// di baris antrean / playlist lokal. Mouse-down mulai
    /// drag, mouse-up commit pindah.
    QueueDrag(usize),
    PlDrag(usize),
    /// Cari lirik manual (v0.1.46, port APK v28): buka dialog
    /// kandidat LRCLIB / pilih kandidat ke-i / hapus mapping.
    LyricSearchManual,
    LyricPick(usize),
    LyricPickClear,
    LyricCandClose,
    /// Hapus semua unduhan offline (Settings > Storage).
    DownloadsClear,
    /// Buka satu kategori Jelajah dari server (indeks
    /// explore_categories); Radio di halaman artis.
    CatOpen(usize),
    ArtistRadio,
    ArtistSong(usize),
    ArtistPlay,
    ArtistShuffle,
    ArtistAlbum(usize),
    /// Slide pill seksi horizontal (revisi Resona 0.1.47):
    /// geser strip kategori Browse / album artis; Show all =
    /// tampilkan semua kategori sebagai grid.
    BrowseCatLeft,
    BrowseCatRight,
    BrowseShowAll,
    ArtistAlbumsLeft,
    ArtistAlbumsRight,
    /// Dropdown Settings (revisi Resona 0.1.47): Theme +
    /// Streaming; slider Crossfade (drag, 0-12 dtk).
    ThemeMenu,
    QualityMenu,
    Crossfade,
    /// Kotak cari kecil sidebar -> fokus ke kotak cari
    /// konten Home (satu input beneran, anti-dobel).
    SidebarSearch,
    /// Panel kanan Now Playing (v0.1.50, Mr Wan 21:44 WIB):
    /// toggle hide/show panel. Hide -> tombol ">" di tepi
    /// kanan buat buka lagi; show -> panel balik.
    NpToggle,
    /// Drag/swipe strip horizontal (v0.1.50, slide card kayak
    /// APK): tekan di strip = mulai drag, geser = ikut jari
    /// per piksel, lepas = BERHENTI DI SITU (v0.1.56 fix
    /// batch 9, item 6: TANPA SNAP — dulu lepas = snap ke
    /// kartu utuh; Resona berhenti di mana jari lepas).
    /// Klik tanpa geser (< 6px) = klik kartu di bawahnya.
    StripDrag(StripKind),
    /// Pill slide < > strip (v0.1.50): sekarang ANIMASI
    /// 1400ms easeInOut 1 kartu (fix batch 9, item 5; dulu
    /// 600ms fix batch 7, 300ms easeOut ~4 kartu), bukan
    /// lompatan kayak dulu.
    StripLeft(StripKind),
    StripRight(StripKind),
    /// Antrean di panel kanan (v0.1.50, Mr Wan 21:53 WIB):
    /// hapus semua (kecuali yang sedang diputar), ciutkan/
    /// bentangkan daftar, hapus satu baris (indeks antrean).
    QueueClear,
    QueueCollapse,
    /// Mode Queue expand penuh (v0.1.55, Opsi B): toggle
    /// panel Queue jadi tampilan sendiri (cover/Next/
    /// Credits/About disembunyikan sementara) — masuk lewat
    /// pill "Open queue" / tombol "Antrean penuh" di header
    /// Queue, keluar lewat tombol "Kembali" / Esc.
    QueueExpand,
    QueueRemove(usize),
}

/// Strip horizontal yang bisa di-slide (v0.1.50, peel ala
/// APK). Satu state drag/animasi dipakai tiga strip:
/// kategori Browse, album artis, playlist seksi Home.
/// v0.1.51: + HomeSongs — strip LAGU Home (grid lagu Card
/// 0.1.46-0.1.50 diganti strip kayak APK, perintah Mr Wan
/// 21:44 WIB yang 0.1.50 gagal penuhi: 0.1.50 cuma
/// men-strip-kan playlist, kartu lagu yang dia lihat tetap
/// grid diam). Id: seksi lain = si; grid pertama = 1000;
/// quick picks = 1001 (di luar jangkauan si HomeSec).
/// v0.1.52: + HomeArtists — strip "Recommended artists".
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum StripKind {
    BrowseCat,
    ArtistAlbums,
    HomeSec(usize),
    HomeSongs(usize),
    HomeArtists,
    /// Baris lingkaran artis satu seksi Home (batch 10,
    /// W4): section.artists — scroll/geometri per seksi,
    /// jangan gabung dengan HomeSec (strip playlist seksi
    /// yang sama) atau HomeArtists (baris turunan).
    HomeSecArtists(usize),
}

/// Konteks menu ⋮ playlist (v0.1.52, port Resona).
#[derive(Clone, Debug)]
pub struct PlMenuCtx {
    pub title: String,
    pub browse_id: Option<String>,
    pub local_idx: Option<usize>,
    pub tracks: Vec<Track>,
}

pub struct Hit {
    pub r: D2D_RECT_F,
    pub action: Action,
    pub tip: Option<&'static str>,
}

pub enum Msg {
    HomeDone(Result<Vec<HomeSection>, String>, Option<String>),
    AuthDone(Result<oasis::auth::Session, String>),
    AuthWindowClosed,
    PlaylistTracksDone {
        title: String,
        result: Result<Vec<Track>, String>,
    },
    /// Hasil impor playlist dari link (v0.1.52): `name` =
    /// nama yang user ketik di panel (kosong = otomatis).
    ImportDone {
        name: String,
        result: Result<Vec<Track>, String>,
    },
    SearchDone(Result<(Vec<Track>, Option<String>), String>),
    StreamReady {
        key: String,
        gen: u64,
        result: Result<oasis::innertube::StreamInfo, String>,
    },
    LocalScan {
        folder: String,
        tracks: Vec<Track>,
    },
    Lyrics {
        key: String,
        lyrics: Option<Lyrics>,
        /// Jejak provider yang dicoba buat lagu ini (status jujur
        /// per provider di panel lirik, batch 12 W2).
        attempts: Vec<oasis::lyrics::ProviderAttempt>,
    },
    Cover {
        key: String,
        bytes: Option<Vec<u8>>,
    },
    Thumb {
        key: String,
        bytes: Option<Vec<u8>>,
        big: bool,
        /// fix17: true kalau server jawab 404/410 = cover
        /// memang tidak ada (bukan gangguan sesaat) — kunci
        /// masuk thumb_dead, jangan di-retry sesi ini.
        not_found: bool,
    },
    /// Hasil resolve thumbnail artis (fix batch 5 item 2):
    /// `done` = nama berhasil resolve (cover_url boleh None
    /// = server tidak kirim foto); `failed` = nama gagal
    /// jaringan/server sesi ini (dead, jangan ulang).
    ArtistThumbs {
        done: Vec<oasis::innertube::ArtistThumb>,
        failed: Vec<String>,
    },
    PickedFolder(Option<String>),
    PickedFiles(Vec<String>),
    MvDone(Result<Option<Track>, String>),
    /// Hasil terjemahan lirik async; key = lagu|bahasa|hash,
    /// hasil basi (lagu/bahasa sudah ganti) dibuang.
    Translation {
        key: String,
        lang_label: String,
        result: Result<oasis::translate::TransResult, String>,
    },
    Peaks {
        key: String,
        peaks: Vec<f32>,
    },
    /// Hasil generate Playlist Builder: lagu sudah didedupe +
    /// difilter + dipotong; `skipped` = duplikat/filter/tanpa
    /// videoId yang dilewati; `notes` = kegagalan per sumber
    /// (jujur, ditampilkan apa adanya).
    BuilderDone {
        tracks: Vec<Track>,
        requested: usize,
        skipped: usize,
        notes: Vec<String>,
    },
    /// Hasil cek manifest update desktop (v0.1.45). `manual` =
    /// dari tombol Settings (gagal manual = status jujur);
    /// cek otomatis sekali per sesi gagal = diam, status
    /// Settings yang bicara (bukan popup tiap buka).
    UpdateChecked(Result<oasis::updater::DesktopManifest, String>, bool),
    /// Hasil unduh + verifikasi SHA-256 update desktop.
    /// Ok = pending siap dipasang (apply otomatis); Err =
    /// batal jujur, file unduhan sudah dihapus updater.
    UpdateDownloaded(Result<oasis::updater::PendingUpdate, String>),
    /// Kategori Jelajah dari server (v0.1.46, port APK v31).
    CategoriesDone(Result<Vec<oasis::innertube::Category>, String>),
    /// Cover asli satu kategori = cover playlist pertama
    /// halaman kategori itu (APK v31 `categoryCover`).
    CatCoverDone {
        params: String,
        cover: Option<String>,
    },
    /// Radio dari satu lagu benih (v0.1.46, port APK v29).
    RadioDone(Result<Vec<Track>, String>),
    /// Halaman artis dari server (v0.1.46, port APK v8).
    ArtistDone(Result<oasis::innertube::ArtistPage, String>),
    /// Kandidat lirik manual LRCLIB (v0.1.46, port APK v28).
    /// `key` = key lagu yang dicari, biar hasil basi dibuang.
    LyricCandidatesDone {
        key: String,
        cands: Vec<oasis::lrclib::LyricCandidate>,
    },
    /// Hasil unduh lagu offline (v0.1.46, port APK v26).
    DownloadDone(Result<oasis::downloads::DownloadedTrack, String>),
    /// Halaman artis buat panel kanan Now Playing (revisi
    /// Resona 0.1.47): About the artist dari server; `key` =
    /// key lagu saat diminta, hasil basi dibuang.
    NpArtistDone {
        key: String,
        result: Result<oasis::innertube::ArtistPage, String>,
    },
}

pub struct App {
    pub hwnd: HWND,
    pub factory: ID2D1Factory,
    pub target: ID2D1HwndRenderTarget,
    pub dw: IDWriteFactory,
    pub scale: f32,
    pub w: f32,
    pub h: f32,
    pub f11: IDWriteTextFormat,
    pub f11wrap: IDWriteTextFormat,
    pub f12: IDWriteTextFormat,
    pub f12wrap: IDWriteTextFormat,
    pub f12c: IDWriteTextFormat,
    pub f12r: IDWriteTextFormat,
    pub f13c: IDWriteTextFormat,
    pub f13: IDWriteTextFormat,
    pub f13b: IDWriteTextFormat,
    pub f15b: IDWriteTextFormat,
    pub f15bc: IDWriteTextFormat,
    pub f12cwrap: IDWriteTextFormat,
    pub f20b: IDWriteTextFormat,
    pub f14cwrap: IDWriteTextFormat,
    pub f16bcwrap: IDWriteTextFormat,
    pub hits: Vec<Hit>,
    pub mouse: (f32, f32),
    pub icon_cache: Vec<(String, ID2D1Bitmap)>,
    /// Logo Oasis FINAL pilihan Mr Wan 2026-12-10: gelombang resonansi
    /// tidak beraturan tanpa daun, turquoise, titik pasir tengah
    /// (aset assets/logo-oasis.png; versi aurora warna-warni ditolak).
    pub logo_bmp: Option<ID2D1Bitmap>,
    /// Splash ilustrasi oasis ACC Mr Wan (assets/splash-oasis.jpg):
    /// tampil singkat pas buka, bitmap dilepas sesudah lewat/klik.
    pub splash_bmp: Option<ID2D1Bitmap>,
    pub empty_bmp: Option<ID2D1Bitmap>,
    pub splash_size: (u32, u32),
    pub splash_until: std::time::Instant,
    pub splash_done: bool,
    /// Cache brush per warna: dulu CreateSolidColorBrush dipanggil
    /// puluhan kali per frame (COM churn + heap). Warna yang dipakai
    /// cuma belasan, jadi di-cache permanen.
    pub brush_cache: std::cell::RefCell<Vec<((u32, u32, u32, u32), ID2D1SolidColorBrush)>>,
    pub tab: Tab,
    pub search_text: String,
    pub search_focus: bool,
    pub caret_on: bool,
    pub yt_results: Vec<Track>,
    pub home_sections: Vec<HomeSection>,
    pub home_requested: bool,
    pub detail: Option<Detail>,
    pub playlists: Vec<Playlist>,
    pub pl_open: Option<usize>,
    pub pl_name_text: String,
    pub pl_focus: bool,
    /// Popup "tambah ke playlist" buat lagu ini.
    pub add_menu: Option<Track>,
    /// Scroll panel menu lagu (v0.1.52): panel menu lagu bisa
    /// lebih tinggi dari window (banyak playlist + 11 baris
    /// aksi) — isi panel di-scroll wheel, header tetap.
    pub add_menu_scroll: f32,
    pub add_menu_max_scroll: f32,
    /// Tambah BANYAK lagu sekaligus ke playlist (menu
    /// playlist "Add to playlist", v0.1.52): lagu-lagu +
    /// label sumber. AddTo/AddToNew memakai ini kalau
    /// terisi; kosong = mode satu lagu (add_menu).
    pub bulk_add: Option<(Vec<Track>, String)>,
    /// Lagu yang disematkan di Home ("Pin to Home", menu
    /// lagu v0.1.52): trek lengkap, persisten settings
    /// pinned_home; strip "Disematkan" di Home.
    pub pinned_home: Vec<Track>,
    /// Artis rekomendasi Home (v0.1.52): nama artis
    /// diurutkan skor dengar (disukai + antrean +
    /// rekomendasi), dihitung pas draw_home; klik kartu =
    /// halaman artis.
    pub home_artists: Vec<String>,
    /// Thumbnail artis Home/Semua artis (fix batch 5 item 2):
    /// nama lowercase -> cover_url server (None = server
    /// tidak kirim foto, inisial huruf jadi fallback).
    /// Diisi dari cache disk `artist-thumbs.json` + hasil
    /// resolve `maybe_fetch_artist_thumbs` (sekali per nama).
    pub artist_thumbs: std::collections::HashMap<String, Option<String>>,
    /// Nama yang sedang di-resolve (1 worker sekuensial buat
    /// semua nama yang hilang, jangan spawn per nama).
    pub artist_thumb_fetching: std::collections::HashSet<String>,
    /// Nama yang gagal resolve sesi ini (jaringan/server):
    /// jangan dihantam ulang tiap frame; coba lagi sesi
    /// berikut. Kegagalan TIDAK masuk cache disk.
    pub artist_thumb_dead: std::collections::HashSet<String>,
    /// Cache disk sudah dimuat ke `artist_thumbs` sekali.
    pub artist_thumbs_disk_loaded: bool,
    /// Menu "+" di Your Library (v0.1.52): "New playlist"
    /// + "Import a playlist from a link".
    pub lib_plus_menu: bool,
    /// Panel impor playlist dari link (v0.1.52): kotak link
    /// + kotak nama (opsional) + tombol Impor.
    pub import_open: bool,
    pub import_link_text: String,
    pub import_link_focus: bool,
    pub import_name_text: String,
    pub import_name_focus: bool,
    pub import_busy: bool,
    /// Menu ⋮ playlist (v0.1.52, port Resona): Download /
    /// Add to playlist / Add songs / Edit details / Copy
    /// link / Delete playlist.
    pub pl_menu: Option<PlMenuCtx>,
    /// Rename playlist ("Edit details", v0.1.52): indeks
    /// lokal yang di-rename + fokus kotak nama (teksnya
    /// pakai pl_name_text yang sama).
    pub pl_rename_idx: Option<usize>,
    pub pl_rename_focus: bool,
    /// Antrean unduh playlist (menu playlist "Download",
    /// v0.1.52): lagu yang menunggu giliran — satu unduhan
    /// jalan dalam satu waktu (download_busy), sisanya
    /// lanjut otomatis pas DownloadDone.
    pub download_queue: Vec<Track>,
    pub local_tracks: Vec<Track>,
    pub local_folder: Option<String>,
    pub queue: Queue,
    pub engine: Engine,
    pub volume: f32,
    pub muted_vol: Option<f32>,
    pub playing: bool,
    pub started: bool,
    pub pos_sec: f64,
    pub status: String,
    pub loading: bool,
    pub visitor: Option<String>,
    /// Sesi login YouTube opsional (None = mode tamu, tetap full).
    pub auth: Option<oasis::auth::Session>,
    /// Panel cadangan tempel cookie (kalau Google nolak jendela
    /// login tertanam). Login utama = jendela Google langsung.
    pub auth_panel: bool,
    pub auth_focus: bool,
    pub auth_cookie_text: String,
    pub auth_busy: bool,
    pub lyrics_open: bool,
    pub lyrics: Option<Lyrics>,
    /// Jejak provider fetch lirik terakhir (lihat `Msg::Lyrics`).
    pub lyric_attempts: Vec<oasis::lyrics::ProviderAttempt>,
    pub lyrics_key: String,
    pub lyrics_scroll: f32,
    pub lyrics_query: String,
    pub lyrics_search_focus: bool,
    /// Ordinal hasil search yang sedang dituju (0-based).
    pub lyrics_match: usize,
    pub list_scroll: f32,
    pub cover_bmp: Option<ID2D1Bitmap>,
    pub cover_key: String,
    pub cover_bytes: Option<Vec<u8>>,
    // Thumb bertingkat sesuai ukuran tampil (cover burem Mr Wan
    // 15:36 WIB: decode 64 ditampilkan di kartu ~274px). Kecil:
    // baris lagu 40px + grid lagu 56px -> fetch 160 decode 96,
    // cap 36 (~37 KB/bitmap). Besar: kartu playlist ~274-418px +
    // Featured 148px -> fetch 544 decode 384, cap 15
    // (~590 KB/bitmap, ~10 kartu tampil = ~5,9 MB).
    pub thumbs: oasis::cache::LruCache<String, Option<ID2D1Bitmap>>,
    pub thumbs_big: oasis::cache::LruCache<String, Option<ID2D1Bitmap>>,
    pub smtc: Option<Smtc>,
    pub tx: Sender<Msg>,
    pub rx: Receiver<Msg>,
    pub smtc_rx: Receiver<SmtcEvent>,
    pub last_ended_seq: u64,
    /// Generasi play: tiap play_current naik. StreamReady generasi
    /// lama dibuang walau lagunya sama (replay klik beruntun dulu
    /// dua-duanya diterima, lagu restart dua kali / engine macet).
    pub play_gen: u64,
    /// Seek yang diminta pas stream masih diambil: diterapkan
    /// sesudah PlayStream, bukan ke lagu lama.
    pub pending_seek: Option<f64>,
    pub pending_pause: bool,
    /// Posisi seek terakhir yang sudah dikirim ke engine pas drag
    /// mulai; mouse-up cuma kirim lagi kalau gesernya jauh.
    pub seek_committed: f64,
    pub seek_at: std::time::Instant,
    pub drag: Option<Action>,
    /// x mouse pas drag pembatas rail mulai (LBUTTONDOWN): lepas
    /// tanpa geser (< 4px) = klik, bukan drag — klik = toggle
    /// HANYA pas sidebar sembunyi (edge handle, v0.1.40);
    /// pas sidebar kelihatan klik pembatas bukan toggle.
    pub divider_down_x: Option<f32>,
    pub tick_count: u64,
    pub maximized: bool,
    /// Rect window normal terakhir + kapan berubah (debounce
    /// simpan di tick): posisi dipulihkan sesudah buka lagi/
    /// reboot (Mr Wan 19:24 WIB, dulu CW_USEDEFAULT kiri atas).
    pub win_normal: Option<oasis::settings::WindowPlacement>,
    pub win_dirty_at: Option<std::time::Instant>,
    pub quit: bool,
    /// Geometri scrollbar panel aktif (x,w,top,bottom,total_h)
    /// buat drag thumb + klik track (Mr Wan 15:30 WIB).
    pub sb_geom: Option<(f32, f32, f32, f32, f32)>,
    pub sb_drag_offset: f32,
    pub layout_rail: f32,
    pub layout_now: f32,
    pub layout_collapsed: bool,
    /// Sidebar sembunyi total (v0.1.39): rail 0px, edge handle di
    /// tepi kiri tetap ada. layout_collapsed dipertahankan supaya
    /// buka-lagi balik ke keadaan semula (lebar/ciut).
    pub layout_hidden: bool,
    /// Panel kanan Now Playing disembunyikan (v0.1.50, Mr Wan
    /// 21:44 WIB): toggle hide/show, persisten settings.json
    /// (np_hidden). Hide -> tepi kanan cuma tombol ">" buat
    /// buka lagi; konten melebar mengisi panel.
    pub np_hidden: bool,
    /// Overlay panel kanan di window sempit (v0.1.50):
    /// w<1080 tidak punya panel docked; QueueToggle membuka
    /// panel Now Playing sebagai overlay 340px (pola fallback
    /// lirik). HANYA lewat aksi eksplisit — bukan default
    /// (queue_open default true tidak boleh memunculkan
    /// overlay sendiri). Esc / NpToggle menutupnya.
    pub np_overlay_open: bool,
    /// Scroll vertikal panel Now Playing (v0.1.50: panel TIDAK
    /// BISA DISCROLL dulu — isi yang tidak muat cuma
    /// disembunyikan guard `if y+.. < bottom`). Sekarang isi
    /// penuh (cover selebar panel + Next + Queue + Credits +
    /// About) digeser -np_scroll di dalam clip, wheel di atas
    /// panel menggeser ini (bukan list_scroll). HANYA wheel
    /// yang menggeser ini — v0.1.52: scroll-lompat ke antrean
    /// (np_scroll_to_queue, 0.1.50/51) DIBUANG, itu yang bikin
    /// antrean MENIMPA card Now Playing (Mr Wan 02:20 WIB).
    pub np_scroll: f32,
    /// Antrean di panel kanan (v0.1.50, Mr Wan 21:53 WIB):
    /// seksi antrean tampil (header + baris) atau tidak.
    /// Default true — antrean memang isi panel kanan, bukan
    /// popout lagi. `queue_open` lama dipakai ulang buat ini
    /// (popout draw_queue_panel DIBUANG).
    pub queue_collapsed: bool,
    /// Drag strip horizontal aktif: (strip, x mulai, scroll
    /// mulai). Lepas = berhenti di situ, tanpa snap
    /// (v0.1.56 fix batch 9, item 6).
    pub strip_drag: Option<(StripKind, f32, f32)>,
    /// Animasi slide strip: (strip, dari, ke, mulai). Tick
    /// 16ms selama animasi (pola hero), 1400ms easeInOutCubic
    /// (v0.1.56 fix batch 9, item 5: dulu 600ms).
    pub strip_anim: Option<(StripKind, f32, f32, std::time::Instant)>,
    /// Durasi animasi strip yang sedang jalan (ms) — chevron
    /// pakai STRIP_ANIM_MS (1400), wheel pakai
    /// STRIP_WHEEL_ANIM_MS (700) per notch (v0.1.56 fix
    /// batch 9, item 5: dulu 600/300). Tick membaca field
    /// ini, bukan konstanta.
    pub strip_anim_dur_ms: u128,
    /// Animasi ikon Lucide (v0.1.56 fix batch 11 W2, Mr Wan
    /// 2026-12-18 18:42 WIB: "jadiin icon-iconnya itu
    /// animated lucide dong.."). SATU slot per ikon yang
    /// punya state — play<->pause, hati like, mode putar,
    /// nav aktif. Pola sama kayak strip_anim: Option +
    /// `*_base` (state terakhir yang sudah mendarat) +
    /// pemicu di actions.rs + expire/edge-detect di tick.
    /// Isi anim = (tujuan, mulai); `from` = base saat
    /// animasi dimulai (play/hati cuma 2 state, jadi
    /// from = !to; mode/nav baca base).
    /// Reduced motion = pemicu no-op + base langsung
    /// di-set (lihat icon_anim_* di actions.rs).
    /// Batch 14: setting "Kurangi animasi" SUDAH ada di
    /// settings.rs (reduce_motion) + toggle Settings —
    /// gerbangnya App.reduce_motion bareng reduced_motion
    /// Windows (SPI_GETCLIENTAREAANIMATION).
    /// Play: tujuan = state playing baru (true = ikon
    /// pause yang dituju).
    pub icon_play_anim: Option<(bool, std::time::Instant)>,
    pub icon_play_base: bool,
    /// Hati: (key lagu, tujuan liked, mulai). Key ikut
    /// supaya ganti lagu TIDAK memicu pop — pop cuma
    /// kalau lagu YANG SAMA berubah liked-nya.
    pub icon_heart_anim: Option<(String, bool, std::time::Instant)>,
    pub icon_heart_base: Option<(String, bool)>,
    /// Mode putar: tujuan = PlayMode baru.
    pub icon_mode_anim: Option<(PlayMode, std::time::Instant)>,
    pub icon_mode_base: PlayMode,
    /// Nav: tab yang BARU jadi aktif (pop di ikon itu).
    /// Local/Settings tidak punya ikon nav utama — base
    /// tetap dicatat, animasi tidak dimulai.
    pub icon_nav_anim: Option<(Tab, std::time::Instant)>,
    pub icon_nav_base: Tab,
    /// Slide prev/next pas diklik (fix16, keyframe Space
    /// iaSlideL/R .5s): (ke kanan?, mulai). Satu slot cukup
    /// — klik terbaru menang.
    pub icon_slide_anim: Option<(bool, std::time::Instant)>,
    /// Pop volume pas tombol mute diklik (fix16, keyframe
    /// Space iaVol/iaPop .55s): mulai.
    pub icon_vol_anim: Option<std::time::Instant>,
    /// Spin gear Settings pas diklik (fix16, keyframe Space
    /// iaSpin .65s): mulai.
    pub icon_settings_anim: Option<std::time::Instant>,
    /// Hover micro-animation Lucide (batch 13 W2):
    /// (nama ikon, pusat x, pusat y) -> saat mouse masuk.
    /// Kunci per INSTANS tombol (bukan per nama) — ikon
    /// yang sama di dua tempat (mis. "search" sidebar +
    /// kotak cari Home) punya entri sendiri-sendiri.
    /// Entri dihapus pas mouse keluar (di draw, lewat
    /// icon_hover_xform_for) atau di-prune tick kalau
    /// sudah lewat durasi + grace (ikon tidak digambar
    /// lagi — menu ditutup, halaman pindah).
    pub icon_hover: Vec<((&'static str, i32, i32), std::time::Instant)>,
    /// Geser jari strip saat ini (px, + = kanan) buat drag
    /// strip (strip_drag_dx dibaca pas drag jalan, 0 pas
    /// tidak drag). v0.1.56 fix batch 9 (spek §27): TIDAK
    /// lagi dipakai buat parallax cover — parallax dihapus,
    /// cover nempel 1:1 ke kartu.
    pub strip_drag_dx: f32,
    /// Offset scroll strip playlist tiap seksi Home (indeks
    /// seksi -> px). Strip Home baru di 0.1.50 (dulu grid).
    pub home_strip_scroll: std::collections::HashMap<usize, f32>,
    /// Geometri strip Home per seksi (total, terlihat, step
    /// kartu) dicatat pas draw, buat pill slide.
    pub home_strip_geom: std::collections::HashMap<usize, (f32, f32, f32)>,
    /// Offset scroll strip LAGU Home (v0.1.51, id lihat
    /// StripKind::HomeSongs) + geometrinya, pola sama.
    pub home_songs_scroll: std::collections::HashMap<usize, f32>,
    pub home_songs_geom: std::collections::HashMap<usize, (f32, f32, f32)>,
    /// Scroll + geometri strip "Recommended artists" Home
    /// (v0.1.52, StripKind::HomeArtists, satu strip saja).
    pub home_artists_scroll: f32,
    pub home_artists_total: f32,
    pub home_artists_view: f32,
    /// Offset scroll + geometri baris lingkaran artis PER
    /// SEKSI Home (batch 10, W4, StripKind::HomeSecArtists):
    /// indeks seksi -> px / (total, terlihat, step).
    pub home_sec_artists_scroll: std::collections::HashMap<usize, f32>,
    pub home_sec_artists_geom: std::collections::HashMap<usize, (f32, f32, f32)>,
    /// Rect strip horizontal (koordinat window, y sudah +
    /// TITLEBAR_H) buat scroll trackpad WM_MOUSEHWHEEL
    /// (v0.1.52): dicatat ulang tiap draw; strip yang
    /// kursornya di atasnya yang digeser.
    pub strip_rects: Vec<(StripKind, D2D_RECT_F)>,
    /// Strip yang scroll-nya SUDAH pernah diatur user /
    /// animasi (batch 14): yang belum pernah disentuh diam
    /// di posisi setengah langkah (strip_rest_scroll) —
    /// kartu parsial di kedua tepi, ikut Space. Tanpa
    /// penanda ini, field 0.0 tidak bisa dibedakan dari
    /// "user sengaja scroll balik ke 0".
    pub strip_scroll_set: std::collections::HashSet<StripKind>,
    /// Titik tekan mouse terakhir (koordinat konten, y
    /// sudah - TITLEBAR_H) — buat skala tekan ikon 0.8
    /// (batch 14, port Space iaHover). Diisi pas
    /// WM_LBUTTONDOWN, dikosongkan pas lepas / pindah.
    pub pressed_xy: Option<(f32, f32)>,
    pub hero_idx: usize,
    pub hero_prev: Option<usize>,
    pub hero_anim: std::time::Instant,
    pub hero_next_at: std::time::Instant,
    pub hero_drag_x: Option<f32>,
    pub hero_rect: Option<D2D_RECT_F>,
    pub radius_factor: f32,
    pub close_to_tray: bool,
    pub hero_auto: bool,
    pub lyrics_auto: bool,
    pub lyrics_highlight: u8,
    pub f13bc: IDWriteTextFormat,
    pub f28bcwrap: IDWriteTextFormat,
    pub f18cwrap: IDWriteTextFormat,
    /// Mode fullscreen Now Playing + lirik gede (overlay
    /// sewindow, Esc keluar). Bukan copy layout Resona.
    pub fullscreen: bool,
    /// Animasi vinyl fullscreen (Mr Wan 21:04 WIB): sudut +
    /// kecepatan sudut (deg/dtk, melambat halus pas pause) +
    /// fase riak resonansi 0..1. Timer cepat hanya saat
    /// fullscreen dan (playing / masih melambat).
    pub vinyl_angle: f32,
    pub vinyl_speed: f32,
    pub vinyl_ripple: f32,
    pub vinyl_last: std::time::Instant,
    pub reduced_motion: bool,
    /// Toggle "Kurangi animasi" di Settings (batch 14,
    /// port Space): mematikan semua motion ikon — gerbang
    /// icon_anim_enabled bareng reduced_motion Windows.
    /// Persisten settings `reduce_motion` (default mati).
    pub reduce_motion: bool,
    pub queue_open: bool,
    /// Mode Queue expand penuh (v0.1.55, Opsi B): panel Queue
    /// jadi tampilan sendiri. Persisten settings
    /// `queue_expanded`; Esc / tombol Kembali keluar mode.
    pub queue_expanded: bool,
    /// Vonis Failed terakhir yang sudah ditangani UI
    /// (v0.1.55 R3, bandingkan `engine.failed_seq`):
    /// auto-recover jalan sekali per kegagalan, maks 3x
    /// per lagu (`recover_attempts` + `recover_key`).
    pub last_failed_seq: u64,
    pub recover_attempts: u8,
    pub recover_key: String,
    pub sleep_menu: bool,
    pub more_menu: bool,
    /// Output audio pilihan (None = default sistem) +
    /// daftar device nyata terakhir dienumerasi + panel picker.
    pub audio_output: Option<String>,
    pub output_devices: Vec<engine::OutputDevice>,
    pub output_menu: bool,
    pub last_output_seq: u64,
    pub sleep_until: Option<std::time::Instant>,
    /// Mini player FLYOUT (batch 14, port Space): panel
    /// 400x232 melayang di atas player bar, pojok kanan
    /// bawah — BUKAN lagi window mini terpisah 460x168
    /// (mode window-mini dihapus). Tutup: tombol expand /
    /// klik luar / Esc, tanpa tombol X.
    pub mini_flyout: bool,
    pub lib_filter: u8,
    /// Mode fullscreen: 0 Both, 1 Cover, 2 Lirik, 3 Video,
    /// 4 Poster (batch 12, W1: cover gede + judul gede).
    pub np_mode: u8,
    pub np_menu: bool,
    pub detail_view: u8,
    pub detail_menu: bool,
    /// Flyout tray (v0.1.44): jendela mini di atas taskbar,
    /// Some = terbuka. flyout_dirty = ada aksi/pesan sesudah
    /// gambar terakhir — tick menggambar ulang cuma kalau
    /// playing atau dirty (bukan tiap 250ms buta).
    pub flyout: Option<flyout::TrayFlyout>,
    pub flyout_dirty: bool,
    /// Warna dominan per key cover (CoverColor APK v17).
    pub cover_colors: Vec<(String, (f32, f32, f32))>,
    /// Warna HERO per key cover (fix16, algoritma Space
    /// coverRGB verbatim — BEDA dari cover_colors di atas
    /// yang pakai dominant() berbobot saturasi). Diisi di
    /// Msg::Thumb bareng cover_colors, dari Cover::
    /// cover_rgb(). Cap 256 FIFO (lebih longgar dari
    /// cover_colors 64 — hero TIDAK BOLEH kehilangan warna
    /// cuma karena 64 cover lain ke-decode duluan; itu akar
    /// hero Negoro Angin abu-abu: bitmap tampil tapi warna
    /// sudah ter-evict dari cover_colors).
    pub hero_colors: Vec<(String, (f32, f32, f32))>,
    pub account_bmp: Option<ID2D1Bitmap>,
    pub mv_status: String,
    /// Terjemahan lirik (APK v28): toggle + bahasa persisten,
    /// baris hasil sejajar indeks lirik asli, status
    /// loading/error jujur di header lirik, menu pill bahasa
    /// floating auto-hide (anchor dari rect pill yang diklik).
    pub lyric_translate: bool,
    pub lyric_translate_lang: String,
    pub translation: Option<Vec<String>>,
    pub translation_key: String,
    pub translation_loading: bool,
    pub translation_status: String,
    pub translation_error_key: String,
    pub translate_menu: bool,
    pub translate_menu_xy: (f32, f32),
    /// Anchor panel dropdown List/Card (digambar terakhir di
    /// draw() biar backdrop auto-hide menang klik luar).
    pub detail_menu_xy: (f32, f32),
    /// Rect panel melayang yang lagi kebuka (koordinat window),
    /// diisi tiap draw; buat auto-hide klik kanan luar.
    pub floating_rects: Vec<D2D_RECT_F>,
    /// Settings APK v33 port desktop (batch 34).
    pub theme: u8,
    /// Bahasa UI (fix21): dari settings.ui_language,
    /// default Indonesia. Dipakai App::tr() di semua draw.
    pub ui_lang: oasis::locale::Lang,
    pub keep_screen: bool,
    pub timeline_style: u8,
    pub timeline_menu: bool,
    pub timeline_menu_xy: (f32, f32),
    pub romanization: bool,
    pub crossfade: bool,
    pub crossfade_secs: f32,
    pub hide_explicit: bool,
    pub hide_video: bool,
    pub quality_stream: u8,
    pub video_quality: u8,
    pub cache_status: String,
    pub peaks: Vec<f32>,
    pub peaks_key: String,
    /// Benih peaks streaming dari cache (sums+counts mentah),
    /// diteruskan ke engine pas StreamReady; None = belum pernah
    /// diputar / bukan stream.
    pub peaks_seed: Option<([f64; 160], [u64; 160])>,
    /// Seq terakhir peaks engine yang sudah ditelan tick.
    pub last_peaks_seq: u64,
    /// Playlist Builder (batch 35): wizard 6 langkah di tab
    /// Library. Default = mock: Santai, genre skip, Sedang,
    /// Campur, Bebas, 20 lagu.
    pub builder_open: bool,
    pub builder_mood: u8,
    pub builder_seed: String,
    pub builder_seed_focus: bool,
    pub builder_genre: Option<u8>,
    pub builder_energy: u8,
    pub builder_lang: u8,
    pub builder_era: u8,
    pub builder_count: u8,
    pub builder_busy: bool,
    pub builder_results: Vec<Track>,
    pub builder_skipped: usize,
    pub builder_requested: usize,
    pub builder_note: String,
    pub builder_saved: Option<usize>,
    /// In-app update desktop (v0.1.45, pola APK Updater.java):
    /// manifest live, popup, cek/unduh yang sedang jalan,
    /// pending yang siap dipasang, dan status nyata buat
    /// Settings (versi terinstall + cek terakhir + hasil).
    /// Musik BERHENTI pas update dipasang (app keluar, helper
    /// ganti exe, app jalan lagi) — itu by design, jangan
    /// diklaim update jalan sambil lagu tetap muter.
    pub update_manifest: Option<oasis::updater::DesktopManifest>,
    pub update_popup: bool,
    pub update_checking: bool,
    pub update_downloading: bool,
    pub update_checked_once: bool,
    pub update_pending: Option<oasis::updater::PendingUpdate>,
    pub update_last_check: String,
    pub update_last_result: String,
    /// Catatan sekali pas start (hasil update sebelumnya dari
    /// update-result.json + helper baru yang ikut dipasang).
    pub update_note: String,
    /// History navigasi halaman (v0.1.46, port APK v30).
    pub nav: oasis::nav::NavHistory,
    /// "Tidak tertarik" (v0.1.46, port APK v21), cermin
    /// settings.json — simpan lewat save_settings().
    pub hidden_tracks: Vec<String>,
    pub hidden_artists: Vec<String>,
    pub hidden_track_names: std::collections::HashMap<String, String>,
    /// Cari lirik manual (v0.1.46, port APK v28): key lagu ->
    /// id LRCLIB pilihan user, cermin settings.json.
    pub lyric_mappings: std::collections::HashMap<String, i64>,
    /// Autoplay radio habis antrean (v0.1.46, port APK v29).
    pub autoplay: bool,
    /// Unduhan offline (v0.1.46, port APK v26), cermin
    /// settings.json.
    pub downloads: Vec<oasis::downloads::DownloadedTrack>,
    pub download_busy: bool,
    /// Jelajah dari server (v0.1.46, port APK v31): kategori
    /// + cover asli per params (None = belum dimuat / tidak
    /// ada cover, gradient jujur). `explore_cats_requested`
    /// = sudah pernah diminta sesi ini.
    pub explore_categories: Vec<oasis::innertube::Category>,
    pub explore_cats_requested: bool,
    pub explore_covers: std::collections::HashMap<String, Option<String>>,
    /// Halaman artis yang sedang dibuka (v0.1.46, port APK v8).
    pub artist_page: Option<oasis::innertube::ArtistPage>,
    pub artist_loading: bool,
    /// Daftar semua artis rekomendasi (v0.1.56 fix batch 4):
    /// halaman daftar dari link "Lihat artis" header Home,
    /// overlay Tab::Home kayak halaman artis. Isi dibaca
    /// live dari home_artists — baris diklik pakai
    /// ArtistCard(i) yang SAMA PERSIS kayak lingkaran.
    pub all_artists_open: bool,
    /// Radio sedang diambil (menu / autoplay), jangan dobel.
    /// `radio_auto` = autoplay habis antrean (tambah ke
    /// antrean); false = radio manual (ganti antrean + putar).
    pub radio_pending: bool,
    pub radio_auto: bool,
    /// Cari lirik manual (v0.1.46): dialog kandidat kebuka +
    /// daftar kandidat + key lagu yang dicari.
    pub lyric_cand_open: bool,
    pub lyric_candidates: Vec<oasis::lrclib::LyricCandidate>,
    pub lyric_cand_key: String,
    pub lyric_cand_busy: bool,
    /// Drag reorder 6-titik (v0.1.46, port APK v27):
    /// (dari, tujuan-saat-ini). Geometri baris dicatat pas
    /// draw buat hitung tujuan dari posisi mouse.
    pub queue_drag: Option<(usize, usize)>,
    pub pl_drag: Option<(usize, usize)>,
    /// Drag FEEL (v0.1.56 fix batch 11 W1, video Nomad):
    /// `drag_grab_dy` = jarak kursor dari tepi atas baris
    /// pas mousedown (koordinat window, ikut TITLEBAR_H);
    /// `drag_lift_top` = tepi atas baris terangkat (konten);
    /// `drag_row_cur` = geser-y kini tiap baris (animasi
    /// menuju drag_row_shift); `drag_line_y` = y kini garis
    /// putus-putus drop (animasi mengejar target); semua
    /// di-reset pas drag mulai/selesai.
    pub drag_grab_dy: f32,
    pub drag_lift_top: f32,
    pub drag_row_cur: Vec<f32>,
    pub drag_line_y: Option<f32>,
    pub drag_anim_last: Option<std::time::Instant>,
    /// (y baris pertama, tinggi baris, indeks lagu pertama
    /// yang tampil) panel antrean; (y, tinggi) baris playlist
    /// lokal. Koordinat konten (sudah termasuk TITLEBAR_H).
    pub drag_geom_queue: Option<(f32, f32, usize)>,
    pub drag_geom_pl: Option<(f32, f32)>,
    /// URL cover yang sedang di-fetch (v0.1.47, Explore):
    /// draw dipanggil tiap frame, tanpa set ini fetch yang
    /// sama di-spawn berulang sebelum masuk cache.
    pub thumb_fetching: std::collections::HashSet<String>,
    /// fix17: kapan sebuah kunci cover BOLEH dicoba lagi
    /// sesudah fetch-nya gagal (throttle 10 dtk, lihat
    /// oasis::THUMB_RETRY_SECS + request_thumb). Tanpa ini,
    /// draw yang tiap frame minta cover yang gagal = spawn
    /// thread baru tiap frame (banjir thread pas offline).
    /// Sukses fetch menghapus entrinya (Msg::Thumb), jadi
    /// eviksi cache nanti boleh fetch ulang langsung.
    pub thumb_retry_at: std::collections::HashMap<String, std::time::Instant>,
    /// fix17: kunci cover yang server jawab 404/410 = cover
    /// memang tidak ada — mati sesi ini (pola
    /// artist_thumb_dead), jangan dihantam ulang tiap 10 dtk.
    /// Home dimuat ulang / cache dibersihkan = dihapus
    /// (URL baru bisa saja hidup lagi).
    pub thumb_dead: std::collections::HashSet<String>,
    /// Panel kanan Now Playing — About the artist (revisi
    /// Resona 0.1.47): halaman artis lagu yang sedang
    /// diputar, dari server; key = lagu saat diminta.
    pub np_artist: Option<oasis::innertube::ArtistPage>,
    pub np_artist_key: String,
    pub np_artist_loading: bool,
    /// Strip horizontal Browse (revisi Resona 0.1.47):
    /// offset scroll px + ukuran total/terlihat (dicatat pas
    /// draw) buat pill slide < >; show_all = grid penuh.
    pub browse_cat_scroll: f32,
    pub browse_cat_total: f32,
    pub browse_cat_view: f32,
    pub browse_show_all: bool,
    /// Strip horizontal Album halaman artis: sama, per strip.
    pub artist_albums_scroll: f32,
    pub artist_albums_total: f32,
    pub artist_albums_view: f32,
    /// Dropdown Settings Theme/Streaming (revisi Resona
    /// 0.1.47): pola timeline_menu (toggle + anchor xy).
    pub theme_menu: bool,
    pub theme_menu_xy: (f32, f32),
    /// Dropdown Settings Bahasa (fix21): pola theme_menu.
    pub language_menu: bool,
    pub language_menu_xy: (f32, f32),
    pub quality_menu: bool,
    pub quality_menu_xy: (f32, f32),
    /// Kartu Featured Home: 0 = tidak ada, 1 = putar, 2 =
    /// acak — diterapkan pas PlaylistTracksDone tiba.
    pub featured_play: u8,
}

pub fn icon_mask(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "play" => include_bytes!("../../assets/icons/icon-play.alpha"),
        "pause" => include_bytes!("../../assets/icons/icon-pause.alpha"),
        "skip-back" => include_bytes!("../../assets/icons/icon-skip-back.alpha"),
        "skip-forward" => include_bytes!("../../assets/icons/icon-skip-forward.alpha"),
        "shuffle" => include_bytes!("../../assets/icons/icon-shuffle.alpha"),
        "repeat" => include_bytes!("../../assets/icons/icon-repeat.alpha"),
        // 0.1.56 fix batch: repeat-1 Lucide ganti repeat-once
        // Phosphor (angka "1" polos, tanpa lingkaran).
        "repeat-1" => include_bytes!("../../assets/icons/icon-repeat-1.alpha"),
        "volume-2" => include_bytes!("../../assets/icons/icon-volume-2.alpha"),
        "volume-x" => include_bytes!("../../assets/icons/icon-volume-x.alpha"),
        "search" => include_bytes!("../../assets/icons/icon-search.alpha"),
        "folder-open" => include_bytes!("../../assets/icons/icon-folder-open.alpha"),
        "music" => include_bytes!("../../assets/icons/icon-music.alpha"),
        "list-music" => include_bytes!("../../assets/icons/icon-list-music.alpha"),
        "list-plus" => include_bytes!("../../assets/icons/icon-list-plus.alpha"),
        "quote" => include_bytes!("../../assets/icons/icon-quote.alpha"),
        "plus" => include_bytes!("../../assets/icons/icon-plus.alpha"),
        "x" => include_bytes!("../../assets/icons/icon-x.alpha"),
        "house" => include_bytes!("../../assets/icons/icon-house.alpha"),
        // fix16: varian SOLID sidebar (port CSS Space
        // .ic.solid): house/compass diisi + cutout panel.
        // fix17 (Mr Wan 06:22 WIB, keputusan dia menang
        // atas Space yang outline): history/library JUGA
        // diisi beneran — history = cakram + jarum cutout,
        // library = 4 batang buku terisi. Lib-chip aktif
        // ikut solid: download/folder-open-solid.
        "house-solid" => include_bytes!("../../assets/icons/icon-house-solid.alpha"),
        "compass-solid" => include_bytes!("../../assets/icons/icon-compass-solid.alpha"),
        "history-solid" => include_bytes!("../../assets/icons/icon-history-solid.alpha"),
        "library-solid" => include_bytes!("../../assets/icons/icon-library-solid.alpha"),
        "download-solid" => include_bytes!("../../assets/icons/icon-download-solid.alpha"),
        "folder-open-solid" => include_bytes!("../../assets/icons/icon-folder-open-solid.alpha"),
        "trash-2" => include_bytes!("../../assets/icons/icon-trash-2.alpha"),
        "check" => include_bytes!("../../assets/icons/icon-check.alpha"),
        "history" => include_bytes!("../../assets/icons/icon-history.alpha"),        "settings" => include_bytes!("../../assets/icons/icon-settings.alpha"),
        "heart" => include_bytes!("../../assets/icons/icon-heart.alpha"),
        "heart-outline" => include_bytes!("../../assets/icons/icon-heart-outline.alpha"),
        "heart-fill" => include_bytes!("../../assets/icons/icon-heart-fill.alpha"),
        "ellipsis" => include_bytes!("../../assets/icons/icon-ellipsis.alpha"),
        "download" => include_bytes!("../../assets/icons/icon-download.alpha"),
        "share" => include_bytes!("../../assets/icons/icon-share.alpha"),
        "compass" => include_bytes!("../../assets/icons/icon-compass.alpha"),
        "moon" => include_bytes!("../../assets/icons/icon-moon.alpha"),
        "library" => include_bytes!("../../assets/icons/icon-library.alpha"),
        "maximize" => include_bytes!("../../assets/icons/icon-maximize.alpha"),
        "picture-in-picture-2" => {
            include_bytes!("../../assets/icons/icon-picture-in-picture-2.alpha")
        }
        "log-in" => include_bytes!("../../assets/icons/icon-log-in.alpha"),
        "log-out" => include_bytes!("../../assets/icons/icon-log-out.alpha"),
        "arrow-left" => include_bytes!("../../assets/icons/icon-arrow-left.alpha"),
        "arrow-right" => include_bytes!("../../assets/icons/icon-arrow-right.alpha"),
        // 0.1.56: Lucide asli (stroke 2/24, round cap/join) buat
        // view Card/List + chevron — lihat
        // scripts/make-lucide-view-icons.py.
        "chevron-left" => include_bytes!("../../assets/icons/icon-chevron-left.alpha"),
        "chevron-right" => include_bytes!("../../assets/icons/icon-chevron-right.alpha"),
        // 0.1.56 fix batch 4 (ITEM C): chevron-up/down Lucide
        // buat prev/next lirik + toggle antrean + ▾ dropdown
        // (dulu glyph teks, tofu di Wine) — mask dari
        // scripts/make-lucide-view-icons.py.
        "chevron-up" => include_bytes!("../../assets/icons/icon-chevron-up.alpha"),
        "chevron-down" => include_bytes!("../../assets/icons/icon-chevron-down.alpha"),
        "layout-list" => include_bytes!("../../assets/icons/icon-layout-list.alpha"),
        "panel-right-close" => include_bytes!("../../assets/icons/icon-panel-right-close.alpha"),
        // 0.1.56 fix batch 3: eye-off (pill hero "Tidak
        // tertarik") + grip-vertical (gagang drag antrean),
        // Lucide asli scripts/make-lucide-view-icons.py.
        "eye-off" => include_bytes!("../../assets/icons/icon-eye-off.alpha"),
        "grip-vertical" => include_bytes!("../../assets/icons/icon-grip-vertical.alpha"),
        // view-card + panel-collapse: CUSTOM persis mock
        // OASIS-REFIX.svg, BUKAN Lucide (tidak ketemu di
        // lucide-react v0.469.0) — jangan diklaim Lucide.
        "view-card" => include_bytes!("../../assets/icons/icon-view-card.alpha"),
        "panel-collapse" => include_bytes!("../../assets/icons/icon-panel-collapse.alpha"),
        _ => return None,
    })
}

/// Bbox glyph terukur dari mask alpha 96x96 (alpha>40):
/// (x, y, lebar, tinggi). Dipakai normalisasi ukuran optik
/// ikon biar nominal sama = terlihat sama gede.
pub fn icon_bbox(name: &str) -> (f32, f32, f32, f32) {
    match name {
        "maximize" => (8.0, 8.0, 81.0, 81.0),
        "check" => (12.0, 20.0, 73.0, 53.0),
        "history" => (8.0, 8.0, 80.0, 80.0),
        // fix16: varian SOLID sidebar (port CSS Space
        // .ic.solid) — bbox dari --check generator.
        // fix17: history/library-solid TERISI (bbox baru
        // --check) + download/folder-open-solid lib-chip.
        "house-solid" => (12.0, 8.0, 73.0, 77.0),
        "compass-solid" => (8.0, 8.0, 81.0, 81.0),
        "history-solid" => (12.0, 12.0, 73.0, 73.0),
        "library-solid" => (9.0, 16.0, 78.0, 66.0),
        "download-solid" => (12.0, 12.0, 73.0, 73.0),
        "folder-open-solid" => (8.0, 12.0, 80.0, 69.0),
        "compass" => (4.0, 4.0, 89.0, 89.0),
        "download" => (8.0, 8.0, 81.0, 81.0),
        "folder-open" => (4.0, 8.0, 88.0, 77.0),
        "settings" => (7.0, 4.0, 82.0, 89.0),
        "heart" => (4.0, 8.0, 89.0, 81.0),
        "heart-outline" => (4.0, 8.0, 89.0, 81.0),
        "heart-fill" => (8.0, 12.0, 81.0, 72.0),
        "ellipsis" => (12.0, 40.0, 73.0, 17.0),
        "house" => (8.0, 4.0, 81.0, 85.0),
        "library" => (12.0, 12.0, 73.0, 73.0),
        "list-music" => (8.0, 20.0, 81.0, 57.0),
        "list-plus" => (8.0, 20.0, 81.0, 57.0),
        "search" => (8.0, 8.0, 81.0, 81.0),
        "moon" => (8.0, 8.0, 81.0, 80.0),
        "music" => (8.0, 8.0, 81.0, 81.0),
        // 0.1.56 fix batch 5 ITEM 6: pause SOLID (2 bar isi
        // penuh, dulu 2 rect STROKE). Bbox baru --check.
        "pause" => (24.0, 16.0, 49.0, 65.0),
        // 0.1.56 fix batch 5 ITEM 6: play/skip SOLID (isi
        // penuh, dulu STROKE) — bbox baru dari --check generator.
        // fix16: polygon-stroke (isi + stroke 2 round join) =
        // bbox membesar 1 unit tiap sisi (play 20,8,65,81;
        // skip 16,12,65,73).
        "play" => (20.0, 8.0, 65.0, 81.0),
        "plus" => (16.0, 16.0, 65.0, 65.0),
        "quote" => (8.0, 8.0, 81.0, 81.0),
        "repeat" => (8.0, 4.0, 81.0, 89.0),
        "repeat-1" => (8.0, 4.0, 81.0, 89.0),
        "share" => (12.0, 4.0, 73.0, 89.0),
        "shuffle" => (4.0, 4.0, 89.0, 89.0),
        "skip-back" => (16.0, 12.0, 65.0, 73.0),
        "skip-forward" => (16.0, 12.0, 65.0, 73.0),
        "volume-2" => (4.0, 11.0, 88.0, 74.0),
        "volume-x" => (4.0, 11.0, 89.0, 74.0),
        "picture-in-picture-2" => (4.0, 12.0, 89.0, 73.0),
        // 0.1.56 fix batch: log-in/log-out Lucide ganti
        // sign-in/sign-out Phosphor (scripts/make-lucide-view-icons.py
        // --check: keduanya (8,8,81,81)).
        "log-out" => (8.0, 8.0, 81.0, 81.0),
        // 0.1.56: diukur scripts/make-lucide-view-icons.py --check
        // (alpha>40). Chevron 4.5x9 grid 24 -> mask 33x57.
        "chevron-left" => (32.0, 20.0, 33.0, 57.0),
        "chevron-right" => (32.0, 20.0, 33.0, 57.0),
        // 0.1.56 fix batch 4: --check generator (alpha>40).
        // Chevron-up/down = transpose kiri/kanan (57x33).
        "chevron-up" => (20.0, 32.0, 57.0, 33.0),
        "chevron-down" => (20.0, 32.0, 57.0, 33.0),
        // 0.1.56 fix batch 3: _rect stroke tengah — bbox baru
        // --check (dulu outline PIL ke dalam, 4px lebih kecil
        // tiap sisi + slit terlalu sempit).
        "layout-list" => (8.0, 8.0, 81.0, 81.0),
        "panel-right-close" => (8.0, 8.0, 81.0, 81.0),
        "view-card" => (8.0, 8.0, 81.0, 81.0),
        "panel-collapse" => (8.0, 8.0, 81.0, 81.0),
        "log-in" => (8.0, 8.0, 81.0, 81.0),
        "arrow-left" => (16.0, 16.0, 65.0, 65.0),
        "arrow-right" => (16.0, 16.0, 65.0, 65.0),
        "trash-2" => (8.0, 4.0, 81.0, 89.0),
        // 0.1.56 fix batch 3: --check generator (alpha>40).
        "eye-off" => (3.0, 4.0, 90.0, 89.0),
        "grip-vertical" => (28.0, 12.0, 41.0, 73.0),
        "x" => (20.0, 20.0, 57.0, 57.0),
        _ => (9.0, 9.0, 78.0, 78.0),
    }
}

fn make_format(
    dw: &IDWriteFactory,
    size: f32,
    weight: DWRITE_FONT_WEIGHT,
    align: DWRITE_TEXT_ALIGNMENT,
    wrap: bool,
) -> IDWriteTextFormat {
    unsafe {
        let fmt = dw
            .CreateTextFormat(
                w!("Segoe UI"),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!("id-ID"),
            )
            .expect("text format");
        let _ = fmt.SetTextAlignment(align);
        if wrap {
            let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR);
            let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP);
        } else {
            let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            // Ellipsis rapi buat judul panjang, bukan kepotong kasar.
            if let Ok(sign) = dw.CreateEllipsisTrimmingSign(&fmt) {
                let trimming = DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                    delimiter: 0,
                    delimiterCount: 0,
                };
                let _ = fmt.SetTrimming(&trimming, &sign);
            }
        }
        fmt
    }
}

const WM_ASYNC: u32 = WM_APP + 2;
const TIMER_TICK: usize = 1;
/// Pesan terdaftar buat launch kedua: instance yang sudah
/// jalan yang menerima, window-nya difokus/restore dari tray.
static WM_SHOW_EXISTING: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Single-instance (Mr Wan 2026-12-11 00:12 WIB: Oasis bisa
/// dibuka banyak-banyak jadi bentrok). Mutex bernama: yang
/// kalah balapan tidak bikin window/proses baru, dia kirim
/// pesan ke window lama (fokus, restore dari tray/minimize)
/// lalu keluar. True = proses ini yang utama, lanjut buka.
fn claim_single_instance() -> bool {
    use windows::Win32::Foundation::GetLastError;
    use windows::Win32::System::Threading::CreateMutexW;
    unsafe {
        let show_msg = RegisterWindowMessageW(w!("OasisShowExisting"));
        WM_SHOW_EXISTING.store(show_msg, std::sync::atomic::Ordering::Relaxed);
        let _mutex = CreateMutexW(None, false, w!("Local\\OasisSingleInstance"));
        if GetLastError().0 != 183 {
            // ERROR_ALREADY_EXISTS bukan: kita instance pertama.
            // Handle mutex sengaja tidak ditutup (hidup selama
            // proses, OS yang beresin pas keluar).
            return true;
        }
        // Instance lama sudah jalan: bangunkan window-nya.
        // Window bisa belum kebuat kalau launch barengan persis,
        // jadi coba beberapa kali sebelum menyerah diam.
        let _ = AllowSetForegroundWindow(u32::MAX);
        for _ in 0..30 {
            let hwnd = FindWindowW(w!("OasisWindow"), None);
            if hwnd.0 != 0 {
                let _ = PostMessageW(hwnd, show_msg, WPARAM(0), LPARAM(0));
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        false
    }
}

/// Work area semua monitor yang ada sekarang + fallback
/// (monitor di bawah cursor, kalau gagal monitor utama).
/// Buat validasi rect tersimpan: monitor dicabut/resolusi
/// berubah tidak boleh bikin window nyangkut di luar layar.
fn monitor_work_areas() -> (Vec<(i32, i32, i32, i32)>, (i32, i32, i32, i32)) {
    unsafe extern "system" fn cb(
        mon: HMONITOR,
        _hdc: HDC,
        _rc: *mut RECT,
        data: LPARAM,
    ) -> windows::Win32::Foundation::BOOL {
        let out = &mut *(data.0 as *mut Vec<((i32, i32, i32, i32), bool)>);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(mon, &mut mi).as_bool() {
            let w = mi.rcWork;
            out.push(((w.left, w.top, w.right, w.bottom), mi.dwFlags & 1 != 0));
        }
        windows::Win32::Foundation::BOOL(1)
    }
    unsafe {
        let mut found: Vec<((i32, i32, i32, i32), bool)> = Vec::new();
        let _ = EnumDisplayMonitors(None, None, Some(cb), LPARAM(&mut found as *mut _ as isize));
        let monitors: Vec<_> = found.iter().map(|(w, _)| *w).collect();
        let mut pt = windows::Win32::Foundation::POINT::default();
        let cursor_work = if GetCursorPos(&mut pt).is_ok() {
            let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(mon, &mut mi).as_bool() {
                let w = mi.rcWork;
                Some((w.left, w.top, w.right, w.bottom))
            } else {
                None
            }
        } else {
            None
        };
        let fallback = cursor_work
            .or_else(|| found.iter().find(|(_, primary)| *primary).map(|(w, _)| *w))
            .or_else(|| monitors.first().copied())
            .unwrap_or((0, 0, 1920, 1080));
        (monitors, fallback)
    }
}

pub fn run() {
    if !claim_single_instance() {
        return;
    }
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let hinst = GetModuleHandleW(None).expect("module");
        let class_name = w!("OasisWindow");
        // Ikon logo gelombang dari resource exe (ID 1 di oasis.rc):
        // class icon + WM_SETICON biar taskbar/titlebar beneran
        // pakai ikon Oasis, bukan ikon default Windows.
        let app_icon = LoadIconW(hinst, windows::core::PCWSTR(1 as *const u16)).unwrap_or_default();
        let wc = WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst.into(),
            lpszClassName: class_name,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: app_icon,
            hbrBackground: windows::Win32::Graphics::Gdi::HBRUSH(0),
            ..Default::default()
        };
        RegisterClassW(&wc);
        flyout::register_class(hinst.into());
        // Nama app buat overlay Windows/SMTC/taskbar: Oasis.
        let _ = windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(w!("Oasis"));
        // Posisi terakhir dipulihkan (validasi monitor yang ada);
        // belum ada data = center monitor cursor/utama. Dulu
        // CW_USEDEFAULT: tiap buka/reboot nongol kiri atas.
        let settings = oasis::settings::load();
        set_theme(settings.theme);
        oasis::innertube::set_quality(settings.quality_stream);
        let (monitors, fallback) = monitor_work_areas();
        let placement =
            oasis::settings::resolve_window_placement(settings.window, &monitors, fallback);
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_name,
            w!("Oasis — Open Audio Streaming & Internal Songs"),
            // Frameless: tanpa caption putih Windows; resize tepi +
            // minimize/maximize tetap dari WS_THICKFRAME dkk,
            // titlebar digambar sendiri (draw_titlebar).
            WS_POPUP | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU,
            placement.x,
            placement.y,
            placement.w,
            placement.h,
            None,
            None,
            hinst,
            None,
        );
        DragAcceptFiles(hwnd, true);
        let _ = SendMessageW(hwnd, WM_SETICON, WPARAM(1), LPARAM(app_icon.0 as isize));
        let _ = SendMessageW(hwnd, WM_SETICON, WPARAM(0), LPARAM(app_icon.0 as isize));
        // DWM gelap buat sisa frame (bayangan/border) menyatu UI.
        set_dark_frame(hwnd);
        let tray_icon =
            LoadIconW(hinst, windows::core::PCWSTR(2 as *const u16)).unwrap_or(app_icon);
        add_tray_icon(hwnd, tray_icon);
        let dpi = GetDpiForWindow(hwnd).max(96) as f32;
        let scale = dpi / 96.0;
        let factory: ID2D1Factory =
            D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).expect("d2d");
        let mut client = RECT::default();
        let _ = GetClientRect(hwnd, &mut client);
        let target = factory
            .CreateHwndRenderTarget(
                &D2D1_RENDER_TARGET_PROPERTIES {
                    pixelFormat: windows::Win32::Graphics::Direct2D::Common::D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode:
                            windows::Win32::Graphics::Direct2D::Common::D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: dpi,
                    dpiY: dpi,
                    ..Default::default()
                },
                &D2D1_HWND_RENDER_TARGET_PROPERTIES {
                    hwnd,
                    pixelSize: D2D_SIZE_U {
                        width: (client.right - client.left).max(1) as u32,
                        height: (client.bottom - client.top).max(1) as u32,
                    },
                    presentOptions: D2D1_PRESENT_OPTIONS_NONE,
                },
            )
            .expect("render target");
        let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).expect("dwrite");
        let (tx, rx) = channel::<Msg>();
        let (smtc_tx, smtc_rx) = channel::<SmtcEvent>();
        let engine = Engine::spawn();
        engine.send(Cmd::Volume(settings.volume));
        engine.send(Cmd::SetCrossfade(settings.crossfade));
        engine.send(Cmd::SetCrossfadeSecs(settings.crossfade_secs));
        engine.send(Cmd::SetOutput(settings.audio_output.clone()));
        let mut queue = Queue::new();
        // v0.1.54: pulihkan sebagai MODE gabungan, bukan dua
        // field mentah — settings lama (<=0.1.53) bisa nyimpen
        // shuffle+repeat dua-duanya nyala; mode = shuffle
        // menang (sama kayak play_mode()). Antrean masih
        // kosong di sini, jadi set_play_mode tidak mengacak
        // apa-apa; queue.set() di bawah yang menerapkan
        // flag shuffle pas rebuild order.
        queue.set_play_mode(if settings.shuffle {
            PlayMode::Shuffle
        } else {
            match settings.repeat {
                Repeat::Off => PlayMode::Off,
                Repeat::All => PlayMode::RepeatAll,
                Repeat::One => PlayMode::RepeatOne,
            }
        });
        if !settings.queue.is_empty() {
            queue.set(settings.queue.clone(), settings.queue_index);
        }
        // v0.1.56 fix batch 11 W2: mode awal (hasil restore
        // settings) dibaca DI SINI — queue dipindah ke struct
        // di bawah, jadi tidak bisa dibaca sesudahnya.
        let init_mode = queue.play_mode();
        let app = Box::new(App {
            hwnd,
            factory,
            target,
            f11: make_format(
                &dw,
                11.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            ),
            f11wrap: make_format(
                &dw,
                11.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                true,
            ),
            f12: make_format(
                &dw,
                12.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            ),
            f12wrap: make_format(
                &dw,
                12.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                true,
            ),
            f12c: make_format(
                &dw,
                12.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            ),
            f12r: make_format(
                &dw,
                12.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_TRAILING,
                false,
            ),
            f13c: make_format(
                &dw,
                13.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            ),
            f13: make_format(
                &dw,
                13.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            ),
            f13b: make_format(
                &dw,
                13.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            ),
            f13bc: make_format(
                &dw,
                13.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            ),
            f28bcwrap: make_format(
                &dw,
                28.0,
                DWRITE_FONT_WEIGHT_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                true,
            ),
            f18cwrap: make_format(
                &dw,
                18.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                true,
            ),
            f15b: make_format(
                &dw,
                15.0,
                DWRITE_FONT_WEIGHT_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            ),
            f15bc: make_format(
                &dw,
                15.0,
                DWRITE_FONT_WEIGHT_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            ),
            f12cwrap: make_format(
                &dw,
                12.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                true,
            ),
            f20b: make_format(
                &dw,
                20.0,
                DWRITE_FONT_WEIGHT_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            ),
            f14cwrap: make_format(
                &dw,
                14.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                true,
            ),
            f16bcwrap: make_format(
                &dw,
                16.0,
                DWRITE_FONT_WEIGHT_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                true,
            ),
            dw,
            scale,
            w: (client.right - client.left) as f32 / scale,
            h: (client.bottom - client.top) as f32 / scale,
            hits: Vec::new(),
            mouse: (-1.0, -1.0),
            icon_cache: Vec::new(),
            logo_bmp: None,
            splash_bmp: None,
            empty_bmp: None,
            splash_size: (0, 0),
            splash_until: std::time::Instant::now() + std::time::Duration::from_millis(1600),
            splash_done: false,
            brush_cache: std::cell::RefCell::new(Vec::new()),
            tab: Tab::Home,
            search_text: String::new(),
            search_focus: false,
            caret_on: true,
            yt_results: Vec::new(),
            home_sections: Vec::new(),
            home_requested: false,
            detail: None,
            playlists: settings.playlists.clone(),
            pl_open: None,
            pl_name_text: String::new(),
            pl_focus: false,
            add_menu: None,
            add_menu_scroll: 0.0,
            add_menu_max_scroll: 0.0,
            bulk_add: None,
            pinned_home: settings.pinned_home.clone(),
            home_artists: Vec::new(),
            artist_thumbs: std::collections::HashMap::new(),
            artist_thumb_fetching: std::collections::HashSet::new(),
            artist_thumb_dead: std::collections::HashSet::new(),
            artist_thumbs_disk_loaded: false,
            lib_plus_menu: false,
            import_open: false,
            import_link_text: String::new(),
            import_link_focus: false,
            import_name_text: String::new(),
            import_name_focus: false,
            import_busy: false,
            pl_menu: None,
            pl_rename_idx: None,
            pl_rename_focus: false,
            download_queue: Vec::new(),
            local_tracks: Vec::new(),
            local_folder: settings.last_folder.clone(),
            queue,
            engine,
            volume: settings.volume,
            muted_vol: None,
            playing: false,
            started: false,
            pos_sec: 0.0,
            status: "Memuat Home…".into(),
            loading: false,
            visitor: None,
            auth: oasis::auth::load_session(),
            auth_panel: false,
            auth_focus: false,
            auth_cookie_text: String::new(),
            auth_busy: false,
            lyrics_open: false,
            lyrics: None,
            lyric_attempts: Vec::new(),
            lyrics_key: String::new(),
            lyrics_scroll: 0.0,
            lyrics_query: String::new(),
            lyrics_search_focus: false,
            lyrics_match: 0,
            list_scroll: 0.0,
            cover_bmp: None,
            cover_key: String::new(),
            cover_bytes: None,
            thumbs: oasis::cache::LruCache::new(36),
            thumbs_big: oasis::cache::LruCache::new(15),
            smtc: Smtc::register(hwnd, smtc_tx),
            tx,
            rx,
            smtc_rx,
            last_ended_seq: 0,
            play_gen: 0,
            pending_seek: None,
            pending_pause: false,
            seek_committed: 0.0,
            seek_at: std::time::Instant::now(),
            drag: None,
            divider_down_x: None,
            tick_count: 0,
            maximized: placement.maximized,
            win_normal: Some(placement),
            win_dirty_at: None,
            quit: false,
            sb_geom: None,
            sb_drag_offset: 0.0,
            // Batch 14 (port Space): rail terbuka ikut lebar
            // window — 192px (>1240px) / 176px (<=1240px).
            // Drag pembatas tetap bisa mengubahnya selama
            // sesi, tapi resize window menjepit lagi ke
            // breakpoint (lihat WM_SIZE).
            layout_rail: oasis::rail_open_w(placement.w as f32),
            layout_now: settings.layout_now.clamp(220.0, 420.0),
            layout_collapsed: settings.layout_collapsed,
            layout_hidden: settings.layout_hidden,
            np_hidden: settings.np_hidden,
            np_overlay_open: false,
            np_scroll: 0.0,
            // v0.1.55: mode expand yang dipulihkan dari
            // settings TIDAK boleh langsung ciut lagi
            // (queue_collapsed tidak persisten, default
            // true) — expand = antrean terbuka penuh.
            queue_collapsed: !settings.queue_expanded,
            strip_drag: None,
            strip_anim: None,
            strip_anim_dur_ms: oasis::STRIP_ANIM_MS,
            icon_play_anim: None,
            icon_play_base: false,
            icon_heart_anim: None,
            icon_heart_base: None,
            icon_mode_anim: None,
            // Base mode = mode hasil restore settings (bukan
            // Off mentah) — kalau tidak, tick pertama langsung
            // memicu flip palsu.
            icon_mode_base: init_mode,
            icon_nav_anim: None,
            icon_nav_base: Tab::Home,
            icon_slide_anim: None,
            icon_vol_anim: None,
            icon_settings_anim: None,
            icon_hover: Vec::new(),
            strip_drag_dx: 0.0,
            home_strip_scroll: std::collections::HashMap::new(),
            home_strip_geom: std::collections::HashMap::new(),
            home_songs_scroll: std::collections::HashMap::new(),
            home_songs_geom: std::collections::HashMap::new(),
            home_artists_scroll: 0.0,
            home_artists_total: 0.0,
            home_artists_view: 0.0,
            home_sec_artists_scroll: std::collections::HashMap::new(),
            home_sec_artists_geom: std::collections::HashMap::new(),
            strip_rects: Vec::new(),
            strip_scroll_set: std::collections::HashSet::new(),
            pressed_xy: None,
            hero_idx: 0,
            hero_prev: None,
            hero_anim: std::time::Instant::now(),
            hero_next_at: std::time::Instant::now() + std::time::Duration::from_secs(5),
            hero_drag_x: None,
            hero_rect: None,
            radius_factor: settings.radius_factor.clamp(0.6, 1.4),
            close_to_tray: settings.close_to_tray,
            hero_auto: settings.hero_auto,
            lyrics_auto: settings.lyrics_auto,
            lyrics_highlight: settings.lyrics_highlight.min(2),
            fullscreen: false,
            vinyl_angle: 0.0,
            vinyl_speed: 0.0,
            vinyl_ripple: 0.0,
            vinyl_last: std::time::Instant::now(),
            reduced_motion: false,
            reduce_motion: settings.reduce_motion,
            queue_open: true,
            queue_expanded: settings.queue_expanded,
            last_failed_seq: 0,
            recover_attempts: 0,
            recover_key: String::new(),
            sleep_menu: false,
            more_menu: false,
            audio_output: settings.audio_output.clone(),
            output_devices: Vec::new(),
            output_menu: false,
            last_output_seq: 0,
            sleep_until: None,
            mini_flyout: false,
            lib_filter: 0,
            np_mode: settings.np_mode.min(4),
            np_menu: false,
            detail_view: settings.detail_view.min(1),
            detail_menu: false,
            flyout: None,
            flyout_dirty: false,
            cover_colors: Vec::new(),
            hero_colors: Vec::new(),
            account_bmp: None,
            mv_status: String::new(),
            lyric_translate: settings.lyric_translate,
            lyric_translate_lang: oasis::translate::valid_label(&settings.lyric_translate_lang)
                .to_string(),
            translation: None,
            translation_key: String::new(),
            translation_loading: false,
            translation_status: String::new(),
            translation_error_key: String::new(),
            translate_menu: false,
            translate_menu_xy: (0.0, 0.0),
            detail_menu_xy: (0.0, 0.0),
            floating_rects: Vec::new(),
            theme: settings.theme.min(3),
            ui_lang: oasis::locale::Lang::from_label(&settings.ui_language),
            keep_screen: settings.keep_screen,
            timeline_style: settings.timeline_style.min(3),
            timeline_menu: false,
            timeline_menu_xy: (0.0, 0.0),
            language_menu: false,
            language_menu_xy: (0.0, 0.0),
            romanization: settings.romanization,
            crossfade: settings.crossfade,
            crossfade_secs: settings.crossfade_secs,
            hide_explicit: settings.hide_explicit,
            hide_video: settings.hide_video,
            quality_stream: settings.quality_stream.min(2),
            video_quality: settings.video_quality.min(1),
            cache_status: String::new(),
            peaks: Vec::new(),
            peaks_key: String::new(),
            peaks_seed: None,
            last_peaks_seq: 0,
            builder_open: false,
            builder_mood: 0,
            builder_seed: String::new(),
            builder_seed_focus: false,
            builder_genre: None,
            builder_energy: 1,
            builder_lang: 2,
            builder_era: 2,
            builder_count: 1,
            builder_busy: false,
            builder_results: Vec::new(),
            builder_skipped: 0,
            builder_requested: 0,
            builder_note: String::new(),
            builder_saved: None,
            update_manifest: None,
            update_popup: false,
            update_checking: false,
            update_downloading: false,
            update_checked_once: false,
            update_pending: None,
            update_last_check: settings.update_last_check.clone(),
            update_last_result: settings.update_last_result.clone(),
            update_note: String::new(),
            nav: oasis::nav::NavHistory::new(),
            hidden_tracks: settings.hidden_tracks.clone(),
            hidden_artists: settings.hidden_artists.clone(),
            hidden_track_names: settings.hidden_track_names.clone(),
            lyric_mappings: settings.lyric_mappings.clone(),
            autoplay: settings.autoplay,
            downloads: settings.downloads.clone(),
            download_busy: false,
            explore_categories: Vec::new(),
            explore_cats_requested: false,
            explore_covers: std::collections::HashMap::new(),
            artist_page: None,
            artist_loading: false,
            all_artists_open: false,
            radio_pending: false,
            radio_auto: false,
            lyric_cand_open: false,
            lyric_candidates: Vec::new(),
            lyric_cand_key: String::new(),
            lyric_cand_busy: false,
            queue_drag: None,
            pl_drag: None,
            drag_grab_dy: 0.0,
            drag_lift_top: 0.0,
            drag_row_cur: Vec::new(),
            drag_line_y: None,
            drag_anim_last: None,
            drag_geom_queue: None,
            drag_geom_pl: None,
            thumb_retry_at: std::collections::HashMap::new(),
            thumb_dead: std::collections::HashSet::new(),
            thumb_fetching: std::collections::HashSet::new(),
            np_artist: None,
            np_artist_key: String::new(),
            np_artist_loading: false,
            browse_cat_scroll: 0.0,
            browse_cat_total: 0.0,
            browse_cat_view: 0.0,
            browse_show_all: false,
            artist_albums_scroll: 0.0,
            artist_albums_total: 0.0,
            artist_albums_view: 0.0,
            theme_menu: false,
            theme_menu_xy: (0.0, 0.0),
            quality_menu: false,
            quality_menu_xy: (0.0, 0.0),
            featured_play: 0,
        });
        let ptr = Box::into_raw(app);
        // In-app update desktop (v0.1.45): hasil update
        // sebelumnya dibaca SEKALI di sini (file-nya dihapus
        // take_update_result), lalu helper baru yang ikut
        // diunduh dipasang ke samping Oasis.exe (helper tidak
        // jalan saat ini, jadi tidak terkunci). Keduanya
        // dilaporkan jujur di status + Settings.
        let mut start_note = String::new();
        if let Some(res) = oasis::updater::take_update_result() {
            start_note = res.message();
        }
        if let Some(note) = oasis::updater::install_staged_helper() {
            if start_note.is_empty() {
                start_note = note;
            } else {
                start_note = format!("{start_note} {note}");
            }
        }
        if !start_note.is_empty() {
            (*ptr).update_note = start_note.clone();
            (*ptr).update_last_result = start_note.clone();
            (*ptr).status = start_note;
            (*ptr).save_settings();
        }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr as isize);
        // Folder terakhir discan ulang di background.
        if let Some(folder) = settings.last_folder.clone() {
            (*ptr).spawn_scan(folder);
        }
        let _ = SetTimer(hwnd, TIMER_TICK, 250, None);
        // Maximized tersimpan: buka langsung maximized, rect
        // normal hasil CreateWindow jadi tujuan restore.
        let _ = ShowWindow(
            hwnd,
            if placement.maximized {
                SW_MAXIMIZE
            } else {
                SW_SHOW
            },
        );
        (*ptr).capture_window();
        if settings.keep_screen {
            apply_keep_screen(true);
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

/// Keep screen on APK: cegah layar mati selama Oasis kebuka.
pub fn apply_keep_screen(on: bool) {
    unsafe {
        use windows::Win32::System::Power::{
            SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED,
        };
        if on {
            SetThreadExecutionState(ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED);
        } else {
            SetThreadExecutionState(ES_CONTINUOUS);
        }
    }
}

unsafe fn app_from(hwnd: HWND) -> Option<&'static mut App> {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;
    if ptr.is_null() {
        None
    } else {
        Some(&mut *ptr)
    }
}

/// Baca teks clipboard (Ctrl+V di kotak cookie cadangan/search).
pub fn paste_text() -> Option<String> {
    use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    unsafe {
        OpenClipboard(None).ok()?;
        let handle = GetClipboardData(13).ok()?; // CF_UNICODETEXT
        let ptr = GlobalLock(windows::Win32::Foundation::HGLOBAL(
            handle.0 as *mut core::ffi::c_void,
        )) as *const u16;
        if ptr.is_null() {
            let _ = CloseClipboard();
            return None;
        }
        let mut len = 0usize;
        while *ptr.add(len) != 0 && len < 16384 {
            len += 1;
        }
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len));
        let _ = GlobalUnlock(windows::Win32::Foundation::HGLOBAL(
            handle.0 as *mut core::ffi::c_void,
        ));
        let _ = CloseClipboard();
        Some(text)
    }
}

/// Tulis teks ke clipboard (menu "Copy link", v0.1.52).
/// Sukses = sistem yang punya handle sesudahnya (jangan
/// di-free); gagal = dibersihkan lagi.
/// v0.1.55 R4 (0.1.52: status bilang berhasil tapi clipboard
/// kosong — tidak bisa dibedakan gagal-di-mana): (1) retry
/// `OpenClipboard` sampai 5x (20/20/40/80ms) kalau clipboard
/// lagi dikunci app lain — dulu sekali gagal langsung false;
/// (2) verifikasi balik: baca isi clipboard sesudah tulis,
/// harus sama persis dengan yang diminta — kalau kosong/beda,
/// laporkan GAGAL (status jujur) walau SetClipboardData
/// mengembalikan ok. Tanpa verifikasi, "berhasil tapi kosong"
/// tidak akan pernah ketahuan.
pub fn copy_text(text: &str) -> bool {
    use windows::Win32::Foundation::GlobalFree;
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    unsafe {
        // Clipboard bisa dikunci app lain sepersekian detik
        // (khususnya sesudah copy dari app lain): retry
        // berbatas, jangan sekali-gagal-langsung-menyerah
        // dan jangan loop tanpa henti.
        let mut opened = false;
        for wait_ms in [0u64, 20, 20, 40, 80] {
            if wait_ms > 0 {
                std::thread::sleep(std::time::Duration::from_millis(wait_ms));
            }
            if OpenClipboard(None).is_ok() {
                opened = true;
                break;
            }
        }
        if !opened {
            oasis::settings::log_error(
                "copy link gagal: OpenClipboard ditolak 5x (clipboard sibuk)",
            );
            return false;
        }
        let _ = EmptyClipboard();
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let Ok(handle) = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2) else {
            let _ = CloseClipboard();
            oasis::settings::log_error("copy link gagal: GlobalAlloc clipboard");
            return false;
        };
        let ptr = GlobalLock(handle) as *mut u16;
        if ptr.is_null() {
            let _ = GlobalFree(handle);
            let _ = CloseClipboard();
            oasis::settings::log_error("copy link gagal: GlobalLock clipboard");
            return false;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        let _ = GlobalUnlock(handle);
        let ok =
            SetClipboardData(13, windows::Win32::Foundation::HANDLE(handle.0 as isize)).is_ok();
        if !ok {
            let _ = GlobalFree(handle);
            let _ = CloseClipboard();
            oasis::settings::log_error("copy link gagal: SetClipboardData ditolak sistem");
            return false;
        }
        let _ = CloseClipboard();
        // Verifikasi balik: isi clipboard harus sama persis.
        match paste_text() {
            Some(got) if got == text => true,
            Some(got) => {
                oasis::settings::log_error(&format!(
                    "copy link gagal verifikasi: clipboard berisi {got:?}, bukan yang diminta"
                ));
                false
            }
            None => {
                oasis::settings::log_error(
                    "copy link gagal verifikasi: clipboard tidak bisa dibaca balik",
                );
                false
            }
        }
    }
}

/// Buka URL di browser sistem (halaman resmi Google buat login).
pub fn open_browser(url: &str) {
    let wide: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let _ = windows::Win32::UI::Shell::ShellExecuteW(
            None,
            windows::core::w!("open"),
            windows::core::PCWSTR(wide.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        );
    }
}

/// Paksa frame DWM gelap (kalau Windows mendukung): immersive
/// dark mode + warna caption/border teal pekat, bukan putih.
pub fn set_dark_frame(hwnd: HWND) {
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: HWND,
            attr: u32,
            value: *const core::ffi::c_void,
            size: u32,
        ) -> i32;
    }
    unsafe {
        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(hwnd, 20, &dark as *const i32 as *const _, 4);
        // COLORREF 0x00BBGGRR buat #041C24.
        // Sudut window rounded beneran (Mr Wan 16:26 WIB):
        // DWMWA_WINDOW_CORNER_PREFERENCE=33, DWMWCP_ROUND=2.
        let corner: i32 = 2;
        let _ = DwmSetWindowAttribute(hwnd, 33, &corner as *const i32 as *const _, 4);
        let caption: u32 = 0x001B1404;
        let _ = DwmSetWindowAttribute(hwnd, 35, &caption as *const u32 as *const _, 4);
        let _ = DwmSetWindowAttribute(hwnd, 34, &caption as *const u32 as *const _, 4);
    }
}

/// Sudut window aplikasi rounded jelas (Mr Wan 21:20 WIB):
/// DWM corner preference saja tidak cukup di WS_POPUP
/// (sudut kotak bocor), jadi region window dipotong rounded
/// radius RADIUS_LG x faktor, selaras panel di dalamnya.
/// Maximized = kotak penuh (region dilepas), mini/normal
/// sama-sama rounded. Dipanggil tiap WM_SIZE + ganti faktor.
pub fn apply_window_region(
    hwnd: HWND,
    w_px: i32,
    h_px: i32,
    scale: f32,
    factor: f32,
    maximized: bool,
) {
    unsafe {
        if maximized || w_px <= 0 || h_px <= 0 {
            let _ = SetWindowRgn(hwnd, windows::Win32::Graphics::Gdi::HRGN::default(), true);
            return;
        }
        let d = ((RADIUS_LG * factor * scale) * 2.0).round() as i32;
        let rgn = CreateRoundRectRgn(0, 0, w_px + 1, h_px + 1, d, d);
        if SetWindowRgn(hwnd, rgn, true) == 0 {
            let _ = DeleteObject(windows::Win32::Graphics::Gdi::HGDIOBJ(rgn.0));
        }
    }
}

/// Ikon tray logo gelombang (Mr Wan 15:16 WIB): close masuk
/// tray, musik tetap jalan; klik tray buka lagi; menu kanan
/// Buka Oasis + Keluar beneran.
pub const WM_TRAY: u32 = WM_APP + 3;
pub fn tray_data(hwnd: HWND, icon: HICON) -> NOTIFYICONDATAW {
    let mut tip = [0u16; 128];
    for (i, c) in "Oasis".encode_utf16().enumerate() {
        tip[i] = c;
    }
    NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_TRAY,
        hIcon: icon,
        szTip: tip,
        ..Default::default()
    }
}
pub fn add_tray_icon(hwnd: HWND, icon: HICON) {
    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &tray_data(hwnd, icon));
    }
}
pub fn remove_tray_icon(hwnd: HWND) {
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &tray_data(hwnd, HICON(0)));
    }
}
pub fn show_window(hwnd: HWND) {
    unsafe {
        // SW_RESTORE cuma kalau minimized; window maximized yang
        // disembunyikan ke tray harus balik maximized, bukan
        // ke-restore jadi kecil.
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        } else {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
        let _ = SetForegroundWindow(hwnd);
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg != 0 && msg == WM_SHOW_EXISTING.load(std::sync::atomic::Ordering::Relaxed) {
        // Launch kedua: fokus window ini, restore dari tray/
        // minimize, jangan bikin proses/window baru.
        show_window(hwnd);
        let _ = InvalidateRect(hwnd, None, false);
        return LRESULT(0);
    }
    let Some(app) = app_from(hwnd) else {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    };
    match msg {
        WM_NCCALCSIZE => {
            // Client = seluruh window (frameless). Saat maximized,
            // WM_GETMINMAXINFO membatasi ke work area biar taskbar
            // tidak ketutup.
            LRESULT(0)
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(lparam.0 as *mut MINMAXINFO);
            info.ptMinTrackSize.x = 900;
            info.ptMinTrackSize.y = 560;
            {
                let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                let mut mi = MONITORINFO {
                    cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                if GetMonitorInfoW(monitor, &mut mi).as_bool() {
                    let work = mi.rcWork;
                    let mon = mi.rcMonitor;
                    info.ptMaxPosition.x = work.left - mon.left;
                    info.ptMaxPosition.y = work.top - mon.top;
                    info.ptMaxSize.x = work.right - work.left;
                    info.ptMaxSize.y = work.bottom - work.top;
                }
            }
            LRESULT(0)
        }
        WM_NCHITTEST => {
            let mut pt = windows::Win32::Foundation::POINT {
                x: (lparam.0 & 0xffff) as i16 as i32,
                y: ((lparam.0 >> 16) & 0xffff) as i16 as i32,
            };
            let _ = ScreenToClient(hwnd, &mut pt);
            let (x, y) = (pt.x as f32 / app.scale, pt.y as f32 / app.scale);
            let (w, h) = (app.w, app.h);
            let b = 6.0;
            if !app.maximized {
                let hit = match (x < b, x > w - b, y < b, y > h - b) {
                    (true, _, true, _) => HTTOPLEFT,
                    (_, true, true, _) => HTTOPRIGHT,
                    (true, _, _, true) => HTBOTTOMLEFT,
                    (_, true, _, true) => HTBOTTOMRIGHT,
                    (true, _, _, _) => HTLEFT,
                    (_, true, _, _) => HTRIGHT,
                    (_, _, true, _) => HTTOP,
                    (_, _, _, true) => HTBOTTOM,
                    _ => HTCLIENT,
                };
                if hit != HTCLIENT {
                    return LRESULT(hit as isize);
                }
            }
            if y < TITLEBAR_H {
                // Tombol window di kanan = client (klik jalan),
                // sisa titlebar = caption (drag + double-click
                // maximize dari sistem). Toggle sidebar (fix15:
                // ujung kiri titlebar, rect TETAP dari
                // oasis::sidebar_toggle_rect) juga client di
                // SEMUA keadaan rail — dulu cuma pas lebar,
                // pas ciut rect yang sama jadi drag window
                // (caption), padahal toggle DIGAMBAR selalu
                // (batch 14). Back/forward Lucide (port APK
                // v30, fix15: lingkaran 28px tetap sesudah
                // toggle) juga client, supaya klik bukan drag
                // window.
                let toggle_hit = oasis::sidebar_toggle_rect(app.rail_w(), w)
                    .map_or(false, |(l, t, r, b)| x >= l && x <= r && y >= t && y <= b);
                let (nb, nf) = oasis::nav_btn_rects();
                let nav_hit = (x >= nb.0 && x <= nb.2 && y >= nb.1 && y <= nb.3)
                    || (x >= nf.0 && x <= nf.2 && y >= nf.1 && y <= nf.3);
                // v0.1.50: titlebar kanan sekarang 5 tombol
                // ([Pengaturan][Login][Min][Max][Close], sel
                // 46px) — semuanya client, bukan drag window.
                // v0.1.53: Login DIHAPUS dari titlebar, tinggal
                // 4 tombol ([settings][Min][Max][Close]).
                // fix15: zona (96..184) DIBUANG — itu bekas
                // teks "Oasis" titlebar yang PINDAH ke sidebar;
                // titlebar kiri sesudah nav (x>=98) sekarang
                // drag window (caption), bukan zona client mati.
                if toggle_hit || nav_hit || x > w - 46.0 * 4.0 {
                    return LRESULT(HTCLIENT as isize);
                }
                return LRESULT(HTCAPTION as isize);
            }
            LRESULT(HTCLIENT as isize)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let _ = BeginPaint(hwnd, &mut ps);
            app.draw();
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_SIZE => {
            if wparam.0 == 1 {
                // SIZE_MINIMIZED: lepas backbuffer + bitmap (Private
                // turun), lalu kembalikan working set ke OS (pola
                // Nomad). Thumb/cover dibangun ulang sesudah restore:
                // cover dari bytes yang dibuang tidak bisa, jadi
                // tandai cover_key kosong biar play berikutnya fetch;
                // thumb refetch lewat tab yang dibuka lagi.
                // Flyout juga tutup: jangan melayang pas app minimize.
                flyout::close(app);
                app.release_graphics();
                unsafe {
                    let _ = windows::Win32::System::ProcessStatus::EmptyWorkingSet(
                        windows::Win32::System::Threading::GetCurrentProcess(),
                    );
                }
                return LRESULT(0);
            }
            app.maximized = wparam.0 == 2; // SIZE_MAXIMIZED
            app.capture_window();
            app.win_dirty_at = Some(std::time::Instant::now());
            let w_px = (lparam.0 & 0xffff) as u32;
            let h_px = ((lparam.0 >> 16) & 0xffff) as u32;
            if w_px > 0 && h_px > 0 {
                let _ = app.target.Resize(&D2D_SIZE_U {
                    width: w_px,
                    height: h_px,
                });
                app.w = w_px as f32 / app.scale;
                app.h = h_px as f32 / app.scale;
                // Batch 14 (port Space): resize window menjepit
                // rail terbuka ke breakpoint (192 >1240px /
                // 176 <=1240px); drag pembatas selama sesi
                // tetap jalan sampai resize berikutnya.
                if !app.layout_collapsed && !app.layout_hidden {
                    app.layout_rail = oasis::rail_open_w(app.w);
                }
                apply_window_region(
                    hwnd,
                    w_px as i32,
                    h_px as i32,
                    app.scale,
                    app.radius_factor,
                    app.maximized,
                );
                app.restore_cover();
                app.refetch_covers();
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_DPICHANGED => {
            app.scale = ((wparam.0 & 0xffff) as f32 / 96.0).max(0.5);
            unsafe { app.target.SetDpi(96.0 * app.scale, 96.0 * app.scale) };
            // Rect saran sistem buat DPI monitor baru: terapkan,
            // jangan abaikan (window bisa lompat/ukuran salah
            // pas pindah monitor beda DPI).
            let r = &*(lparam.0 as *const RECT);
            let _ = SetWindowPos(
                hwnd,
                None,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            LRESULT(0)
        }
        WM_MOVE => {
            app.capture_window();
            app.win_dirty_at = Some(std::time::Instant::now());
            LRESULT(0)
        }
        WM_EXITSIZEMOVE => {
            // Drag/resize selesai: simpan sekarang juga.
            app.capture_window();
            app.win_dirty_at = None;
            app.save_settings();
            LRESULT(0)
        }
        WM_QUERYENDSESSION => {
            // Reboot/shutdown: simpan posisi sebelum sesi mati.
            app.capture_window();
            app.save_settings();
            LRESULT(1)
        }
        WM_SETCURSOR => {
            // Kursor resize di pembatas panel (drag divider).
            let over_divider = app.drag.map_or(false, |a| {
                matches!(a, Action::DividerRail | Action::DividerNow)
            }) || app.hits.iter().rev().any(|h| {
                matches!(h.action, Action::DividerRail | Action::DividerNow)
                    && app.mouse.0 >= h.r.left
                    && app.mouse.0 <= h.r.right
                    && app.mouse.1 >= h.r.top
                    && app.mouse.1 <= h.r.bottom
            });
            if over_divider && (lparam.0 & 0xffff) as u32 == HTCLIENT {
                unsafe {
                    let _ = SetCursor(LoadCursorW(None, IDC_SIZEWE).unwrap_or_default());
                }
                return LRESULT(1);
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_LBUTTONDBLCLK => {
            // Klik dua kali pembatas = reset lebar panel itu.
            let x = (lparam.0 & 0xffff) as i16 as f32 / app.scale;
            let y = ((lparam.0 >> 16) & 0xffff) as i16 as f32 / app.scale;
            app.mouse = (x, y);
            if let Some(hit) = app.hits.iter().rev().find(|h| {
                matches!(h.action, Action::DividerRail | Action::DividerNow)
                    && x >= h.r.left
                    && x <= h.r.right
                    && y >= h.r.top
                    && y <= h.r.bottom
            }) {
                match hit.action {
                    Action::DividerRail => {
                        app.layout_rail = oasis::rail_open_w(app.w);
                        app.layout_collapsed = false;
                        app.layout_hidden = false;
                    }
                    _ => {
                        app.layout_now = 272.0;
                    }
                }
                app.drag = None;
                let _ = ReleaseCapture();
                app.save_settings();
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            app.mouse = (
                (lparam.0 & 0xffff) as i16 as f32 / app.scale,
                ((lparam.0 >> 16) & 0xffff) as i16 as f32 / app.scale,
            );
            // Batch 14: lepas di luar window tidak selalu
            // kirim LBUTTONUP — kalau tombol kiri sudah tidak
            // ditekan, sinyal tekan ikon dibersihkan di sini
            // (MK_LBUTTON = 0x0001) supaya tidak nyangkut.
            if (wparam.0 & 0x0001) == 0 {
                app.pressed_xy = None;
            }
            if let Some(action) = app.drag {
                app.drag_to(action, app.mouse.0, app.mouse.1);
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            if !app.splash_done {
                // Klik pas splash = langsung masuk, bitmap dilepas.
                app.splash_done = true;
                app.splash_bmp = None;
                let _ = InvalidateRect(hwnd, None, false);
                return LRESULT(0);
            }
            let x = (lparam.0 & 0xffff) as i16 as f32 / app.scale;
            let y = ((lparam.0 >> 16) & 0xffff) as i16 as f32 / app.scale;
            app.mouse = (x, y);
            if let Some(hit) = app
                .hits
                .iter()
                .rev()
                .find(|h| x >= h.r.left && x <= h.r.right && y >= h.r.top && y <= h.r.bottom)
            {
                // Batch 14: sinyal tekan ikon (scale 0.8 Space)
                // — titik tekan koordinat konten (y - TITLEBAR_H,
                // sama kayak hov()); dikosongkan pas lepas.
                app.pressed_xy = Some((x, y - TITLEBAR_H));
                let (action, r) = (hit.action, hit.r);
                app.on_action(action, r, x);
                if action == Action::DividerRail {
                    app.divider_down_x = Some(x);
                }
                if matches!(
                    action,
                    Action::Seek
                        | Action::Volume
                        | Action::Crossfade
                        | Action::Scrollbar
                        | Action::DividerRail
                        | Action::DividerNow
                        | Action::HeroSwipe
                        | Action::QueueDrag(_)
                        | Action::PlDrag(_)
                        | Action::StripDrag(_)
                ) {
                    app.drag = Some(action);
                    SetCapture(hwnd);
                }
            } else {
                app.search_focus = false;
                app.lyrics_search_focus = false;
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_RBUTTONDOWN => {
            // Klik kanan di luar panel melayang = nutup (klik
            // kiri luar diurus backdrop hit tiap panel).
            let x = (lparam.0 & 0xffff) as i16 as f32 / app.scale;
            let y = ((lparam.0 >> 16) & 0xffff) as i16 as f32 / app.scale;
            let inside = app
                .floating_rects
                .iter()
                .any(|r| x >= r.left && x <= r.right && y >= r.top && y <= r.bottom);
            if !inside {
                app.close_floating();
            }
            // v0.1.52 (menu konteks Resona, Mr Wan 02:29 +
            // 02:31 WIB): klik kanan di atas lagu = menu lagu
            // (Play next / Add to queue / Radio / ...); klik
            // kanan di atas baris playlist sidebar = menu
            // playlist. Long-press sentuh di Windows otomatis
            // jadi klik kanan, jadi ikut ter-cover.
            if !inside {
                let _ = app.open_track_menu_at(x, y) || app.open_playlist_menu_at(x, y);
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_ACTIVATEAPP => {
            // Klik aplikasi lain / Alt-Tab: panel melayang jangan
            // stay kebuka pas balik.
            if wparam.0 == 0 {
                app.close_floating();
                // Batch 14: pindah aplikasi = sinyal tekan
                // ikon ikut dibersihkan.
                app.pressed_xy = None;
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if app.drag == Some(Action::HeroSwipe) {
                let x = (lparam.0 & 0xffff) as i16 as f32 / app.scale;
                app.hero_swipe_end(x);
            }
            // v0.1.50: lepas drag strip = berhenti di situ
            // tanpa snap (fix batch 9, item 6) atau klik kartu
            // kalau tidak geser.
            if matches!(app.drag, Some(Action::StripDrag(_))) {
                let x = (lparam.0 & 0xffff) as i16 as f32 / app.scale;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as f32 / app.scale;
                app.strip_drag_end(x, y);
            }
            // v0.1.46 drag 6-titik: lepas = commit pindah sekali.
            if matches!(
                app.drag,
                Some(Action::QueueDrag(_)) | Some(Action::PlDrag(_))
            ) {
                app.commit_drag();
            }
            if app.drag == Some(Action::Seek) {
                // Drag timeline = preview saja; seek beneran sekali
                // di sini pas dilepas (dulu tiap mousemove = fetch
                // Range beruntun, play freeze, bug 18:06 WIB).
                app.seek_commit();
            }
            // v0.1.40: klik (bukan drag) di pembatas rail =
            // toggle pas sidebar sembunyi total (strip tepi
            // kiri, satu-satunya cara buka) DAN pas ciut
            // (0.1.56 fix batch: strip setinggi penuh di tepi
            // rail = tombol showing). Pas sidebar LEBAR, klik
            // pembatas bukan toggle lagi (perilaku 0.1.39
            // dibuang): lepas tanpa geser tidak berbuat
            // apa-apa; drag tetap resize, klik dua kali tetap
            // reset. Aturan di oasis::divider_click_toggles,
            // dites unit. Drag TIDAK mati: mousedown sudah
            // mulai drag (DividerRail), toggle cuma jalan pas
            // lepas tanpa geser < 4px.
            if app.drag == Some(Action::DividerRail)
                && oasis::divider_click_toggles(app.layout_hidden, app.layout_collapsed)
            {
                let x = (lparam.0 & 0xffff) as i16 as f32 / app.scale;
                if let Some(dx) = app.divider_down_x {
                    if (x - dx).abs() < 4.0 {
                        app.on_action(Action::LayoutToggleRail, rect(0.0, 0.0, 0.0, 0.0), x);
                    }
                }
            }
            app.divider_down_x = None;
            if app.drag.take().is_some() {
                let _ = ReleaseCapture();
                app.save_settings();
            }
            // Batch 14: lepas tombol = sinyal tekan ikon
            // dibersihkan + gambar ulang (skala 0.8 hilang).
            app.pressed_xy = None;
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xffff) as i16 as f32;
            let mut pt = windows::Win32::Foundation::POINT {
                x: (lparam.0 & 0xffff) as i16 as i32,
                y: ((lparam.0 >> 16) & 0xffff) as i16 as i32,
            };
            let _ = ScreenToClient(hwnd, &mut pt);
            let x = pt.x as f32 / app.scale;
            let y = pt.y as f32 / app.scale;
            // v0.1.56 fix batch 7 (R3-d): cek strip DULU —
            // kalau kursor di atas strip horizontal, wheel
            // BIASA (tanpa Shift) geser strip itu (bukan
            // halaman); Shift tetap didukung sebagai alias
            // (konvensi Windows lama, v0.1.52). Kursor di luar
            // strip = wheel tetap scroll halaman seperti dulu.
            if app.strip_at(x, y).is_some() || (wparam.0 & 4) != 0 {
                app.strip_wheel_h(delta, x, y);
            } else if (app.add_menu.is_some() || app.bulk_add.is_some())
                && app
                    .floating_rects
                    .iter()
                    .any(|r| x >= r.left && x <= r.right && y >= r.top && y <= r.bottom)
            {
                // v0.1.52: wheel di atas panel menu lagu =
                // scroll isi panel (header tetap) — panel
                // bisa lebih tinggi dari window.
                app.add_menu_scroll =
                    (app.add_menu_scroll - delta / 2.0).clamp(0.0, app.add_menu_max_scroll);
            } else if app.lyrics_open && x > app.w - 340.0 {
                app.lyrics_scroll -= delta / 2.0;
            } else if let Some((px, pw)) = app.np_panel_rect() {
                // v0.1.50: wheel di atas panel kanan = scroll
                // panel Now Playing (bukan list konten).
                if x >= px && x <= px + pw {
                    app.np_scroll = (app.np_scroll - delta / 2.0).max(0.0);
                } else {
                    app.list_scroll = (app.list_scroll - delta / 2.0).max(0.0);
                }
            } else {
                app.list_scroll = (app.list_scroll - delta / 2.0).max(0.0);
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_MOUSEHWHEEL => {
            // v0.1.52: scroll horizontal trackpad / tilt wheel
            // (Mr Wan 02:25 WIB: card tidak bisa di-slide pakai
            // trackpad) — strip di bawah kursor yang digeser,
            // bukan list vertikal. Delta + = geser kanan.
            let delta = ((wparam.0 >> 16) & 0xffff) as i16 as f32;
            let mut pt = windows::Win32::Foundation::POINT {
                x: (lparam.0 & 0xffff) as i16 as i32,
                y: ((lparam.0 >> 16) & 0xffff) as i16 as i32,
            };
            let _ = ScreenToClient(hwnd, &mut pt);
            let x = pt.x as f32 / app.scale;
            let y = pt.y as f32 / app.scale;
            app.strip_wheel_h(delta, x, y);
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_CHAR => {
            let ch = char::from_u32(wparam.0 as u32).unwrap_or('\0');
            if app.lyrics_open && app.lyrics_search_focus {
                if ch == '\u{8}' {
                    app.lyrics_query.pop();
                    app.lyrics_query_changed();
                } else if ch >= ' ' && ch != '\u{7f}' && app.lyrics_query.chars().count() < 64 {
                    app.lyrics_query.push(ch);
                    app.lyrics_query_changed();
                }
                let _ = InvalidateRect(hwnd, None, false);
            } else if app.auth_panel && app.auth_focus {
                if ch == '\u{8}' {
                    app.auth_cookie_text.pop();
                } else if ch == '\u{16}' {
                    if let Some(t) = paste_text() {
                        app.auth_cookie_text.push_str(t.trim());
                    }
                } else if ch >= ' ' && ch != '\u{7f}' && app.auth_cookie_text.chars().count() < 4000
                {
                    app.auth_cookie_text.push(ch);
                }
                let _ = InvalidateRect(hwnd, None, false);
            } else if (app.search_focus && (app.tab == Tab::YouTube || app.tab == Tab::Home)) {
                if ch == '\u{8}' {
                    app.search_text.pop();
                } else if ch >= ' ' && ch != '\u{7f}' {
                    app.search_text.push(ch);
                }
                let _ = InvalidateRect(hwnd, None, false);
            } else if app.builder_open && app.builder_seed_focus {
                // Kotak seed Playlist Builder (langkah 2).
                if ch == '\u{8}' {
                    app.builder_seed.pop();
                } else if ch == '\u{16}' {
                    if let Some(t) = paste_text() {
                        app.builder_seed.push_str(t.trim());
                    }
                } else if ch >= ' ' && ch != '\u{7f}' && app.builder_seed.chars().count() < 64 {
                    app.builder_seed.push(ch);
                }
                let _ = InvalidateRect(hwnd, None, false);
            } else if app.pl_focus && app.tab == Tab::Playlist {
                if ch == '\u{8}' {
                    app.pl_name_text.pop();
                } else if ch >= ' ' && ch != '\u{7f}' && app.pl_name_text.chars().count() < 48 {
                    app.pl_name_text.push(ch);
                }
                let _ = InvalidateRect(hwnd, None, false);
            } else if app.import_link_focus {
                // Kotak link impor playlist (v0.1.52): tempel
                // link (Ctrl+V) atau ketik.
                if ch == '\u{8}' {
                    app.import_link_text.pop();
                } else if ch == '\u{16}' {
                    if let Some(t) = paste_text() {
                        app.import_link_text.push_str(t.trim());
                    }
                } else if ch >= ' ' && ch != '\u{7f}' && app.import_link_text.chars().count() < 512
                {
                    app.import_link_text.push(ch);
                }
                let _ = InvalidateRect(hwnd, None, false);
            } else if app.import_name_focus {
                if ch == '\u{8}' {
                    app.import_name_text.pop();
                } else if ch >= ' ' && ch != '\u{7f}' && app.import_name_text.chars().count() < 48 {
                    app.import_name_text.push(ch);
                }
                let _ = InvalidateRect(hwnd, None, false);
            } else if app.pl_rename_focus {
                // Kotak rename playlist (v0.1.52, Edit details):
                // teksnya pakai pl_name_text yang sama.
                if ch == '\u{8}' {
                    app.pl_name_text.pop();
                } else if ch >= ' ' && ch != '\u{7f}' && app.pl_name_text.chars().count() < 48 {
                    app.pl_name_text.push(ch);
                }
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            if vk == b'F' as u16 && GetKeyState(VK_CONTROL.0 as i32) < 0 {
                app.lyrics_open = true;
                app.lyrics_search_focus = true;
                app.search_focus = false;
                app.pl_focus = false;
                let _ = InvalidateRect(hwnd, None, false);
                return LRESULT(0);
            }
            if vk == b'K' as u16 && GetKeyState(VK_CONTROL.0 as i32) < 0 {
                // v0.1.46: Ctrl+K fokus ke kotak cari di tempat
                // (Home/Jelajah punya kotak cari konten sendiri);
                // tab lain pindah Home dulu, bukan Jelajah.
                if app.tab != Tab::Home && app.tab != Tab::YouTube {
                    app.tab = Tab::Home;
                    app.detail = None;
                    app.list_scroll = 0.0;
                    app.load_home();
                }
                if app.tab == Tab::Home {
                    // Kotak cari Home di atas scroll: pastikan
                    // kelihatan pas Ctrl+K, bukan nyangkut di bawah.
                    app.list_scroll = 0.0;
                }
                app.search_focus = true;
                app.pl_focus = false;
                let _ = InvalidateRect(hwnd, None, false);
                return LRESULT(0);
            }
            if vk == VK_RETURN.0 && app.lyrics_search_focus {
                if GetKeyState(VK_SHIFT.0 as i32) < 0 {
                    app.lyrics_jump_match(-1);
                } else {
                    app.lyrics_jump_match(1);
                }
            } else if vk == VK_DOWN.0 && app.lyrics_search_focus {
                app.lyrics_jump_match(1);
            } else if vk == VK_UP.0 && app.lyrics_search_focus {
                app.lyrics_jump_match(-1);
            } else if vk == VK_RETURN.0 && app.search_focus {
                app.do_search();
            } else if vk == VK_RETURN.0 && app.builder_seed_focus {
                app.generate_builder(false);
            } else if vk == VK_RETURN.0 && app.pl_focus {
                app.create_playlist();
            } else if vk == VK_RETURN.0 && (app.import_link_focus || app.import_name_focus) {
                app.submit_import();
            } else if vk == VK_RETURN.0 && app.pl_rename_focus {
                app.on_action(Action::PlRenameSave, rect(0.0, 0.0, 0.0, 0.0), 0.0);
            } else if vk == VK_BACK.0 && app.search_focus {
                // WM_CHAR juga mengirim backspace; jangan dobel.
            } else if vk == VK_SPACE.0
                && !app.search_focus
                && !app.lyrics_search_focus
                && !app.pl_focus
                && !app.builder_seed_focus
                && !app.import_link_focus
                && !app.import_name_focus
                && !app.pl_rename_focus
            {
                app.toggle_play();
            } else if vk == VK_RIGHT.0 && !app.search_focus && !app.lyrics_search_focus {
                app.next_track(false);
            } else if vk == VK_LEFT.0 && !app.search_focus && !app.lyrics_search_focus {
                app.prev_track();
            } else if vk == VK_ESCAPE.0 {
                // Auto-hide (Mr Wan 23:03 WIB): Esc nutup SEMUA
                // dropdown/popout/panel melayang sekali tekan;
                // fullscreen keluar hanya kalau tidak ada yang
                // melayang kebuka. Builder = halaman, Esc
                // menutupnya balik ke daftar Library.
                // v0.1.50: queue_open BUKAN floating lagi
                // (antrean inline panel kanan) — Esc tidak
                // menutup seksi antrean; overlay sempit yang
                // ditutup Esc.
                let floating = app.np_overlay_open
                    || app.sleep_menu
                    || app.more_menu
                    || app.mini_flyout
                    || app.output_menu
                    || app.add_menu.is_some()
                    || app.auth_panel
                    || app.translate_menu
                    || app.np_menu
                    || app.detail_menu
                    || app.timeline_menu
                    || app.builder_open
                    || app.update_popup
                    || app.lyric_cand_open
                    || app.theme_menu
                    || app.quality_menu
                    || app.lib_plus_menu
                    || app.import_open
                    || app.pl_menu.is_some()
                    || app.pl_rename_idx.is_some()
                    || app.bulk_add.is_some();
                app.close_floating();
                if app.builder_open {
                    app.builder_open = false;
                    app.builder_seed_focus = false;
                }
                if !floating && app.fullscreen {
                    app.fullscreen = false;
                } else if !floating && app.queue_expanded {
                    // v0.1.55 Opsi B: Esc keluar dari mode
                    // Queue expand dulu (balik ke NP normal),
                    // bukan langsung nutup panel/fullscreen.
                    app.queue_expanded = false;
                    app.save_settings();
                    app.status = "Kembali ke Now Playing.".into();
                }
                if app.lyrics_search_focus {
                    app.lyrics_query.clear();
                    app.lyrics_match = 0;
                    app.lyrics_search_focus = false;
                }
                app.search_focus = false;
                app.pl_focus = false;
                app.builder_seed_focus = false;
                app.import_link_focus = false;
                app.import_name_focus = false;
                app.pl_rename_focus = false;
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_APPCOMMAND => {
            // Media keys keyboard.
            let cmd = ((lparam.0 >> 16) & 0xfff) as u32;
            match cmd {
                14 => app.toggle_play(),     // APPCOMMAND_MEDIA_PLAY_PAUSE
                11 => app.next_track(false), // APPCOMMAND_MEDIA_NEXTTRACK
                12 => app.prev_track(),      // APPCOMMAND_MEDIA_PREVIOUSTRACK
                13 => {
                    app.engine.send(Cmd::Stop);
                    app.playing = false;
                    app.started = false;
                    app.smtc_state();
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_DROPFILES => {
            let hdrop = HDROP(wparam.0 as isize);
            let count = DragQueryFileW(hdrop, 0xFFFFFFFF, None);
            let mut paths = Vec::new();
            for i in 0..count {
                let len = DragQueryFileW(hdrop, i, None) as usize;
                let mut buf = vec![0u16; len + 1];
                DragQueryFileW(hdrop, i, Some(&mut buf));
                paths.push(String::from_utf16_lossy(&buf[..len]));
            }
            DragFinish(hdrop);
            app.on_drop(paths);
            LRESULT(0)
        }
        WM_TIMER => {
            app.tick();
            LRESULT(0)
        }
        m if m == WM_ASYNC => {
            app.drain_msgs();
            let _ = InvalidateRect(hwnd, None, false);
            // Ganti lagu / pesan engine: flyout ikut segar
            // (cuma kalau terbuka; invalidate kosong = no-op).
            flyout::invalidate(app);
            LRESULT(0)
        }
        WM_CLOSE => {
            // Flyout tray jangan ketinggalan melayang pas
            // window utama ditutup/disembunyikan ke tray.
            flyout::close(app);
            app.capture_window();
            if app.quit || !app.close_to_tray {
                app.save_settings();
                remove_tray_icon(hwnd);
                let _ = DestroyWindow(hwnd);
            } else {
                // Close = masuk tray, musik tetap jalan.
                app.save_settings();
                let _ = ShowWindow(hwnd, SW_HIDE);
                app.status = "Oasis jalan di tray. Klik ikon tray buat buka lagi.".into();
            }
            LRESULT(0)
        }
        WM_TRAY => {
            let event = (lparam.0 & 0xffff) as u32;
            if event == WM_LBUTTONUP {
                // Klik kiri tray = flyout mini (v0.1.44, bukan
                // lagi langsung buka window utama): toggle
                // buka/tutup. Buka window utama dari klik
                // cover/judul di flyout, atau menu kanan.
                flyout::open(app);
                let _ = InvalidateRect(hwnd, None, false);
            } else if event == WM_LBUTTONDBLCLK {
                // Klik dua kali = pintasan lama: tutup flyout,
                // buka window utama langsung.
                flyout::close(app);
                show_window(hwnd);
                let _ = InvalidateRect(hwnd, None, false);
            } else if event == WM_RBUTTONUP {
                if let Ok(menu) = CreatePopupMenu() {
                    let _ = AppendMenuW(menu, MF_STRING, 1, w!("Buka Oasis"));
                    let _ = AppendMenuW(menu, MF_STRING, 2, w!("Keluar"));
                    let mut pt = windows::Win32::Foundation::POINT::default();
                    let _ = GetCursorPos(&mut pt);
                    let _ = SetForegroundWindow(hwnd);
                    let cmd = TrackPopupMenu(
                        menu,
                        TPM_RETURNCMD | TPM_RIGHTBUTTON,
                        pt.x,
                        pt.y,
                        0,
                        hwnd,
                        None,
                    );
                    let _ = DestroyMenu(menu);
                    match cmd.0 {
                        1 => {
                            show_window(hwnd);
                            let _ = InvalidateRect(hwnd, None, false);
                        }
                        2 => {
                            app.quit = true;
                            let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                        }
                        _ => {}
                    }
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            app.save_settings();
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

impl App {
    /// Teks UI sesuai bahasa yang dipilih (fix21): semua
    /// draw memanggil ini, jadi ganti bahasa di Pengaturan
    /// langsung berlaku tanpa restart (draw membaca bahasa
    /// tiap frame, sama seperti ganti Theme).
    pub fn tr(&self, key: oasis::locale::T) -> &'static str {
        oasis::locale::tr(self.ui_lang, key)
    }

    /// Lebar sidebar efektif (v0.1.39): 0 kalau sembunyi total,
    /// 64 kalau ciut, layout_rail kalau lebar. Satu rumus dipakai
    /// draw + drag pembatas, biar tidak ada yang ketinggalan
    /// keadaan sembunyi.
    pub fn rail_w(&self) -> f32 {
        if self.layout_hidden {
            0.0
        } else if self.layout_collapsed {
            RAIL_COLLAPSED_W
        } else {
            self.layout_rail
        }
    }

    /// Rect panel kanan Now Playing yang sedang tampil (v0.1.50):
    /// - docked kanan (w>=1080, tidak hide): (w-right_w, right_w);
    /// - overlay 340px (w<1080 + seksi antrean dibuka, pola
    ///   fallback lirik): panel melayang di atas konten kanan;
    /// - None = panel tidak tampil (hide di w>=1080, atau
    ///   antrean tidak dibuka di w<1080).
    /// Kembalian (x, lebar) koordinat konten. Dipakai wheel
    /// scroll + aksi NpToggle (hide di overlay = tutup antrean).
    pub fn np_panel_rect(&self) -> Option<(f32, f32)> {
        if self.w >= 1080.0 {
            if self.np_hidden {
                None
            } else {
                let rw = self.layout_now + 8.0;
                Some((self.w - rw, rw))
            }
        } else if self.np_overlay_open && !self.lyrics_open {
            Some((self.w - 340.0, 340.0))
        } else {
            None
        }
    }

    /// Catat rect normal + keadaan maximized sekarang buat
    /// disimpan. Minimized dilewati (rect-nya posisi parkir
    /// Windows, bukan posisi user); maximized rect normal
    /// lama dipertahankan buat restore.
    pub fn capture_window(&mut self) {
        unsafe {
            if IsIconic(self.hwnd).as_bool() {
                return;
            }
            if IsZoomed(self.hwnd).as_bool() {
                self.maximized = true;
                return;
            }
            self.maximized = false;
            let mut r = RECT::default();
            if GetWindowRect(self.hwnd, &mut r).is_ok() && r.right > r.left && r.bottom > r.top {
                self.win_normal = Some(oasis::settings::WindowPlacement {
                    x: r.left,
                    y: r.top,
                    w: r.right - r.left,
                    h: r.bottom - r.top,
                    maximized: false,
                });
            }
        }
    }

    pub fn spawn<F: FnOnce() + Send + 'static>(&self, f: F) {
        let hwnd = self.hwnd;
        // Worker async (search/thumb/lirik/scan): stack 512 KiB cukup,
        // default 2 MiB per thread ikut commit Private saat banyak spawn.
        let _ = std::thread::Builder::new()
            .name("worker".into())
            .stack_size(512 * 1024)
            .spawn(move || {
                f();
                unsafe {
                    let _ = PostMessageW(hwnd, WM_ASYNC, WPARAM(0), LPARAM(0));
                }
            });
    }
    pub fn brush(&self, c: D2D1_COLOR_F) -> ID2D1SolidColorBrush {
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

    /// Lepas resource gambar saat minimize: backbuffer render target
    /// dikecilkan ke 1x1 (1180x760 BGRA = 3,6 MB/buffer), bitmap
    /// thumb/ikon/cover dibuang dan dibangun ulang saat restore.
    /// Ini nurunin Private beneran, bukan cuma working set.
    pub fn release_graphics(&mut self) {
        let _ = unsafe {
            self.target.Resize(&D2D_SIZE_U {
                width: 1,
                height: 1,
            })
        };
        self.icon_cache.clear();
        self.logo_bmp = None;
        self.empty_bmp = None;
        self.splash_bmp = None;
        self.splash_done = true;
        self.brush_cache.borrow_mut().clear();
        self.thumbs = oasis::cache::LruCache::new(36);
        self.thumbs_big = oasis::cache::LruCache::new(15);
        self.cover_bmp = None;
        // cover_bytes (maks 256 KB) ditahan supaya cover nowbar bisa
        // dibangun ulang sesudah restore tanpa fetch ulang.
    }

    pub fn restore_cover(&mut self) {
        if self.cover_bmp.is_none() {
            self.cover_bmp = self
                .cover_bytes
                .as_deref()
                .and_then(|b| cover::decode_to(b, 384))
                .and_then(|c| self.bitmap_from_cover(&c));
        }
    }
    pub fn ink(&self, a: f32) -> ID2D1SolidColorBrush {
        self.brush(color(INK().0, INK().1, INK().2, a))
    }
    pub fn dim(&self, a: f32) -> ID2D1SolidColorBrush {
        self.brush(color(DIM().0, DIM().1, DIM().2, a))
    }
    pub fn text(&self, s: &str, fmt: &IDWriteTextFormat, r: D2D_RECT_F, b: &ID2D1SolidColorBrush) {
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
    pub fn text_w(&self, s: &str, fmt: &IDWriteTextFormat) -> f32 {
        let wide: Vec<u16> = s.encode_utf16().collect();
        match unsafe { self.dw.CreateTextLayout(&wide, fmt, 100000.0, 100.0) } {
            Ok(layout) => {
                let mut m = windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_METRICS::default();
                unsafe {
                    let _ = layout.GetMetrics(&mut m);
                }
                m.width
            }
            Err(_) => s.chars().count() as f32 * 7.0,
        }
    }
}

mod actions;
mod draw;
mod flyout;
