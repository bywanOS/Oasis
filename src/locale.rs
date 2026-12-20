//! Bahasa UI aplikasi (fix21): Indonesia + Inggris.
//! Default Indonesia — sama seperti teks UI yang sudah ada
//! ("Riwayat putar", "Jelajah", "Antrean", dst).
//!
//! Semua teks UI yang terlihat dipanggil lewat `App::tr(key)`
//! supaya ganti bahasa di Pengaturan langsung berlaku tanpa
//! restart (draw membaca bahasa tiap frame, sama seperti
//! ganti Theme). Bahasa disimpan sebagai label
//! ("Indonesia"/"English") di `settings.json` (`ui_language`),
//! pola yang sama dengan `lyric_translate_lang` (batch 32).
//! Label tidak dikenal (settings lama/rusak) balik ke
//! Indonesia, bukan bahasa karangan.

/// Pilihan bahasa UI (label tampil, kode singkat).
pub const UI_LANGS: [(&str, &str); 2] = [("Indonesia", "id"), ("English", "en")];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Id,
    En,
}

impl Lang {
    pub fn from_label(label: &str) -> Lang {
        match label {
            "English" | "en" => Lang::En,
            _ => Lang::Id,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Lang::Id => "Indonesia",
            Lang::En => "English",
        }
    }
}

/// Label sah dari settings lama/rusak: yang tidak dikenal
/// balik ke Indonesia (default), bukan kode karangan.
pub fn valid_label(label: &str) -> &'static str {
    UI_LANGS
        .iter()
        .find(|(l, _)| *l == label)
        .map(|(l, _)| *l)
        .unwrap_or("Indonesia")
}

/// Kunci string UI. Satu kunci = satu teks yang terlihat.
/// Teks dinamis (angka/nama) memakai template `{n}`/`{s}`/
/// `{v}` dan diganti pemanggil dengan `replacen` — bukan
/// `format!` di dalam tabel, supaya tabel tetap `&'static str`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum T {
    // -- Pengaturan (header + seksi) --
    SettingsTitle,
    // -- Pengaturan: APPEARANCE --
    Theme,
    ThemeDesc,
    Language,
    LanguageDesc,
    ChooseTheme,
    ChooseLanguage,
    LangIndonesianDesc,
    LangEnglishDesc,
    Rounded,
    RoundedDesc,
    RoundedCompact,
    RoundedStandard,
    RoundedMore,
    HeroAuto,
    HeroAutoDesc,
    KeepScreen,
    KeepScreenDesc,
    ReduceMotion,
    ReduceMotionDesc,
    TimelineSeek,
    TimelineSeekDesc,
    ChooseTimeline,
    TimelineLine,
    TimelineLineDesc,
    TimelineWave,
    TimelineWaveDesc,
    TimelineBars,
    TimelineBarsDesc,
    TimelineFlow,
    TimelineFlowDesc,
    // -- Pengaturan: PLAYBACK --
    Crossfade,
    CrossfadeDesc,
    CrossfadeSecs,
    SecsAbbr,
    Shuffle,
    ShuffleDesc,
    Repeat,
    Off,
    RepeatAll,
    RepeatOne,
    Change,
    Autoplay,
    AutoplayDesc,
    HideExplicit,
    HideExplicitDesc,
    HideVideo,
    HideVideoDesc,
    // -- Pengaturan: AUDIO QUALITY --
    Streaming,
    StreamingDesc,
    ChooseQuality,
    QualityLow,
    QualityLowDesc,
    QualityStd,
    QualityStdDesc,
    QualityHigh,
    QualityHighDesc,
    Download,
    DownloadEmpty,
    DownloadCount,
    MvQuality,
    AudioOutput,
    ChooseOutput,
    OutputDefault,
    OutputMissing,
    Volume,
    // -- Pengaturan: EQUALIZER / CONTENT --
    Equalizer,
    EqualizerDesc,
    LibraryTabs,
    LibraryTabsDesc,
    OpenLibrary,
    // -- Pengaturan: REKOMENDASI --
    RecEmpty,
    RecHiddenTrack,
    RecHiddenArtist,
    ShowAgain,
    // -- Pengaturan: LYRICS --
    LyricsAuto,
    LyricsAutoDesc,
    LyricsHighlight,
    HlMarker,
    HlContrast,
    LyricsPanel,
    LyricsPanelDesc,
    CloseLyrics,
    OpenLyrics,
    Romanization,
    RomanizationDesc,
    LyricTranslate,
    LyricTranslateDesc,
    TranslateOffDesc,
    TranslateLang,
    TranslateCache,
    TranslateCacheDesc,
    ClearCache,
    // -- Pengaturan: WINDOWS / STORAGE --
    RailCompact,
    RailCompactDesc,
    PanelWidth,
    PanelWidthDesc,
    ResetLayout,
    CloseToTray,
    CloseToTrayDesc,
    ClearCacheTitle,
    CacheDesc,
    Clean,
    RemoveDownloads,
    DownloadsEmpty,
    DownloadsCount,
    RemoveAll,
    // -- Pengaturan: ACCOUNT / ABOUT --
    LoggedIn,
    AccountName,
    HomePersonalActive,
    GuestMode,
    GuestDesc,
    Login,
    Logout,
    LoginWindowFailed,
    LoginWindowFailedWith,
    LoginWebView2Missing,
    LoginWindowCreateFailed,
    LoginWindowFailed2,
    UpdateApp,
    Checking,
    Downloading,
    CheckForUpdates,
    NeverChecked,
    LastCheck,
    InstalledVersion,
    NoUpdateResult,
    AboutVersion,
    AboutLicenses,
    SettingsSavedNote,
    // -- Notifikasi (SMTC) --
    NotifSmtcDesc,
    // -- Sidebar --
    SettingsTip,
    SearchHint,
    SearchTip,
    PlusPlaylist,
    // -- Home --
    PlayHistory,
    HistoryTitle,
    HistoryEmptyTitle,
    HistoryEmptyHint,
    HistoryEmptyLoginHint,
    GoHome,
    TopSongs,
    NoArtistsYet,
    ArtistsHint,
    ArtistsFromLocalHint,
    LikedSongs,
    ViewArtist,
    NotInterested,
    SearchGo,
    ShowNowPlaying,
    OpenSidebar,
    CloseSidebar,
    Back,
    Pinned,
    PlayAll,
    Play,
    ShuffleBtn,
    PlayThis,
    PlayRadio,
    SearchAgain,
    SearchSongs,
    SearchAddHint,
    ViewPlaylist,
    DragReorderPlaylist,
    // -- Player bar / antrean / lirik --
    PlayMode,
    Queue,
    QueueEmpty,
    QueueFull,
    QueueFullHint,
    QueueFullExpand,
    ClearQueue,
    RemoveFromQueue,
    DragReorderQueue,
    CloseQueue,
    ViewFullQueue,
    Lyrics,
    SearchInLyrics,
    SearchInLyricsPh,
    FindLyricsManually,
    Like,
    SongsN,
    FlyoutNoSong,
    FlyoutPickFromList,
    FlyoutNoSongTitle,
    FlyoutLoading,
    FlyoutPlaying,
    FlyoutPaused,
    AddToPlaylist,
    AddToPlaylistHint,
    MiniPlayer,
    Fullscreen,
    LocalCollection,
    LocalEmptyHint,
    OpenFolderHint,
    // -- Menu / umum --
    LikedSongsTip,
    DownloadsTip,
    OpenFolder,
    Cancel,
    Save,
    Delete,
    Close,
    // -- Library / menu lagu / playlist --
    PlusPlaylistTip,
    NewPlaylistTip,
    RemoveFromPlaylist,
    ViewPlaylistContent,
    PlayPlaylist,
    DeletePlaylist,
    CreatePlaylist,
    CreatePlaylistBtn,
    NewPlaylistNamePh,
    PlaylistBuilder,
    BuilderIntro,
    BuilderPickOne,
    BuilderGenreRef,
    BuilderSeedHint,
    BuilderEnergyQ,
    BuilderLangEra,
    BuilderLangEraHint,
    BuilderMixHint,
    BuilderCountQ,
    BuilderResult,
    BuilderMaking,
    BuilderNoResult,
    BuilderPickSteps,
    BuilderMoreSongs,
    NoAlbumsYet,
    AlbumsHint,
    ViewAlbumSongs,
    ViewArtistSongs,
    NoPlaylistsYet,
    NoPlaylistsHint,
    PlaylistYtTitle,
    ImportPlaylistLink,
    PastePlaylistLinkPh,
    PlaylistNamePh,
    PlaylistLinkHint,
    NewPlaylist,
    ImportSpotifyNo,
    ClearManualLyrics,
    BackToAutoLyrics,
    SearchingLrclib,
    NoCandidates,
    LoginYtOptional,
    LoginWithGoogle,
    SaveCookie,
    OpenInBrowser,
    NoFolderChosen,
    SearchingSongs,
    LoadingCategories,
    HideNowPlaying,
    RemoveFromLiked,
    LikeThisSong,
    QueueEndsAfterSong,
    ClearSearch,
    LyricsNotFound,
    LyricsSyncProvider,
    LyricsPlainProvider,
    NotFoundInLyrics,
    LyricsNotFoundSong,
    PickFromHome,
    HideArtist,
    HideTrack,
    AddTracksToPlaylist,
    HomeGuestSubtitle,
    LoadingTitle,
    LoadingRecommendations,
    AllArtists,
    ArtistsRecCount,
    LikedCount,
    NoOfflineSongs,
    SongsCount,
    ArtistSongs,
    PlaylistMenu,
    OpeningArtistPage,
    LoadingArtistData,
    BuilderMoodQ,
    BuilderGenreSkip,
    BuilderEnergyHint,
    BuilderCountHint,
    AuthInfo,
    LoginWindowOpening,
    TitleLabel,
    ArtistLabel,
    AlbumWord,
    FilterAll,
    DurationLabel,
    SourceLabel,
    DetailViewTip,
    LibrarySubtitle,
    AddFilesTip,
    ViewModeTip,
    YtAccountFallback,
    ListenAgain,
    SleepMinutes,
    SleepRemaining,
    DividerTipRail,
    DividerTipRail2,
    DividerTipNp,
    UpdateRestartNote,
    UpdateNow,
    NoOutputDevices,
    RenamePlaylistPh,
    PickFromList,
    // -- Status umum --
    TypeFirst,
    LikedNotLoaded,
    LikedNeedsLogin,
    DownloadBusy,
    LocalSongExists,
    LoginWindowOpen,
    LoginRead,
    StillCheckingUpdates,
    CheckingUpdates,
    UpdateDownloading,
    NoUpdateReady,
    UpdateCancelledNoExe,
    UpdateCancelledNoUpdater,
    BuilderNoResultPlay,
    BuilderNoResultSave,
    PlaylistEmpty,
    ServerPlaylistNoEdit,
    PlaylistLinkCopied,
    CopyLinkFailed,
    LocalPlaylistNoLink,
    ServerPlaylistNoDelete,
    SongRemovedPlaylist,
    BackToNowPlaying,
    QueueEmptyStatus,
    SleepTimerOff,
    SleepTimerDone,
    TranslateCacheCleared,
    SwitchingOutput,
    QualityAppliesNext,
    MvQualitySaved,
    NoUpdateDownloadable,
    RadioNeedsStream,
    LocalNoAlbumPage,
    SongLinkCopied,
    LocalSongNoLink,
    PickSongFirst,
    OpenPlaylistFirst,
    PlaylistAllDownloaded,
    LinkNotPlaylist,
    ImportingPlaylist,
    PlaylistUnreadable,
    LrclibNoCandidates,
    UpdateDownloadedRestart,
    EmptyPlaylistTitle,
    LyricsEmptyHint,
    UpdateAvailable,
    SearchingFor,
    RadioExhausted,
    OpeningPlaylist,
    TrackGone,
    DownloadedPartial,
    DownloadedCount,
    LoadingRadio,
    OpeningPage,
    HiddenFromHome,
    ArtistHiddenFromHome,
    AlreadyDownloaded,
    DownloadingTrack,
    LyricsPicked,
    QueueReordered,
    PlaylistReordered,
    PersonalDataRejected,
    SessionSaveFailed,
    CookieNoSapisid,
    PlaylistCreated,
    SongsAddedToPlaylist,
    SongsAddedToPlaylistDup,
    AddedToPlaylist,
    AlreadyInPlaylist,
    ScanningFolder,
    DownloadingUpdate,
    UpdateCancelled,
    DragDropFiles,
    MakingPlaylist,
    BuilderMainSearchFailed,
    BuilderRadioFailed,
    BuilderSeedNotFound,
    BuilderSeedSearchFailed,
    BuilderBackupSearchFailed,
    PlaylistAlreadySaved,
    PlaylistSaved,
    PlaylistRenamed,
    OpeningAlbum,
    Unplayable,
    PlaylistStillEmpty,
    PlaylistDeleted,
    RepeatOffStatus,
    RepeatAllStatus,
    RepeatOneStatus,
    LoginInBrowser,
    LoggedOut,
    QueueOnlyCurrent,
    QueueCleared,
    RemovedFromQueue,
    SleepTimerSet,
    LookingForMv,
    NoSongForMv,
    LocalFilePath,
    CacheClearedCount,
    PlayNext,
    AddedToQueue,
    UnpinnedFromHome,
    PinnedToHome,
    ShownInHome,
    ArtistShownInHome,
    ManualLyricsCleared,
    DownloadsRemoved,
    OpeningCategory,
    NowPlayingStatus,
    FetchingStream,
    RemovedFromLiked,
    AddedToLiked,
    DownloadingFromPlaylist,
    StreamDroppedRetry,
    HomePersonalStatus,
    HomeGuestStatus,
    HomeLoadFailed,
    PlaylistTrackCount,
    PlaylistOpenFailed,
    PlaylistImported,
    ImportFailed,
    SongsFound,
    SearchFailed,
    BrowseCategories,
    BrowseCategoriesFailed,
    AutoplayAdded,
    RadioSimilar,
    RadioFailed,
    ArtistTopSongs,
    ArtistPageFailed,
    DownloadDone,
    DownloadFailed,
    BuilderGotAll,
    BuilderGotNone,
    BuilderGotSome,
    UpdateOasisAvailable,
    AlreadyLatest,
    AlreadyLatestDetail,
    UpdateCheckFailed,
    UpdateCheckFailedShort,
    UpdateDownloadFailed,
    UpdateFailed,
    StreamFetchFailed,
    NoAudioFiles,
    LocalSongsFrom,
    LyricsAlreadyLang,
    TranslationActive,
    Translating,
    TranslationFailedLines,
    LoggedInAs,
    SimpleLoginFailed,
    LoginWindowClosed,
    MvFound,
    MvNotFound,
    MvSearchFailed,
}

/// Tabel terjemahan: (Indonesia, Inggris).
/// Nama diri ("Oasis", "Glass", "YouTube Music") sama di
/// kedua bahasa; tema "Biru teal Oasis" diterjemahkan karena
/// itu deskripsi warna, bukan nama diri.
pub fn tr(lang: Lang, key: T) -> &'static str {
    use T::*;
    let (id, en) = match key {
        // -- Pengaturan (header + seksi) --
        SettingsTitle => ("Pengaturan", "Settings"),
        // -- Pengaturan: APPEARANCE --
        Theme => ("Theme", "Theme"),
        ThemeDesc => ("Warna aplikasi.", "App colors."),
        Language => ("Bahasa", "Language"),
        LanguageDesc => ("Bahasa aplikasi.", "App language."),
        ChooseTheme => ("Pilih theme", "Choose theme"),
        ChooseLanguage => ("Pilih bahasa", "Choose language"),
        LangIndonesianDesc => ("Bahasa Indonesia", "Indonesian"),
        LangEnglishDesc => ("English", "English"),
        Rounded => ("Sudut rounded", "Corner radius"),
        RoundedDesc => (
            "Skala radius panel, kartu, player bar.",
            "Radius scale for panels, cards and the player bar.",
        ),
        RoundedCompact => ("Ringkas", "Compact"),
        RoundedStandard => ("Standar", "Standard"),
        RoundedMore => ("Lebih rounded", "More rounded"),
        HeroAuto => ("Carousel hero otomatis", "Auto hero carousel"),
        HeroAutoDesc => (
            "Cover hero bergeser sendiri tiap 5 detik.",
            "The hero cover slides by itself every 5 seconds.",
        ),
        KeepScreen => ("Keep screen on", "Keep screen on"),
        KeepScreenDesc => (
            "Layar tetap nyala selama Oasis kebuka.",
            "The screen stays on while Oasis is open.",
        ),
        ReduceMotion => ("Kurangi animasi", "Reduce motion"),
        ReduceMotionDesc => (
            "Gerak ikon dimatikan (hover + klik).",
            "Icon motion is turned off (hover + click).",
        ),
        TimelineSeek => ("Timeline seek", "Timeline seek"),
        ChooseTimeline => ("Pilih gaya timeline seek", "Choose timeline seek style"),
        TimelineSeekDesc => (
            "Gaya seek player bar + fullscreen, ada preview.",
            "Seek style for the player bar + fullscreen, with preview.",
        ),
        TimelineLine => ("Garis", "Line"),
        TimelineLineDesc => ("Garis lurus + garis pasir", "Straight line + sand line"),
        TimelineWave => ("Gelombang", "Waveform"),
        TimelineWaveDesc => ("Waveform simetris dari audio lagu", "Symmetric waveform from the song audio"),
        TimelineBars => ("Garis-garis", "Bars"),
        TimelineBarsDesc => ("Bar waveform naik dari bawah", "Waveform bars rising from the bottom"),
        TimelineFlow => ("Gelombang mengalir", "Flowing waves"),
        TimelineFlowDesc => ("Pita berlapis mengalir ikut irama lagu", "Layered ribbons flowing with the song rhythm"),
        // -- Pengaturan: PLAYBACK --
        Crossfade => ("Crossfade", "Crossfade"),
        CrossfadeDesc => (
            "Lagu baru fade-in halus (belum overlap dua lagu).",
            "New songs fade in smoothly (two songs don't overlap yet).",
        ),
        CrossfadeSecs => ("Durasi crossfade", "Crossfade duration"),
        SecsAbbr => ("dtk", "sec"),
        Shuffle => ("Shuffle", "Shuffle"),
        ShuffleDesc => ("Antrean diputar acak.", "The queue plays in random order."),
        Repeat => ("Repeat", "Repeat"),
        Off => ("Mati", "Off"),
        RepeatAll => ("Semua lagu", "All songs"),
        RepeatOne => ("Satu lagu", "One song"),
        Change => ("Ganti", "Change"),
        Autoplay => ("Autoplay", "Autoplay"),
        AutoplayDesc => (
            "Antrean habis = lanjut radio dari lagu terakhir.",
            "When the queue ends, radio continues from the last song.",
        ),
        HideExplicit => ("Hide explicit", "Hide explicit"),
        HideExplicitDesc => (
            "Lagu bertanda explicit dilewati di antrean.",
            "Songs marked explicit are skipped in the queue.",
        ),
        HideVideo => ("Hide video songs", "Hide video songs"),
        HideVideoDesc => (
            "Lagu video dilewati di antrean.",
            "Video songs are skipped in the queue.",
        ),
        // -- Pengaturan: AUDIO QUALITY --
        Streaming => ("Streaming", "Streaming"),
        StreamingDesc => ("Kualitas audio streaming.", "Streaming audio quality."),
        QualityLow => ("Hemat", "Data saver"),
        QualityLowDesc => ("Kualitas rendah, hemat kuota", "Lower quality, saves data"),
        ChooseQuality => ("Pilih kualitas streaming", "Choose streaming quality"),
        QualityStd => ("Standar", "Standard"),
        QualityStdDesc => ("Kualitas standar", "Standard quality"),
        QualityHigh => ("Tinggi", "High"),
        QualityHighDesc => ("Kualitas tertinggi", "Highest quality"),
        Download => ("Download", "Download"),
        DownloadCount => ("{} lagu offline · {} total.", "{} offline songs · {} total."),
        DownloadEmpty => (
            "Belum ada lagu offline. Download dari menu lagu (titik-tiga di baris lagu).",
            "No offline songs yet. Download from the song menu (the three dots on a song row).",
        ),
        MvQuality => ("Kualitas video MV", "Music video quality"),
        ChooseOutput => ("Pilih output suara", "Choose audio output"),
        AudioOutput => ("Output suara", "Audio output"),
        OutputDefault => ("Default sistem", "System default"),
        OutputMissing => (
            "Perangkat pilihan (tidak terhubung)",
            "Chosen device (not connected)",
        ),
        Volume => ("Volume", "Volume"),
        // -- Pengaturan: EQUALIZER / CONTENT --
        Equalizer => ("Equalizer", "Equalizer"),
        EqualizerDesc => (
            "Belum bisa di desktop: efek equalizer Android tidak ada di Windows.",
            "Not available on desktop yet: the Android equalizer effect doesn't exist on Windows.",
        ),
        LibraryTabs => ("Library tabs", "Library tabs"),
        LibraryTabsDesc => (
            "Filter Library: Semua/Playlist/Album/Artis.",
            "Library filter: All/Playlist/Album/Artist.",
        ),
        OpenLibrary => ("Buka Library", "Open Library"),
        // -- Pengaturan: REKOMENDASI --
        RecEmpty => (
            "Belum ada lagu/artis yang disembunyikan dari Home.",
            "No songs or artists hidden from Home yet.",
        ),
        RecHiddenTrack => ("Lagu disembunyikan dari Home", "Song hidden from Home"),
        RecHiddenArtist => ("Artis disembunyikan dari Home", "Artist hidden from Home"),
        ShowAgain => ("Tampilkan lagi", "Show again"),
        // -- Pengaturan: LYRICS --
        LyricsAuto => (
            "Lirik ikut lagu (auto-scroll)",
            "Lyrics follow the song (auto-scroll)",
        ),
        LyricsAutoDesc => (
            "Baris aktif dijaga di tengah panel lirik.",
            "The active line is kept in the middle of the lyrics panel.",
        ),
        LyricsHighlight => ("Highlight baris aktif", "Active line highlight"),
        HlMarker => ("Stabilo", "Highlighter"),
        HlContrast => ("Huruf kontras", "Contrasting text"),
        LyricsPanel => ("Panel lirik", "Lyrics panel"),
        LyricsPanelDesc => (
            "Lirik sinkron dari beberapa provider, kosong kalau tidak ketemu.",
            "Synced lyrics from several providers, empty if none are found.",
        ),
        CloseLyrics => ("Tutup lirik", "Close lyrics"),
        OpenLyrics => ("Buka lirik", "Open lyrics"),
        Romanization => ("Romanization", "Romanization"),
        RomanizationDesc => (
            "Aksara Latin/Kiril/Yunani/Kana/Hangul jadi Latin; Hanzi tetap.",
            "Latin/Cyrillic/Greek/Kana/Hangul scripts become Latin; Chinese stays.",
        ),
        LyricTranslate => ("Terjemahan lirik", "Lyrics translation"),
        LyricTranslateDesc => (
            "Baris terjemahan di bawah lirik asli, gratis tanpa key.",
            "Translated lines under the original lyrics, free with no key.",
        ),
        TranslateOffDesc => ("Lirik asli saja", "Original lyrics only"),
        TranslateLang => ("Bahasa terjemahan", "Translation language"),
        TranslateCache => ("Cache terjemahan", "Translation cache"),
        TranslateCacheDesc => (
            "Terjemahan tersimpan per lagu, maks 24.",
            "Translations are saved per song, max 24.",
        ),
        ClearCache => ("Hapus cache", "Clear cache"),
        // -- Pengaturan: WINDOWS / STORAGE --
        RailCompact => ("Rail ciut (ikon saja)", "Compact rail (icons only)"),
        RailCompactDesc => (
            "Sidebar menyempit, label disembunyikan.",
            "The sidebar narrows and labels are hidden.",
        ),
        PanelWidth => ("Lebar panel", "Panel width"),
        PanelWidthDesc => (
            "Rail {}px · Now Playing {}px. Drag pembatas panel buat ubah.",
            "Rail {}px · Now Playing {}px. Drag the panel divider to change.",
        ),
        ResetLayout => ("Reset layout", "Reset layout"),
        CloseToTray => ("Tutup masuk tray", "Close to tray"),
        CloseToTrayDesc => (
            "Musik tetap jalan, klik ikon tray buat buka lagi.",
            "Music keeps playing; click the tray icon to open again.",
        ),
        ClearCacheTitle => ("Clear cache", "Clear cache"),
        CacheDesc => (
            "Cache cover + warna di memori.",
            "Cover + colour cache in memory.",
        ),
        Clean => ("Bersihkan", "Clean"),
        RemoveDownloads => ("Remove all downloads", "Remove all downloads"),
        DownloadsEmpty => ("Belum ada unduhan offline.", "No offline downloads yet."),
        DownloadsCount => (
            "{} lagu · {} total. File di %APPDATA%\\Oasis\\downloads.",
            "{} songs · {} total. Files in %APPDATA%\\Oasis\\downloads.",
        ),
        RemoveAll => ("Hapus semua", "Remove all"),
        // -- Pengaturan: ACCOUNT / ABOUT --
        LoggedIn => ("Sudah login Google", "Signed in to Google"),
        AccountName => ("Akun: {}", "Account: {}"),
        HomePersonalActive => ("Home personal aktif.", "Personal Home is active."),
        GuestMode => ("Mode tamu", "Guest mode"),
        GuestDesc => (
            "Login buat Home personal, playlist, riwayat.",
            "Sign in for a personal Home, playlists and history.",
        ),
        Login => ("Login", "Login"),
        LoginWindowFailed => ("Jendela login gagal dibuka.", "The login window failed to open."),
        LoginWindowFailedWith => (
            "Jendela login gagal dibuka: {}",
            "The login window failed to open: {}",
        ),
        LoginWebView2Missing => (
            "WebView2 tidak tersedia di laptop ini, pakai cara cadangan tempel cookie.",
            "WebView2 isn't available on this laptop, using the paste-cookie fallback.",
        ),
        LoginWindowCreateFailed => (
            "Jendela login gagal dibuat, pakai cara cadangan.",
            "The login window couldn't be created, using the fallback.",
        ),
        LoginWindowFailed2 => ("Jendela login gagal: {}", "Login window failed: {}"),
        Logout => ("Logout", "Logout"),
        UpdateApp => ("Update aplikasi", "Update app"),
        Checking => ("Mengecek…", "Checking…"),
        Downloading => ("Mengunduh…", "Downloading…"),
        CheckForUpdates => ("Check for updates", "Check for updates"),
        NeverChecked => ("belum pernah cek", "never checked"),
        LastCheck => ("cek terakhir {}", "last checked {}"),
        InstalledVersion => ("Versi terinstall {} · {}", "Installed version {} · {}"),
        NoUpdateResult => ("Belum ada hasil cek update.", "No update check result yet."),
        AboutVersion => (
            "Versi {v} · YouTube Music + file lokal · Windows",
            "Version {v} · YouTube Music + local files · Windows",
        ),
        AboutLicenses => (
            "About & licenses: ikon Lucide (ISC) · lirik LRCLIB/Kugou/lrc.red/PaxSenix/BetterLyrics · terjemahan Google Translate/MyMemory · YouTube Music lewat innertube (tidak resmi, bisa berubah). Oasis tidak berafiliasi dengan YouTube/Google.",
            "About & licenses: Lucide icons (ISC) · lyrics LRCLIB/Kugou/lrc.red/PaxSenix/BetterLyrics · translations Google Translate/MyMemory · YouTube Music via innertube (unofficial, may change). Oasis is not affiliated with YouTube/Google.",
        ),
        SettingsSavedNote => (
            "Pengaturan kesimpan di %APPDATA%\\Oasis\\settings.json, sesi login terenkripsi di laptop ini saja.",
            "Settings are saved in %APPDATA%\\Oasis\\settings.json; the login session is encrypted on this laptop only.",
        ),
        // -- Notifikasi (SMTC) --
        NotifSmtcDesc => (
            "Desktop pakai overlay media Windows (SMTC), bukan notifikasi Android.",
            "Desktop uses the Windows media overlay (SMTC), not Android notifications.",
        ),
        // -- Sidebar --
        SettingsTip => ("Pengaturan", "Settings"),
        SearchHint => (
            "Cari lagu, artis, album…",
            "Search songs, artists, albums…",
        ),
        SearchTip => ("Cari (Ctrl+K)", "Search (Ctrl+K)"),
        PlusPlaylist => ("+ Playlist", "+ Playlist"),
        // -- Home --
        PlayHistory => ("Riwayat putar", "Play history"),
        HistoryTitle => ("Riwayat", "History"),
        HistoryEmptyTitle => ("Riwayatmu masih sepi", "Your history is still empty"),
        HistoryEmptyHint => (
            "Putar lagu dulu, nanti riwayatnya nongol di sini.",
            "Play a song first, your history will show up here.",
        ),
        HistoryEmptyLoginHint => (
            "Login Google lewat Pengaturan > Account biar riwayat YouTube-mu kebawa ke Oasis.",
            "Sign in to Google via Settings > Account so your YouTube history carries over to Oasis.",
        ),
        GoHome => ("Ke Home", "Go Home"),
        TopSongs => ("Lagu Teratas", "Top songs"),
        NoArtistsYet => ("Belum ada artis", "No artists yet"),
        ArtistsHint => (
            "Artis rekomendasi muncul sesudah Home dimuat.",
            "Recommended artists appear after Home loads.",
        ),
        ArtistsFromLocalHint => (
            "Artis muncul dari lagu di playlist lokal, file lokal, dan lagu disukai akunmu.",
            "Artists come from songs in local playlists, local files and your account's liked songs.",
        ),
        LikedSongs => ("Lagu Disukai", "Liked songs"),
        PlusPlaylistTip => ("+ Playlist", "+ Playlist"),
        NewPlaylistTip => ("Playlist baru / impor playlist", "New playlist / import playlist"),
        RemoveFromPlaylist => ("Keluarkan dari playlist", "Remove from playlist"),
        ViewPlaylistContent => ("Lihat isi playlist", "View playlist contents"),
        PlayPlaylist => ("Putar playlist", "Play playlist"),
        DeletePlaylist => ("Hapus playlist", "Delete playlist"),
        CreatePlaylist => ("Buat", "Create"),
        CreatePlaylistBtn => ("Buat playlist", "Create playlist"),
        NewPlaylistNamePh => ("Nama playlist baru…", "New playlist name…"),
        PlaylistBuilder => ("Playlist Builder", "Playlist Builder"),
        BuilderIntro => (
            "Jawab 5 pertanyaan, Oasis bikinin playlist-nya dari YouTube Music asli.",
            "Answer 5 questions and Oasis will build the playlist from real YouTube Music.",
        ),
        BuilderPickOne => ("Pilih satu — bisa diganti nanti", "Pick one — you can change it later"),
        BuilderGenreRef => ("Genre / artis acuan", "Genre / reference artist"),
        BuilderSeedHint => ("Artis acuan dipakai sebagai benih,", "The reference artist is used as a seed,"),
        BuilderEnergyQ => ("Energi lagunya?", "How energetic should the songs be?"),
        BuilderLangEra => ("Bahasa / era", "Language / era"),
        BuilderLangEraHint => ("Pilih yang cocok buat lu", "Pick what suits you"),
        BuilderMixHint => (
            "Campur + Bebas = paling gampang ketemu lagu.",
            "Mixed + Any = the easiest way to find songs.",
        ),
        BuilderCountQ => ("Berapa lagu?", "How many songs?"),
        BuilderResult => ("Hasil: playlist lokal", "Result: local playlist"),
        BuilderMaking => ("Membuat playlist…", "Making the playlist…"),
        BuilderNoResult => ("Belum ada hasil.", "No result yet."),
        BuilderPickSteps => (
            "Pilih jawaban di langkah 1–5, lalu klik Buat playlist.",
            "Pick answers in steps 1–5, then click Create playlist.",
        ),
        BuilderMoreSongs => ("+ {} lagu lagi • total {}", "+ {} more songs • {} total"),
        NoAlbumsYet => ("Belum ada album", "No albums yet"),
        AlbumsHint => (
            "Album muncul dari lagu di playlist lokal, file lokal, dan lagu disukai akunmu.",
            "Albums come from songs in local playlists, local files and your account's liked songs.",
        ),
        ViewAlbumSongs => ("Lihat lagu album ini", "View this album's songs"),
        ViewArtistSongs => ("Lihat lagu artis ini", "View this artist's songs"),
        NoPlaylistsYet => ("Belum ada playlist", "No playlists yet"),
        NoPlaylistsHint => (
            "Ketik namanya di kotak atas, klik Buat, terus isi lagu favoritmu pakai tombol +.",
            "Type its name in the box above, click Create, then add your favourite songs with the + button.",
        ),
        PlaylistYtTitle => ("Playlist YouTube Music kamu", "Your YouTube Music playlists"),
        ImportPlaylistLink => ("Import a playlist from a link", "Import a playlist from a link"),
        PastePlaylistLinkPh => ("Tempel link playlist YouTube…", "Paste a YouTube playlist link…"),
        PlaylistNamePh => ("Nama playlist (kosong = otomatis)…", "Playlist name (empty = automatic)…"),
        PlaylistLinkHint => (
            "Link playlist YouTube. Spotify belum didukung.",
            "YouTube playlist link. Spotify isn't supported yet.",
        ),
        NewPlaylist => ("Playlist baru", "New playlist"),
        ImportSpotifyNo => (
            "Impor Spotify belum didukung — baru link playlist YouTube yang bisa diimpor.",
            "Spotify import isn't supported yet — only YouTube playlist links can be imported.",
        ),
        ClearManualLyrics => ("Hapus pilihan manual", "Clear manual choice"),
        BackToAutoLyrics => (
            "Kembali ke pencarian lirik otomatis.",
            "Back to automatic lyrics search.",
        ),
        SearchingLrclib => ("Mencari di LRCLIB…", "Searching LRCLIB…"),
        NoCandidates => ("Tidak ada kandidat. Coba lagi nanti.", "No candidates. Try again later."),
        LoginYtOptional => ("Login YouTube (opsional)", "Login to YouTube (optional)"),
        LoginWithGoogle => ("Login dengan Google", "Sign in with Google"),
        SaveCookie => ("Simpan cookie", "Save cookie"),
        OpenInBrowser => ("Buka di browser", "Open in browser"),
        NoFolderChosen => ("Belum ada folder dipilih", "No folder chosen yet"),
        SearchingSongs => ("Lagi nyari lagunya…", "Looking for the songs…"),
        LoadingCategories => ("Memuat kategori dari YouTube Music…", "Loading categories from YouTube Music…"),
        HideNowPlaying => ("Sembunyikan Now Playing", "Hide Now Playing"),
        RemoveFromLiked => ("Keluarkan dari Lagu Disukai", "Remove from Liked songs"),
        LikeThisSong => ("Suka lagu ini", "Like this song"),
        QueueEndsAfterSong => ("Antrean habis sesudah lagu ini.", "The queue ends after this song."),
        ClearSearch => ("Bersihkan pencarian", "Clear search"),
        LyricsNotFound => ("Liriknya belum ketemu", "Lyrics not found yet"),
        LyricsSyncProvider => ("Lirik sinkron · {}", "Synced lyrics · {}"),
        LyricsPlainProvider => ("Lirik polos · {} (tidak sinkron per baris)", "Plain lyrics · {} (not synced per line)"),
        NotFoundInLyrics => ("Tidak ketemu di lirik ini.", "Not found in these lyrics."),
        LyricsNotFoundSong => ("Liriknya belum ketemu buat lagu ini.", "Lyrics not found for this song yet."),
        PickFromHome => ("Pilih dari Home", "Pick from Home"),
        HomeGuestSubtitle => (
            "Rekomendasi umum · mode tamu — login buat yang personal",
            "General recommendations · guest mode — sign in for personal ones",
        ),
        LoadingTitle => ("Sebentar ya", "One moment"),
        LoadingRecommendations => (
            "Lagi ngambil rekomendasi buat kamu…",
            "Fetching recommendations for you…",
        ),
        AllArtists => ("Semua artis", "All artists"),
        ArtistsRecCount => ("{} artis rekomendasi", "{} recommended artists"),
        LikedCount => ("{} lokal + {} dari akun", "{} local + {} from account"),
        NoOfflineSongs => ("Belum ada lagu offline", "No offline songs yet"),
        SongsCount => ("{} lagu · {}", "{} songs · {}"),
        ArtistSongs => ("{} · {} lagu", "{} · {} songs"),
        PlaylistMenu => ("Menu playlist", "Playlist menu"),
        OpeningArtistPage => ("Membuka halaman artis…", "Opening artist page…"),
        LoadingArtistData => (
            "Lagi ngambil data artis dari YouTube Music.",
            "Fetching artist data from YouTube Music.",
        ),
        BuilderMoodQ => ("Lagi ngapain / mood?", "What are you up to / mood?"),
        BuilderGenreSkip => ("Boleh diketik, boleh skip", "Type it or skip"),
        BuilderEnergyHint => (
            "Ngatur tempo & suasana hasil",
            "Sets the tempo & vibe of the result",
        ),
        BuilderCountHint => (
            "Durasi kira-kira ikut dihitung",
            "Rough duration is counted too",
        ),
        AuthInfo => (
            "Mode tamu tetap full tanpa login. Login membuka Home personal, playlist YouTube Music, lagu disukai, dan riwayat.\n\nCara simpel: klik \u{201c}Login dengan Google\u{201d}, jendela Google kebuka, login kayak biasa, beres.\n\nKalau Google nolak jendela itu: buka music.youtube.com di browser biasa, login, salin cookie sesinya (yang ada SAPISID-nya), tempel di kotak bawah.",
            "Guest mode stays full without signing in. Signing in unlocks a personal Home, YouTube Music playlists, liked songs and history.\n\nThe easy way: click \u{201c}Sign in with Google\u{201d}, the Google window opens, sign in as usual, done.\n\nIf Google rejects that window: open music.youtube.com in a regular browser, sign in, copy its session cookie (the one with SAPISID), paste it in the box below.",
        ),
        LoginWindowOpening => ("Jendela login kebuka…", "Login window opening…"),
        TitleLabel => ("Judul", "Title"),
        ArtistLabel => ("Artis", "Artist"),
        AlbumWord => ("Album", "Album"),
        FilterAll => ("Semua", "All"),
        DurationLabel => ("Durasi", "Duration"),
        SourceLabel => ("Sumber", "Source"),
        DetailViewTip => ("Tampilan daftar", "List view"),
        LibrarySubtitle => (
            "Koleksi lu: lokal + akun YouTube",
            "Your collection: local + YouTube account",
        ),
        AddFilesTip => ("Tambah file", "Add files"),
        ViewModeTip => ("Mode tampilan", "View mode"),
        YtAccountFallback => ("akun YouTube", "YouTube account"),
        ListenAgain => ("Dengarkan lagi", "Listen again"),
        SleepMinutes => ("{} menit", "{} min"),
        SleepRemaining => ("sisa {}:{}", "{}:{} left"),
        DividerTipRail => (
            "Klik = buka sidebar (atau tombol di bar atas), geser = atur lebar, klik dua kali = reset",
            "Click = open sidebar (or the button in the top bar), drag = set width, double-click = reset",
        ),
        DividerTipRail2 => (
            "Geser buat atur lebar sidebar, klik dua kali = reset",
            "Drag to set the sidebar width, double-click = reset",
        ),
        DividerTipNp => (
            "Geser buat atur lebar Now Playing, klik dua kali reset",
            "Drag to set the Now Playing width, double-click resets",
        ),
        UpdateRestartNote => (
            "Musik berhenti sebentar: Oasis restart buat pasang update.",
            "Music pauses briefly: Oasis restarts to install the update.",
        ),
        UpdateNow => ("Update sekarang", "Update now"),
        NoOutputDevices => (
            "Tidak ada perangkat output terdeteksi.",
            "No output device detected.",
        ),
        RenamePlaylistPh => ("Nama playlist…", "Playlist name…"),
        PickFromList => ("Pilih dari daftar", "Pick one from the list"),
        HideArtist => ("Jangan tampilkan artis ini", "Don't show this artist"),
        HideTrack => ("Tidak tertarik (lagu ini)", "Not interested (this song)"),
        AddTracksToPlaylist => ("Tambah {} lagu ke playlist", "Add {} songs to playlist"),
        ViewArtist => ("Lihat artis", "View artist"),
        NotInterested => ("Tidak tertarik", "Not interested"),
        SearchGo => ("Cari", "Search"),
        ShowNowPlaying => ("Tampilkan Now Playing", "Show Now Playing"),
        OpenSidebar => ("Buka sidebar", "Open sidebar"),
        CloseSidebar => ("Tutup sidebar", "Close sidebar"),
        Back => ("Kembali", "Back"),
        Pinned => ("Disematkan", "Pinned"),
        PlayAll => ("Putar semua", "Play all"),
        Play => ("Putar", "Play"),
        ShuffleBtn => ("Acak", "Shuffle"),
        PlayThis => ("Putar lagu ini", "Play this song"),
        PlayRadio => ("Putar radio", "Play radio"),
        SearchAgain => ("Cari lagi", "Search again"),
        SearchSongs => ("Cari lagu", "Search songs"),
        SearchAddHint => (
            "Cari lagu, lalu tambah pakai tombol + di baris lagu.",
            "Search for a song, then add it with the + button on a song row.",
        ),
        ViewPlaylist => ("Lihat playlist", "View playlist"),
        DragReorderPlaylist => ("Seret buat urut ulang playlist", "Drag to reorder the playlist"),
        // -- Player bar / antrean / lirik --
        PlayMode => ("Mode putar", "Play mode"),
        Queue => ("Antrean", "Queue"),
        QueueEmpty => (
            "Antrean kosong. Putar lagu dari Home dulu.",
            "Queue is empty. Play a song from Home first.",
        ),
        QueueFull => ("Antrean penuh", "Full queue"),
        QueueFullExpand => ("Antrean penuh (mode expand)", "Full queue (expanded mode)"),
        QueueFullHint => (
            "Antrean penuh — Esc / Kembali buat balik ke Now Playing.",
            "Full queue — Esc / Back to return to Now Playing.",
        ),
        ClearQueue => (
            "Hapus semua antrean (kecuali yang diputar)",
            "Clear the whole queue (except the playing song)",
        ),
        RemoveFromQueue => ("Hapus dari antrean", "Remove from queue"),
        DragReorderQueue => ("Seret buat urut ulang antrean", "Drag to reorder the queue"),
        CloseQueue => ("Tutup antrean", "Close queue"),
        ViewFullQueue => ("Lihat antrean penuh", "View full queue"),
        Lyrics => ("Lirik", "Lyrics"),
        SearchInLyrics => ("Cari di lirik (Ctrl+F)", "Search in lyrics (Ctrl+F)"),
        FindLyricsManually => ("Cari lirik manual", "Find lyrics manually"),
        FlyoutNoSong => ("Belum ada lagu", "No song yet"),
        FlyoutPickFromList => ("Pilih dari daftar", "Pick one from the list"),
        FlyoutNoSongTitle => ("Oasis • Belum ada lagu", "Oasis • No song yet"),
        FlyoutLoading => ("Oasis • Memuat…", "Oasis • Loading…"),
        FlyoutPlaying => ("Oasis • Sedang memutar", "Oasis • Now playing"),
        FlyoutPaused => ("Oasis • Dijeda", "Oasis • Paused"),
        SearchInLyricsPh => ("Cari di lirik…", "Search in lyrics…"),
        Like => ("Suka", "Like"),
        SongsN => ("{} lagu", "{} songs"),
        AddToPlaylist => ("Tambah ke playlist", "Add to playlist"),
        AddToPlaylistHint => (
            "Cari lagu, lalu ⋮ lagu -> Tambah ke playlist buat masukin ke {}.",
            "Search for a song, then ⋮ song -> Add to playlist to put it in {}.",
        ),
        MiniPlayer => ("Mini player", "Mini player"),
        Fullscreen => ("Fullscreen", "Fullscreen"),
        LocalCollection => ("Koleksi lokalmu", "Your local collection"),
        LocalEmptyHint => (
            "Buka folder musikmu pakai tombol folder di atas, atau drag-drop file ke jendela ini.",
            "Open your music folder with the folder button above, or drag and drop files into this window.",
        ),
        OpenFolderHint => (
            "Buka folder musikmu, atau drag-drop file ke sini.",
            "Open your music folder, or drag and drop files here.",
        ),
        // -- Menu / umum --
        LikedSongsTip => ("Buka lagu disukai akun", "Open account liked songs"),
        DownloadsTip => ("Buka lagu offline", "Open offline songs"),
        OpenFolder => ("Buka folder", "Open folder"),
        Cancel => ("Batal", "Cancel"),
        Save => ("Simpan", "Save"),
        Delete => ("Hapus", "Delete"),
        Close => ("Tutup", "Close"),
        // -- Status umum --
        TypeFirst => (
            "Ketik dulu judul atau artisnya.",
            "Type a title or artist first.",
        ),
        LikedNotLoaded => (
            "Lagu disukai belum kebaca. Buka Home buat muat ulang.",
            "Liked songs haven't loaded yet. Open Home to reload.",
        ),
        LikedNeedsLogin => (
            "Lagu disukai butuh login Google dulu.",
            "Liked songs need a Google login first.",
        ),
        DownloadBusy => (
            "Masih ada unduhan yang jalan, tunggu selesai dulu.",
            "A download is still running, please wait for it to finish.",
        ),
        LocalSongExists => (
            "Lagu lokal sudah ada di perangkat.",
            "That local song is already on this device.",
        ),
        LoginWindowOpen => (
            "Jendela login Google kebuka, login kayak biasa di sana…",
            "The Google login window is open — sign in there as usual…",
        ),
        LoginRead => (
            "Login kebaca. Memuat Home personal…",
            "Signed in. Loading your personal Home…",
        ),
        StillCheckingUpdates => ("Masih mengecek update…", "Still checking for updates…"),
        CheckingUpdates => ("Mengecek update…", "Checking for updates…"),
        UpdateDownloading => ("Update masih diunduh…", "The update is still downloading…"),
        NoUpdateReady => (
            "Tidak ada update yang siap dipasang.",
            "No update is ready to install.",
        ),
        UpdateCancelledNoExe => (
            "Update batal: folder exe tidak ketemu.",
            "Update cancelled: the exe folder was not found.",
        ),
        UpdateCancelledNoUpdater => (
            "Update batal: oasis-updater.exe tidak ada di samping Oasis.exe.",
            "Update cancelled: oasis-updater.exe is not next to Oasis.exe.",
        ),
        BuilderNoResultPlay => (
            "Belum ada hasil buat diputar. Klik Buat playlist dulu.",
            "No result to play yet. Click Create playlist first.",
        ),
        BuilderNoResultSave => (
            "Belum ada hasil buat disimpan. Klik Buat playlist dulu.",
            "No result to save yet. Click Create playlist first.",
        ),
        PlaylistEmpty => ("Playlist ini masih kosong.", "This playlist is empty."),
        ServerPlaylistNoEdit => (
            "Playlist server tidak bisa diedit dari sini.",
            "Server playlists can't be edited from here.",
        ),
        PlaylistLinkCopied => ("Link playlist disalin.", "Playlist link copied."),
        CopyLinkFailed => (
            "Gagal menyalin link (clipboard sibuk).",
            "Couldn't copy the link (clipboard busy).",
        ),
        LocalPlaylistNoLink => (
            "Playlist lokal tidak punya link.",
            "Local playlists don't have a link.",
        ),
        ServerPlaylistNoDelete => (
            "Playlist server tidak bisa dihapus dari sini.",
            "Server playlists can't be deleted from here.",
        ),
        SongRemovedPlaylist => (
            "Lagu dikeluarkan dari playlist.",
            "Song removed from the playlist.",
        ),
        BackToNowPlaying => ("Kembali ke Now Playing.", "Back to Now Playing."),
        QueueEmptyStatus => ("Antrean habis.", "Queue finished."),
        SleepTimerOff => ("Sleep timer mati.", "Sleep timer off."),
        SleepTimerDone => (
            "Sleep timer habis, musik di-pause.",
            "Sleep timer finished, music paused.",
        ),
        TranslateCacheCleared => ("Cache terjemahan dihapus.", "Translation cache cleared."),
        SwitchingOutput => ("Pindah output audio…", "Switching audio output…"),
        QualityAppliesNext => (
            "Kualitas streaming berlaku lagu berikutnya.",
            "Streaming quality applies to the next song.",
        ),
        MvQualitySaved => (
            "Kualitas video MV tersimpan; decode MV desktop belum ada.",
            "Music video quality saved; desktop MV decoding isn't available yet.",
        ),
        NoUpdateDownloadable => (
            "Tidak ada update yang bisa diunduh.",
            "No update available to download.",
        ),
        RadioNeedsStream => (
            "Radio butuh lagu streaming, bukan file lokal.",
            "Radio needs a streaming song, not a local file.",
        ),
        LocalNoAlbumPage => (
            "File lokal tidak punya halaman album.",
            "Local files don't have an album page.",
        ),
        SongLinkCopied => ("Link lagu disalin.", "Song link copied."),
        LocalSongNoLink => ("Lagu lokal tidak punya link.", "Local songs don't have a link."),
        PickSongFirst => ("Pilih lagu dulu.", "Pick a song first."),
        OpenPlaylistFirst => ("Buka dulu playlistnya.", "Open the playlist first."),
        PlaylistAllDownloaded => (
            "Semua lagu playlist ini sudah diunduh.",
            "All songs in this playlist are already downloaded.",
        ),
        LinkNotPlaylist => (
            "Link bukan playlist — tempel link playlist YouTube (music.youtube.com/playlist?list=...).",
            "That link isn't a playlist — paste a YouTube playlist link (music.youtube.com/playlist?list=...).",
        ),
        ImportingPlaylist => ("Mengimpor playlist…", "Importing playlist…"),
        PlaylistUnreadable => (
            "Playlist itu kosong / tidak bisa dibaca.",
            "That playlist is empty / can't be read.",
        ),
        LrclibNoCandidates => (
            "LRCLIB tidak menemukan kandidat lirik buat lagu ini.",
            "LRCLIB found no lyrics candidates for this song.",
        ),
        UpdateDownloadedRestart => (
            "Update sudah diunduh, Oasis restart buat pasang.",
            "Update downloaded, Oasis will restart to install it.",
        ),
        EmptyPlaylistTitle => (
            "Playlist ini masih kosong",
            "This playlist is still empty",
        ),
        LyricsEmptyHint => (
            "Putar lagu dulu, liriknya muncul di sini.",
            "Play a song first; its lyrics will appear here.",
        ),
        UpdateAvailable => (
            "Terinstall {} · Tersedia {} (live)",
            "Installed {} · Available {} (live)",
        ),
        SearchingFor => (
            "Mencari \"{}\" di YouTube Music…",
            "Searching for \"{}\" on YouTube Music…",
        ),
        RadioExhausted => (
            "Radio {} sudah habis diputar ulang? Buka lagi dari menu lagu.",
            "Radio {} is out of songs — open it again from the song menu.",
        ),
        OpeningPlaylist => ("Membuka playlist {}…", "Opening playlist {}…"),
        TrackGone => ("\"{}\" tidak ketemu lagi.", "\"{}\" is gone."),
        DownloadedPartial => (
            "Downloaded: {} dari {} file masih ada ({} hilang/rusak, tidak ditampilkan).",
            "Downloaded: {} of {} files still there ({} missing/broken, hidden).",
        ),
        DownloadedCount => ("Downloaded: {} lagu offline.", "Downloaded: {} offline songs."),
        LoadingRadio => ("Memuat radio {}…", "Loading radio {}…"),
        OpeningPage => ("Membuka halaman {}…", "Opening page {}…"),
        HiddenFromHome => (
            "\"{}\" disembunyikan dari Home. Batalkan di Pengaturan > Rekomendasi.",
            "\"{}\" hidden from Home. Undo in Settings > Recommendations.",
        ),
        ArtistHiddenFromHome => (
            "Artis {} disembunyikan dari Home. Batalkan di Pengaturan > Rekomendasi.",
            "Artist {} hidden from Home. Undo in Settings > Recommendations.",
        ),
        AlreadyDownloaded => (
            "\u{201c}{}\u{201d} sudah diunduh.",
            "\u{201c}{}\u{201d} is already downloaded.",
        ),
        DownloadingTrack => (
            "Mengunduh \u{201c}{}\u{201d}…",
            "Downloading \u{201c}{}\u{201d}…",
        ),
        LyricsPicked => ("Lirik dipilih: {} — {}.", "Lyrics picked: {} — {}."),
        QueueReordered => (
            "Antrean diurut ulang: lagu nomor {} pindah ke {}.",
            "Queue reordered: song #{} moved to #{}.",
        ),
        PlaylistReordered => ("Playlist {} diurut ulang.", "Playlist {} reordered."),
        PersonalDataRejected => (
            "Data personal ditolak ({}). Ini Home umum; coba logout lalu login lagi.",
            "Personal data rejected ({}). This is the general Home; try logging out and back in.",
        ),
        SessionSaveFailed => ("Sesi gagal disimpan: {}", "Failed to save session: {}"),
        CookieNoSapisid => (
            "Cookie itu tidak ada SAPISID-nya, bukan sesi login Google. Cek lagi tempelannya.",
            "That cookie has no SAPISID — it's not a Google login session. Check the paste again.",
        ),
        PlaylistCreated => ("Playlist \"{}\" dibuat.", "Playlist \"{}\" created."),
        SongsAddedToPlaylist => (
            "{} lagu dari {} masuk ke {}.",
            "{} songs from {} added to {}.",
        ),
        SongsAddedToPlaylistDup => (
            "{} lagu dari {} masuk ke {} ({} sudah ada).",
            "{} songs from {} added to {} ({} already there).",
        ),
        AddedToPlaylist => ("\"{}\" masuk ke {}.", "\"{}\" added to {}."),
        AlreadyInPlaylist => ("\"{}\" sudah ada di {}.", "\"{}\" is already in {}."),
        ScanningFolder => ("Memindai {}…", "Scanning {}…"),
        DownloadingUpdate => ("Mengunduh Oasis {}…", "Downloading Oasis {}…"),
        UpdateCancelled => ("Update batal: {}", "Update cancelled: {}"),
        DragDropFiles => ("{} file dari drag-drop.", "{} files from drag-drop."),
        MakingPlaylist => ("Membuat playlist {}…", "Making playlist {}…"),
        BuilderMainSearchFailed => ("pencarian utama gagal: {}", "main search failed: {}"),
        BuilderRadioFailed => ("radio {} gagal: {}", "radio {} failed: {}"),
        BuilderSeedNotFound => (
            "seed tidak ketemu lagunya di YouTube Music",
            "seed found no songs on YouTube Music",
        ),
        BuilderSeedSearchFailed => ("cari seed gagal: {}", "seed search failed: {}"),
        BuilderBackupSearchFailed => (
            "pencarian cadangan gagal: {}",
            "backup search failed: {}",
        ),
        PlaylistAlreadySaved => (
            "Playlist \"{}\" sudah disimpan sebelumnya.",
            "Playlist \"{}\" was already saved.",
        ),
        PlaylistSaved => (
            "Playlist \"{}\" disimpan: {} lagu.",
            "Playlist \"{}\" saved: {} songs.",
        ),
        PlaylistRenamed => ("Playlist diganti jadi {}.", "Playlist renamed to {}."),
        OpeningAlbum => ("Membuka album {}…", "Opening album {}…"),
        Unplayable => (
            "\"{}\" tidak bisa diputar (server tidak kirim id videonya).",
            "\"{}\" can't be played (the server didn't send a video id).",
        ),
        PlaylistStillEmpty => ("Playlist {} masih kosong.", "Playlist {} is still empty."),
        PlaylistDeleted => ("Playlist {} dihapus.", "Playlist {} deleted."),
        RepeatOffStatus => ("Repeat mati.", "Repeat off."),
        RepeatAllStatus => ("Repeat semua.", "Repeat all."),
        RepeatOneStatus => ("Repeat lagu ini.", "Repeat this song."),
        LoginInBrowser => (
            "Login di browser itu, lalu tempel cookie sesinya di panel ini.",
            "Sign in in that browser, then paste the session cookie in this panel.",
        ),
        LoggedOut => (
            "Logout. Mode tamu tetap full: Home umum, cari, playlist lokal.",
            "Logged out. Guest mode stays full: general Home, search, local playlists.",
        ),
        QueueOnlyCurrent => (
            "Antrean sudah tinggal lagu yang diputar.",
            "Only the playing song is left in the queue.",
        ),
        QueueCleared => (
            "Antrean dibersihkan ({} lagu dihapus, yang diputar tetap).",
            "Queue cleared ({} songs removed, the playing one stays).",
        ),
        RemovedFromQueue => ("Dihapus dari antrean: {}.", "Removed from queue: {}."),
        SleepTimerSet => (
            "Sleep timer {} menit: musik pause sendiri sesudah itu.",
            "Sleep timer {} min: music pauses by itself after that.",
        ),
        LookingForMv => ("Nyari MV resmi…", "Looking for the official MV…"),
        NoSongForMv => (
            "Belum ada lagu buat dicari MV-nya.",
            "No song to look up an MV for.",
        ),
        LocalFilePath => ("File lokal: {}", "Local file: {}"),
        CacheClearedCount => (
            "Cache dibersihkan ({} entri cover/warna).",
            "Cache cleared ({} cover/color entries).",
        ),
        PlayNext => ("\"{}\" diputar berikutnya.", "\"{}\" plays next."),
        AddedToQueue => ("\"{}\" masuk antrean.", "\"{}\" added to the queue."),
        UnpinnedFromHome => ("\"{}\" dilepas dari Home.", "\"{}\" unpinned from Home."),
        PinnedToHome => ("\"{}\" disematkan di Home.", "\"{}\" pinned to Home."),
        ShownInHome => (
            "\"{}\" ditampilkan lagi di Home.",
            "\"{}\" shown in Home again.",
        ),
        ArtistShownInHome => (
            "Artis {} ditampilkan lagi di Home.",
            "Artist {} shown in Home again.",
        ),
        ManualLyricsCleared => (
            "Pilihan lirik manual dihapus, balik ke lirik otomatis.",
            "Manual lyric choice removed, back to automatic lyrics.",
        ),
        DownloadsRemoved => (
            "{} dari {} file unduhan dihapus.",
            "{} of {} download files removed.",
        ),
        OpeningCategory => ("Membuka kategori {}…", "Opening category {}…"),
        NowPlayingStatus => ("Memutar {} — {}", "Playing {} — {}"),
        FetchingStream => ("Mengambil stream {}…", "Fetching stream {}…"),
        RemovedFromLiked => (
            "\"{}\" dikeluarkan dari Lagu Disukai.",
            "\"{}\" removed from Liked songs.",
        ),
        AddedToLiked => ("\"{}\" masuk Lagu Disukai.", "\"{}\" added to Liked songs."),
        DownloadingFromPlaylist => (
            "Mengunduh {} lagu dari {}…",
            "Downloading {} songs from {}…",
        ),
        StreamDroppedRetry => (
            "Stream putus di {} — mencoba lagi dari posisi itu…",
            "Stream dropped at {} — retrying from that spot…",
        ),
        HomePersonalStatus => (
            "Home personal: {} lagu + {} playlist dari akunmu.",
            "Personal Home: {} songs + {} playlists from your account.",
        ),
        HomeGuestStatus => (
            "Home: {} lagu + {} playlist rekomendasi umum. Personal butuh login Google.",
            "Home: {} songs + {} general recommendation playlists. Personal needs a Google login.",
        ),
        HomeLoadFailed => ("Home gagal dimuat: {}", "Home failed to load: {}"),
        PlaylistTrackCount => ("Playlist {}: {} lagu.", "Playlist {}: {} songs."),
        PlaylistOpenFailed => ("Playlist gagal dibuka: {}", "Playlist failed to open: {}"),
        PlaylistImported => (
            "Playlist {} diimpor ({} lagu).",
            "Playlist {} imported ({} songs).",
        ),
        ImportFailed => ("Impor gagal: {}", "Import failed: {}"),
        SongsFound => ("{} lagu ketemu.", "{} songs found."),
        SearchFailed => ("Pencarian gagal: {}", "Search failed: {}"),
        BrowseCategories => (
            "Jelajah: {} kategori dari YouTube Music.",
            "Browse: {} categories from YouTube Music.",
        ),
        BrowseCategoriesFailed => (
            "Kategori Jelajah gagal dimuat: {}",
            "Browse categories failed to load: {}",
        ),
        AutoplayAdded => (
            "Autoplay: radio menambah {} lagu sejenis ke antrean.",
            "Autoplay: radio added {} similar songs to the queue.",
        ),
        RadioSimilar => ("Radio: {} lagu sejenis.", "Radio: {} similar songs."),
        RadioFailed => ("Radio gagal: {}", "Radio failed: {}"),
        ArtistTopSongs => ("Artis {}: {} lagu teratas.", "Artist {}: {} top songs."),
        ArtistPageFailed => ("Halaman artis gagal: {}", "Artist page failed: {}"),
        DownloadDone => (
            "Download selesai: {} ({}), bisa diputar offline.",
            "Download finished: {} ({}), playable offline.",
        ),
        DownloadFailed => ("Download gagal: {}", "Download failed: {}"),
        BuilderGotAll => ("Dapat {} lagu sesuai permintaan.", "Got {} songs as requested."),
        BuilderGotNone => (
            "Tidak ada lagu yang ketemu. Coba ubah mood/genre, atau Cari lagi.",
            "No songs found. Try changing mood/genre, or Search again.",
        ),
        BuilderGotSome => (
            "Dapat {} dari {} yang diminta, {} dilewati (duplikat/filter).",
            "Got {} of {} requested, {} skipped (duplicates/filter).",
        ),
        UpdateOasisAvailable => (
            "Update Oasis {} tersedia.",
            "Oasis update {} available.",
        ),
        AlreadyLatest => (
            "Oasis sudah versi terbaru ({}).",
            "Oasis is already the latest version ({}).",
        ),
        AlreadyLatestDetail => (
            "Sudah terbaru ({} / {}, live {} / {})",
            "Already latest ({} / {}, live {} / {})",
        ),
        UpdateCheckFailed => ("Cek update gagal: {}", "Update check failed: {}"),
        UpdateCheckFailedShort => ("Cek gagal: {}", "Check failed: {}"),
        UpdateDownloadFailed => ("Unduh gagal: {}", "Download failed: {}"),
        UpdateFailed => ("Update gagal: {}", "Update failed: {}"),
        StreamFetchFailed => (
            "Stream YouTube Music gagal diambil ({}). Coba lagu lain atau cari ulang.",
            "Couldn't fetch the YouTube Music stream ({}). Try another song or search again.",
        ),
        NoAudioFiles => ("Tidak ada file audio di {}.", "No audio files in {}."),
        LocalSongsFrom => ("{} lagu lokal dari {}.", "{} local songs from {}."),
        LyricsAlreadyLang => ("Lirik sudah berbahasa {}", "Lyrics are already in {}"),
        TranslationActive => ("Terjemahan aktif", "Translation active"),
        Translating => ("Menerjemahkan…", "Translating…"),
        TranslationFailedLines => (
            "Terjemahan gagal: jumlah baris tidak sama",
            "Translation failed: line count doesn't match",
        ),
        LoggedInAs => (
            "Login sebagai {}. Memuat Home personal…",
            "Signed in as {}. Loading personal Home…",
        ),
        SimpleLoginFailed => (
            "Login simpel gagal: {} Cara cadangan di panel ini, mode tamu tetap jalan.",
            "Simple sign-in failed: {} The backup way is in this panel; guest mode still works.",
        ),
        LoginWindowClosed => (
            "Jendela login ditutup sebelum login. Coba lagi, atau pakai cara cadangan di panel ini.",
            "Login window closed before signing in. Try again, or use the backup way in this panel.",
        ),
        MvFound => (
            "MV resmi ketemu: {} — decode samar desktop belum, latar cover samar dulu.",
            "Official MV found: {} — desktop blur decode isn't here yet, blurred cover background for now.",
        ),
        MvNotFound => (
            "MV resmi nggak ketemu buat lagu ini.",
            "No official MV found for this song.",
        ),
        MvSearchFailed => ("Cari MV gagal: {}", "MV search failed: {}"),
    };
    match lang {
        Lang::Id => id,
        Lang::En => en,
    }
}

/// Format terjemahan dengan argumen posisional `{}` (fix21):
/// `format!` butuh string literal, jadi isi tabel tidak bisa
/// langsung jadi argumen format — helper ini mengganti `{}`
/// satu per satu sesuai urutan argumen.
pub fn tr1(lang: Lang, key: T, a: &dyn std::fmt::Display) -> String {
    tr(lang, key).replacen("{}", &a.to_string(), 1)
}
pub fn tr2(lang: Lang, key: T, a: &dyn std::fmt::Display, b: &dyn std::fmt::Display) -> String {
    tr(lang, key)
        .replacen("{}", &a.to_string(), 1)
        .replacen("{}", &b.to_string(), 1)
}
pub fn tr3(
    lang: Lang,
    key: T,
    a: &dyn std::fmt::Display,
    b: &dyn std::fmt::Display,
    c: &dyn std::fmt::Display,
) -> String {
    tr(lang, key)
        .replacen("{}", &a.to_string(), 1)
        .replacen("{}", &b.to_string(), 1)
        .replacen("{}", &c.to_string(), 1)
}
pub fn tr4(
    lang: Lang,
    key: T,
    a: &dyn std::fmt::Display,
    b: &dyn std::fmt::Display,
    c: &dyn std::fmt::Display,
    d: &dyn std::fmt::Display,
) -> String {
    tr(lang, key)
        .replacen("{}", &a.to_string(), 1)
        .replacen("{}", &b.to_string(), 1)
        .replacen("{}", &c.to_string(), 1)
        .replacen("{}", &d.to_string(), 1)
}

/// Nama tema sesuai bahasa (dipakai dropdown + menu Theme).
/// "Glass" nama diri, sama di kedua bahasa.
pub fn theme_names_lang(lang: Lang) -> [&'static str; 4] {
    match lang {
        Lang::Id => ["Biru teal Oasis", "Gelap netral", "Pasir terang", "Glass"],
        Lang::En => ["Oasis teal blue", "Neutral dark", "Light sand", "Glass"],
    }
}

/// Sub-label tema sesuai bahasa.
pub fn theme_descs_lang(lang: Lang) -> [&'static str; 4] {
    match lang {
        Lang::Id => [
            "Teal malam khas Oasis",
            "Abu gelap netral",
            "Krem terang",
            "Abu gelap kalem, blur ringan",
        ],
        Lang::En => [
            "Oasis night teal",
            "Neutral dark grey",
            "Light cream",
            "Calm dark grey, light blur",
        ],
    }
}

/// Teks footer kontekstual sidebar (fix15, Space FOOT)
/// sesuai bahasa. Output Indonesia PERSIS sama dengan
/// `sidebar_foot_text` lama (tes lama mengunci kalimatnya);
/// Inggris memakai koma + jamak yang benar.
pub fn foot_home(lang: Lang, home_songs: usize, home_playlists: usize) -> String {
    match lang {
        Lang::Id => {
            let mut head = String::from("Home:");
            if home_songs > 0 {
                head.push_str(&format!(" {home_songs} lagu"));
            }
            if home_playlists > 0 {
                head.push_str(&format!(
                    "{} {home_playlists} playlist",
                    if home_songs > 0 { " +" } else { "" }
                ));
            }
            head.push_str(" rekomendasi umum.");
            head.push_str(" Personal butuh login Google.");
            head
        }
        Lang::En => {
            let mut parts: Vec<String> = Vec::new();
            if home_songs > 0 {
                parts.push(format!(
                    "{home_songs} song{}",
                    if home_songs == 1 { "" } else { "s" }
                ));
            }
            if home_playlists > 0 {
                parts.push(format!(
                    "{home_playlists} playlist{}",
                    if home_playlists == 1 { "" } else { "s" }
                ));
            }
            let mid = if parts.is_empty() {
                String::new()
            } else {
                format!(" {}", parts.join(" + "))
            };
            if mid.is_empty() {
                "Home: general recommendations. Personal needs a Google login.".to_string()
            } else {
                format!("Home:{mid}, general recommendations. Personal needs a Google login.")
            }
        }
    }
}

pub fn foot_text(
    lang: Lang,
    ctx: FootCtx,
    browse_cats: usize,
    logged_in: bool,
    version: &str,
) -> String {
    match ctx {
        FootCtx::Home => unreachable!("pakai foot_home buat Home"),
        FootCtx::Browse => {
            if browse_cats > 0 {
                match lang {
                    Lang::Id => format!("Jelajah: {browse_cats} kategori dari YouTube Music."),
                    Lang::En => format!(
                        "Browse: {browse_cats} categor{} from YouTube Music.",
                        if browse_cats == 1 { "y" } else { "ies" }
                    ),
                }
            } else {
                match lang {
                    Lang::Id => "Jelajah: kategori dari YouTube Music.".to_string(),
                    Lang::En => "Browse: categories from YouTube Music.".to_string(),
                }
            }
        }
        FootCtx::Library => match lang {
            Lang::Id => {
                "Library: koleksi kamu di perangkat ini. Personal butuh login Google.".to_string()
            }
            Lang::En => "Library: your collection on this device. Personal needs a Google login."
                .to_string(),
        },
        FootCtx::History => match lang {
            Lang::Id => "History: lagu yang baru kamu putar di sesi ini.".to_string(),
            Lang::En => "History: songs you just played in this session.".to_string(),
        },
        FootCtx::Liked => match lang {
            Lang::Id => "Lagu disukai butuh login Google dulu.".to_string(),
            Lang::En => "Liked songs need a Google login first.".to_string(),
        },
        FootCtx::Downloads => match lang {
            Lang::Id => "Downloads: lagu tersimpan di perangkat ini.".to_string(),
            Lang::En => "Downloads: songs saved on this device.".to_string(),
        },
        FootCtx::Local => match lang {
            Lang::Id => "Lokal: file musik dari perangkat ini.".to_string(),
            Lang::En => "Local: music files from this device.".to_string(),
        },
        FootCtx::Search => match lang {
            Lang::Id => "Search: cari lagu, artis, atau album dari YouTube Music.".to_string(),
            Lang::En => "Search: find songs, artists, or albums from YouTube Music.".to_string(),
        },
        FootCtx::Detail => match lang {
            Lang::Id => "Detail: daftar lagu dari YouTube Music.".to_string(),
            Lang::En => "Detail: song list from YouTube Music.".to_string(),
        },
        FootCtx::Settings => match lang {
            Lang::Id => {
                if logged_in {
                    format!("Pengaturan: Oasis {version} · sudah masuk.")
                } else {
                    format!("Pengaturan: Oasis {version} · mode tamu.")
                }
            }
            Lang::En => {
                if logged_in {
                    format!("Settings: Oasis {version} · signed in.")
                } else {
                    format!("Settings: Oasis {version} · guest mode.")
                }
            }
        },
    }
}

/// Konteks footer (cermin `SidebarFootCtx` di lib.rs —
/// enum itu tetap di sana, ini salinan ringan supaya
/// `locale` tidak bergantung ke tipe lib yang lebih besar).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FootCtx {
    Home,
    Browse,
    Library,
    History,
    Liked,
    Downloads,
    Local,
    Search,
    Detail,
    Settings,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Semua kunci: kedua bahasa tidak kosong.
    #[test]
    fn fix21_tabel_lengkap_kedua_bahasa() {
        // Daftar kunci ditulis eksplisit supaya kunci baru
        // yang lupa diisi di salah satu bahasa langsung
        // ketahuan (bukan cuma "jumlahnya sama").
        let keys = [
            T::SettingsTitle,
            T::Theme,
            T::ThemeDesc,
            T::Language,
            T::LanguageDesc,
            T::LangIndonesianDesc,
            T::LangEnglishDesc,
            T::Rounded,
            T::RoundedDesc,
            T::RoundedCompact,
            T::RoundedStandard,
            T::RoundedMore,
            T::HeroAuto,
            T::HeroAutoDesc,
            T::KeepScreen,
            T::KeepScreenDesc,
            T::ReduceMotion,
            T::ReduceMotionDesc,
            T::TimelineSeek,
            T::TimelineSeekDesc,
            T::TimelineLine,
            T::TimelineWave,
            T::TimelineBars,
            T::TimelineFlow,
            T::Crossfade,
            T::CrossfadeDesc,
            T::CrossfadeSecs,
            T::Shuffle,
            T::ShuffleDesc,
            T::Repeat,
            T::Off,
            T::RepeatAll,
            T::RepeatOne,
            T::Change,
            T::Autoplay,
            T::AutoplayDesc,
            T::HideExplicit,
            T::HideExplicitDesc,
            T::HideVideo,
            T::HideVideoDesc,
            T::Streaming,
            T::StreamingDesc,
            T::QualityLow,
            T::QualityStd,
            T::QualityHigh,
            T::Download,
            T::DownloadEmpty,
            T::MvQuality,
            T::AudioOutput,
            T::OutputDefault,
            T::OutputMissing,
            T::Volume,
            T::Equalizer,
            T::EqualizerDesc,
            T::LibraryTabs,
            T::LibraryTabsDesc,
            T::OpenLibrary,
            T::RecEmpty,
            T::RecHiddenTrack,
            T::RecHiddenArtist,
            T::ShowAgain,
            T::LyricsAuto,
            T::LyricsAutoDesc,
            T::LyricsHighlight,
            T::HlMarker,
            T::HlContrast,
            T::LyricsPanel,
            T::LyricsPanelDesc,
            T::CloseLyrics,
            T::OpenLyrics,
            T::Romanization,
            T::RomanizationDesc,
            T::LyricTranslate,
            T::LyricTranslateDesc,
            T::TranslateLang,
            T::TranslateCache,
            T::TranslateCacheDesc,
            T::ClearCache,
            T::RailCompact,
            T::RailCompactDesc,
            T::PanelWidth,
            T::ResetLayout,
            T::CloseToTray,
            T::CloseToTrayDesc,
            T::ClearCacheTitle,
            T::CacheDesc,
            T::Clean,
            T::RemoveDownloads,
            T::DownloadsEmpty,
            T::RemoveAll,
            T::LoggedIn,
            T::HomePersonalActive,
            T::GuestMode,
            T::GuestDesc,
            T::Login,
            T::Logout,
            T::UpdateApp,
            T::Checking,
            T::Downloading,
            T::CheckForUpdates,
            T::NeverChecked,
            T::NoUpdateResult,
            T::AboutVersion,
            T::AboutLicenses,
            T::SettingsSavedNote,
            T::NotifSmtcDesc,
            T::SettingsTip,
            T::SearchHint,
            T::SearchTip,
            T::PlusPlaylist,
            T::PlayHistory,
            T::Pinned,
            T::PlayAll,
            T::Play,
            T::ShuffleBtn,
            T::PlayThis,
            T::PlayRadio,
            T::SearchAgain,
            T::PlayMode,
            T::Queue,
            T::QueueEmpty,
            T::QueueFull,
            T::QueueFullHint,
            T::ClearQueue,
            T::RemoveFromQueue,
            T::DragReorderQueue,
            T::CloseQueue,
            T::ViewFullQueue,
            T::Lyrics,
            T::SearchInLyrics,
            T::FindLyricsManually,
            T::LikedSongsTip,
            T::DownloadsTip,
            T::OpenFolder,
            T::Cancel,
            T::Save,
            T::Delete,
            T::Close,
            T::TypeFirst,
            T::LikedNotLoaded,
            T::LikedNeedsLogin,
            T::HomeGuestSubtitle,
            T::LoadingTitle,
            T::LoadingRecommendations,
            T::AllArtists,
            T::ArtistsRecCount,
            T::LikedCount,
            T::NoOfflineSongs,
            T::SongsCount,
            T::ArtistSongs,
            T::PlaylistMenu,
            T::OpeningArtistPage,
            T::LoadingArtistData,
            T::BuilderMoodQ,
            T::BuilderGenreSkip,
            T::BuilderEnergyHint,
            T::BuilderCountHint,
            T::AuthInfo,
            T::LoginWindowOpening,
            T::TitleLabel,
            T::ArtistLabel,
            T::AlbumWord,
            T::FilterAll,
            T::SleepMinutes,
            T::SleepRemaining,
            T::DividerTipRail,
            T::DividerTipRail2,
            T::DividerTipNp,
            T::UpdateRestartNote,
            T::UpdateNow,
            T::NoOutputDevices,
            T::RenamePlaylistPh,
            T::PickFromList,
            T::CreatePlaylistBtn,
            T::NewPlaylistNamePh,
            T::DurationLabel,
            T::SourceLabel,
            T::DetailViewTip,
            T::LibrarySubtitle,
            T::AddFilesTip,
            T::ViewModeTip,
            T::YtAccountFallback,
            T::ListenAgain,
            T::SearchingFor,
            T::RadioExhausted,
            T::OpeningPlaylist,
            T::TrackGone,
            T::DownloadedPartial,
            T::DownloadedCount,
            T::LoadingRadio,
            T::OpeningPage,
            T::HiddenFromHome,
            T::ArtistHiddenFromHome,
            T::AlreadyDownloaded,
            T::DownloadingTrack,
            T::LyricsPicked,
            T::QueueReordered,
            T::PlaylistReordered,
            T::PersonalDataRejected,
            T::SessionSaveFailed,
            T::CookieNoSapisid,
            T::PlaylistCreated,
            T::SongsAddedToPlaylist,
            T::SongsAddedToPlaylistDup,
            T::AddedToPlaylist,
            T::AlreadyInPlaylist,
            T::ScanningFolder,
            T::DownloadingUpdate,
            T::UpdateCancelled,
            T::DragDropFiles,
            T::MakingPlaylist,
            T::BuilderMainSearchFailed,
            T::BuilderRadioFailed,
            T::BuilderSeedNotFound,
            T::BuilderSeedSearchFailed,
            T::BuilderBackupSearchFailed,
            T::PlaylistAlreadySaved,
            T::PlaylistSaved,
            T::PlaylistRenamed,
            T::OpeningAlbum,
            T::Unplayable,
            T::PlaylistStillEmpty,
            T::PlaylistDeleted,
            T::RepeatOffStatus,
            T::RepeatAllStatus,
            T::RepeatOneStatus,
            T::LoginInBrowser,
            T::LoggedOut,
            T::QueueOnlyCurrent,
            T::QueueCleared,
            T::RemovedFromQueue,
            T::SleepTimerSet,
            T::LookingForMv,
            T::NoSongForMv,
            T::LocalFilePath,
            T::CacheClearedCount,
            T::PlayNext,
            T::AddedToQueue,
            T::UnpinnedFromHome,
            T::PinnedToHome,
            T::ShownInHome,
            T::ArtistShownInHome,
            T::ManualLyricsCleared,
            T::DownloadsRemoved,
            T::OpeningCategory,
            T::NowPlayingStatus,
            T::FetchingStream,
            T::RemovedFromLiked,
            T::AddedToLiked,
            T::DownloadingFromPlaylist,
            T::StreamDroppedRetry,
            T::HomePersonalStatus,
            T::HomeGuestStatus,
            T::HomeLoadFailed,
            T::PlaylistTrackCount,
            T::PlaylistOpenFailed,
            T::PlaylistImported,
            T::ImportFailed,
            T::SongsFound,
            T::SearchFailed,
            T::BrowseCategories,
            T::BrowseCategoriesFailed,
            T::AutoplayAdded,
            T::RadioSimilar,
            T::RadioFailed,
            T::ArtistTopSongs,
            T::ArtistPageFailed,
            T::DownloadDone,
            T::DownloadFailed,
            T::BuilderGotAll,
            T::BuilderGotNone,
            T::BuilderGotSome,
            T::UpdateOasisAvailable,
            T::AlreadyLatest,
            T::AlreadyLatestDetail,
            T::UpdateCheckFailed,
            T::UpdateCheckFailedShort,
            T::UpdateDownloadFailed,
            T::UpdateFailed,
            T::StreamFetchFailed,
            T::NoAudioFiles,
            T::LocalSongsFrom,
            T::LyricsAlreadyLang,
            T::TranslationActive,
            T::Translating,
            T::TranslationFailedLines,
            T::LoggedInAs,
            T::SimpleLoginFailed,
            T::LoginWindowClosed,
            T::MvFound,
            T::MvNotFound,
            T::MvSearchFailed,
        ];
        for key in keys {
            let id = tr(Lang::Id, key);
            let en = tr(Lang::En, key);
            assert!(!id.is_empty(), "kunci {key:?} kosong (id)");
            assert!(!en.is_empty(), "kunci {key:?} kosong (en)");
        }
    }

    /// Spot check: kunci yang memang beda bahasa harus beda.
    #[test]
    fn fix21_terjemahan_inggris_beda_dari_indonesia() {
        assert_ne!(tr(Lang::Id, T::PlayHistory), tr(Lang::En, T::PlayHistory));
        assert_ne!(
            tr(Lang::Id, T::SettingsTitle),
            tr(Lang::En, T::SettingsTitle)
        );
        assert_ne!(tr(Lang::Id, T::Queue), tr(Lang::En, T::Queue));
        assert_ne!(tr(Lang::Id, T::Language), tr(Lang::En, T::Language));
        assert_eq!(tr(Lang::Id, T::PlayHistory), "Riwayat putar");
        assert_eq!(tr(Lang::En, T::PlayHistory), "Play history");
        assert_eq!(tr(Lang::En, T::Queue), "Queue");
        assert_eq!(tr(Lang::Id, T::Queue), "Antrean");
    }

    /// Label settings lama/rusak balik ke Indonesia.
    #[test]
    fn fix21_helper_tr_ganti_placeholder_urut() {
        assert_eq!(
            tr2(Lang::En, T::DownloadDone, &"Lagu", &"3 MB"),
            "Download finished: Lagu (3 MB), playable offline."
        );
        assert_eq!(
            tr4(
                Lang::Id,
                T::AlreadyLatestDetail,
                &"0.1.57",
                &57,
                &"0.1.57",
                &57
            ),
            "Sudah terbaru (0.1.57 / 57, live 0.1.57 / 57)"
        );
        // Placeholder yang tidak ada argumennya dibiarkan apa adanya.
        assert_eq!(tr1(Lang::Id, T::SongsN, &20), "20 lagu");
    }

    #[test]
    fn fix21_label_bahasa_tidak_dikenal_jadi_indonesia() {
        assert_eq!(valid_label("Indonesia"), "Indonesia");
        assert_eq!(valid_label("English"), "English");
        assert_eq!(valid_label(""), "Indonesia");
        assert_eq!(valid_label("xx"), "Indonesia");
        assert_eq!(Lang::from_label("English"), Lang::En);
        assert_eq!(Lang::from_label("en"), Lang::En);
        assert_eq!(Lang::from_label("Indonesia"), Lang::Id);
        assert_eq!(Lang::from_label("rusak"), Lang::Id);
    }

    /// Footer Home: angka + jamak Inggris benar.
    #[test]
    fn fix21_footer_home_jamak_inggris() {
        assert_eq!(
            foot_home(Lang::Id, 53, 49),
            "Home: 53 lagu + 49 playlist rekomendasi umum. Personal butuh login Google."
        );
        assert_eq!(
            foot_home(Lang::En, 1, 1),
            "Home: 1 song + 1 playlist, general recommendations. Personal needs a Google login."
        );
        assert_eq!(
            foot_home(Lang::En, 0, 0),
            "Home: general recommendations. Personal needs a Google login."
        );
    }
}
