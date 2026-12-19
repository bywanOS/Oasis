package id.bywan.oasis;
import android.*; import android.app.*; import android.content.*; import android.content.pm.PackageManager;
import android.database.Cursor; import android.graphics.*; import android.graphics.drawable.*;
import android.media.*; import android.net.Uri; import android.os.*; import android.provider.MediaStore;
import android.text.*; import android.view.*; import android.webkit.*;
import android.widget.*;
import java.io.*; import java.net.*; import java.text.Normalizer; import java.util.*;
import java.util.concurrent.*;

// UI Oasis Android v2: adaptasi fitur referensi tablet, layout Oasis sendiri
// (biru teal, gelombang resonansi, pasir). Home/Browse/Library/Settings,
// player fullscreen cover kiri + lirik kanan, queue drag, radio, unduhan.
public class MainActivity extends Activity {
    int BG=0xFF01090C, PANEL=0xFF04141B, CARD=0xFF09222C,
        TURQ=0xFF3ED6C5, SAND=0xFFF2C078, TEXT=0xFFE8F4F2, MUTED=0xFF8FB3B8;
    Store store; PlayerService svc;
    LinearLayout content, playerBar; TextView status, barTitle, barArtist, barTime, barDur;
    ImageView barCover, playBtn, heartBtn, npPlay; SeekView seek, npSeek; TextView npPos, npDur;
    ProgressBar playSpinner;
    Map<String,LinearLayout> navItems=new HashMap<>();
    TextView loginLabel; int heroIndex=0; List<Track> heroSongs=null;
    Runnable heroTick; FrameLayout heroBox;
    Handler handler=new Handler(Looper.getMainLooper());
    String tab="Home", libFilter="Semua";
    // v0.1.42: playlist lokal yang sedang dibuka — penanda aktif
    // baris playlist di sidebar (nama TURQ+tebal mode lebar, garis
    // tepi TURQ 1dp di thumb mode ciut). Di-set renderLocalPlaylist,
    // dibersihkan applyRoute buat rute bukan-local.
    String curLocal=null;
    List<Innertube.Section> homeSections=null;
    List<Innertube.Category> categories=null;
    ExecutorService imgPool=Executors.newFixedThreadPool(4);
    ExecutorService catPool=Executors.newSingleThreadExecutor();
    Map<String,Bitmap> imgCache=new LinkedHashMap<String,Bitmap>(32,0.75f,true){
        protected boolean removeEldestEntry(Map.Entry<String,Bitmap> e){ return size()>64; } };
    FrameLayout root, queueBackdrop=null; LinearLayout nowPlaying=null, queuePanel=null;
    LinearLayout sidebarPlaylists=null, npRepeat=null, barRepeatBtn=null;
    ImageView barShuffle, barRepeat; int shownRepeat=-1;
    LinearLayout railView=null; FrameLayout edgeHandle=null; int sidebarMode=0;
    // v0.1.39: area tepi resize sidebar (pengganti tombol Sembunyikan +
    // garis divider yang dihapus) — View transparan tanpa garis/glyph.
    View edgeDrag=null; int edgeDragW=-1;
    ListView lyricList=null; List<Lyrics.Line> shownLyrics=null; int activeLyric=-1;
    // Adapter asli disimpan sendiri: notify harus lewat field ini,
    // bukan cast getAdapter() (cast ke sana = ClassCastException
    // crash v18/v19).
    BaseAdapter lyricAdapter=null;
    LinearLayout lyricEmpty=null; TextView lyricHeadStatus=null;
    LinearLayout lyricTransPill=null;
    // Terjemahan lirik v28: baris terjemahan sejajar shownLyrics,
    // kunci = lagu|bahasa|hash isi, biar hasil basi tidak nempel.
    List<String> shownTranslation=null; String translationKey="";
    String translationErrorKey=""; boolean translationLoading=false;
    VinylView vinyl=null; EditText searchBox;
    // Mode Video v32: MV resmi samar sebagai background fullscreen
    // lyric+vinyl (blur/dim opacity rendah), bukan mode dominan.
    FrameLayout npWrap=null; TextureView npVideo=null;
    VideoEngine videoEngine=null; String videoForKey="";
    TextView videoStatus=null; int videoGen=0;
    String accountName="",accountPhoto=""; boolean accountLoading=false;
    // History navigasi page v30 (Mr Wan: nggak ada back/forward):
    // stack rute beneran kayak browser. Navigasi baru memotong
    // forward, rute sama persis tidak didobel, tombol Back Android
    // ikut history dulu baru keluar. navGen membuang hasil async
    // halaman yang sudah ditinggal (back pas loading).
    static class Route{
        String kind,a,b,c,d,e; List<Track> tracks;
        Route(String kind,String a,String b,String c,String d,String e){
            this.kind=kind; this.a=a; this.b=b; this.c=c; this.d=d; this.e=e; }
        String key(){ return kind+"|"+a+"|"+b+"|"+c; }
    }
    List<Route> history=new ArrayList<>(Arrays.asList(
        new Route("tab","Home",null,null,null,null)));
    int histIdx=0; int navGen=0;
    LinearLayout backBtn=null, fwdBtn=null;
    // Playlist Builder v34: wizard 6 langkah, generate dari Innertube asli.
    PlaylistBuilder builder=new PlaylistBuilder();
    int builderStep=0; // 0 mood, 1 genre+seed, 2 energi, 3 bahasa+era, 4 jumlah, 5 hasil
    List<Track> builderResult=null; int builderSkipped=0;
    int builderSkippedLong=0, builderSkippedHistory=0, builderSkippedPattern=0;
    String builderError="";
    boolean builderBusy=false; int builderGen=0; EditText builderSeedInput=null;
    void navigate(Route r){
        if(r.key().equals(history.get(histIdx).key())){ applyRoute(r); return; }
        while(history.size()>histIdx+1) history.remove(history.size()-1);
        history.add(r); histIdx++;
        if(history.size()>60){ history.remove(0); histIdx--; }
        applyRoute(r);
    }
    void navigateTab(String name){
        navigate(new Route("tab",name,null,null,null,null)); }
    boolean goBack(){
        if(histIdx<=0) return false;
        histIdx--; applyRoute(history.get(histIdx)); return true; }
    boolean goForward(){
        if(histIdx>=history.size()-1) return false;
        histIdx++; applyRoute(history.get(histIdx)); return true; }
    void updateHistoryButtons(){
        if(backBtn!=null){
            boolean on=histIdx>0;
            backBtn.setEnabled(on); backBtn.setAlpha(on?1f:0.35f);
            ((ImageView)backBtn.getChildAt(0)).setColorFilter(on?TEXT:MUTED); }
        if(fwdBtn!=null){
            boolean on=histIdx<history.size()-1;
            fwdBtn.setEnabled(on); fwdBtn.setAlpha(on?1f:0.35f);
            ((ImageView)fwdBtn.getChildAt(0)).setColorFilter(on?TEXT:MUTED); }
    }
    void applyRoute(Route r){
        navGen++;
        updateHistoryButtons();
        // v0.1.42: penanda aktif playlist sidebar ikut rute — rute
        // bukan-local membersihkan curLocal (renderLocalPlaylist
        // mengisinya lagi kalau rute local).
        if(!r.kind.equals("local")) curLocal=null;
        if(r.kind.equals("tab")){
            tab=r.a; updateNav(); render();
            if(tab.equals("Browse")&&categories==null) loadCategories();
        } else if(r.kind.equals("search")) applySearch(r.a);
        else if(r.kind.equals("browse")) applyBrowse(r.a,r.b,r.c,r.d,r.e);
        else if(r.kind.equals("artist")) applyArtist(r.a,r.b,r.c);
        else if(r.kind.equals("local")) applyLocal(r.a,r.b);
        else if(r.kind.equals("builder")){ tab="Detail"; updateNav(); renderBuilder(); }
        else if(r.kind.equals("tracks")){
            tab="Detail"; updateNav(); status.setText(r.a);
            content.removeAllViews(); sectionTitle(r.a);
            if(r.b!=null){
                LinearLayout playAll=pill("play",r.b,SAND,0xFF1A1206,false);
                List<Track> tr=r.tracks;
                playAll.setOnClickListener(v->play(tr,0));
                content.addView(playAll); }
            addTrackRows(r.tracks);
        }
        refreshSidebarPlaylists();
    }

    int dp(int v){ return (int)(v*getResources().getDisplayMetrics().density); }
    // Breakpoint sempit/portrait (mode hp MatePad, audit 360-600dp):
    // rail kiri dibuang, bottom nav + topbar ringkas + hero tumpuk.
    int widthDp(){ return (int)(getResources().getDisplayMetrics().widthPixels
        /getResources().getDisplayMetrics().density); }
    boolean narrow(){ return widthDp()<700; }
    boolean wasNarrow=false;
    public void onConfigurationChanged(android.content.res.Configuration c){
        super.onConfigurationChanged(c);
        if(narrow()!=wasNarrow) recreate(); }
    GradientDrawable rounded(int color,int radius){
        GradientDrawable g=new GradientDrawable(); g.setColor(color);
        g.setCornerRadius(dp(radius)); return g; }
    TextView tv(String s,int size,int color,boolean bold){
        TextView t=new TextView(this); t.setText(s); t.setTextSize(size);
        t.setTextColor(color); if(bold) t.setTypeface(null,Typeface.BOLD);
        return t; }
    Button btn(String s,int bg,int fg){
        Button b=new Button(this); b.setText(s); b.setTextColor(fg);
        b.setBackground(rounded(bg,999)); b.setAllCaps(false);
        b.setPadding(dp(18),dp(8),dp(18),dp(8)); b.setMinHeight(dp(40)); return b; }
    int resId(String name){ int id=getResources().getIdentifier(name,"drawable",getPackageName());
        return id!=0?id:getResources().getIdentifier("ic_music","drawable",getPackageName()); }
    // Ikon v5: satu set Lucide stroke rounded (vector, stroke 2/24),
    // transport filled. Ukuran optik satu token: 16 kartu / 18 pill-search /
    // 22 standar / 26 besar. Box sentuh 44, pitch antar ikon 44.
    // Aktif turquoise (disukai pasir), nonaktif MUTED, primer TEXT.
    ImageView icon(String name,int color,int size){
        ImageView iv=new ImageView(this); iv.setImageResource(resId("ic_"+name));
        iv.setColorFilter(color); iv.setScaleType(ImageView.ScaleType.FIT_CENTER);
        iv.setLayoutParams(new LinearLayout.LayoutParams(dp(size),dp(size))); return iv; }
    LinearLayout iconBtn(String name,int color,String desc){
        LinearLayout b=new LinearLayout(this); b.setGravity(Gravity.CENTER);
        b.setContentDescription(desc); b.setTooltipText(desc);
        b.setLayoutParams(new LinearLayout.LayoutParams(dp(44),dp(44)));
        b.addView(icon(name,color,22)); return b; }
    // ikon tidak universal: label terlihat di bawah, pitch sama 64
    LinearLayout toolBtn(String name,int color,String label){
        LinearLayout b=new LinearLayout(this); b.setOrientation(LinearLayout.VERTICAL);
        b.setGravity(Gravity.CENTER); b.setContentDescription(label);
        b.setLayoutParams(new LinearLayout.LayoutParams(dp(64),dp(52)));
        b.addView(icon(name,color,22));
        TextView t=tv(label,11,MUTED,false); t.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);
        lp.topMargin=dp(3); b.addView(t,lp); return b; }
    void setIcon(LinearLayout b,String name,int color){
        ImageView iv=(ImageView)b.getChildAt(0);
        iv.setImageResource(resId("ic_"+name)); iv.setColorFilter(color); }
    // pill ikon+teks proporsional: lebar ikut isi, pad kiri=kanan
    LinearLayout pill(String iconName,String label,int bg,int fg,boolean outline){
        LinearLayout b=new LinearLayout(this); b.setGravity(Gravity.CENTER_VERTICAL);
        GradientDrawable g=rounded(bg,999);
        if(outline) g.setStroke(dp(1),TURQ);
        b.setBackground(g); b.setPadding(dp(18),dp(10),dp(18),dp(10));
        if(iconName!=null){ b.addView(icon(iconName,fg,18));
            View gap=new View(this); gap.setLayoutParams(new LinearLayout.LayoutParams(dp(8),1));
            b.addView(gap); }
        TextView lab=tv(label,14,fg,true); lab.setSingleLine(true); b.addView(lab); return b; }
    // Dropdown v31 (Mr Wan: jangan pill segmented): tombol label aktif
    // + chevron-down, popout panel Oasis pilihan aktif bertanda check,
    // auto-hide klik luar/Back (OasisDialog), pilihan persisten caller.
    LinearLayout dropdown(String current,String[] opts,
            java.util.function.Consumer<String> pick){
        LinearLayout b=new LinearLayout(this); b.setGravity(Gravity.CENTER_VERTICAL);
        GradientDrawable g=rounded(CARD,12); g.setStroke(dp(1),TURQ);
        b.setBackground(g); b.setPadding(dp(14),dp(9),dp(12),dp(9));
        TextView lab=tv(current,14,TEXT,true); lab.setSingleLine(true);
        b.addView(lab);
        ImageView chev=icon("chevron",TURQ,16); chev.setRotation(90);
        LinearLayout.LayoutParams clp=new LinearLayout.LayoutParams(dp(16),dp(16));
        clp.leftMargin=dp(8); b.addView(chev,clp);
        b.setContentDescription("Pilih: "+current);
        b.setOnClickListener(v->{
            String[] items=new String[opts.length];
            for(int i=0;i<opts.length;i++)
                items[i]=(opts[i].equals(current)?"\u2713  ":"     ")+opts[i];
            dialog().setItems(items,(d,w)->pick.accept(opts[w])).show();
        });
        return b;
    }
    // Akun asli v31: nama+foto dari account_menu sesi login, cache
    // prefs, fallback inisial/ikon generik jujur kalau server kosong.
    void loadAccount(){
        if(store.cookie()==null){ accountName=""; accountPhoto=""; return; }
        accountName=store.prefS("account_name","");
        accountPhoto=store.prefS("account_photo","");
        if(accountLoading) return; accountLoading=true;
        new Thread(()->{ try{
            String[] a=Innertube.account(store.cookie());
            runOnUiThread(()->{ accountLoading=false;
                boolean changed=!a[0].equals(accountName)||!a[1].equals(accountPhoto);
                if(!a[0].isEmpty()){ accountName=a[0];
                    store.setPrefS("account_name",a[0]); }
                if(!a[1].isEmpty()){ accountPhoto=a[1];
                    store.setPrefS("account_photo",a[1]); }
                if(changed&&tab.equals("Profile")) render();
                if(changed&&!narrow()) fillRail();
            });
        }catch(Exception e){ runOnUiThread(()->accountLoading=false); } }).start();
    }
    // Motion tokens Receipts RP-124 + Emil: easing kuat, bukan default
    // Android. ease-out cubic-bezier(0.23,1,0.32,1) masuk/respons,
    // ease-in-out (0.77,0,0.175,1) gerak di layar. UI <300ms;
    // pengecualian morph warna cover 360ms (jarang, anti-seam).
    static final android.view.animation.Interpolator EASE_OUT=
        new android.view.animation.PathInterpolator(0.23f,1f,0.32f,1f);
    static final android.view.animation.Interpolator EASE_IN_OUT=
        new android.view.animation.PathInterpolator(0.77f,0f,0.175f,1f);
    GradientDrawable grad(int c1,int c2,GradientDrawable.Orientation o){
        GradientDrawable g=new GradientDrawable(o,new int[]{c1,c2});
        g.setCornerRadius(dp(18)); return g; }
    void clipRounded(View v,int radius){
        v.setClipToOutline(true);
        v.setOutlineProvider(new ViewOutlineProvider(){
            public void getOutline(View view,Outline o){
                o.setRoundRect(0,0,view.getWidth(),view.getHeight(),dp(radius)); } }); }
    // Fade mulus anti-seam (v13): alpha smoothstep multi-stop, turunan
    // nol di kedua ujung. GradientDrawable 2-4 stop linear bikin garis
    // seam vertikal di tepi fade (screenshot hero Mr Wan) karena warna
    // solid fade beda dari gradasi diagonal layer di bawahnya.
    // Crop focal: CENTER_CROP memotong dua sisi sama rata, subjek
    // di kanan cover 16:9 jadi mepet/terpotong tepi (screenshot
    // hero Pundhutna Mr Wan 2026-12-11 03:42 WIB). Bias 0,72 =
    // jendela crop digeser ke kanan, subjek kanan utuh, sisi kiri
    // yang terpotong (ketutup fade panel juga).
    static class FocalImageView extends ImageView{
        float biasX=0.72f; float biasY=0.5f;
        FocalImageView(Context c){ super(c); setScaleType(ScaleType.MATRIX); }
        void applyMatrix(){
            android.graphics.drawable.Drawable d=getDrawable();
            if(d==null||getWidth()==0||getHeight()==0) return;
            int bw=d.getIntrinsicWidth(), bh=d.getIntrinsicHeight();
            if(bw<=0||bh<=0) return;
            float scale=Math.max((float)getWidth()/bw,(float)getHeight()/bh);
            float dx=(getWidth()-bw*scale)*biasX;
            float dy=(getHeight()-bh*scale)*biasY;
            Matrix m=new Matrix(); m.setScale(scale,scale);
            m.postTranslate(dx,dy); setImageMatrix(m); }
        protected void onLayout(boolean ch,int l,int t,int r,int b){
            super.onLayout(ch,l,t,r,b); applyMatrix(); }
        public void setImageBitmap(Bitmap bm){
            super.setImageBitmap(bm); applyMatrix(); }
    }
    static class SmoothFade extends View{
        int color; final boolean horiz;
        final float fromA,toA,start,end;
        // gradasi panel di belakang (v17): warna fade di tiap titik =
        // warna gradasi panel di posisi global yang sama, jadi daerah
        // alpha 1 menyatu persis dengan panel = tanpa seam, walau
        // panelnya gradasi warna cover bukan solid.
        int gradFrom=0,gradTo=0; boolean useGrad=false;
        SmoothFade(android.content.Context c,int color,boolean horiz,
                float fromA,float toA,float start,float end){
            super(c); this.color=color; this.horiz=horiz;
            this.fromA=fromA; this.toA=toA; this.start=start; this.end=end; }
        void setGrad(int from,int to){ gradFrom=from; gradTo=to; useGrad=true;
            color=to; invalidate(); }
        protected void onDraw(Canvas cv){
            int w=getWidth(),h=getHeight(); if(w==0||h==0) return;
            View parent=(View)getParent();
            int pw=parent!=null?parent.getWidth():w;
            int ph=parent!=null?parent.getHeight():h;
            int n=33; int[] cols=new int[n]; float[] pos=new float[n];
            for(int i=0;i<n;i++){ float t=i/(n-1f); pos[i]=t;
                float u=Math.max(0f,Math.min(1f,(t-start)/(end-start)));
                float sm=u*u*(3f-2f*u);
                float a=fromA+(toA-fromA)*sm;
                int c=color;
                if(useGrad){ float g=horiz
                        ?(getLeft()+t*w)/Math.max(1f,(float)pw)
                        :(getTop()+t*h)/Math.max(1f,(float)ph);
                    c=CoverColor.lerp(gradFrom,gradTo,g); }
                cols[i]=((int)(a*255f)<<24)|(c&0x00FFFFFF); }
            Paint paint=new Paint();
            paint.setShader(new LinearGradient(0,0,horiz?w:0,horiz?0:h,
                cols,pos,Shader.TileMode.CLAMP));
            cv.drawRect(0,0,w,h,paint); }
    }
    // Warna cover per URL di-cache: lapisan hero dibangun ulang tiap
    // slide, warna langsung ada (transisi antar slide lewat nyingkap
    // lapisan berwarna masing-masing), tidak flash panel polos.
    Map<String,Integer> coverColorCache=new HashMap<>();
    // Terapkan warna cover ke panel gradasi + fade-nya, animasi halus
    // dari warna sekarang ke warna cover pas bitmap baru sampai.
    // mode: 0 hero lebar (gelap kiri->cover kanan), 1 vertikal
    // (cover atas->gelap bawah), 2 panel (gelap cover atas->BG bawah)
    void applyCoverColor(String url,final GradientDrawable bg,
            final SmoothFade fade,final int mode,
            final TextView[] tintTexts,final View[] tintOutlines){
        if(url==null||url.isEmpty()) return;
        Integer cached=coverColorCache.get(url);
        if(cached!=null){ paintCoverColor(cached,bg,fade,mode,tintTexts,tintOutlines);
            return; }
        loadCoverBitmap(url,b->{
            final int target=CoverColor.fromBitmap(b);
            coverColorCache.put(url,target);
            final int from=CoverColor.FALLBACK;
            android.animation.ValueAnimator va=
                android.animation.ValueAnimator.ofObject(
                    new android.animation.ArgbEvaluator(),from,target);
            va.setDuration(360);
            va.setInterpolator(EASE_IN_OUT);
            va.addUpdateListener(a->paintCoverColor(
                (Integer)a.getAnimatedValue(),bg,fade,mode,
                tintTexts,tintOutlines));
            va.start(); });
    }
    void paintCoverColor(int base,GradientDrawable bg,SmoothFade fade,
            int mode,TextView[] tintTexts,View[] tintOutlines){
        int dark=CoverColor.dark(base);
        int from=mode==0?dark:mode==1?base:dark;
        int to=mode==0?base:mode==1?dark:BG;
        bg.setColors(new int[]{from,to});
        if(fade!=null) fade.setGrad(from,to);
        if(tintTexts!=null) for(int i=0;i<tintTexts.length;i++){
            TextView t=tintTexts[i];
            // tintTexts[0] = judul utama -> paper() hampir putih;
            // sisanya (artis/subtitle) -> light(). Panel hero/detail/
            // artis SELALU gelap (CoverColor.dark), jadi teks terang
            // benar di ketiga theme — TEXT/MUTED theme terang gelap
            // di atas panel cokelat gelap tidak terbaca (screenshot
            // Mr Wan 2026-12-12, "Yang Terdalam").
            if(t!=null) t.setTextColor(i==0?CoverColor.paper(base)
                :CoverColor.light(base)); }
        if(tintOutlines!=null) for(View v:tintOutlines){
            if(v!=null&&v.getBackground() instanceof GradientDrawable)
                ((GradientDrawable)v.getBackground())
                    .setStroke(dp(1),CoverColor.light(base)); }
    }
    // cover KOTAK 1:1 utuh rasio asli (FIT_CENTER, kepala tidak kepotong),
    // clip rounded mengikuti wadah, placeholder nada. DILARANG 4:3/landscape.
    FrameLayout coverBox(String url,int size,int radius){
        return coverBox(url,size,size,radius); }
    // Cover lebar tetap di tengah; wadahnya yang menyempit/melebar
    // (slide nyingkap) jadi gambar terpotong terungkap, bukan gepeng.
    FrameLayout coverBox(String url,int w,int h,int radius){
        FrameLayout f=new FrameLayout(this);
        f.setBackground(rounded(CARD,radius)); clipRounded(f,radius);
        ImageView ph=icon("music",MUTED,26);
        FrameLayout.LayoutParams pp=new FrameLayout.LayoutParams(dp(28),dp(28),Gravity.CENTER);
        f.addView(ph,pp);
        ImageView iv=new ImageView(this);
        iv.setScaleType(ImageView.ScaleType.FIT_CENTER);
        FrameLayout.LayoutParams ip=new FrameLayout.LayoutParams(dp(w),dp(h),Gravity.CENTER);
        f.addView(iv,ip);
        f.setTag(iv);
        loadCover(url,iv);
        f.setLayoutParams(new LinearLayout.LayoutParams(dp(w),dp(h)));
        return f; }
    // Avatar lingkaran PRESISI (Mr Wan 2026-12-11 03:47 WIB, artis
    // teratas ellipse lonjong): akar kemarin applyReveal peel mengubah
    // lebar cover artis jadi selebar sel (164) sementara tinggi tetap
    // diameter (136) = rounded-rect 164x136 radius 68 = ellipse.
    // CircleBox: wadah persegi 1:1, clip + bg lingkaran diameter
    // min(w,h) tepat tengah; peel menyempitkan wadah = diameter
    // mengecil, TIDAK PERNAH gepeng. Gambar focal center-crop
    // (biasY 0,38 jaga wajah), bukan FIT_CENTER letterbox.
    class CircleBox extends FrameLayout{
        CircleBox(){ super(MainActivity.this); setWillNotDraw(false); }
        float dia(){ return Math.min(getWidth(),getHeight()); }
        protected void onDraw(Canvas cv){
            float d=dia(); if(d<=0) return;
            Paint p=new Paint(Paint.ANTI_ALIAS_FLAG);
            p.setColor(CARD);
            cv.drawCircle(getWidth()/2f,getHeight()/2f,d/2f,p); }
        public void dispatchDraw(Canvas cv){
            float d=dia(); if(d<=0){ super.dispatchDraw(cv); return; }
            cv.save();
            Path clip=new Path();
            clip.addCircle(getWidth()/2f,getHeight()/2f,d/2f,Path.Direction.CW);
            cv.clipPath(clip);
            super.dispatchDraw(cv);
            cv.restore(); }
    }
    FrameLayout circleBox(String url,int size){
        CircleBox f=new CircleBox();
        ImageView ph=icon("user",MUTED,26);
        f.addView(ph,new FrameLayout.LayoutParams(dp(28),dp(28),Gravity.CENTER));
        FocalImageView iv=new FocalImageView(this);
        iv.biasX=0.5f; iv.biasY=0.38f;
        f.addView(iv,new FrameLayout.LayoutParams(dp(size),dp(size),Gravity.CENTER));
        f.setTag(iv);
        loadCover(url,iv);
        f.setLayoutParams(new LinearLayout.LayoutParams(dp(size),dp(size)));
        return f; }
    // Popout/dialog Oasis sendiri (Mr Wan: kotak abu-abu raksasa square
    // bawaan Android ditolak). SATU panel buat semua menu/dialog:
    // blue-teal rounded 24, lebar pas isi maks 420dp, header judul
    // (menu lagu: cover kotak + judul/artis), row pitch 48 gap rata
    // hover/pressed turquoise, tombol pill pasir/outline, klik luar
    // + Back/Esc nutup (auto-hide).
    OasisDialog dialog(){ return new OasisDialog(); }
    class OasisDialog{
        String title=null,message=null,posLabel=null,negLabel=null;
        View custom=null; Track headerTrack=null;
        String[] items=null; ListAdapter adapter=null;
        DialogInterface.OnClickListener itemClick=null,posClick=null,negClick=null;
        Dialog dlg=null;
        OasisDialog setTitle(String t){ title=t; return this; }
        OasisDialog setMessage(String m){ message=m; return this; }
        OasisDialog setView(View v){ custom=v; return this; }
        OasisDialog setTrackHeader(Track t){ headerTrack=t; return this; }
        OasisDialog setItems(String[] it,DialogInterface.OnClickListener c){
            items=it; itemClick=c; return this; }
        OasisDialog setAdapter(ListAdapter a,DialogInterface.OnClickListener c){
            adapter=a; itemClick=c; return this; }
        OasisDialog setPositiveButton(String l,DialogInterface.OnClickListener c){
            posLabel=l; posClick=c; return this; }
        OasisDialog setNegativeButton(String l,DialogInterface.OnClickListener c){
            negLabel=l; negClick=c; return this; }
        OasisDialog create(){ build(); return this; }
        void dismiss(){ if(dlg!=null) dlg.dismiss(); }
        void build(){
            dlg=new Dialog(MainActivity.this);
            dlg.requestWindowFeature(Window.FEATURE_NO_TITLE);
            dlg.setCanceledOnTouchOutside(true);
            LinearLayout panel=new LinearLayout(MainActivity.this);
            panel.setOrientation(LinearLayout.VERTICAL);
            GradientDrawable bg=grad(PANEL,BG,GradientDrawable.Orientation.TL_BR);
            bg.setCornerRadius(dp(24)); bg.setStroke(dp(1),0x553ED6C5);
            panel.setBackground(bg);
            panel.setPadding(dp(20),dp(18),dp(20),dp(16));
            if(headerTrack!=null){
                LinearLayout head=new LinearLayout(MainActivity.this);
                head.setGravity(Gravity.CENTER_VERTICAL);
                head.addView(coverBox(headerTrack.cover,56,14));
                LinearLayout texts=new LinearLayout(MainActivity.this);
                texts.setOrientation(LinearLayout.VERTICAL);
                texts.setPadding(dp(14),0,0,0);
                TextView tt=tv(headerTrack.title,17,TEXT,true);
                tt.setMaxLines(1); tt.setEllipsize(TextUtils.TruncateAt.END);
                texts.addView(tt);
                TextView ta=tv(headerTrack.artist,13,MUTED,false);
                ta.setMaxLines(1); ta.setEllipsize(TextUtils.TruncateAt.END);
                texts.addView(ta);
                head.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
                panel.addView(head);
            } else if(title!=null){
                TextView tt=tv(title,17,TEXT,true);
                tt.setMaxLines(2); tt.setEllipsize(TextUtils.TruncateAt.END);
                panel.addView(tt);
            }
            if(message!=null){
                TextView m=tv(message,14,MUTED,false);
                LinearLayout.LayoutParams mlp=new LinearLayout.LayoutParams(-1,-2);
                mlp.topMargin=dp(10); panel.addView(m,mlp);
            }
            if(custom!=null){
                LinearLayout.LayoutParams clp=new LinearLayout.LayoutParams(-1,-2);
                clp.topMargin=dp(12); panel.addView(custom,clp);
            }
            int count=adapter!=null?adapter.getCount()
                :items!=null?items.length:0;
            if(count>0){
                ScrollView scroll=new ScrollView(MainActivity.this);
                scroll.setVerticalScrollBarEnabled(false);
                LinearLayout list=new LinearLayout(MainActivity.this);
                list.setOrientation(LinearLayout.VERTICAL);
                for(int i=0;i<count;i++){
                    final int idx=i; View row;
                    if(adapter!=null) row=adapter.getView(i,null,list);
                    else{
                        LinearLayout r=new LinearLayout(MainActivity.this);
                        r.setGravity(Gravity.CENTER_VERTICAL);
                        r.setPadding(dp(16),0,dp(16),0);
                        r.addView(tv(items[i],15,TEXT,false),
                            new LinearLayout.LayoutParams(0,-2,1));
                        row=r;
                    }
                    row.setMinimumHeight(dp(48));
                    StateListDrawable sel=new StateListDrawable();
                    sel.addState(new int[]{android.R.attr.state_pressed},
                        rounded(0x333ED6C5,14));
                    sel.addState(new int[]{android.R.attr.state_hovered},
                        rounded(0x1A3ED6C5,14));
                    sel.addState(new int[]{},rounded(0x00000000,14));
                    row.setBackground(sel);
                    row.setOnClickListener(v->{ dismiss();
                        if(itemClick!=null) itemClick.onClick(dlg,idx); });
                    list.addView(row,new LinearLayout.LayoutParams(-1,dp(48)));
                }
                scroll.addView(list);
                int maxH=(int)(getResources().getDisplayMetrics().heightPixels*0.62f);
                LinearLayout.LayoutParams slp=new LinearLayout.LayoutParams(-1,
                    Math.min(dp(48*count),maxH));
                slp.topMargin=dp(10); panel.addView(scroll,slp);
            }
            if(posLabel!=null||negLabel!=null){
                LinearLayout btns=new LinearLayout(MainActivity.this);
                btns.setGravity(Gravity.END|Gravity.CENTER_VERTICAL);
                LinearLayout.LayoutParams blp=new LinearLayout.LayoutParams(-1,-2);
                blp.topMargin=dp(14); panel.addView(btns,blp);
                if(negLabel!=null){
                    LinearLayout b=pill(null,negLabel,PANEL,MUTED,true);
                    b.setOnClickListener(v->{ dismiss();
                        if(negClick!=null) negClick.onClick(dlg,-2); });
                    btns.addView(b);
                }
                if(posLabel!=null){
                    LinearLayout b=pill(null,posLabel,SAND,0xFF1A1206,false);
                    LinearLayout.LayoutParams plp=new LinearLayout.LayoutParams(-2,-2);
                    plp.leftMargin=dp(10); b.setLayoutParams(plp);
                    b.setOnClickListener(v->{ dismiss();
                        if(posClick!=null) posClick.onClick(dlg,-1); });
                    btns.addView(b);
                }
            }
            dlg.setContentView(panel);
            Window w=dlg.getWindow();
            if(w!=null){
                w.setBackgroundDrawable(new ColorDrawable(Color.TRANSPARENT));
                int width=Math.min(dp(420),
                    getResources().getDisplayMetrics().widthPixels-dp(48));
                w.setLayout(width,WindowManager.LayoutParams.WRAP_CONTENT);
            }
        }
        void show(){ if(dlg==null) build(); dlg.show(); }
    }
    // Versi asli dari build (v0.1.36, Mr Wan: About masih hardcode
    // "Oasis 28.0"). Jangan pernah hardcode nomor versi di teks UI lagi.
    String appVersion(){
        try{ android.content.pm.PackageInfo pi=getPackageManager()
                .getPackageInfo(getPackageName(),0);
            return "Oasis "+pi.versionName+" ("+pi.versionCode+")"; }
        catch(Exception e){ return "Oasis"; } }
    void toast(String s){ Toast.makeText(this,s,Toast.LENGTH_LONG).show(); }
    void setStatus(String s){ runOnUiThread(()->status.setText(s)); }
    String fmt(long sec){ return (sec/60)+":"+String.format("%02d",sec%60); }

    void applyTheme(){
        int th=store.prefI("theme",0);
        if(th==1){ BG=0xFF0A0A0C; PANEL=0xFF141418; CARD=0xFF1E1E24;
            TURQ=0xFF3ED6C5; SAND=0xFFF2C078; TEXT=0xFFF2F2F2; MUTED=0xFF9A9AA3; }
        else if(th==2){ BG=0xFFF4EDE0; PANEL=0xFFEBDFC8; CARD=0xFFFFFFFF;
            TURQ=0xFF0E7C6F; SAND=0xFFB97A1E; TEXT=0xFF1C2A2C; MUTED=0xFF5E7377; }
        else { BG=0xFF01090C; PANEL=0xFF04141B; CARD=0xFF09222C;
            TURQ=0xFF3ED6C5; SAND=0xFFF2C078; TEXT=0xFFE8F4F2; MUTED=0xFF8FB3B8; }
    }
    // Logo gelombang per theme (v0.1.36, Mr Wan: logo tidak kontras di
    // Pasir terang — turquoise terang 1,37:1 di atas krem, praktis hilang).
    // Theme terang pakai varian gelap (teal gelap 7,16:1 + titik amber
    // gelap); theme gelap tetap gelombang turquoise asli. Launcher icon
    // TIDAK berubah (bg gelap + tanpa garis tepi, v0.1.35).
    int logoWaveRes(){ return resId(store.prefI("theme",0)==2
        ?"logo_wave_dark":"logo_wave"); }
    void applyQuality(){
        String q=store.prefS("quality_stream","Tinggi");
        Innertube.maxBitrate=q.equals("Hemat")?64000:q.equals("Standar")?128000:0;
    }

    String lastErrorToasted=null;
    protected void onCreate(Bundle saved){
        super.onCreate(saved);
        PlayerService.installCrashHandler(this);
        store=new Store(this); applyTheme(); applyQuality();
        if(Build.VERSION.SDK_INT>=33&&checkSelfPermission(
                android.Manifest.permission.POST_NOTIFICATIONS)
                !=PackageManager.PERMISSION_GRANTED)
            requestPermissions(new String[]{
                android.Manifest.permission.POST_NOTIFICATIONS},7);
        if(store.pref("keep_screen",false))
            getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        startForegroundService(new Intent(this,PlayerService.class));
        root=new FrameLayout(this); root.setBackgroundColor(BG);
        wasNarrow=narrow();
        LinearLayout shell=new LinearLayout(this);
        if(narrow()){
            shell.setOrientation(LinearLayout.VERTICAL);
            shell.addView(buildTopbar());
            ScrollView scroll=new ScrollView(this);
            scroll.setVerticalScrollBarEnabled(false);
            content=new LinearLayout(this); content.setOrientation(LinearLayout.VERTICAL);
            content.setPadding(dp(16),dp(4),dp(16),dp(16));
            scroll.addView(content);
            shell.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
            shell.addView(buildPlayerBar());
            shell.addView(buildBottomNav());
        } else {
            sidebarMode=Math.max(0,Math.min(2,store.prefI("sidebar_mode",0)));
            shell.addView(buildRail());
            LinearLayout col=new LinearLayout(this);
            col.setOrientation(LinearLayout.VERTICAL);
            col.addView(buildTopbar());
            ScrollView scroll=new ScrollView(this);
            scroll.setVerticalScrollBarEnabled(false);
            content=new LinearLayout(this); content.setOrientation(LinearLayout.VERTICAL);
            content.setPadding(dp(20),dp(8),dp(20),dp(20));
            scroll.addView(content);
            col.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
            col.addView(buildPlayerBar());
            shell.addView(col,new LinearLayout.LayoutParams(0,-1,1));
        }
        root.addView(shell);
        if(!narrow()) root.addView(buildEdgeHandle());
        if(!narrow()) root.addView(buildEdgeDrag());
        setContentView(root);
        updateNav();
        handler.postDelayed(this::bindService,300);
        showLastCrashIfAny();
        loadHome(); loadAccount();
        if(store.pref("auto_update",true)) Updater.check(this,false);
        handler.post(tick);
        handleShortcutIntent(getIntent());
    }
    // App shortcuts v0.1.35 (long-press launcher): Cari, Lagu yang
    // disukai, Lagu yang diunduh, Pustaka. Route yang sama dengan
    // di dalam app, lewat navigate() supaya history back/forward
    // v30 tetap jalan. "Hapus instalasi" bawaan sistem, bukan shortcut.
    protected void onNewIntent(Intent intent){
        super.onNewIntent(intent);
        setIntent(intent);
        handleShortcutIntent(intent);
    }
    void handleShortcutIntent(Intent intent){
        if(intent==null) return;
        String sc=intent.getStringExtra("oasis_shortcut");
        if(sc==null||sc.isEmpty()) return;
        if(sc.equals("search")) focusSearch();
        else if(sc.equals("liked"))
            navigate(new Route("local","Lagu Disukai","Playlist lokal",null,null,null));
        else if(sc.equals("downloads"))
            navigate(new Route("local","Downloaded","Lagu offline",null,null,null));
        else if(sc.equals("library")) navigateTab("Library");
    }
    void focusSearch(){
        // Buka Home dulu (topbar search selalu ada), lalu fokus ke
        // kotak cari + tampilkan keyboard.
        navigateTab("Home");
        if(searchBox==null) return;
        searchBox.requestFocus();
        handler.postDelayed(()->{
            android.view.inputmethod.InputMethodManager imm=
                (android.view.inputmethod.InputMethodManager)
                getSystemService(android.content.Context.INPUT_METHOD_SERVICE);
            if(imm!=null) imm.showSoftInput(searchBox,0);
        },300);
    }
    // Sidebar lebar ala referensi Musa, identitas Oasis: logo+nama,
    // Home/Explore/Library/Profile ikon+label sebaris, Playlists list
    // cover kecil+nama+jumlah lagu, Settings+Login di bawah.
    // Sidebar 3 keadaan (Mr Wan 2026-12-11): 0 lebar penuh 236dp
    // ikon+label+Playlists, 1 ciut 76dp ikon doang TANPA label terlihat
    // (tooltip saja), 2 sembunyi total (konten melebar penuh, pegangan
    // half-square di tepi kiri / hover / swipe kanan buat munculin lagi).
    // Toggle v0.1.39: SATU saja, di brand row atas — ◧ (separuh kiri
    // penuh) saat sidebar TERBUKA, klik = ciut; ◨ (separuh kanan penuh)
    // saat sidebar CIUT, klik = lebar. Tombol "Sembunyikan sidebar" di
    // bawah (duplikat toggle kedua, v0.1.38) DIHAPUS: satu layar tidak
    // boleh ada dua tombol fungsi sama. Sembunyi total cuma lewat
    // seret area tepi kiri jauh (lihat buildEdgeDrag).
    // Garis divider v0.1.39: DIHAPUS TOTAL — rail pakai warna BG yang
    // sama dengan konten, jadi tidak ada garis pemisah yang kelihatan
    // antara sidebar dan konten. Resize tetap jalan lewat area tepi
    // tak terlihat (buildEdgeDrag), bukan lewat garis.
    // Ikon digambar sendiri (ic_half_collapse/ic_half_expand), bukan emoji.
    // State kesimpan prefs sidebar_mode.
    LinearLayout buildRail(){
        railView=new LinearLayout(this); railView.setOrientation(LinearLayout.VERTICAL);
        railView.setBackgroundColor(BG);
        railView.setClipChildren(true);
        int w=sidebarMode==0?236:sidebarMode==1?76:0;
        railView.setLayoutParams(new LinearLayout.LayoutParams(dp(w),-1));
        if(sidebarMode==2) railView.setVisibility(View.GONE);
        fillRail();
        return railView;
    }
    void fillRail(){
        if(railView==null) return;
        railView.removeAllViews();
        boolean icons=sidebarMode==1;
        railView.setPadding(dp(icons?10:18),dp(8),dp(icons?10:18),dp(16));
        LinearLayout brand=new LinearLayout(this);
        ImageView logo=new ImageView(this);
        logo.setImageResource(logoWaveRes());
        logo.setContentDescription("Oasis");
        // v0.1.43 (Mr Wan 2026-12-13): REVERT v0.1.42 — posisi toggle
        // mode ciut KEMBALI ke baris sendiri di bawah logo, seperti
        // v0.1.41 ke bawah (posisi itu UDAH PAS, jangan dipindah).
        // Mode ciut brand VERTIKAL: logo 40dp atas, toggle iconBtn
        // 44x36dp baris sendiri di bawahnya (topMargin 6), brand
        // ciut 82dp, Home ikut turun ~42dp ke posisi semula.
        // Mode lebar TIDAK berubah (logo+Oasis+toggle 44dp sebaris).
        // Nav aktif TANPA blok (v0.1.42) TETAP dipertahankan.
        if(icons){
            brand.setOrientation(LinearLayout.VERTICAL);
            brand.setGravity(Gravity.CENTER_HORIZONTAL);
            LinearLayout.LayoutParams llp=new LinearLayout.LayoutParams(dp(40),dp(40));
            llp.gravity=Gravity.CENTER_HORIZONTAL;
            brand.addView(logo,llp);
            LinearLayout toggle=iconBtn("half_expand",MUTED,"Lebarkan sidebar");
            LinearLayout.LayoutParams tlp=new LinearLayout.LayoutParams(dp(44),dp(36));
            tlp.topMargin=dp(6); tlp.gravity=Gravity.CENTER_HORIZONTAL;
            toggle.setOnClickListener(v->setSidebarMode(0));
            brand.addView(toggle,tlp);
        } else {
            brand.setGravity(Gravity.CENTER_VERTICAL);
            brand.addView(logo,new LinearLayout.LayoutParams(dp(40),dp(40)));
            TextView name=tv("Oasis",24,TEXT,true);
            LinearLayout.LayoutParams nlp=new LinearLayout.LayoutParams(0,-2,1);
            nlp.leftMargin=dp(12); brand.addView(name,nlp);
            LinearLayout toggle=iconBtn("half_collapse",MUTED,"Ciutkan sidebar");
            toggle.setOnClickListener(v->setSidebarMode(1));
            brand.addView(toggle);
        }
        // v0.1.40 (screenshot Mr Wan 2026-12-13): Home rapat ke atas —
        // ruang kosong di atas Home cuma 8+8dp (dulu padding atas 20 +
        // margin bawah brand 26 = 46dp kosong). Brand row mode lebar
        // (logo+Oasis+toggle, 44dp) tetap, yang dipangkas ruang
        // kosongnya; mode ciut brand 82dp lagi sejak revert v0.1.43.
        LinearLayout.LayoutParams blp=new LinearLayout.LayoutParams(-1,-2);
        blp.bottomMargin=dp(8); railView.addView(brand,blp);
        railView.addView(navItemWide("Home","Home","home"));
        railView.addView(navItemWide("Explore","Browse","compass"));
        railView.addView(navItemWide("Library","Library","library"));
        railView.addView(navItemWide("Profile","Profile","user"));
        if(!icons){
            LinearLayout plHead=new LinearLayout(this);
            plHead.setGravity(Gravity.CENTER_VERTICAL);
            LinearLayout.LayoutParams phlp=new LinearLayout.LayoutParams(-1,-2);
            phlp.topMargin=dp(24); phlp.bottomMargin=dp(10); plHead.setLayoutParams(phlp);
            plHead.addView(tv("Playlists",16,TEXT,true),
                new LinearLayout.LayoutParams(0,-2,1));
            LinearLayout plus=iconBtn("plus",MUTED,"Playlist baru");
            plus.setLayoutParams(new LinearLayout.LayoutParams(dp(36),dp(36)));
            plus.setOnClickListener(v->createPlaylistDialog());
            plHead.addView(plus);
            LinearLayout bld=iconBtn("sparkles",MUTED,"Playlist Builder");
            bld.setLayoutParams(new LinearLayout.LayoutParams(dp(36),dp(36)));
            bld.setOnClickListener(v->startBuilder());
            plHead.addView(bld);
            railView.addView(plHead);
        } else {
            LinearLayout plus=iconBtn("plus",MUTED,"Playlist baru");
            LinearLayout.LayoutParams plp=new LinearLayout.LayoutParams(dp(48),dp(44));
            plp.topMargin=dp(16); plp.bottomMargin=dp(6);
            plp.gravity=Gravity.CENTER_HORIZONTAL; plus.setLayoutParams(plp);
            plus.setOnClickListener(v->createPlaylistDialog());
            railView.addView(plus);
            LinearLayout bld=iconBtn("sparkles",MUTED,"Playlist Builder");
            LinearLayout.LayoutParams bbp=new LinearLayout.LayoutParams(dp(48),dp(44));
            bbp.gravity=Gravity.CENTER_HORIZONTAL; bld.setLayoutParams(bbp);
            bld.setOnClickListener(v->startBuilder());
            railView.addView(bld);
        }
        ScrollView plScroll=new ScrollView(this);
        plScroll.setVerticalScrollBarEnabled(false);
        sidebarPlaylists=new LinearLayout(this);
        sidebarPlaylists.setOrientation(LinearLayout.VERTICAL);
        plScroll.addView(sidebarPlaylists);
        railView.addView(plScroll,new LinearLayout.LayoutParams(-1,0,1));
        refreshSidebarPlaylists();
        // v0.1.39: tombol "Sembunyikan sidebar" (half_collapse kedua di
        // bawah, duplikat toggle brand row) DIHAPUS — satu toggle di atas
        // saja. Sembunyi total lewat seret area tepi kiri jauh.
        railView.addView(navItemWide("Settings","Settings","gear"));
        LinearLayout login=new LinearLayout(this);
        login.setGravity(icons?Gravity.CENTER:Gravity.CENTER_VERTICAL);
        login.setPadding(dp(icons?0:12),dp(11),dp(icons?0:12),dp(11));
        FrameLayout avatar;
        if(store.cookie()!=null&&!accountPhoto.isEmpty())
            avatar=circleBox(accountPhoto,34);
        else{
            avatar=new FrameLayout(this);
            GradientDrawable circ=new GradientDrawable();
            circ.setShape(GradientDrawable.OVAL); circ.setColor(CARD);
            circ.setStroke(dp(1),TURQ); avatar.setBackground(circ);
            if(store.cookie()!=null&&!accountName.isEmpty()){
                TextView ini=tv(accountName.substring(0,1).toUpperCase(),
                    15,SAND,true); ini.setGravity(Gravity.CENTER);
                avatar.addView(ini,new FrameLayout.LayoutParams(dp(34),dp(34)));
            // v0.1.40: ikon akun/logout WAJIB Lucide log-out (pintu +
            // panah keluar) / log-in — headset HANYA buat audio/musik,
            // jangan pernah dipakai buat login/logout (screenshot Mr Wan
            // 2026-12-13: Logout desktop pakai headphones, salah makna).
            } else avatar.addView(icon(store.cookie()!=null?"logout":"login",TURQ,20),
                new FrameLayout.LayoutParams(dp(20),dp(20),Gravity.CENTER));
        }
        login.addView(avatar,new LinearLayout.LayoutParams(dp(34),dp(34)));
        if(!icons){
            loginLabel=tv(store.cookie()!=null?(!accountName.isEmpty()?accountName:"Logout"):"Login YouTube",14,MUTED,false);
            LinearLayout.LayoutParams llp=new LinearLayout.LayoutParams(-1,-2);
            llp.leftMargin=dp(14); login.addView(loginLabel,llp);
        } else loginLabel=null;
        login.setContentDescription(store.cookie()!=null?"Logout":"Login YouTube");
        login.setTooltipText(store.cookie()!=null?"Logout":"Login YouTube");
        login.setOnClickListener(v->{ if(store.cookie()!=null){
                store.clearCookie();
                if(loginLabel!=null) loginLabel.setText("Login YouTube");
                toast("Logout, kembali mode tamu"); loadHome(); }
            else showLogin(null); });
        railView.addView(login);
        updateNav();
    }
    void setSidebarMode(int mode){
        mode=Math.max(0,Math.min(2,mode));
        if(mode==sidebarMode&&railView!=null
                &&railView.getVisibility()==(mode==2?View.GONE:View.VISIBLE)) return;
        sidebarMode=mode;
        store.setPrefI("sidebar_mode",mode);
        if(railView==null) return;
        final int target=dp(mode==0?236:mode==1?76:0);
        int from=railView.getWidth();
        if(mode!=2){ railView.setVisibility(View.VISIBLE); fillRail(); }
        if(edgeHandle!=null)
            edgeHandle.setVisibility(mode==2?View.VISIBLE:View.GONE);
        android.animation.ValueAnimator va=
            android.animation.ValueAnimator.ofInt(from,target);
        va.setDuration(240);
        va.setInterpolator(EASE_OUT);
        va.addUpdateListener(a->{
            LinearLayout.LayoutParams lp=
                (LinearLayout.LayoutParams)railView.getLayoutParams();
            lp.width=(Integer)a.getAnimatedValue(); railView.setLayoutParams(lp);
            layoutEdgeDrag(); });
        va.addListener(new android.animation.AnimatorListenerAdapter(){
            public void onAnimationEnd(android.animation.Animator a){
                if(sidebarMode==2) railView.setVisibility(View.GONE);
                layoutEdgeDrag();
                // hero teks lebarnya ikut konten: gambar ulang Home
                if(tab.equals("Home")) render();
            } });
        va.start();
    }
    // Pegangan tepi kiri pas sidebar sembunyi: klik / hover / swipe kanan
    FrameLayout buildEdgeHandle(){
        edgeHandle=new FrameLayout(this);
        GradientDrawable g=rounded(CARD,999);
        g.setStroke(dp(1),(TURQ&0x00FFFFFF)|0x55000000);
        edgeHandle.setBackground(g);
        edgeHandle.addView(icon("half_expand",TURQ,18),
            new FrameLayout.LayoutParams(dp(18),dp(18),Gravity.CENTER));
        edgeHandle.setContentDescription("Munculkan sidebar");
        edgeHandle.setTooltipText("Munculkan sidebar");
        FrameLayout.LayoutParams lp=new FrameLayout.LayoutParams(dp(26),dp(76),
            Gravity.START|Gravity.CENTER_VERTICAL);
        lp.leftMargin=dp(4); edgeHandle.setLayoutParams(lp);
        edgeHandle.setVisibility(sidebarMode==2?View.VISIBLE:View.GONE);
        final float[] downX={0};
        edgeHandle.setOnTouchListener((v,ev)->{
            if(ev.getAction()==MotionEvent.ACTION_DOWN){ downX[0]=ev.getX(); return true; }
            if(ev.getAction()==MotionEvent.ACTION_MOVE
                    &&ev.getX()-downX[0]>dp(18)){ setSidebarMode(1); return true; }
            if(ev.getAction()==MotionEvent.ACTION_UP){ setSidebarMode(1); return true; }
            return true; });
        edgeHandle.setOnHoverListener((v,ev)->{
            if(ev.getAction()==MotionEvent.ACTION_HOVER_ENTER) setSidebarMode(1);
            return false; });
        return edgeHandle;
    }
    // Area tepi resize sidebar v0.1.39 (pengganti garis divider +
    // tombol Sembunyikan yang dihapus): View transparan 16dp di
    // perbatasan rail|konten, TANPA background/garis/glyph — di app
    // tidak kelihatan sama sekali. Seret horizontal = lebar rail ikut
    // jari (0..236dp), lepas = snap ke keadaan terdekat: <38dp =
    // sembunyi total, <156dp = ciut 76dp, sisanya lebar 236dp.
    // Ketuk tanpa geser (<4dp, pola yang sama dengan klik pembatas
    // desktop) = BUKAN toggle, tidak terjadi apa-apa. Zona ini cuma
    // menutupi padding mati (rail kanan 10/18dp + konten kiri 20dp),
    // jadi tidak menelan tombol/kartu. Sempit (<700dp) tidak ada
    // rail, zona tidak dibuat (onCreate, recreate pas ganti mode).
    View buildEdgeDrag(){
        edgeDrag=new View(this);
        edgeDrag.setBackgroundColor(0x00000000);
        edgeDrag.setClickable(true);
        edgeDrag.setContentDescription("Seret untuk mengatur lebar sidebar");
        edgeDrag.setTooltipText("Seret untuk mengatur lebar sidebar");
        edgeDrag.setLayoutParams(new FrameLayout.LayoutParams(dp(16),-1));
        final float[] downX={0}; final int[] startW={0}; final boolean[] moved={false};
        edgeDrag.setOnTouchListener((v,ev)->{
            if(railView==null) return false;
            if(ev.getAction()==MotionEvent.ACTION_DOWN){
                downX[0]=ev.getRawX();
                startW[0]=railView.getWidth()>0?railView.getWidth()
                    :((LinearLayout.LayoutParams)railView.getLayoutParams()).width;
                edgeDragW=startW[0]; moved[0]=false; return true; }
            if(ev.getAction()==MotionEvent.ACTION_MOVE){
                float dx=ev.getRawX()-downX[0];
                if(Math.abs(dx)>dp(4)) moved[0]=true;
                if(!moved[0]) return true;
                int w=Math.max(0,Math.min(dp(236),startW[0]+(int)dx));
                edgeDragW=w;
                LinearLayout.LayoutParams rlp=
                    (LinearLayout.LayoutParams)railView.getLayoutParams();
                rlp.width=w; railView.setLayoutParams(rlp);
                layoutEdgeDrag();
                return true; }
            if(ev.getAction()==MotionEvent.ACTION_UP
                    ||ev.getAction()==MotionEvent.ACTION_CANCEL){
                if(!moved[0]) return true; // ketuk = bukan toggle, diam saja
                int w=edgeDragW>=0?edgeDragW:railView.getWidth();
                edgeDragW=-1;
                setSidebarMode(w<dp(38)?2:w<dp(156)?1:0);
                return true; }
            return true; });
        layoutEdgeDrag();
        return edgeDrag;
    }
    void layoutEdgeDrag(){
        if(edgeDrag==null) return;
        boolean show=!narrow()&&sidebarMode!=2&&railView!=null;
        edgeDrag.setVisibility(show?View.VISIBLE:View.GONE);
        if(!show) return;
        // Lebar di LayoutParams adalah sumber kebenaran: animator
        // setSidebarMode + drag MOVE menulisnya tiap frame, sementara
        // getWidth() baru ikut sesudah layout pass berikutnya.
        int w=0;
        if(railView.getLayoutParams()!=null)
            w=railView.getLayoutParams().width;
        if(w<=0) w=railView.getWidth();
        if(w<=0) w=dp(sidebarMode==0?236:sidebarMode==1?76:0);
        FrameLayout.LayoutParams lp=
            (FrameLayout.LayoutParams)edgeDrag.getLayoutParams();
        lp.leftMargin=Math.max(0,w-dp(8)); lp.width=dp(16);
        edgeDrag.setLayoutParams(lp);
    }
    LinearLayout navItemWide(String display,String tabName,String iconName){
        LinearLayout item=new LinearLayout(this);
        boolean icons=sidebarMode==1;
        item.setGravity(icons?Gravity.CENTER:Gravity.CENTER_VERTICAL);
        item.setPadding(dp(icons?0:12),dp(11),dp(icons?0:12),dp(11));
        item.setContentDescription(display); item.setTooltipText(display);
        item.addView(icon(iconName,MUTED,22));
        if(!icons){
            TextView t=tv(display,15,MUTED,false);
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);
            lp.leftMargin=dp(14); item.addView(t,lp);
        }
        LinearLayout.LayoutParams ip=new LinearLayout.LayoutParams(
            icons?dp(56):-1,-2);
        if(icons) ip.gravity=Gravity.CENTER_HORIZONTAL;
        ip.bottomMargin=dp(4); item.setLayoutParams(ip);
        item.setOnClickListener(v->navigateTab(tabName));
        navItems.put(tabName,item);
        return item;
    }
    void createPlaylistDialog(){
        EditText input=new EditText(this); input.setHint("Nama playlist");
        dialog().setTitle("Playlist baru").setView(input)
            .setPositiveButton("Buat",(d,w)->{
                String name=input.getText().toString().trim();
                if(!name.isEmpty()){ Map<String,List<Track>> m=store.playlists();
                    if(!m.containsKey(name)) m.put(name,new ArrayList<>());
                    store.savePlaylists(m); refreshSidebarPlaylists();
                    if(tab.equals("Library")) render(); } })
            .setNegativeButton("Batal",null).show();
    }
    void refreshSidebarPlaylists(){
        if(sidebarPlaylists==null) return;
        sidebarPlaylists.removeAllViews();
        for(Map.Entry<String,List<Track>> e:store.playlists().entrySet()){
            String plName=e.getKey(); List<Track> songs=e.getValue();
            // v0.1.42: penanda aktif playlist — SATU saja per mode,
            // tanpa blok: mode lebar = nama TURQ+tebal, mode ciut =
            // garis tepi TURQ 1dp di thumb (tanpa label di sana).
            boolean plActive=plName.equals(curLocal);
            LinearLayout row=new LinearLayout(this);
            row.setGravity(Gravity.CENTER_VERTICAL);
            row.setPadding(dp(8),dp(7),dp(8),dp(7));
            View thumb;
            if(plName.equals("Lagu Disukai")){
                FrameLayout heartBox=new FrameLayout(this);
                heartBox.setBackground(rounded(SAND,10));
                heartBox.addView(icon("heart_fill",0xFF1A1206,20),
                    new FrameLayout.LayoutParams(dp(20),dp(20),Gravity.CENTER));
                heartBox.setLayoutParams(
                    new LinearLayout.LayoutParams(dp(40),dp(40)));
                thumb=heartBox;
            } else if(!songs.isEmpty()&&!songs.get(0).cover.isEmpty()){
                thumb=coverBox(songs.get(0).cover,40,10);
            } else {
                FrameLayout phBox=new FrameLayout(this);
                phBox.setBackground(rounded(CARD,10));
                phBox.addView(icon("queue",TURQ,20),
                    new FrameLayout.LayoutParams(dp(20),dp(20),Gravity.CENTER));
                phBox.setLayoutParams(
                    new LinearLayout.LayoutParams(dp(40),dp(40)));
                thumb=phBox;
            }
            if(plActive&&sidebarMode==1){
                GradientDrawable bg=(GradientDrawable)thumb.getBackground();
                if(bg!=null) bg.setStroke(dp(1),TURQ);
            }
            row.addView(thumb);
            row.setContentDescription(plName+" · "+songs.size()+" lagu");
            row.setTooltipText(plName+" · "+songs.size()+" lagu");
            if(sidebarMode==1){
                row.setGravity(Gravity.CENTER);
                row.setPadding(dp(4),dp(6),dp(4),dp(6));
            } else {
            LinearLayout texts=new LinearLayout(this);
            texts.setOrientation(LinearLayout.VERTICAL);
            texts.setPadding(dp(12),0,0,0);
            TextView tt=tv(plName,14,plActive?TURQ:TEXT,plActive);
            tt.setSingleLine(true);
            tt.setEllipsize(TextUtils.TruncateAt.END); texts.addView(tt);
            texts.addView(tv(songs.size()+" lagu",12,MUTED,false));
            row.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
            }
            row.setOnClickListener(v->navigate(new Route("local",plName,
                plName.equals("Lagu Disukai")?"Playlist lokal kamu"
                    :"Playlist lokal",null,null,null)));
            if(!plName.equals("Lagu Disukai"))
                row.setOnLongClickListener(v->{
                    dialog().setTitle(plName)
                        .setMessage("Hapus playlist ini?")
                        .setPositiveButton("Hapus",(d,w)->{
                            Map<String,List<Track>> m=store.playlists();
                            m.remove(plName); store.savePlaylists(m);
                            refreshSidebarPlaylists(); })
                        .setNegativeButton("Batal",null).show();
                    return true; });
            sidebarPlaylists.addView(row);
        }
    }
    LinearLayout buildBottomNav(){
        LinearLayout bar=new LinearLayout(this);
        bar.setBackgroundColor(PANEL);
        bar.setPadding(dp(8),dp(6),dp(8),dp(10));
        String[][] nav={{"Home","home"},{"Explore","compass"},
            {"Library","library"},{"Profile","user"}};
        for(String[] n:nav){
            LinearLayout item=navItem(n[0],n[1]);
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,-2,1);
            lp.bottomMargin=0; item.setLayoutParams(lp);
            bar.addView(item);
        }
        LinearLayout login=new LinearLayout(this);
        login.setOrientation(LinearLayout.VERTICAL); login.setGravity(Gravity.CENTER);
        login.setPadding(dp(6),dp(9),dp(6),dp(9));
        login.addView(icon(store.cookie()!=null?"logout":"login",MUTED,22));
        loginLabel=tv(store.cookie()!=null?"Logout":"Login",11,MUTED,false);
        loginLabel.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams llp=new LinearLayout.LayoutParams(-1,-2);
        llp.topMargin=dp(4); login.addView(loginLabel,llp);
        login.setContentDescription(store.cookie()!=null?"Logout":"Login YouTube");
        login.setOnClickListener(v->{ if(store.cookie()!=null){
                store.clearCookie(); loginLabel.setText("Login");
                toast("Logout, kembali mode tamu"); loadHome(); }
            else showLogin(null); });
        bar.addView(login,new LinearLayout.LayoutParams(0,-2,1));
        return bar;
    }
    LinearLayout navItem(String label,String iconName){
        LinearLayout item=new LinearLayout(this); item.setOrientation(LinearLayout.VERTICAL);
        item.setGravity(Gravity.CENTER);
        item.setPadding(dp(6),dp(9),dp(6),dp(9));
        item.addView(icon(iconName,MUTED,22));
        TextView t=tv(label,11,MUTED,false); t.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);
        lp.topMargin=dp(4); item.addView(t,lp);
        LinearLayout.LayoutParams ip=new LinearLayout.LayoutParams(-1,-2);
        ip.bottomMargin=dp(6); item.setLayoutParams(ip);
        String tabName=label.equals("Explore")?"Browse":label;
        item.setOnClickListener(v->navigateTab(tabName));
        navItems.put(tabName,item);
        return item;
    }
    // v0.1.42 (Mr Wan 2026-12-13): penanda aktif nav TANPA blok.
    // Dulu item aktif digambar rounded(CARD,16) selebar baris, di
    // screenshot tampil sebagai kotak/balon besar teal ("nggk enak
    // banget lihatnya"). Sekarang aktif = ikon + teks TURQ + tebal
    // saja, tanpa background apa pun. Berlaku sidebar lebar/ciut +
    // bottom nav sempit, konsisten semua theme (TURQ ada di ketiganya:
    // teal gelap #3ED6C5, gelap netral #3ED6C5, terang #0E7C6F).
    void updateNav(){
        for(Map.Entry<String,LinearLayout> e:navItems.entrySet()){
            boolean active=e.getKey().equals(tab);
            LinearLayout item=e.getValue();
            item.setBackground(null);
            ((ImageView)item.getChildAt(0)).setColorFilter(active?TURQ:MUTED);
            if(item.getChildCount()>1){
                TextView t=(TextView)item.getChildAt(1);
                t.setTextColor(active?TURQ:MUTED);
                t.setTypeface(null,active?Typeface.BOLD:Typeface.NORMAL); }
        }
    }
    LinearLayout buildTopbar(){
        LinearLayout top=new LinearLayout(this); top.setGravity(Gravity.CENTER_VERTICAL);
        top.setPadding(dp(narrow()?16:20),dp(12),dp(narrow()?16:20),dp(8));
        // Back/forward page (v30): chevron universal tanpa label,
        // lingkaran CARD sama kayak cast, disabled redup jujur.
        backBtn=iconBtn("chevron",MUTED,"Halaman sebelumnya");
        backBtn.getChildAt(0).setRotation(180);
        backBtn.setBackground(rounded(CARD,999));
        backBtn.setOnClickListener(v->goBack());
        top.addView(backBtn);
        fwdBtn=iconBtn("chevron",MUTED,"Halaman berikutnya");
        fwdBtn.setBackground(rounded(CARD,999));
        LinearLayout.LayoutParams fwdLp=new LinearLayout.LayoutParams(dp(44),dp(44));
        fwdLp.leftMargin=dp(8); fwdBtn.setLayoutParams(fwdLp);
        fwdBtn.setOnClickListener(v->goForward());
        top.addView(fwdBtn);
        updateHistoryButtons();
        status=tv("",12,MUTED,false); status.setSingleLine(true);
        status.setEllipsize(TextUtils.TruncateAt.END);
        if(narrow()){
            status.setVisibility(View.GONE);
            top.addView(status,new LinearLayout.LayoutParams(0,-2));
        } else top.addView(status,new LinearLayout.LayoutParams(0,-2,1));
        // search pill tengah, tanpa tombol Cari: Enter / ikon kaca
        FrameLayout searchWrap=new FrameLayout(this);
        searchWrap.setBackground(rounded(CARD,999));
        ImageView mag=icon("search",MUTED,18);
        FrameLayout.LayoutParams mp=new FrameLayout.LayoutParams(dp(18),dp(18),
            Gravity.CENTER_VERTICAL|Gravity.START);
        mp.leftMargin=dp(16); searchWrap.addView(mag,mp);
        searchBox=new EditText(this); searchBox.setHint(narrow()?"Cari lagu, artis...":"Cari lagu, artis, album, podcast");
        searchBox.setHintTextColor(MUTED); searchBox.setTextColor(TEXT);
        searchBox.setBackground(null); searchBox.setTextSize(14);
        searchBox.setPadding(dp(44),0,dp(16),0); searchBox.setSingleLine(true);
        searchBox.setImeOptions(android.view.inputmethod.EditorInfo.IME_ACTION_SEARCH);
        searchBox.setOnEditorActionListener((v,a,e)->{
            doSearch(searchBox.getText().toString()); return true; });
        searchWrap.addView(searchBox,new FrameLayout.LayoutParams(-1,dp(44)));
        mag.setOnClickListener(v->doSearch(searchBox.getText().toString()));
        LinearLayout.LayoutParams swp=narrow()
            ?new LinearLayout.LayoutParams(0,dp(44),1)
            :new LinearLayout.LayoutParams(dp(420),dp(44));
        swp.leftMargin=dp(narrow()?10:16); swp.rightMargin=dp(narrow()?10:16);
        top.addView(searchWrap,swp);
        LinearLayout cast=iconBtn("cast",MUTED,"Output audio");
        cast.setBackground(rounded(CARD,999));
        cast.setOnClickListener(v->showCast()); top.addView(cast);
        return top;
    }
    void showLastCrashIfAny(){
        try{ File f=new File(getFilesDir(),"crash.log");
            if(!f.exists()||f.length()==0) return;
            byte[] b=new byte[(int)Math.min(f.length(),4000)];
            FileInputStream is=new FileInputStream(f); int n=is.read(b); is.close();
            String log=new String(b,0,Math.max(n,0),"UTF-8");
            f.delete();
            dialog().setTitle("Oasis sempat crash")
                .setMessage(log.length()>900?log.substring(0,900):log)
                .setPositiveButton("Oke",null).show();
        }catch(Exception ignored){}
    }
    void bindService(){ svc=PlayerService.instance;
        if(svc!=null){ svc.listener=()->runOnUiThread(this::refreshBar);
            svc.shuffle=store.pref("shuffle",false);
            svc.repeat=store.prefI("repeat",0); }
        refreshBar(); }
    Runnable tick=new Runnable(){ public void run(){
        if(svc==null) bindService();
        refreshSeek();
        if(vinyl!=null&&svc!=null){ vinyl.playing=svc.playing; vinyl.invalidate(); }
        handler.postDelayed(this,svc!=null&&svc.playing?100:500); } };


    // Timeline seek empat gaya (Settings, persisten timeline_style):
    // Garis / Gelombang waveform simetris / Garis-garis bars bawah /
    // Gelombang mengalir pita berlapis transparan (referensi Mr Wan).
    // Waveform dari puncak PCM nyata PlayerService.wavePeaks();
    // bucket belum ter-decode tampil datar redup, bukan pola karangan.
    // Drag = preview posisi + waktu langsung, seek sekali pas lepas.
    int timelineStyle(){
        String v=store!=null?store.prefS("timeline_style","Gelombang mengalir"):"Gelombang mengalir";
        return v.equals("Garis")?0:v.equals("Garis-garis")?2:
            v.equals("Gelombang mengalir")?3:1; }
    void applyTimelineStyle(){
        if(seek!=null){ seek.style=timelineStyle(); seek.invalidate(); }
        if(npSeek!=null){ npSeek.style=timelineStyle(); npSeek.invalidate(); } }
    // v0.1.41: ikon repeat ikut state — repeat==2 (satu lagu) pakai
    // ic_repeat_one (Lucide repeat-1: panah repeat + angka "1" polos
    // di tengah, TANPA lingkaran/badge di sekitar angka 1); repeat
    // 0/1 pakai ic_repeat biasa. Warna: aktif turquoise, mati MUTED.
    // Dipanggil dari klik bar/fullscreen + refreshBar (biar toggle
    // dari notifikasi/service ikut ke-update); guard shownRepeat
    // biar setImageResource tidak diulang tiap tick refreshBar.
    String repeatIcon(){ return svc!=null&&svc.repeat==2?"repeat_one":"repeat"; }
    void updateRepeatIcons(){
        if(svc==null) return;
        if(svc.repeat==shownRepeat) return;
        shownRepeat=svc.repeat;
        String ic=repeatIcon(); int col=svc.repeat>0?TURQ:MUTED;
        String desc=svc.repeat==2?"Ulang satu lagu":svc.repeat==1?"Ulang semua":"Ulang";
        if(barRepeat!=null){ barRepeat.setImageResource(resId("ic_"+ic)); barRepeat.setColorFilter(col); }
        if(barRepeatBtn!=null) barRepeatBtn.setContentDescription(desc);
        if(npRepeat!=null){ setIcon(npRepeat,ic,col); npRepeat.setContentDescription(desc); } }
    class SeekView extends View {
        int style=1; float frac=0f, dragFrac=-1f, pace=1f; boolean playing=false;
        boolean preview=false; // mini preview di popout Settings
        float[] peaks=null;
        Paint paint=new Paint(Paint.ANTI_ALIAS_FLAG);
        SeekView(){ super(MainActivity.this);
            setContentDescription("Timeline lagu"); }
        float shown(){ return dragFrac>=0?dragFrac:frac; }
        public boolean onTouchEvent(MotionEvent e){
            if(preview) return false;
            float f=getWidth()>0?Math.max(0f,Math.min(1f,e.getX()/getWidth())):0f;
            switch(e.getActionMasked()){
                case MotionEvent.ACTION_DOWN:
                    if(getParent()!=null)
                        getParent().requestDisallowInterceptTouchEvent(true);
                    dragFrac=f; seekPreview(f); invalidate(); return true;
                case MotionEvent.ACTION_MOVE:
                    dragFrac=f; seekPreview(f); invalidate(); return true;
                case MotionEvent.ACTION_UP:
                    dragFrac=-1f; frac=f; invalidate();
                    if(svc!=null&&svc.duration()>0)
                        svc.seek((long)(svc.duration()*f));
                    performClick(); return true;
                case MotionEvent.ACTION_CANCEL:
                    dragFrac=-1f; invalidate(); return true;
            }
            return super.onTouchEvent(e); }
        public boolean performClick(){ super.performClick(); return true; }
        protected void onDraw(Canvas cv){
            float w=getWidth(), h=getHeight(), cy=h/2f, f=shown();
            if(preview){
                // sapuan posisi bolak-balik biar gaya kelihatan hidup
                double ph=(System.currentTimeMillis()%3600)/3600.0;
                f=(float)(0.12+0.76*(ph<0.5?ph*2:2-ph*2));
                playing=true;
                if(isAttachedToWindow()) postInvalidateDelayed(66); }
            if(style==3){ drawFlow(cv,w,h,cy,f);
                if(playing) postInvalidateDelayed(66);
                return; }
            if(style==0){
                // v0.1.41 (screenshot Mr Wan 2026-12-13 "timeline garis
                // masa gini"): Garis WAJIB garis SOLID kontinu — SATU
                // round-rect track + SATU round-rect progress, tebal
                // sama 4dp, ujung rounded, tanpa putus/dash. Progress
                // turquoise penuh, thumb pasir bulat. Dua drawLine
                // lama diganti fill rect biar tidak ada celah/efek
                // stroke yang bisa terbaca putus-putus; paint
                // di-reset eksplisit (field shared, gaya lain pakai
                // STROKE/FILL bergantian + drawFlow pakai path).
                float th=dp(4), r=dp(2), x0=dp(6), x1=w-dp(6);
                float px=x0+(x1-x0)*f;
                paint.setStyle(Paint.Style.FILL);
                paint.setStrokeWidth(0); paint.setPathEffect(null);
                paint.setColor(0xFF2A4A52);
                cv.drawRoundRect(x0,cy-th/2f,x1,cy+th/2f,r,r,paint);
                paint.setColor(TURQ);
                cv.drawRoundRect(x0,cy-th/2f,Math.max(px,x0+th),cy+th/2f,r,r,paint);
                paint.setColor(SAND);
                cv.drawCircle(px,cy,dp(dragFrac>=0?8:6),paint);
                return; }
            int n=Math.max(24,(int)(w/dp(7)));
            float bw=w/n;
            for(int i=0;i<n;i++){
                float v=peaks!=null?peaks[i*peaks.length/n]:-1f;
                float bh=v<0?dp(3):Math.max(dp(3),v*(h-dp(4)));
                boolean played=(i+0.5f)/n<=f;
                paint.setStyle(Paint.Style.FILL);
                paint.setColor(played?TURQ:0xFF33565E);
                float x=i*bw+bw*0.24f, x2=(i+1)*bw-bw*0.24f;
                if(style==2) cv.drawRoundRect(x,h-bh,x2,h,dp(2),dp(2),paint);
                else cv.drawRoundRect(x,cy-bh/2f,x2,cy+bh/2f,dp(2),dp(2),paint); }
            if(dragFrac>=0){ paint.setColor(SAND);
                cv.drawCircle(w*f,cy,dp(5),paint); }
        }
        // Pita gelombang berlapis transparan biru-teal-turquoise
        // (+ aksen violet tipis kayak referensi), simetris terhadap
        // garis tengah, amplitudo dari envelope puncak PCM nyata
        // yang dihaluskan; fase mengalir ikut pacing lagu (pace dari
        // BPM/energi PcmEngine). Bagian terlewat terang, sisanya
        // redup. Bucket belum ter-decode = pita datar tipis redup,
        // bukan gelombang karangan.
        void drawFlow(Canvas cv,float w,float h,float cy,float f){
            int n=110; float[] env=new float[n];
            for(int i=0;i<n;i++){
                if(peaks==null){ env[i]=0.05f; continue; }
                int c=i*peaks.length/n; float sum=0; int cnt=0;
                for(int k=-4;k<=4;k++){ int j=c+k;
                    if(j<0||j>=peaks.length) continue;
                    if(peaks[j]>=0){ sum+=peaks[j]; cnt++; } }
                env[i]=cnt>0?Math.min(1f,(float)Math.pow(
                            Math.max(0.05f,sum/cnt)*1.6f,0.7f)):0.12f; }
            // haluskan envelope biar pita mengalir, bukan patah-patah
            for(int pass=0;pass<2;pass++){ float[] sm=new float[n];
                for(int i=0;i<n;i++){ float a=env[Math.max(0,i-1)],
                    b=env[i], c=env[Math.min(n-1,i+1)];
                    sm[i]=(a+2*b+c)/4f; } env=sm; }
            double t=System.currentTimeMillis()/1000.0;
            int[] cols={0xFF2D7DFF,0xFF7A5CFF,0xFF14919B,0xFF3ED6C5};
            float[] scale={1f,0.78f,0.6f,0.42f};
            for(int pass=0;pass<2;pass++){
                cv.save();
                if(pass==0) cv.clipRect(f*w,0,w,h);
                else cv.clipRect(0,0,f*w,h);
                for(int layer=0;layer<4;layer++){
                    Path path=new Path();
                    double cycles=2.1+layer*0.75;
                    double phase=t*pace*(1.1+layer*0.45)+layer*1.9;
                    for(int i=0;i<n;i++){
                        float x=w*i/(n-1f);
                        double taper=0.22+0.78*Math.pow(
                            Math.sin(Math.PI*i/(n-1f)),0.4);
                        double wave=0.52+0.48*Math.abs(Math.sin(
                            phase+2*Math.PI*cycles*i/(n-1f)));
                        float half=(float)(env[i]*taper*wave
                            *h*0.46f*scale[layer]);
                        half=Math.max(dp(1),half);
                        float off=(float)(Math.sin(phase*0.8
                            +2*Math.PI*(cycles*0.6)*i/(n-1f))
                            *h*0.07f*env[i]);
                        if(i==0) path.moveTo(x,cy+off-half);
                        else path.lineTo(x,cy+off-half); }
                    for(int i=n-1;i>=0;i--){
                        float x=w*i/(n-1f);
                        double taper=0.22+0.78*Math.pow(
                            Math.sin(Math.PI*i/(n-1f)),0.4);
                        double wave=0.52+0.48*Math.abs(Math.sin(
                            phase+2*Math.PI*cycles*i/(n-1f)));
                        float half=(float)(env[i]*taper*wave
                            *h*0.46f*scale[layer]);
                        half=Math.max(dp(1),half);
                        float off=(float)(Math.sin(phase*0.8
                            +2*Math.PI*(cycles*0.6)*i/(n-1f))
                            *h*0.07f*env[i]);
                        path.lineTo(x,cy+off+half); }
                    path.close();
                    paint.setStyle(Paint.Style.FILL);
                    int alpha=pass==1?105+layer*16:30+layer*7;
                    paint.setColor((alpha<<24)|(cols[layer]&0x00FFFFFF));
                    cv.drawPath(path,paint); }
                cv.restore(); }
            paint.setStyle(Paint.Style.STROKE);
            paint.setStrokeCap(Paint.Cap.ROUND);
            paint.setStrokeWidth(dp(1));
            paint.setColor(0x663ED6C5);
            cv.drawLine(0,cy,w,cy,paint);
            paint.setColor(0xFF3ED6C5);
            cv.drawLine(0,cy,w*f,cy,paint);
            paint.setStyle(Paint.Style.FILL); paint.setColor(SAND);
            cv.drawCircle(w*f,cy,dp(dragFrac>=0?6:4),paint);
        }
    }
    void seekPreview(float f){
        if(svc==null||svc.duration()<=0) return;
        String t=fmt((long)(svc.duration()*f/1000));
        barTime.setText(t); if(npPos!=null) npPos.setText(t); }
    // Player bar tipis transparan ala Musa: satu baris, cover+judul kiri,
    // kontrol+seek tengah, volume/shuffle/repeat/queue kanan.
    LinearLayout buildPlayerBar(){
        playerBar=new LinearLayout(this); playerBar.setOrientation(LinearLayout.VERTICAL);
        int translucent=(PANEL&0x00FFFFFF)|0xE6000000;
        int translucent2=(CARD&0x00FFFFFF)|0xD9000000;
        GradientDrawable bg=new GradientDrawable(
            GradientDrawable.Orientation.LEFT_RIGHT,new int[]{translucent,translucent2});
        bg.setCornerRadius(dp(18)); bg.setStroke(dp(1),(TURQ&0x00FFFFFF)|0x33000000);
        playerBar.setBackground(bg);
        playerBar.setPadding(dp(14),dp(8),dp(14),dp(8));
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);
        lp.setMargins(dp(narrow()?10:16),dp(4),dp(narrow()?10:16),dp(narrow()?8:14));
        playerBar.setLayoutParams(lp);
        seek=new SeekView(); seek.style=timelineStyle();
        barTime=tv("0:00",11,MUTED,false);
        barDur=tv("0:00",11,MUTED,false);
        if(narrow()){
            // sempit: seek tipis di atas, baris mini di bawah
            LinearLayout seekRow=new LinearLayout(this);
            seekRow.setGravity(Gravity.CENTER_VERTICAL);
            seekRow.addView(barTime);
            LinearLayout.LayoutParams skp=new LinearLayout.LayoutParams(0,dp(28),1);
            skp.leftMargin=dp(8); skp.rightMargin=dp(8); seekRow.addView(seek,skp);
            seekRow.addView(barDur);
            playerBar.addView(seekRow);
        }
        LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
        LinearLayout left=new LinearLayout(this); left.setGravity(Gravity.CENTER_VERTICAL);
        FrameLayout coverWrap=new FrameLayout(this);
        coverWrap.setBackground(rounded(CARD,10)); clipRounded(coverWrap,10);
        coverWrap.addView(icon("music",MUTED,22),
            new FrameLayout.LayoutParams(dp(22),dp(22),Gravity.CENTER));
        barCover=new ImageView(this); barCover.setScaleType(ImageView.ScaleType.FIT_CENTER);
        coverWrap.addView(barCover,new FrameLayout.LayoutParams(-1,-1));
        left.addView(coverWrap,new LinearLayout.LayoutParams(dp(46),dp(46)));
        LinearLayout texts=new LinearLayout(this); texts.setOrientation(LinearLayout.VERTICAL);
        texts.setPadding(dp(12),0,dp(10),0);
        barTitle=tv("Belum ada lagu",14,TEXT,true); barTitle.setSingleLine(true);
        barTitle.setEllipsize(TextUtils.TruncateAt.END);
        barArtist=tv(narrow()?"Pilih lagu":"Pilih lagu dari Home atau Explore",12,MUTED,false);
        barArtist.setSingleLine(true); barArtist.setEllipsize(TextUtils.TruncateAt.END);
        texts.addView(barTitle); texts.addView(barArtist);
        left.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
        left.setOnClickListener(v->showNowPlaying());
        row.addView(left,new LinearLayout.LayoutParams(0,-2,narrow()?1f:0.9f));
        // tengah: prev/play/next + waktu + seek (wide satu baris)
        LinearLayout center=new LinearLayout(this); center.setGravity(Gravity.CENTER_VERTICAL);
        if(!narrow()){
            LinearLayout prev=iconBtn("skip_back",TEXT,"Sebelumnya");
            prev.setOnClickListener(v->{ if(svc!=null) svc.prev(); });
            center.addView(prev);
        }
        FrameLayout playWrap=new FrameLayout(this);
        GradientDrawable circ=new GradientDrawable();
        circ.setShape(GradientDrawable.OVAL); circ.setColor(SAND);
        playWrap.setBackground(circ); playWrap.setContentDescription("Putar / jeda");
        playBtn=icon("play",0xFF1A1206,22);
        playWrap.addView(playBtn,new FrameLayout.LayoutParams(dp(22),dp(22),Gravity.CENTER));
        playSpinner=new ProgressBar(this); playSpinner.setVisibility(View.GONE);
        playSpinner.getIndeterminateDrawable().setTint(0xFF1A1206);
        playWrap.addView(playSpinner,new FrameLayout.LayoutParams(dp(24),dp(24),Gravity.CENTER));
        LinearLayout.LayoutParams pwp=new LinearLayout.LayoutParams(dp(46),dp(46));
        pwp.leftMargin=dp(6); pwp.rightMargin=dp(6);
        center.addView(playWrap,pwp);
        playWrap.setOnClickListener(v->{ if(svc!=null) svc.toggle(); });
        LinearLayout next=iconBtn("skip_forward",TEXT,"Berikutnya");
        next.setOnClickListener(v->{ if(svc!=null) svc.next(); }); center.addView(next);
        if(!narrow()){
            LinearLayout.LayoutParams tp=new LinearLayout.LayoutParams(-2,-2);
            tp.leftMargin=dp(14); tp.rightMargin=dp(8); center.addView(barTime,tp);
            center.addView(seek,new LinearLayout.LayoutParams(0,dp(32),1));
            LinearLayout.LayoutParams dpLp=new LinearLayout.LayoutParams(-2,-2);
            dpLp.leftMargin=dp(8); center.addView(barDur,dpLp);
            row.addView(center,new LinearLayout.LayoutParams(0,-2,1.6f));
        } else row.addView(center);
        // kanan: heart (sempit) / volume+shuffle+repeat+queue (wide)
        LinearLayout right=new LinearLayout(this); right.setGravity(Gravity.CENTER_VERTICAL);
        LinearLayout heartWrap=iconBtn("heart",MUTED,"Sukai");
        heartBtn=(ImageView)heartWrap.getChildAt(0);
        heartWrap.setOnClickListener(v->{
            if(svc!=null&&svc.current()!=null){
                boolean liked=store.toggleLike(svc.current());
                toast(liked?"Masuk Lagu Disukai":"Keluar dari Lagu Disukai");
                refreshBar(); refreshSidebarPlaylists(); } });
        if(narrow()){ right.addView(heartWrap);
            LinearLayout lyricBtnN=iconBtn("lyrics",MUTED,"Lirik fullscreen");
            lyricBtnN.setOnClickListener(v->{ store.setPrefS("np_mode","Lirik");
                showNowPlaying(); });
            right.addView(lyricBtnN); }
        if(!narrow()){
            right.addView(icon("volume",MUTED,20));
            SeekBar volume=new SeekBar(this); volume.setMax(100);
            volume.getProgressDrawable().setTint(TURQ); volume.getThumb().setTint(SAND);
            AudioManager am=(AudioManager)getSystemService(AUDIO_SERVICE);
            int maxV=am.getStreamMaxVolume(AudioManager.STREAM_MUSIC);
            volume.setProgress(maxV>0?am.getStreamVolume(AudioManager.STREAM_MUSIC)*100/maxV:50);
            volume.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener(){
                public void onProgressChanged(SeekBar s,int p,boolean user){
                    if(user) am.setStreamVolume(AudioManager.STREAM_MUSIC,
                        Math.round(p*maxV/100f),0); }
                public void onStartTrackingTouch(SeekBar s){}
                public void onStopTrackingTouch(SeekBar s){} });
            LinearLayout.LayoutParams vp=new LinearLayout.LayoutParams(dp(84),-2);
            vp.leftMargin=dp(4); vp.rightMargin=dp(8); right.addView(volume,vp);
            LinearLayout shuffle=iconBtn("shuffle",MUTED,"Acak");
            barShuffle=(ImageView)shuffle.getChildAt(0);
            shuffle.setOnClickListener(v->{ if(svc==null) return;
                svc.shuffle=!svc.shuffle; store.setPref("shuffle",svc.shuffle);
                barShuffle.setColorFilter(svc.shuffle?TURQ:MUTED);
                toast("Shuffle "+(svc.shuffle?"nyala":"mati")); });
            right.addView(shuffle);
            LinearLayout repeat=iconBtn("repeat",MUTED,"Ulang");
            barRepeatBtn=repeat;
            barRepeat=(ImageView)repeat.getChildAt(0);
            repeat.setOnClickListener(v->{ if(svc==null) return;
                svc.repeat=(svc.repeat+1)%3; store.setPrefI("repeat",svc.repeat);
                updateRepeatIcons();
                toast("Repeat "+new String[]{"mati","semua","satu lagu"}[svc.repeat]); });
            right.addView(repeat);
            LinearLayout queue=iconBtn("queue",MUTED,"Antrean");
            queue.setOnClickListener(v->showQueue()); right.addView(queue);
            LinearLayout lyricBtn=iconBtn("lyrics",MUTED,"Lirik");
            lyricBtn.setOnClickListener(v->showNowPlaying()); right.addView(lyricBtn);
        }
        LinearLayout menuBtn=iconBtn("dots",MUTED,"Menu lagu");
        menuBtn.setOnClickListener(v->{
            if(svc!=null&&svc.current()!=null) trackMenu(svc.current());
            else toast("Belum ada lagu"); });
        right.addView(menuBtn);
        LinearLayout.LayoutParams rp=new LinearLayout.LayoutParams(-2,-2);
        rp.leftMargin=dp(narrow()?2:14); row.addView(right,rp);
        playerBar.addView(row);
        return playerBar;
    }
    void refreshBar(){
        if(svc==null) return;
        Track t=svc.current();
        if(t!=null){ barTitle.setText(t.title); barArtist.setText(t.artist);
            boolean liked=store.isLiked(t);
            heartBtn.setImageResource(resId(liked?"ic_heart_fill":"ic_heart"));
            heartBtn.setColorFilter(liked?SAND:MUTED);
            loadCover(t.cover,barCover);
        }
        playBtn.setImageResource(resId(svc.playing?"ic_pause":"ic_play"));
        // Loading jujur + langsung kelihatan pas klik (v13): spinner
        // ganti ikon play selama stream disiapkan, bukan diam membisu.
        if(playSpinner!=null){ playSpinner.setVisibility(svc.loading?View.VISIBLE:View.GONE);
            playBtn.setVisibility(svc.loading?View.INVISIBLE:View.VISIBLE); }
        if(barShuffle!=null) barShuffle.setColorFilter(svc.shuffle?TURQ:MUTED);
        updateRepeatIcons(); // bar + fullscreen; guard shownRepeat di dalam
        if(npPlay!=null) npPlay.setImageResource(resId(svc.playing?"ic_pause":"ic_play"));
        if(svc.loading&&t!=null) barArtist.setText("Memuat "+t.artist+"...");
        if(svc.error!=null){ status.setText(svc.error);
            if(t!=null) barArtist.setText(svc.error);
            if(!svc.error.equals(lastErrorToasted)
                    &&svc.error.contains("belum bisa diputar")){
                lastErrorToasted=svc.error; toast(svc.error); } }
        if(nowPlaying!=null) refreshNowPlaying();
        if(queuePanel!=null) rebuildQueue();
    }
    void refreshSeek(){
        if(svc==null||svc.duration()<=0) return;
        float f=(float)svc.position()/svc.duration();
        float bpm=svc.pcm!=null?svc.pcm.bpm:0;
        float en=svc.pcm!=null?svc.pcm.energy:0;
        float pace=bpm>=40?Math.max(0.5f,Math.min(2f,bpm/90f))
            :0.7f+0.6f*Math.min(1f,en);
        seek.pace=pace; seek.playing=svc.playing;
        if(seek.dragFrac<0){ seek.frac=f; seek.peaks=svc.wavePeaks();
            seek.invalidate(); }
        barTime.setText(fmt(svc.position()/1000));
        barDur.setText(fmt(svc.duration()/1000));
        if(npSeek!=null){ npSeek.pace=pace; npSeek.playing=svc.playing;
            if(npSeek.dragFrac<0){ npSeek.frac=f;
                npSeek.peaks=svc.wavePeaks(); npSeek.invalidate(); }
            if(npPos!=null) npPos.setText(fmt(svc.position()/1000));
            if(npDur!=null) npDur.setText(fmt(svc.duration()/1000)); }
        if(nowPlaying!=null&&lyricList!=null) updateActiveLyric();
    }
    void loadCover(String url,ImageView iv){
        if(url==null||url.isEmpty()){ iv.setImageDrawable(null); return; }
        Bitmap cached=imgCache.get(url);
        if(cached!=null){ iv.setImageBitmap(cached); return; }
        iv.setTag(url);
        imgPool.submit(()->{ try{
            HttpURLConnection c=(HttpURLConnection)new URL(url).openConnection();
            Bitmap b=BitmapFactory.decodeStream(c.getInputStream());
            if(b!=null){ imgCache.put(url,b);
                runOnUiThread(()->{ if(url.equals(iv.getTag())) iv.setImageBitmap(b); }); }
        }catch(Exception ignored){} });
    }
    void loadCoverBitmap(String url,java.util.function.Consumer<Bitmap> cb){
        if(url==null||url.isEmpty()) return;
        Bitmap cached=imgCache.get(url); if(cached!=null){ cb.accept(cached); return; }
        imgPool.submit(()->{ try{
            HttpURLConnection c=(HttpURLConnection)new URL(url).openConnection();
            Bitmap b=BitmapFactory.decodeStream(c.getInputStream());
            if(b!=null){ imgCache.put(url,b); runOnUiThread(()->cb.accept(b)); }
        }catch(Exception ignored){} });
    }

    // ---------- data ----------
    // v37: login pakai homePersonal (Lagu disukai + Riwayat putar
    // server di atas, baru homeRich); tamu tetap homeRich(null).
    // Status jujur: login tanpa seksi personal dari server disebut
    // eksplisit, bukan diklaim personal penuh.
    void loadHome(){
        setStatus(store.cookie()!=null?"Memuat Home personal...":"Memuat rekomendasi umum (mode tamu)...");
        new Thread(()->{ try{
            homeSections=store.cookie()!=null
                ?Innertube.homePersonal(store.cookie())
                :Innertube.homeRich(null);
            runOnUiThread(()->{ if(store.cookie()!=null){
                    boolean personal=false;
                    for(Innertube.Section s:homeSections)
                        if(isPersonalSection(s.title)&&!s.songs.isEmpty()) personal=true;
                    status.setText(personal?"Home personal"
                        :"Home personal \u00b7 Lagu disukai/Riwayat tidak dikirim server");
                } else status.setText("Rekomendasi umum \u2014 login buat yang personal");
                if(tab.equals("Home")) render(); });
        }catch(Exception e){ setStatus("Home gagal: "+e.getMessage()); } }).start();
    }
    // Seksi personal server (v37): judul persis dari homePersonal.
    boolean isPersonalSection(String t){
        return "Lagu disukai".equals(t)||"Riwayat putar".equals(t); }
    void loadCategories(){
        setStatus("Memuat kategori mood & genre...");
        new Thread(()->{ try{ categories=Innertube.categories();
            runOnUiThread(()->{ status.setText(categories.size()+" kategori");
                if(tab.equals("Browse")) render(); });
        }catch(Exception e){ setStatus("Kategori gagal: "+e.getMessage()); } }).start();
    }
    void doSearch(String q){
        if(q.trim().isEmpty()) return;
        navigate(new Route("search",q.trim(),null,null,null,null)); }
    void applySearch(String q){
        final int gen=navGen;
        tab="Cari"; updateNav(); setStatus("Mencari "+q+"...");
        if(searchBox!=null&&!searchBox.getText().toString().equals(q))
            searchBox.setText(q);
        content.removeAllViews();
        content.addView(tv("Mencari "+q+"...",15,MUTED,false));
        new Thread(()->{ try{
            List<Track> results=Innertube.search(q.trim());
            List<String[]> pods=new ArrayList<>();
            try{ pods=Innertube.podcastSearch(q.trim()); }catch(Exception ignored){}
            final List<String[]> fp=pods;
            runOnUiThread(()->{ if(gen!=navGen) return;
                status.setText(results.size()+" lagu · "+fp.size()+" podcast");
                content.removeAllViews();
                content.addView(tv("Lagu",18,TEXT,true)); addTrackRows(results);
                if(!fp.isEmpty()){ content.addView(tv("Podcast",18,TEXT,true));
                    for(String[] c:fp) addPlaylistCard(c); } });
        }catch(Exception e){ setStatus("Cari gagal: "+e.getMessage()); } }).start();
    }
    void openBrowse(String browseId,String params,String title){
        openBrowse(browseId,params,title,null,null); }
    // Halaman detail playlist orang/album/podcast/kategori (v26,
    // video Mr Wan 03:58 WIB): kemarin cuma judul + SATU baris slide
    // kartu, bawahnya kosong. Sekarang header cover/judul/info +
    // Putar/Acak, toggle List/Card kesimpan, list lagu baris biasa
    // bernomor, card grid multi-baris responsif. Bukan slide.
    void openBrowse(String browseId,String params,String title,
            String subtitle,String cover){
        navigate(new Route("browse",browseId,params,title,subtitle,cover)); }
    void applyBrowse(String browseId,String params,String title,
            String subtitle,String cover){
        final int gen=navGen;
        tab="Detail"; updateNav();
        setStatus("Membuka "+title+"...");
        content.removeAllViews();
        content.addView(tv("Memuat "+title+"...",15,MUTED,false));
        new Thread(()->{ try{
            Innertube.BrowsePage page=Innertube.browseDetail(
                browseId,params,store.cookie());
            runOnUiThread(()->{ if(gen!=navGen) return;
                String kind=detailKind(browseId);
                List<Track> all=new ArrayList<>(); Set<String> seen=new HashSet<>();
                for(Innertube.Section sec:page.sections)
                    for(Track t:sec.songs)
                        if(!filteredOut(t)&&seen.add(t.key())) all.add(t);
                boolean collection=kind.equals("Playlist")
                    ||kind.equals("Album")||kind.equals("Podcast");
                String ttl=page.title.isEmpty()?title:page.title;
                status.setText(ttl);
                renderTrackDetail(ttl,
                    page.subtitle.isEmpty()
                        ?(subtitle==null?"":subtitle):page.subtitle,
                    page.description,
                    page.cover.isEmpty()?(cover==null?"":cover):page.cover,
                    kind,collection?all:null,all,page.sections,browseId,
                    "Belum ada lagu di halaman ini.");
            });
        }catch(Exception e){ setStatus("Gagal membuka: "+e.getMessage());
            runOnUiThread(()->{ if(gen!=navGen) return; content.removeAllViews();
                content.addView(tv("Halaman gagal dibuka: "+e.getMessage(),
                    15,TEXT,false)); }); } }).start();
    }
    String detailKind(String browseId){
        if(browseId==null) return "Playlist";
        if(browseId.startsWith("MPRE")) return "Album";
        if(browseId.startsWith("MPSP")) return "Podcast";
        if(browseId.startsWith("UC")) return "Artis";
        if(browseId.startsWith("FE")) return "Kategori";
        return "Playlist"; }
    int contentWidthDp(){
        int side=narrow()?0:sidebarMode==0?236:sidebarMode==1?76:0;
        return Math.max(280,widthDp()-side-(narrow()?32:40)); }
    int detailCols(){
        return Math.max(2,Math.min(6,
            Math.round((contentWidthDp()+12)/176f))); }
    String totalDur(List<Track> songs){
        long total=0; for(Track t:songs) total+=t.durationSec;
        if(total<=0) return "";
        if(total>=3600) return (total/3600)+" j "+((total%3600)/60)+" mnt";
        return Math.max(1,total/60)+" mnt"; }

    // ---------- Playlist Builder v34 ----------
    // Wizard 6 langkah (mood -> genre/artis acuan -> energi ->
    // bahasa/era -> jumlah -> hasil). Semua pilihan bisa diubah sebelum
    // generate; hasil bisa di-generate ulang (Cari lagi = kueri cadangan).
    // Lagu 100% dari Innertube asli, jangan karang. Rute "builder" supaya
    // back/forward history v30 tetap jalan.
    void startBuilder(){
        builder.reset(); builderStep=0; builderResult=null; builderError="";
        builderBusy=false; builderSeedInput=null;
        navigate(new Route("builder",null,null,null,null,null)); }
    void saveBuilderSeed(){
        if(builderSeedInput!=null)
            builder.seedText=builderSeedInput.getText().toString().trim(); }
    void builderChoiceRow(String[] opts,String current,boolean useIcon,
            java.util.function.Consumer<String> pick){
        LinearLayout row=new LinearLayout(this);
        for(String o:opts){ boolean sel=o.equals(current);
            LinearLayout p=pill(useIcon?categoryIcon(o):null,o,
                sel?SAND:PANEL,sel?0xFF1A1206:TEXT,!sel);
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-2,-2);
            lp.rightMargin=dp(8); row.addView(p,lp);
            p.setOnClickListener(v->{ saveBuilderSeed(); pick.accept(o);
                renderBuilder(); }); }
        content.addView(plainRow(row)); }
    void renderBuilder(){
        tab="Detail"; updateNav();
        content.removeAllViews();
        TextView h=tv("Playlist Builder",26,TEXT,true);
        h.setPadding(0,dp(6),0,dp(2)); content.addView(h);
        content.addView(tv("6 langkah \u00b7 lagu asli dari YouTube Music, bukan karangan",
            13,MUTED,false));
        // Indikator langkah: 6 titik stadium, aktif turquoise.
        LinearLayout dots=new LinearLayout(this);
        dots.setGravity(Gravity.CENTER_VERTICAL);
        LinearLayout.LayoutParams dlp=new LinearLayout.LayoutParams(-1,-2);
        dlp.topMargin=dp(16); dlp.bottomMargin=dp(4); dots.setLayoutParams(dlp);
        for(int i=0;i<6;i++){
            View d=new View(this);
            GradientDrawable g=new GradientDrawable();
            g.setShape(GradientDrawable.RECTANGLE);
            g.setCornerRadius(dp(4));
            g.setColor(i<=builderStep?TURQ:CARD);
            d.setBackground(g);
            LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(
                dp(i==builderStep?24:8),dp(8));
            if(i>0) p.leftMargin=dp(8);
            dots.addView(d,p); }
        content.addView(dots);
        String[] stepTitles={"1. Mood-nya apa?","2. Genre & artis acuan",
            "3. Energinya gimana?","4. Bahasa & era",
            "5. Berapa lagu?","6. Hasil"};
        content.addView(tv(stepTitles[builderStep],19,TEXT,true));
        if(builderStep==0){
            content.addView(tv("Pilih suasana playlist yang mau dibuat.",
                13,MUTED,false));
            builderChoiceRow(PlaylistBuilder.MOODS,builder.mood,true,
                o->builder.mood=o);
        } else if(builderStep==1){
            content.addView(tv("Genre (boleh kosong, nanti dicampur):",
                13,MUTED,false));
            String[] g2=new String[PlaylistBuilder.GENRES.length+1];
            g2[0]="Bebas"; System.arraycopy(PlaylistBuilder.GENRES,0,g2,1,
                PlaylistBuilder.GENRES.length);
            builderChoiceRow(g2,builder.genre.isEmpty()?"Bebas":builder.genre,
                false,o->builder.genre=o.equals("Bebas")?"":o);
            content.addView(tv("Artis / lagu acuan (boleh kosong, dipakai sebagai benih radio):",
                13,MUTED,false));
            EditText seed=new EditText(this);
            seed.setHint("mis. Hindia, Payung Teduh...");
            seed.setText(builder.seedText);
            seed.setTextColor(TEXT); seed.setHintTextColor(MUTED);
            seed.setBackground(rounded(CARD,12));
            seed.setPadding(dp(14),dp(12),dp(14),dp(12));
            LinearLayout.LayoutParams slp=new LinearLayout.LayoutParams(-1,-2);
            slp.topMargin=dp(10); content.addView(seed,slp);
            builderSeedInput=seed;
        } else if(builderStep==2){
            content.addView(tv("Tempo playlist-nya:",
                13,MUTED,false));
            builderChoiceRow(PlaylistBuilder.ENERGIS,builder.energi,false,
                o->builder.energi=o);
        } else if(builderStep==3){
            content.addView(tv("Bahasa:",13,MUTED,false));
            builderChoiceRow(PlaylistBuilder.BAHASAS,builder.bahasa,false,
                o->builder.bahasa=o);
            content.addView(tv("Era:",13,MUTED,false));
            builderChoiceRow(PlaylistBuilder.ERAS,builder.era,false,
                o->builder.era=o);
        } else if(builderStep==4){
            content.addView(tv("Jumlah lagu (durasi total dihitung dari lagu asli hasil generate):",
                13,MUTED,false));
            String[] counts={"10 lagu","20 lagu","30 lagu"};
            String cur=builder.count+" lagu";
            builderChoiceRow(counts,cur,false,
                o->builder.count=Integer.parseInt(o.split(" ")[0]));
            content.addView(tv("Ringkasan: "+builderSummary(),14,TEXT,false));
        } else {
            renderBuilderResult();
        }
        // Navigasi langkah (langkah hasil punya tombolnya sendiri)
        if(builderStep<5){
        LinearLayout nav=new LinearLayout(this);
        LinearLayout.LayoutParams nlp=new LinearLayout.LayoutParams(-1,-2);
        nlp.topMargin=dp(20); nav.setLayoutParams(nlp);
        if(builderStep>0&&builderStep<5){
            LinearLayout back=pill("chevron","Kembali",PANEL,TEXT,true);
            // ic_chevron = chevron-right (0 derajat = kanan); tombol
            // Kembali WAJIB mengarah kiri, jadi putar 180 derajat.
            ((ImageView)back.getChildAt(0)).setRotation(180);
            back.setOnClickListener(v->{ saveBuilderSeed(); builderStep--;
                renderBuilder(); });
            nav.addView(back);
        }
        if(builderStep<4){
            LinearLayout next=pill(null,builderStep==0?"Lanjut":"Lanjut",
                builder.mood.isEmpty()&&builderStep==0?CARD:SAND,
                builderStep==0&&builder.mood.isEmpty()?MUTED:0xFF1A1206,false);
            LinearLayout.LayoutParams llp=new LinearLayout.LayoutParams(-2,-2);
            llp.leftMargin=dp(12); next.setLayoutParams(llp);
            next.setOnClickListener(v->{ saveBuilderSeed();
                if(builderStep==0&&builder.mood.isEmpty()){
                    toast("Pilih mood dulu"); return; }
                builderStep++; renderBuilder(); });
            nav.addView(next);
        } else if(builderStep==4){
            LinearLayout go=pill("sparkles","Buat playlist",SAND,0xFF1A1206,false);
            LinearLayout.LayoutParams glp=new LinearLayout.LayoutParams(-2,-2);
            glp.leftMargin=dp(12); go.setLayoutParams(glp);
            go.setOnClickListener(v->{ saveBuilderSeed(); builderStep=5;
                runBuilderGenerate(false); });
            nav.addView(go);
        }
        content.addView(nav);
        }
    }
    String builderSummary(){
        StringBuilder sb=new StringBuilder();
        sb.append(builder.mood.isEmpty()?"-":builder.mood);
        if(!builder.genre.isEmpty()) sb.append(" \u00b7 ").append(builder.genre);
        if(!builder.seedText.trim().isEmpty())
            sb.append(" \u00b7 acuan: ").append(builder.seedText.trim());
        sb.append(" \u00b7 ").append(builder.energi);
        sb.append(" \u00b7 ").append(builder.bahasa);
        sb.append(" \u00b7 ").append(builder.era);
        sb.append(" \u00b7 ").append(builder.count).append(" lagu");
        return sb.toString(); }
    void renderBuilderResult(){
        if(builderBusy){
            content.addView(tv("Membuat playlist dari YouTube Music...",
                15,MUTED,false));
            return; }
        if(builderError!=null&&!builderError.isEmpty()){
            content.addView(tv(builderError,15,TEXT,false));
            LinearLayout btns=new LinearLayout(this);
            LinearLayout.LayoutParams blp=new LinearLayout.LayoutParams(-1,-2);
            blp.topMargin=dp(14); btns.setLayoutParams(blp);
            LinearLayout retry=pill("refresh","Cari lagi",PANEL,TURQ,true);
            retry.setOnClickListener(v->runBuilderGenerate(true));
            btns.addView(retry);
            LinearLayout edit=pill(null,"Ubah pilihan",PANEL,TEXT,true);
            edit.setOnClickListener(v->{ builderStep=0; renderBuilder(); });
            LinearLayout.LayoutParams elp=new LinearLayout.LayoutParams(-2,-2);
            elp.leftMargin=dp(12); btns.addView(edit,elp);
            content.addView(btns);
            return; }
        if(builderResult==null) return;
        int got=builderResult.size(), want=builder.count;
        String honest=got>=want
            ?"Dapat "+got+" lagu yang diminta."
            :"Dapat "+got+" dari "+want+" yang diminta.";
        // v0.1.35: rincian jujur kenapa lagu dilewati — total durasi
        // dihitung dari durasi nyata hasil (totalDur), bukan estimasi.
        if(builderSkippedLong>0||builderSkippedHistory>0||builderSkippedPattern>0){
            List<String> parts=new ArrayList<>();
            if(builderSkippedLong>0) parts.add(builderSkippedLong+" terlalu panjang (>10 mnt)");
            if(builderSkippedHistory>0) parts.add(builderSkippedHistory+" sudah pernah diputar / di antrean / disukai / playlist Builder");
            if(builderSkippedPattern>0) parts.add(builderSkippedPattern+" ambience/kompilasi berjam-jam");
            honest+=" Dilewati: "+TextUtils.join(", ",parts)+"."; }
        else if(builderSkipped>0)
            honest+=" "+builderSkipped+" lagu dilewati (filter / disembunyikan / tanpa video).";
        String dur=totalDur(builderResult);
        if(!dur.isEmpty()) honest+=" Total \u00b1"+dur+".";
        content.addView(tv(honest,15,TEXT,false));
        if(got>0){
            LinearLayout btns=new LinearLayout(this);
            LinearLayout.LayoutParams blp=new LinearLayout.LayoutParams(-1,-2);
            blp.topMargin=dp(14); btns.setLayoutParams(blp);
            LinearLayout save=pill("play","Simpan & Putar",SAND,0xFF1A1206,false);
            save.setOnClickListener(v->saveBuilderPlaylist());
            btns.addView(save);
            LinearLayout retry=pill("refresh","Cari lagi",PANEL,TURQ,true);
            retry.setOnClickListener(v->runBuilderGenerate(true));
            LinearLayout.LayoutParams rlp=new LinearLayout.LayoutParams(-2,-2);
            rlp.leftMargin=dp(12); btns.addView(retry,rlp);
            LinearLayout edit=pill(null,"Ubah pilihan",PANEL,TEXT,true);
            edit.setOnClickListener(v->{ builderStep=0; renderBuilder(); });
            LinearLayout.LayoutParams elp=new LinearLayout.LayoutParams(-2,-2);
            elp.leftMargin=dp(12); btns.addView(edit,elp);
            content.addView(btns);
            sectionTitle(builder.defaultName());
            addTrackRows(builderResult);
        } else {
            LinearLayout retry=pill("refresh","Cari lagi",PANEL,TURQ,true);
            retry.setOnClickListener(v->runBuilderGenerate(true));
            LinearLayout.LayoutParams rlp=new LinearLayout.LayoutParams(-2,-2);
            rlp.topMargin=dp(14); content.addView(retry,rlp);
        }
    }
    void runBuilderGenerate(boolean backup){
        builder.useBackup=backup;
        builderBusy=true; builderError=""; builderResult=null; builderSkipped=0;
        builderSkippedLong=0; builderSkippedHistory=0; builderSkippedPattern=0;
        final int gen=++builderGen;
        renderBuilder();
        setStatus("Membuat playlist dari YouTube Music...");
        new Thread(()->{ try{
            List<Innertube.Category> cats=categories;
            if(cats==null){
                try{ cats=Innertube.categories(); categories=cats; }
                catch(Exception ignored){} }
            // v0.1.35: buang videoId yang sudah ada di riwayat putar,
            // antrean tersimpan, Lagu Disukai, dan semua playlist lokal
            // (termasuk playlist Builder sebelumnya) + unduhan.
            Set<String> exclude=new HashSet<>();
            for(Track t:store.history()) exclude.add(t.key());
            for(Track t:store.savedQueue()) exclude.add(t.key());
            for(Track t:store.downloads()) exclude.add(t.key());
            for(List<Track> l:store.playlists().values())
                for(Track t:l) exclude.add(t.key());
            PlaylistBuilder.Result r=builder.generate(cats,store.cookie(),
                t->!filteredOut(t)&&!store.isHidden(t),exclude);
            runOnUiThread(()->{ if(gen!=builderGen) return;
                builderBusy=false; builderResult=r.tracks;
                builderSkipped=r.skipped;
                builderSkippedLong=r.skippedLong;
                builderSkippedHistory=r.skippedHistory;
                builderSkippedPattern=r.skippedPattern;
                builderError=r.tracks.isEmpty()
                    ?"Tidak dapat lagu dari YouTube Music. Coba ubah mood/genre atau Cari lagi."
                    :"";
                status.setText(builderResult.size()+" lagu dibuat");
                renderBuilder(); });
        }catch(Exception e){ runOnUiThread(()->{ if(gen!=builderGen) return;
            builderBusy=false;
            builderError="Gagal membuat: "+e.getMessage();
            renderBuilder(); }); } }).start();
    }
    void saveBuilderPlaylist(){
        if(builderResult==null||builderResult.isEmpty()) return;
        Map<String,List<Track>> m=store.playlists();
        String name=PlaylistBuilder.uniqueName(m,builder.defaultName());
        m.put(name,new ArrayList<>(builderResult));
        store.savePlaylists(m); refreshSidebarPlaylists();
        navigate(new Route("local",name,"Playlist lokal",null,null,null));
        play(new ArrayList<>(builderResult),0);
    }

    // ---------- drag reorder 6 titik (v27) ----------
    // Akar v26 tidak berfungsi: handler queue memanggil rebuildQueue()
    // di tengah ACTION_MOVE. Rebuild menghancurkan view gagang yang
    // sedang menerima sentuhan -> gesture dibatalkan Android, drag
    // mati sesudah langkah pertama (atau tidak terasa jalan sama
    // sekali), ScrollView juga ikut mengintercept. Sekarang SATU
    // mekanisme buat queue + list playlist lokal:
    // - sentuh gagang (tahan sebentar / langsung seret) = drag aktif,
    //   parent dilarang intercept, scroll tidak bentrok;
    // - baris yang diseret mengikuti jari (translationY), baris lain
    //   bergeser membuka celah di slot tujuan = indikator posisi,
    //   baris aktif terangkat + stroke turquoise + gagang menyala;
    // - daftar TIDAK dibangun ulang selama drag; data + urutan view
    //   baru dipindah sekali pas jari dilepas, lalu callback simpan;
    // - dekat tepi atas/bawah ScrollView = auto-scroll sambil drag;
    // - klik baris tetap play (gagang mengonsumsi sentuhannya sendiri).
    interface ReorderCallback{ void moved(int from,int to); }
    ScrollView ancestorScroll(View v){
        ViewParent par=v.getParent();
        while(par!=null){ if(par instanceof ScrollView) return (ScrollView)par;
            par=par.getParent(); }
        return null; }
    void attachDragHandle(final LinearLayout handle,final LinearLayout row,
            final LinearLayout container,final ReorderCallback cb){
        handle.setOnTouchListener(new View.OnTouchListener(){
            float startRawY=0,lastRawY=0; int startIdx=-1,targetIdx=-1;
            int pitch=0,scrollStart=0; boolean active=false,down=false;
            android.graphics.drawable.Drawable origBg=null;
            ScrollView scroll=null; Runnable autoScroll=null;
            void disallow(boolean dis){
                ViewParent par=handle.getParent();
                while(par!=null){ par.requestDisallowInterceptTouchEvent(dis);
                    par=par.getParent(); } }
            void layoutDrag(){
                if(!active||pitch<=0) return;
                float dy=lastRawY-startRawY
                    +((scroll!=null?scroll.getScrollY():0)-scrollStart);
                int n=container.getChildCount();
                float clamped=Math.max(-startIdx*pitch,
                    Math.min((n-1-startIdx)*pitch,dy));
                row.setTranslationY(clamped);
                int t=startIdx+Math.round(clamped/pitch);
                t=Math.max(0,Math.min(n-1,t));
                if(t!=targetIdx){
                    targetIdx=t;
                    handle.setContentDescription(
                        "Seret buat urut ulang, posisi "+(t+1)+" dari "+n);
                    for(int i=0;i<n;i++){
                        View c=container.getChildAt(i);
                        if(c==row) continue;
                        float ty=0;
                        if(targetIdx>startIdx&&i>startIdx&&i<=targetIdx) ty=-pitch;
                        else if(targetIdx<startIdx&&i>=targetIdx&&i<startIdx) ty=pitch;
                        c.animate().translationY(ty).setDuration(140).setInterpolator(EASE_OUT).start();
                    }
                }
            }
            void activate(){
                if(active||!down) return;
                active=true;
                row.setElevation(dp(10));
                GradientDrawable g=rounded(CARD,16);
                g.setStroke(dp(2),TURQ); row.setBackground(g);
                setIcon(handle,"grip",TURQ);
                handle.performHapticFeedback(
                    android.view.HapticFeedbackConstants.LONG_PRESS);
                layoutDrag();
            }
            void finish(boolean commit){
                if(autoScroll!=null) handler.removeCallbacks(autoScroll);
                autoScroll=null;
                disallow(false);
                int from=startIdx,to=targetIdx;
                for(int i=0;i<container.getChildCount();i++){
                    View c=container.getChildAt(i);
                    c.animate().cancel(); c.setTranslationY(0); }
                row.setElevation(0);
                if(origBg!=null) row.setBackground(origBg);
                setIcon(handle,"grip",MUTED);
                boolean wasActive=active;
                active=false; down=false; startIdx=-1; targetIdx=-1;
                if(commit&&wasActive&&from>=0&&to>=0&&from!=to){
                    container.removeView(row);
                    container.addView(row,to);
                    cb.moved(from,to);
                }
            }
            public boolean onTouch(View v,MotionEvent ev){
                switch(ev.getActionMasked()){
                case MotionEvent.ACTION_DOWN: {
                    down=true; active=false;
                    startRawY=lastRawY=ev.getRawY();
                    startIdx=targetIdx=container.indexOfChild(row);
                    if(startIdx<0||container.getChildCount()<2){ down=false; return false; }
                    LinearLayout.LayoutParams lp=
                        (LinearLayout.LayoutParams)row.getLayoutParams();
                    pitch=row.getHeight()+(lp!=null?lp.bottomMargin:0);
                    if(pitch<=0) pitch=dp(68);
                    origBg=row.getBackground();
                    scroll=ancestorScroll(row);
                    scrollStart=scroll!=null?scroll.getScrollY():0;
                    disallow(true);
                    // tahan sebentar = aktif; seret langsung juga aktif
                    handler.postDelayed(()->activate(),140);
                    return true; }
                case MotionEvent.ACTION_MOVE: {
                    if(!down) return false;
                    lastRawY=ev.getRawY();
                    if(!active&&Math.abs(lastRawY-startRawY)>dp(10)) activate();
                    if(active){
                        layoutDrag();
                        if(scroll!=null&&autoScroll==null){
                            autoScroll=new Runnable(){ public void run(){
                                if(!active||scroll==null) return;
                                int[] loc=new int[2];
                                scroll.getLocationOnScreen(loc);
                                int edge=dp(72),dir=0;
                                if(lastRawY<loc[1]+edge) dir=-1;
                                else if(lastRawY>loc[1]+scroll.getHeight()-edge) dir=1;
                                if(dir!=0){ scroll.scrollBy(0,dir*dp(14));
                                    layoutDrag(); }
                                handler.postDelayed(this,16); } };
                            handler.post(autoScroll);
                        }
                    }
                    return true; }
                case MotionEvent.ACTION_UP:
                    if(!down) return false;
                    lastRawY=ev.getRawY();
                    if(active) layoutDrag();
                    finish(true);
                    return true;
                case MotionEvent.ACTION_CANCEL:
                    if(down) finish(false);
                    return true;
                }
                return false;
            }
        });
    }
    // List seperti biasa: nomor, cover kotak, judul, artis,
    // durasi kanan, menu. Klik baris = putar dari antrean ini.
    void addDetailRows(LinearLayout parent,List<Track> tracks){
        addDetailRows(parent,tracks,null); }
    void addDetailRows(LinearLayout parent,final List<Track> tracks,
            final ReorderCallback reorder){
        // wadah khusus baris: drag reorder menggeser anak wadah ini
        // saja, header/seksi lain di parent tidak ikut kegeser.
        LinearLayout list=new LinearLayout(this);
        list.setOrientation(LinearLayout.VERTICAL);
        parent.addView(list);
        for(int i=0;i<tracks.size();i++){
            final int idx=i; Track t=tracks.get(i);
            boolean playing=svc!=null&&svc.current()!=null
                &&svc.current().key().equals(t.key());
            LinearLayout row=new LinearLayout(this);
            row.setGravity(Gravity.CENTER_VERTICAL);
            row.setBackground(rounded(playing?CARD:PANEL,16));
            row.setPadding(dp(10),dp(9),dp(8),dp(9));
            LinearLayout.LayoutParams rlp=new LinearLayout.LayoutParams(-1,-2);
            rlp.bottomMargin=dp(8); row.setLayoutParams(rlp);
            TextView num=tv(String.valueOf(i+1),14,
                playing?SAND:MUTED,true);
            num.setTag("rownum");
            num.setGravity(Gravity.CENTER);
            row.addView(num,new LinearLayout.LayoutParams(dp(38),-2));
            row.addView(coverBox(t.cover,52,10));
            LinearLayout texts=new LinearLayout(this);
            texts.setOrientation(LinearLayout.VERTICAL);
            texts.setPadding(dp(14),0,dp(8),0);
            TextView title=tv(t.title,15,playing?SAND:TEXT,true);
            title.setSingleLine(true);
            title.setEllipsize(TextUtils.TruncateAt.END);
            texts.addView(title);
            String sub=t.artist+(store.isDownloaded(t)?"  ·  offline":"");
            TextView artist=tv(sub,13,MUTED,false);
            artist.setSingleLine(true);
            artist.setEllipsize(TextUtils.TruncateAt.END);
            texts.addView(artist);
            row.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
            if(t.durationSec>0){
                TextView dur=tv(fmt(t.durationSec),13,MUTED,false);
                dur.setGravity(Gravity.END);
                row.addView(dur,new LinearLayout.LayoutParams(dp(52),-2)); }
            LinearLayout menu=iconBtn("dots",MUTED,"Menu lagu");
            menu.setOnClickListener(v->trackMenu(t)); row.addView(menu);
            if(reorder!=null){
                LinearLayout handle=iconBtn("grip",MUTED,
                    "Seret buat urut ulang");
                row.addView(handle);
                attachDragHandle(handle,row,list,(from,to)->{
                    Track mv=tracks.remove(from); tracks.add(to,mv);
                    // nomor baris mengikuti urutan baru
                    for(int j=0;j<list.getChildCount();j++){
                        View numV=((LinearLayout)list.getChildAt(j))
                            .findViewWithTag("rownum");
                        if(numV instanceof TextView)
                            ((TextView)numV).setText(String.valueOf(j+1)); }
                    reorder.moved(from,to);
                });
            }
            row.setOnClickListener(v->play(tracks,idx));
            list.addView(row);
        }
    }
    // Card grid multi-baris: kolom ikut lebar konten nyata,
    // kartu kotak 1:1, gap 12 satu token, bukan horizontal slide.
    void addTrackGrid(LinearLayout parent,List<Track> tracks){
        int cols=detailCols();
        int size=(contentWidthDp()-12*(cols-1))/cols;
        for(int i=0;i<tracks.size();i+=cols){
            LinearLayout row=new LinearLayout(this);
            for(int j=i;j<Math.min(tracks.size(),i+cols);j++){
                final int idx=j;
                LinearLayout cell=songCard(tracks.get(j),size,
                    v->play(tracks,idx));
                LinearLayout.LayoutParams lp=
                    (LinearLayout.LayoutParams)cell.getLayoutParams();
                lp.rightMargin=j<i+cols-1?dp(12):0;
                lp.bottomMargin=dp(12);
                row.addView(cell);
            }
            parent.addView(row);
        }
    }
    void addBrowseGrid(LinearLayout parent,List<String[]> cards){
        int cols=detailCols();
        int size=(contentWidthDp()-12*(cols-1))/cols;
        for(int i=0;i<cards.size();i+=cols){
            LinearLayout row=new LinearLayout(this);
            for(int j=i;j<Math.min(cards.size(),i+cols);j++){
                String[] c=cards.get(j);
                LinearLayout cell=c[2].startsWith("UC")
                    ?artistCard(c,size)
                    :squareCard(c[3],c[0],c[1],size,
                        v->openBrowse(c[2],null,c[0],c[1],c[3]),null);
                LinearLayout.LayoutParams lp=
                    (LinearLayout.LayoutParams)cell.getLayoutParams();
                lp.rightMargin=j<i+cols-1?dp(12):0;
                lp.bottomMargin=dp(12);
                row.addView(cell);
            }
            parent.addView(row);
        }
    }
    void styleDetailToggle(LinearLayout b,boolean active){
        b.setBackground(rounded(active?SAND:0x00000000,999));
        int fg=active?0xFF1A1206:TEXT;
        ((ImageView)b.getChildAt(0)).setColorFilter(fg);
        ((TextView)b.getChildAt(2)).setTextColor(fg); }
    void renderTrackDetail(String title,String subtitle,String description,
            String cover,String kind,List<Track> primary,List<Track> playSongs,
            List<Innertube.Section> sections,String selfId,String emptyText){
        renderTrackDetail(title,subtitle,description,cover,kind,primary,
            playSongs,sections,selfId,emptyText,null); }
    void renderTrackDetail(String title,String subtitle,String description,
            String cover,String kind,final List<Track> primary,
            final List<Track> playSongs,
            List<Innertube.Section> sections,String selfId,String emptyText,
            final ReorderCallback reorder){
        content.removeAllViews();
        List<Track> songs=playSongs==null?new ArrayList<>():playSongs;
        String coverUrl=cover!=null&&!cover.isEmpty()?cover
            :!songs.isEmpty()?songs.get(0).cover:"";
        // Header: cover kotak + judul/info + Putar/Acak, panel warna cover
        LinearLayout header=new LinearLayout(this);
        header.setOrientation(narrow()?LinearLayout.VERTICAL
            :LinearLayout.HORIZONTAL);
        header.setGravity(narrow()?Gravity.CENTER_HORIZONTAL
            :Gravity.CENTER_VERTICAL);
        GradientDrawable hbg=new GradientDrawable(
            GradientDrawable.Orientation.TL_BR,
            new int[]{CoverColor.dark(CoverColor.FALLBACK),BG});
        hbg.setCornerRadius(dp(22)); header.setBackground(hbg);
        // hfade dideklarasi di luar biar applyCoverColor sekali
        // sesudah judul/subtitle dibuat (judul ikut ditint terang).
        SmoothFade hfade=null;
        if(narrow()){
            // v31 hero detail HP FULL-BLEED: cover/kolase selebar hero
            // di atas, fade cover ke panel warna ikut cover tanpa
            // seam, teks/meta/tombol di bawah fade. Dulu kolase kecil
            // tengah panel kosong (screenshot sleep 16.12).
            header.setPadding(0,0,0,dp(22));
            clipRounded(header,22);
            FrameLayout coverWrap=new FrameLayout(this);
            FocalImageView civ=new FocalImageView(this); civ.biasX=0.5f;
            coverWrap.addView(civ,new FrameLayout.LayoutParams(-1,-1));
            loadCover(coverUrl,civ);
            SmoothFade hfade2=new SmoothFade(this,CoverColor.FALLBACK,
                false,0f,1f,0.55f,1f);
            coverWrap.addView(hfade2,new FrameLayout.LayoutParams(-1,-1));
            header.addView(coverWrap,new LinearLayout.LayoutParams(-1,dp(250)));
            hfade=hfade2;
        } else {
            header.setPadding(dp(24),dp(22),dp(24),dp(22));
            header.addView(coverBox(coverUrl,208,18));
        }
        LinearLayout texts=new LinearLayout(this);
        texts.setOrientation(LinearLayout.VERTICAL);
        texts.setPadding(narrow()?dp(20):dp(24),narrow()?dp(4):0,
            narrow()?dp(20):0,0);
        if(narrow()) texts.setGravity(Gravity.CENTER_HORIZONTAL);
        TextView kindTv=tv(kind.toUpperCase(),12,TURQ,true);
        texts.addView(kindTv);
        // Judul/subtitle header detail AWALNYA terang (panel header
        // gelap warna cover) + ditint applyCoverColor di bawah.
        TextView ttl=tv(title,narrow()?28:36,0xFFE8F4F2,true);
        ttl.setMaxLines(2); ttl.setEllipsize(TextUtils.TruncateAt.END);
        ttl.setLineSpacing(0,0.98f);
        LinearLayout.LayoutParams ttlLp=new LinearLayout.LayoutParams(-2,-2);
        ttlLp.topMargin=dp(6); texts.addView(ttl,ttlLp);
        TextView subTv=null;
        if(subtitle!=null&&!subtitle.isEmpty()){
            subTv=tv(subtitle,15,0xFFB9D6D2,false);
            subTv.setMaxLines(2); subTv.setEllipsize(TextUtils.TruncateAt.END);
            LinearLayout.LayoutParams slp=new LinearLayout.LayoutParams(-2,-2);
            slp.topMargin=dp(8); texts.addView(subTv,slp); }
        String meta=songs.size()+" lagu";
        String td=totalDur(songs);
        if(!td.isEmpty()) meta+="  ·  "+td;
        TextView metaTv=tv(meta,13,SAND,false);
        LinearLayout.LayoutParams mlp=new LinearLayout.LayoutParams(-2,-2);
        mlp.topMargin=dp(8); texts.addView(metaTv,mlp);
        if(description!=null&&!description.isEmpty()){
            TextView desc=tv(description,13,MUTED,false);
            desc.setMaxLines(3); desc.setEllipsize(TextUtils.TruncateAt.END);
            desc.setLineSpacing(dp(3),1f);
            LinearLayout.LayoutParams dlp=new LinearLayout.LayoutParams(-2,-2);
            dlp.topMargin=dp(10); texts.addView(desc,dlp); }
        if(!songs.isEmpty()){
            LinearLayout actions=new LinearLayout(this);
            actions.setGravity(Gravity.CENTER_VERTICAL);
            LinearLayout.LayoutParams alp=new LinearLayout.LayoutParams(-2,-2);
            alp.topMargin=dp(18); actions.setLayoutParams(alp);
            LinearLayout play=pill("play","Putar",SAND,0xFF1A1206,false);
            play.setOnClickListener(v->play(songs,0)); actions.addView(play);
            LinearLayout shuffle=pill("shuffle","Acak",0xCC04141B,TURQ,true);
            LinearLayout.LayoutParams shp=new LinearLayout.LayoutParams(-2,-2);
            shp.leftMargin=dp(10); actions.addView(shuffle,shp);
            shuffle.setOnClickListener(v->{ List<Track> q=new ArrayList<>(songs);
                Collections.shuffle(q); play(q,0); });
            texts.addView(actions);
        }
        header.addView(texts,narrow()
            ?new LinearLayout.LayoutParams(-2,-2)
            :new LinearLayout.LayoutParams(0,-2,1));
        // Panel + fade + judul/subtitle ikut warna cover (tint
        // terang, panel selalu gelap) — satu panggilan saja.
        applyCoverColor(coverUrl,hbg,hfade,narrow()?1:2,
            new TextView[]{ttl,subTv},null);
        content.addView(header);
        // Toggle List/Card + isi. Pilihan kesimpan (detail_view).
        final boolean[] cardView={store.prefS("detail_view","list")
            .equals("card")};
        LinearLayout body=new LinearLayout(this);
        body.setOrientation(LinearLayout.VERTICAL);
        LinearLayout headRow=new LinearLayout(this);
        headRow.setGravity(Gravity.CENTER_VERTICAL);
        headRow.setPadding(0,dp(20),0,dp(12));
        headRow.addView(tv(primary!=null?"Lagu":"Isi halaman",19,TEXT,true),
            new LinearLayout.LayoutParams(0,-2,1));
        // v31 List/Card DROPDOWN bukan pill segmented
        final Runnable[] rebuildRef=new Runnable[1];
        LinearLayout toggle=dropdown(cardView[0]?"Card":"List",
            new String[]{"List","Card"},choice->{
                cardView[0]=choice.equals("Card");
                store.setPrefS("detail_view",cardView[0]?"card":"list");
                // label dropdown ikut pilihan: render ulang header
                // lewat rebuild + ganti teks tombol
                if(rebuildRef[0]!=null) rebuildRef[0].run();
            });
        headRow.addView(toggle);
        content.addView(headRow);
        content.addView(body);
        Runnable rebuild=()->{
            ((TextView)toggle.getChildAt(0)).setText(cardView[0]?"Card":"List");
            body.removeAllViews();
            Set<String> primaryKeys=new HashSet<>();
            if(primary!=null){
                for(Track t:primary) primaryKeys.add(t.key());
                if(primary.isEmpty()){
                    LinearLayout empty=new LinearLayout(this);
                    empty.setOrientation(LinearLayout.VERTICAL);
                    empty.setGravity(Gravity.CENTER);
                    empty.setBackground(rounded(PANEL,18));
                    empty.setPadding(dp(24),dp(28),dp(24),dp(28));
                    empty.addView(icon("music",MUTED,26));
                    TextView et=tv(emptyText,15,MUTED,false);
                    et.setGravity(Gravity.CENTER);
                    LinearLayout.LayoutParams elp=
                        new LinearLayout.LayoutParams(-2,-2);
                    elp.topMargin=dp(10); empty.addView(et,elp);
                    body.addView(empty);
                } else if(cardView[0]) addTrackGrid(body,primary);
                else addDetailRows(body,primary,reorder==null?null:(from,to)->{
                    // urutan Putar/Acak ikut urutan list yang baru
                    if(playSongs!=null&&playSongs!=primary
                            &&playSongs.size()==primary.size()){
                        playSongs.clear(); playSongs.addAll(primary); }
                    reorder.moved(from,to);
                });
            }
            if(sections!=null){
                Set<String> shownCards=new HashSet<>();
                for(Innertube.Section sec:sections){
                    List<Track> extra=new ArrayList<>();
                    for(Track t:sec.songs)
                        if(!filteredOut(t)&&!primaryKeys.contains(t.key()))
                            extra.add(t);
                    List<String[]> cards=new ArrayList<>();
                    for(String[] c:sec.playlists)
                        if(!c[2].equals(selfId)&&shownCards.add(c[2]))
                            cards.add(c);
                    if(extra.isEmpty()&&cards.isEmpty()) continue;
                    if(!sec.title.isEmpty()){
                        TextView st=tv(sec.title,18,TEXT,true);
                        st.setPadding(0,dp(18),0,dp(10)); body.addView(st); }
                    if(!extra.isEmpty()){
                        if(cardView[0]) addTrackGrid(body,extra);
                        else addDetailRows(body,extra); }
                    if(!cards.isEmpty()) addBrowseGrid(body,cards);
                }
            }
            if(body.getChildCount()==0)
                body.addView(tv(emptyText,15,MUTED,false));
        };
        rebuildRef[0]=rebuild;
        rebuild.run();
    }
    void applyLocal(String name,String subtitle){
        List<Track> songs=name.equals("Downloaded")?store.downloads()
            :store.playlists().get(name);
        renderLocalPlaylist(name,songs==null?new ArrayList<>():songs,subtitle); }
    void renderLocalPlaylist(final String name,List<Track> songs,String subtitle){
        tab="Detail"; updateNav(); status.setText(name);
        curLocal=name; refreshSidebarPlaylists(); // v0.1.42: penanda
        // aktif baris playlist sidebar (jalur ini juga dipanggil
        // langsung dari kartu Library, bukan cuma lewat applyRoute).
        String cover=!songs.isEmpty()?songs.get(0).cover:"";
        final List<Track> ordered=new ArrayList<>(songs);
        renderTrackDetail(name,subtitle,"",cover,"Playlist",
            ordered,new ArrayList<>(songs),null,null,
            "Kosong. Menu lagu → Tambah ke playlist.",
            (from,to)->{
                // urutan baru disimpan persisten: playlist lokal ke
                // map playlists, Downloaded ke daftar unduhan.
                if(name.equals("Downloaded"))
                    store.saveDownloads(ordered);
                else{
                    Map<String,List<Track>> m=store.playlists();
                    m.put(name,new ArrayList<>(ordered));
                    store.savePlaylists(m);
                }
                toast("Urutan "+name+" disimpan");
            });
    }
    void play(List<Track> q,int idx){
        if(svc==null) bindService();
        if(svc!=null){ store.pushHistory(q.get(idx)); svc.playQueue(q,idx); refreshBar(); }
        else toast("Player belum siap, coba lagi");
    }
    boolean filteredOut(Track t){
        String s=(t.title+" "+t.artist).toLowerCase();
        if(store.pref("hide_explicit",false)
            &&(s.contains("explicit")||t.title.contains("[E]"))) return true;
        if(store.pref("hide_video",false)
            &&(s.contains("official video")||s.contains("music video"))) return true;
        return false;
    }
    // Tidak tertarik (v21): lagu/artis disembunyikan user dari Home.
    // Hanya permukaan Home; search/Library/artist page tetap tampil
    // karena itu pilihan user sendiri, bukan rekomendasi server.
    boolean hiddenOut(Track t){ return store.isHidden(t); }

    // ---------- render ----------
    // Slide NYINGKAP persis rasa referensi video (frame 4,8-7,1 dtk):
    // kartu yang baru masuk dari tepi MELEBAR dari celah sempit sampai
    // lebar penuh, kartu yang keluar MENYEMPIT jadi celah, kartu tengah
    // lebar penuh, tinggi tetap, gap tetap. Lebar layout beneran berubah
    // mengikuti jari per piksel (bukan scale tempelan v4): cover di dalam
    // lebarnya tetap dan terpotong wadah, jadi gambar terungkap seperti
    // tirai, tidak gepeng. Lebar = fungsi fraksi kartu yang sudah masuk
    // viewport; scroll dikompensasi supaya kartu jangkar tidak lompat.
    boolean revealApplying=false;
    HorizontalScrollView revealRow(final LinearLayout row,final int itemWdp){
        HorizontalScrollView hs=new HorizontalScrollView(this){
            protected void onScrollChanged(int l,int t,int ol,int ot){
                super.onScrollChanged(l,t,ol,ot); applyReveal(this,row); } };
        hs.setHorizontalScrollBarEnabled(false);
        hs.setClipChildren(false); hs.setClipToPadding(false);
        row.setClipChildren(false);
        row.setPadding(dp(4),dp(4),dp(24),dp(6));
        hs.addView(row);
        hs.post(()->{ // kunci lebar dasar tiap item sekali
            for(int i=0;i<row.getChildCount();i++){ View c=row.getChildAt(i);
                if(!(c.getTag() instanceof Object[]))
                    c.setTag(new Object[]{c.getWidth(),null,null,null}); }
            applyReveal(hs,row); });
        return hs;
    }
    // Baris scroll NORMAL (v25): chips mood/filter + lingkaran artis
    // Library TIDAK boleh ikut peel kartu. Peel menyquash lebar layout
    // chip jadi 26% -> ikon+teks pill numpuk/wrap (video Mr Wan
    // 03:52 WIB: "Gaming" patah dua baris, ikon Bepergian ketimpa).
    // Chip lebar konten tetap, gap tetap, geser apa adanya terpotong
    // tepi viewport seperti scroll biasa.
    HorizontalScrollView plainRow(final LinearLayout row){
        HorizontalScrollView hs=new HorizontalScrollView(this);
        hs.setHorizontalScrollBarEnabled(false);
        row.setPadding(dp(4),dp(4),dp(24),dp(6));
        hs.addView(row);
        return hs;
    }
    void applyReveal(HorizontalScrollView hs,LinearLayout row){
        if(revealApplying) return;
        int vw=hs.getWidth(); if(vw==0) return;
        revealApplying=true;
        try{
            for(int pass=0;pass<2;pass++){
                int sx=hs.getScrollX();
                // jangkar: kartu pertama yang utuh kelihatan, posisi
                // layarnya dipertahankan sesudah lebar berubah
                View anchor=null; int anchorScreen=0;
                for(int i=0;i<row.getChildCount();i++){ View c=row.getChildAt(i);
                    if(c.getLeft()>=sx&&c.getRight()<=sx+vw){
                        anchor=c; anchorScreen=c.getLeft()-sx; break; } }
                boolean changed=false;
                for(int i=0;i<row.getChildCount();i++){
                    View c=row.getChildAt(i);
                    if(!(c.getTag() instanceof Object[])) continue;
                    Object[] tag=(Object[])c.getTag();
                    int base=(Integer)tag[0]; if(base<=0) continue;
                    int left=c.getLeft(), right=c.getRight(), w=c.getWidth();
                    int vis=Math.max(0,Math.min(right,sx+vw)-Math.max(left,sx));
                    float frac=w>0?(float)vis/w:0f;
                    float f=frac>=0.999f?1f:0.26f+0.74f*(float)Math.pow(frac,0.75);
                    int target=Math.round(base*f);
                    if(Math.abs(target-w)>1){
                        LinearLayout.LayoutParams lp=
                            (LinearLayout.LayoutParams)c.getLayoutParams();
                        lp.width=target; c.setLayoutParams(lp); changed=true;
                        // cover ikut lebar wadah, gambar di dalam tetap
                        if(tag[1] instanceof View){
                            View cover=(View)tag[1];
                            LinearLayout.LayoutParams clp=
                                (LinearLayout.LayoutParams)cover.getLayoutParams();
                            clp.width=target; cover.setLayoutParams(clp); }
                    }
                    float textA=frac>=0.999f?1f:Math.max(0f,(f-0.45f)/0.55f);
                    if(tag[2] instanceof View) ((View)tag[2]).setAlpha(textA);
                    if(tag[3] instanceof View) ((View)tag[3]).setAlpha(textA);
                }
                if(!changed) break;
                row.requestLayout();
                // paksa ukur ulang sinkron lalu kompensasi scroll jangkar
                int wSpec=View.MeasureSpec.makeMeasureSpec(0,View.MeasureSpec.UNSPECIFIED);
                int hSpec=View.MeasureSpec.makeMeasureSpec(hs.getHeight(),
                    View.MeasureSpec.AT_MOST);
                row.measure(wSpec,hSpec);
                row.layout(row.getLeft(),row.getTop(),
                    row.getLeft()+row.getMeasuredWidth(),row.getBottom());
                if(anchor!=null){
                    int delta=(anchor.getLeft()-hs.getScrollX())-anchorScreen;
                    if(delta!=0) hs.scrollTo(hs.getScrollX()+delta,0);
                }
            }
        }finally{ revealApplying=false; }
    }
    void pressReveal(final View v){
        v.setOnTouchListener((view,ev)->{
            if(ev.getAction()==MotionEvent.ACTION_DOWN)
                view.animate().alpha(0.82f).scaleX(0.97f).scaleY(0.97f)
                    .setDuration(120).setInterpolator(EASE_OUT).start();
            else if(ev.getAction()==MotionEvent.ACTION_UP
                    ||ev.getAction()==MotionEvent.ACTION_CANCEL)
                view.animate().alpha(1f).scaleX(1f).scaleY(1f)
                    .setDuration(160).setInterpolator(EASE_OUT).start();
            return false; });
    }
    void render(){
        content.removeAllViews();
        content.setAlpha(0f); content.setTranslationY(dp(12));
        content.animate().alpha(1f).translationY(0).setDuration(240)
            .setInterpolator(EASE_OUT).start();
        refreshSidebarPlaylists();
        if(tab.equals("Home")) renderHome();
        else if(tab.equals("Browse")) renderBrowse();
        else if(tab.equals("Library")) renderLibrary();
        else if(tab.equals("Profile")) renderProfile();
        else if(tab.equals("Settings")) renderSettings();
    }
    void sectionTitle(String s){ sectionHeader(s,null,null); }
    void sectionHeader(String s,String action,View.OnClickListener click){
        LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(0,dp(18),0,dp(8));
        row.addView(tv(s,19,TEXT,true),new LinearLayout.LayoutParams(0,-2,1));
        if(action!=null){ TextView a=tv(action,13,TURQ,true);
            a.setPadding(dp(10),dp(6),dp(2),dp(6)); a.setOnClickListener(click);
            row.addView(a); }
        content.addView(row); }
    // satu makna satu ikon buat mood/genre, fallback audio
    String categoryIcon(String title){
        String t=title.toLowerCase();
        if(t.contains("santai")||t.contains("chill")) return "leaf";
        if(t.contains("fokus")||t.contains("focus")) return "target";
        if(t.contains("semangat")||t.contains("energi")) return "zap";
        if(t.contains("sedih")||t.contains("galau")) return "cloud_rain";
        if(t.contains("romantis")||t.contains("cinta")) return "heart";
        if(t.contains("tidur")||t.contains("sleep")) return "sleep";
        if(t.contains("olah")||t.contains("workout")) return "dumbbell";
        if(t.contains("bepergian")||t.contains("perjalanan")) return "plane";
        if(t.contains("senang")||t.contains("happy")) return "smile";
        if(t.contains("parti")||t.contains("party")) return "party";
        if(t.contains("gaming")||t.contains("game")) return "gamepad";
        if(t.contains("gitar")||t.contains("rock")) return "guitar";
        if(t.contains("piano")||t.contains("klasik")||t.contains("jazz")) return "piano";
        if(t.contains("podcast")) return "podcast";
        return "audio"; }
    String greeting(){ int h=Calendar.getInstance().get(Calendar.HOUR_OF_DAY);
        return h<11?"Selamat pagi":h<15?"Selamat siang":h<19?"Selamat sore":"Selamat malam"; }
    // Home padat ala Resona (Mr Wan 02:06 WIB, sepi cuma 2 baris):
    // sapaan -> mood chips -> hero featured -> speed dial -> quick
    // picks grid rapat -> banyak seksi horizontal server asli (Mix,
    // playlist trending, album terbaru, Trending, artis/album teratas,
    // tangga lagu, episode) scroll vertikal kaya. Kartu kotak peel.
    void renderHome(){
        // v44: toggle List/Card Home (pref "home_view", default Card =
        // tampilan lama). Dropdown v31 yang sama dengan detail_view
        // (OasisDialog, auto-hide klik luar/Back), pilihan persisten.
        // List = baris bernomor (addDetailRows), Card = grid multi-baris
        // kartu kotak 1:1 (addTrackGrid/addBrowseGrid). Berlaku quick
        // picks + semua seksi Home (personal + generik); hero, chips
        // mood, dan speed dial tidak ikut toggle.
        final boolean homeCardView=store.prefS("home_view","card")
            .equals("card");
        LinearLayout headRow=new LinearLayout(this);
        headRow.setGravity(Gravity.CENTER_VERTICAL);
        headRow.setPadding(0,dp(6),0,dp(2));
        TextView greet=tv(greeting(),narrow()?22:26,TEXT,true);
        headRow.addView(greet,new LinearLayout.LayoutParams(0,-2,1));
        headRow.addView(dropdown(homeCardView?"Card":"List",
            new String[]{"List","Card"},choice->{
                store.setPrefS("home_view",
                    choice.equals("Card")?"card":"list");
                render(); // render() polos = refresh Home, tanpa push history
            }));
        content.addView(headRow);
        // v37: label personal diperkuat dengan nama akun asli
        // (accountName dari account_menu, bukan karangan); tamu
        // disebut eksplisit mode tamu + ajakan login.
        content.addView(tv(store.cookie()!=null
            ?(!accountName.isEmpty()?"Home personal \u00b7 "+accountName
                :"Rekomendasi personal buat kamu")
            :"Rekomendasi umum \u00b7 mode tamu \u2014 login buat yang personal",13,MUTED,false));
        if(homeSections==null){
            TextView load=tv("Memuat rekomendasi...",15,MUTED,false);
            load.setPadding(0,dp(24),0,0); content.addView(load); return; }
        // Chips mood ringkas outline, langsung bawah sapaan
        LinearLayout chips=new LinearLayout(this);
        for(String mood:new String[]{"Santai","Fokus","Semangat!","Sedih","Romantis",
                "Tidur","Olah Raga","Bepergian","Merasa senang","Parti","Gaming"}){
            LinearLayout chip=pill(categoryIcon(mood),mood,PANEL,TURQ,true);
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-2,-2);
            lp.rightMargin=dp(8); chips.addView(chip,lp);
            chip.setOnClickListener(v->{
                if(categories!=null) for(Innertube.Category c:categories)
                    if(c.title.equals(mood)){ openBrowse(
                        "FEmusic_moods_and_genres_category",c.params,mood); return; }
                doSearch("lagu "+mood.toLowerCase()); });
        }
        content.addView(plainRow(chips));
        if(categories==null) loadCategories();
        // v37: pisah seksi personal server dari seksi generik.
        // Personal dirender sendiri tepat di atas (sesudah hero,
        // sebelum speed dial/quick picks) supaya tidak ketelan
        // hero/quick picks; generik dirender di akhir seperti biasa.
        List<Innertube.Section> personalSecs=new ArrayList<>(),
            restSecs=new ArrayList<>();
        for(Innertube.Section sec:homeSections)
            (isPersonalSection(sec.title)?personalSecs:restSecs).add(sec);
        // Hero carousel featured: cover kotak full atas-bawah kanan.
        // Lagu/artis yang disembunyikan user tidak boleh jadi hero;
        // kumpulkan dari seksi-seksi awal sampai 5 yang lolos filter.
        heroSongs=new ArrayList<>(); Set<String> hseen=new HashSet<>();
        for(Innertube.Section sec:homeSections){
            for(Track t:sec.songs)
                if(!filteredOut(t)&&!hiddenOut(t)&&heroSongs.size()<5
                        &&hseen.add(t.key())) heroSongs.add(t);
            if(heroSongs.size()>=5) break; }
        if(heroSongs!=null&&!heroSongs.isEmpty()){
            heroIndex=Math.min(heroIndex,heroSongs.size()-1);
            buildHero(content,-1);
            startHeroAuto();
        }
        if(!personalSecs.isEmpty()) renderSections(personalSecs,true);
        int card=narrow()?140:164;
        // Speed dial: pin + riwayat + disukai (asli punya user)
        List<Track> dial=new ArrayList<>(); Set<String> seen=new HashSet<>();
        for(Track t:store.speedDial()) if(!hiddenOut(t)&&seen.add(t.key())) dial.add(t);
        for(Track t:store.history()) if(!hiddenOut(t)&&seen.add(t.key())) dial.add(t);
        for(Track t:store.playlists().get("Lagu Disukai")) if(!hiddenOut(t)&&seen.add(t.key())) dial.add(t);
        if(!dial.isEmpty()){
            sectionHeader("Speed dial","Putar semua",v->play(dial,0));
            LinearLayout row=new LinearLayout(this);
            for(int i=0;i<Math.min(dial.size(),14);i++){
                final int idx=i;
                row.addView(songCard(dial.get(i),card,v->play(dial,idx)));
            }
            content.addView(revealRow(row,card));
        }
        // Quick picks: grid rapat baris kompak dari lagu server
        // sesudah 5 hero, biar tidak dobel persis sama hero.
        List<Track> picks=new ArrayList<>(); Set<String> pseen=new HashSet<>();
        if(heroSongs!=null) for(Track t:heroSongs) pseen.add(t.key());
        for(Innertube.Section sec:restSecs)
            for(Track t:sec.songs)
                if(!filteredOut(t)&&!hiddenOut(t)&&pseen.add(t.key())) picks.add(t);
        if(picks.size()>=4){
            List<Track> qp=new ArrayList<>(picks.subList(0,Math.min(12,picks.size())));
            sectionHeader("Quick picks","Putar semua",v->play(qp,0));
            // v44: ikut toggle Home — List = baris bernomor, Card =
            // grid multi-baris kartu kotak 1:1. Grid kompak 3 kolom
            // lama diganti addTrackGrid/addDetailRows (satu pola
            // dengan halaman detail v26, klik baris/kartu = play).
            if(homeCardView) addTrackGrid(content,qp);
            else addDetailRows(content,qp);
        }
        renderSections(restSecs,true);
    }
    // Hero NYINGKAP: lapisan lagu sekarang menyempit jadi celah di sisi
    // arah drag, lapisan berikutnya terungkap melebar dari sisi lawan,
    // mengikuti jari per piksel. Bukan scale/alpha tempelan.
    FrameLayout heroLayer(Track f,int idx,boolean interactive){
        final int H=narrow()?430:248;
        FrameLayout layer=new FrameLayout(this);
        // Panel hero menyesuaikan warna cover kayak notifikasi (Mr Wan
        // 02:25 WIB): gradasi gelap sisi teks -> warna cover sisi cover.
        // Fade selebar cover PERSIS, alpha 1 di tepi cover larut
        // smoothstep ke warna gradasi panel di posisi sama = tanpa
        // seam. (Lama: panel PANEL tetap + fade lebih lebar dari cover,
        // alpha ~0,5 di tepi cover = garis seam vertikal.)
        GradientDrawable bg=new GradientDrawable(
            narrow()?GradientDrawable.Orientation.TOP_BOTTOM
                    :GradientDrawable.Orientation.LEFT_RIGHT,
            new int[]{CoverColor.dark(CoverColor.FALLBACK),
                      CoverColor.FALLBACK});
        bg.setCornerRadius(dp(20));
        layer.setBackground(bg);
        clipRounded(layer,20);
        FrameLayout cover=new FrameLayout(this);
        // Cover hero WAJIB full atas-bawah panel (Mr Wan 03:35 WIB):
        // cover 16:9 dipasang FIT_CENTER di kotak persegi = band panel
        // atas/bawah. CENTER_CROP: gambar diskala sampai menutup kotak
        // penuh, kelebihan sisi dipotong tengah, tanpa distorsi.
        FocalImageView iv=new FocalImageView(this);
        cover.addView(iv,new FrameLayout.LayoutParams(-1,-1));
        loadCover(f.cover,iv);
        SmoothFade fade;
        LinearLayout texts=new LinearLayout(this); texts.setOrientation(LinearLayout.VERTICAL);
        // Judul/artis hero AWALNYA terang (panel hero selalu gelap
        // warna cover; TEXT/MUTED theme Pasir terang gelap = tidak
        // terbaca sebelum bitmap datang). applyCoverColor menint
        // ulang keduanya pas warna cover ketemu.
        TextView title; TextView artist; LinearLayout actions=null;
        if(narrow()){
            // v31 hero HP FULL-BLEED selebar hero di atas (dulu cover
            // kotak 196 kecil tengah, band kosong kiri-kanan): crop
            // tengah tanpa distorsi/band, fade cover ke panel warna
            // panel ikut cover jangan ada seam (fade selebar+setinggi
            // cover persis, alpha habis di warna gradasi panel sama).
            int coverH=250;
            FrameLayout.LayoutParams scp=new FrameLayout.LayoutParams(
                -1,dp(coverH),Gravity.TOP);
            layer.addView(cover,scp);
            fade=new SmoothFade(this,CoverColor.FALLBACK,false,0f,1f,0.55f,1f);
            FrameLayout.LayoutParams sfp=new FrameLayout.LayoutParams(
                -1,dp(coverH),Gravity.TOP);
            layer.addView(fade,sfp);
            texts.setPadding(dp(20),dp(14),dp(20),dp(18));
            title=tv(f.title,22,0xFFE8F4F2,true);
            title.setMaxLines(2); title.setEllipsize(TextUtils.TruncateAt.END);
            texts.addView(title);
            artist=tv(f.artist,14,0xFFB9D6D2,false);
            artist.setSingleLine(true); artist.setEllipsize(TextUtils.TruncateAt.END);
            LinearLayout.LayoutParams ap=new LinearLayout.LayoutParams(-1,-2);
            ap.topMargin=dp(4); ap.bottomMargin=dp(14); texts.addView(artist,ap);
            if(interactive){ actions=heroActions(idx); texts.addView(actions); }
            FrameLayout.LayoutParams tp=new FrameLayout.LayoutParams(-1,-2,
                Gravity.BOTTOM|Gravity.START);
            tp.rightMargin=dp(64); // ruang dots kanan bawah
            layer.addView(texts,tp);
        } else {
            FrameLayout.LayoutParams cp=new FrameLayout.LayoutParams(dp(H),dp(H),
                Gravity.END|Gravity.CENTER_VERTICAL);
            layer.addView(cover,cp);
            fade=new SmoothFade(this,CoverColor.FALLBACK,true,1f,0f,0f,0.72f);
            layer.addView(fade,new FrameLayout.LayoutParams(dp(H),dp(H),
                Gravity.END|Gravity.CENTER_VERTICAL));
            texts.setGravity(Gravity.CENTER_VERTICAL);
            texts.setPadding(dp(28),dp(24),dp(28),dp(24));
            title=tv(f.title,30,0xFFE8F4F2,true);
            title.setMaxLines(2); title.setEllipsize(TextUtils.TruncateAt.END);
            texts.addView(title);
            artist=tv(f.artist,16,0xFFB9D6D2,false);
            artist.setSingleLine(true); artist.setEllipsize(TextUtils.TruncateAt.END);
            if(interactive&&f.artistId!=null&&!f.artistId.isEmpty())
                artist.setOnClickListener(v->openArtist(f.artistId,f.artist,f.cover));
            LinearLayout.LayoutParams ap=new LinearLayout.LayoutParams(-1,-2);
            ap.topMargin=dp(6); ap.bottomMargin=dp(20); texts.addView(artist,ap);
            if(interactive){ actions=heroActions(idx); texts.addView(actions); }
            int heroWdp=widthDp()-40-(sidebarMode==0?236:sidebarMode==1?76:0);
            FrameLayout.LayoutParams tp=new FrameLayout.LayoutParams(
                dp(Math.max(320,heroWdp-(H-70))),-1,Gravity.START);
            layer.addView(texts,tp);
        }
        if(!narrow()){
            // Kotak cover melebar ikut rasio asli (maks 1,6x tinggi):
            // cover 16:9 di kotak persegi kehilangan 44% lebar,
            // wajah kanan mepet tepi. Melebar = full height tetap,
            // tanpa band, crop sisa kecil + focal bias kanan.
            final FrameLayout coverF=cover; final SmoothFade fadeF=fade;
            final LinearLayout textsF=texts;
            loadCoverBitmap(f.cover,b->{
                float aspect=Math.max(1f,Math.min(1.6f,
                    (float)b.getWidth()/Math.max(1,b.getHeight())));
                int coverWdp=Math.round(H*aspect);
                FrameLayout.LayoutParams cp2=(FrameLayout.LayoutParams)
                    coverF.getLayoutParams();
                cp2.width=dp(coverWdp); coverF.setLayoutParams(cp2);
                FrameLayout.LayoutParams fp2=(FrameLayout.LayoutParams)
                    fadeF.getLayoutParams();
                fp2.width=dp(coverWdp); fadeF.setLayoutParams(fp2);
                int heroWdp2=widthDp()-40-(sidebarMode==0?236:sidebarMode==1?76:0);
                FrameLayout.LayoutParams tp2=(FrameLayout.LayoutParams)
                    textsF.getLayoutParams();
                tp2.width=dp(Math.max(320,heroWdp2-(coverWdp-70)));
                textsF.setLayoutParams(tp2);
                iv.applyMatrix(); });
        }
        applyCoverColor(f.cover,bg,fade,narrow()?1:0,
            new TextView[]{title,artist},
            actions!=null?new View[]{actions.getChildAt(1)}:null);
        layer.setTag(new View[]{cover,texts,fade});
        return layer;
    }
    LinearLayout heroActions(final int idx){
        LinearLayout actions=new LinearLayout(this);
        actions.setGravity(Gravity.CENTER_VERTICAL);
        LinearLayout play=pill("play","Putar",SAND,0xFF1A1206,false);
        play.setOnClickListener(v->play(heroSongs,idx)); actions.addView(play);
        LinearLayout shuffle=pill("shuffle","Acak",0x00000000,TURQ,true);
        LinearLayout.LayoutParams shp=new LinearLayout.LayoutParams(-2,-2);
        shp.leftMargin=dp(10); actions.addView(shuffle,shp);
        shuffle.setOnClickListener(v->{
            List<Track> q=new ArrayList<>(heroSongs);
            Collections.shuffle(q); play(q,0); });
        // Tidak tertarik langsung dari hero (rekomendasi server yang
        // tidak diinginkan, mis. dangdut): sembunyikan lagu/artis ini
        // dari Home, persisten lokal.
        LinearLayout hide=iconBtn("eye_off",MUTED,"Tidak tertarik");
        LinearLayout.LayoutParams hlp=new LinearLayout.LayoutParams(dp(44),dp(44));
        hlp.leftMargin=dp(6); actions.addView(hide,hlp);
        hide.setOnClickListener(v->notInterested(heroSongs.get(idx)));
        return actions;
    }
    FrameLayout heroCurrent,heroPrev,heroNext; boolean heroAnimating=false;
    int heroDotFrom=-1; // indeks lama buat animasi lebar titik indikator
    void buildHero(LinearLayout parent,int at){
        final int H=narrow()?430:248, n=heroSongs.size();
        heroBox=new FrameLayout(this);
        clipRounded(heroBox,20);
        LinearLayout.LayoutParams hp=new LinearLayout.LayoutParams(-1,dp(H));
        hp.topMargin=dp(16); heroBox.setLayoutParams(hp);
        heroPrev=heroLayer(heroSongs.get((heroIndex-1+n)%n),0,false);
        heroNext=heroLayer(heroSongs.get((heroIndex+1)%n),0,false);
        heroPrev.setVisibility(View.INVISIBLE);
        heroNext.setVisibility(View.INVISIBLE);
        heroBox.addView(heroPrev,new FrameLayout.LayoutParams(-1,-1));
        heroBox.addView(heroNext,new FrameLayout.LayoutParams(-1,-1));
        heroCurrent=heroLayer(heroSongs.get(heroIndex),heroIndex,true);
        heroBox.addView(heroCurrent,new FrameLayout.LayoutParams(-1,-1));
        // Indikator titik di atas semua lapisan (Mr Wan 02:36 WIB,
        // titik aktif anomali): geometri stadium presisi, BUKAN oval
        // ellipse 18x7. Tinggi SEMUA 8dp, nonaktif 8x8 lingkaran,
        // aktif 24x8 radius 4 (= setengah tinggi), gap 8 satu token
        // antar titik TANPA margin sisa di ujung, garis tengah semua
        // titik sejajar (wadah sentuh 24dp, titik tengah vertikal).
        // Pindah slide: lebar + warna beranimasi halus dari indeks
        // lama ke baru, tinggi/radius tidak berubah di tengah jalan.
        LinearLayout dots=new LinearLayout(this); dots.setGravity(Gravity.CENTER_VERTICAL);
        final int dotH=dp(8), dotOff=dp(8), dotOn=dp(24);
        final int colOff=(MUTED&0x00FFFFFF)|0x99000000, colOn=SAND;
        final int from=(heroDotFrom>=0&&heroDotFrom<n&&heroDotFrom!=heroIndex)
            ?heroDotFrom:heroIndex;
        heroDotFrom=-1;
        final View[] dotViews=new View[n];
        final GradientDrawable[] dotBgs=new GradientDrawable[n];
        for(int i=0;i<n;i++){
            final int di=i;
            FrameLayout touch=new FrameLayout(this);
            View dot=new View(this);
            GradientDrawable dg=new GradientDrawable();
            dg.setShape(GradientDrawable.RECTANGLE);
            dg.setCornerRadius(dotH/2f);
            dg.setColor(i==from?colOn:colOff); dot.setBackground(dg);
            touch.addView(dot,new FrameLayout.LayoutParams(
                i==from?dotOn:dotOff,dotH,Gravity.CENTER));
            LinearLayout.LayoutParams dlp=new LinearLayout.LayoutParams(
                i==from?dotOn:dotOff,dp(24));
            if(i<n-1) dlp.rightMargin=dp(8);
            dots.addView(touch,dlp);
            touch.setContentDescription("Slide "+(i+1));
            touch.setOnClickListener(v->heroGo(di>heroIndex?1:-1,di));
            dotViews[i]=dot; dotBgs[i]=dg;
        }
        if(from!=heroIndex){
            android.animation.ValueAnimator dva=
                android.animation.ValueAnimator.ofFloat(0f,1f);
            dva.setDuration(240);
            dva.setInterpolator(EASE_OUT);
            final android.animation.ArgbEvaluator argb=
                new android.animation.ArgbEvaluator();
            dva.addUpdateListener(a->{
                float t=(Float)a.getAnimatedValue();
                for(int i=0;i<n;i++){
                    float w0=i==from?dotOn:dotOff, w1=i==heroIndex?dotOn:dotOff;
                    int w=Math.round(w0+(w1-w0)*t);
                    FrameLayout.LayoutParams flp=
                        (FrameLayout.LayoutParams)dotViews[i].getLayoutParams();
                    flp.width=w; dotViews[i].setLayoutParams(flp);
                    LinearLayout.LayoutParams llp=(LinearLayout.LayoutParams)
                        ((View)dotViews[i].getParent()).getLayoutParams();
                    llp.width=w;
                    ((View)dotViews[i].getParent()).setLayoutParams(llp);
                    int c0=i==from?colOn:colOff, c1=i==heroIndex?colOn:colOff;
                    dotBgs[i].setColor((Integer)argb.evaluate(t,c0,c1));
                }
            });
            dva.start();
        }
        FrameLayout.LayoutParams dpLp=new FrameLayout.LayoutParams(-2,-2,
            Gravity.BOTTOM|(narrow()?Gravity.END:Gravity.START));
        if(narrow()) dpLp.rightMargin=dp(20); else dpLp.leftMargin=dp(28);
        dpLp.bottomMargin=dp(10); // titik (tengah wadah 24) bawahnya 18 dari tepi
        heroBox.addView(dots,dpLp);
        final float[] downX={0};
        heroBox.setOnTouchListener((v,ev)->{
            if(heroAnimating||n<2) return false;
            if(ev.getAction()==MotionEvent.ACTION_DOWN){ downX[0]=ev.getX(); return false; }
            if(ev.getAction()==MotionEvent.ACTION_MOVE){
                float dx=ev.getX()-downX[0];
                if(Math.abs(dx)>dp(8)){ setHeroReveal(dx); return true; }
                return false; }
            if(ev.getAction()==MotionEvent.ACTION_UP
                    ||ev.getAction()==MotionEvent.ACTION_CANCEL){
                float dx=ev.getX()-downX[0];
                if(Math.abs(dx)>dp(56)){
                    int dir=dx<0?1:-1;
                    animateHeroReveal(dir,(heroIndex+dir+n)%n,dx);
                    return true; }
                animateHeroReveal(0,heroIndex,dx); }
            return false; });
        if(at>=0) parent.addView(heroBox,at); else parent.addView(heroBox);
    }
    // dx<0 drag kiri = lagu berikut terungkap dari kanan; dx>0 sebaliknya.
    // Lapisan sekarang menyempit (lebar layout beneran), isinya tetap
    // di posisi absolutnya lalu terpotong celah = nyingkap.
    void setHeroReveal(float dx){
        int W=heroBox.getWidth(); if(W==0) return;
        float reveal=Math.min(W,Math.abs(dx)*1.15f);
        FrameLayout under=dx<0?heroNext:heroPrev;
        FrameLayout other=dx<0?heroPrev:heroNext;
        under.setVisibility(View.VISIBLE); other.setVisibility(View.INVISIBLE);
        FrameLayout.LayoutParams lp=
            (FrameLayout.LayoutParams)heroCurrent.getLayoutParams();
        lp.width=Math.max(dp(28),Math.round(W-reveal));
        lp.gravity=(dx<0?Gravity.START:Gravity.END)|Gravity.CENTER_VERTICAL;
        heroCurrent.setLayoutParams(lp);
        View[] parts=(View[])heroCurrent.getTag();
        // cover+fade tetap absolut: geser lawan arah menyempitnya wadah
        float shift=dx<0?reveal:-reveal;
        parts[0].setTranslationX(shift); parts[2].setTranslationX(shift);
        parts[1].setAlpha(Math.max(0f,1f-reveal/(W*0.32f))); // teks lama padam total dulu
        if(dx>0) parts[1].setTranslationX(-reveal);
        // lapisan bawah parallax: cover masuk lebih lambat dari celahnya
        View[] up=(View[])under.getTag();
        float par=(W-reveal)*0.18f*(dx<0?1:-1);
        up[0].setTranslationX(par); up[1].setTranslationX(par*0.6f);
        up[1].setAlpha(Math.max(0f,Math.min(1f,(reveal/(float)W-0.42f)/0.33f))); // teks baru masuk sesudah lama padam: satu teks aktif, tanpa overlap
    }
    void animateHeroReveal(final int dir,final int target,float fromDx){
        if(heroAnimating) return;
        final int W=heroBox.getWidth(); if(W==0){ heroIndex=target; render(); return; }
        heroAnimating=true;
        final float start=fromDx;
        final float end=dir==0?0:-dir*W/1.15f;
        android.animation.ValueAnimator va=
            android.animation.ValueAnimator.ofFloat(start,end);
        va.setDuration(dir==0?200:300);
        va.setInterpolator(dir==0?EASE_OUT:EASE_IN_OUT);
        va.addUpdateListener(a->setHeroReveal((Float)a.getAnimatedValue()));
        va.addListener(new android.animation.AnimatorListenerAdapter(){
            public void onAnimationEnd(android.animation.Animator a){
                heroAnimating=false;
                if(dir!=0){
                    heroDotFrom=heroIndex;
                    heroIndex=target;
                    ViewGroup parent=(ViewGroup)heroBox.getParent();
                    if(parent instanceof LinearLayout){
                        int at=parent.indexOfChild(heroBox);
                        parent.removeView(heroBox);
                        buildHero((LinearLayout)parent,at);
                    } else render();
                } else setHeroReveal(0);
            } });
        va.start();
    }
    void heroGo(final int dir,final int target){
        if(heroSongs==null||heroSongs.isEmpty()||target==heroIndex||heroAnimating) return;
        if(heroBox==null||heroBox.getParent()==null){ heroIndex=target; render(); return; }
        animateHeroReveal(dir,target,0);
    }
    void startHeroAuto(){
        if(heroTick!=null) handler.removeCallbacks(heroTick);
        if(!store.pref("hero_auto",true)) return;
        heroTick=()->{
            if(tab.equals("Home")&&heroSongs!=null&&heroSongs.size()>1
                    &&nowPlaying==null&&queuePanel==null){
                heroGo(1,(heroIndex+1)%heroSongs.size()); }
            startHeroAuto(); };
        handler.postDelayed(heroTick,5000);
    }
    // Kartu cover KOTAK 1:1 (Mr Wan 2026-12-11, 4:3/landscape DILARANG):
    // cover utuh rasio asli clip rounded, fade gelap bawah, judul+artis
    // di atas fade, play pasir pojok kanan bawah. Slide nyingkap tetap:
    // wadah menyempit/melebar, gambar di dalam lebar tetap terpotong
    // wadah (terungkap, bukan gepeng).
    LinearLayout squareCard(String coverUrl,String title,String sub,int size,
            View.OnClickListener click,
            View.OnLongClickListener longClick){
        LinearLayout cell=new LinearLayout(this);
        cell.setOrientation(LinearLayout.VERTICAL);
        LinearLayout.LayoutParams clp=new LinearLayout.LayoutParams(dp(size),-2);
        clp.rightMargin=dp(12); cell.setLayoutParams(clp);
        FrameLayout cover=coverBox(coverUrl,size,size,16);
        // Scrim bawah kartu SELALU gelap pekat (bukan BG theme):
        // theme gelap: fade BG gelap alpha 0,78 di atas cover
        // terang ("It Will Rain") bikin judul putih tidak terbaca;
        // theme Pasir: fade krem + subtitle putih hilang. Scrim
        // 0,92 + judul/subtitle putih = terbaca di cover apa pun,
        // theme apa pun. Fade dari 30% tinggi, bukan 42%.
        View fade=new SmoothFade(this,0xFF01090C,false,0f,0.92f,0.30f,1f);
        cover.addView(fade,new FrameLayout.LayoutParams(-1,-1));
        LinearLayout texts=new LinearLayout(this);
        texts.setOrientation(LinearLayout.VERTICAL);
        texts.setPadding(dp(12),0,dp(6),dp(10));
        TextView tt=tv(title,13,0xFFFFFFFF,true); tt.setSingleLine(true);
        tt.setEllipsize(TextUtils.TruncateAt.END); texts.addView(tt);
        TextView ta=tv(sub,12,0xCCFFFFFF,false); ta.setSingleLine(true);
        ta.setEllipsize(TextUtils.TruncateAt.END); texts.addView(ta);
        FrameLayout.LayoutParams tlp=new FrameLayout.LayoutParams(
            dp(Math.max(60,size-12)),-2,
            Gravity.BOTTOM|Gravity.START);
        cover.addView(texts,tlp);
        // Tanpa ikon play di card (Mr Wan 01:40, v10): klik card =
        // play. Audit v44: parameter showPlay sudah dihapus total
        // (dulu songCard kirim true tapi tidak pernah digambar —
        // tidak ada satu pun draw play di badan fungsi ini);
        // satu-satunya ic_play di APK ada di player bar (transport)
        // + pill "Putar" (tombol aksi), bukan di card.
        cell.addView(cover);
        cell.setTag(new Object[]{dp(size),cover,tt,ta});
        cell.setOnClickListener(click);
        pressReveal(cell);
        if(longClick!=null) cell.setOnLongClickListener(longClick);
        return cell;
    }
    LinearLayout songCard(Track t,int size,View.OnClickListener click){
        return squareCard(t.cover,t.title,t.artist,size,click,
            v->{ trackMenu(t); return true; });
    }
    // Kartu artis: avatar lingkaran + nama tengah, klik halaman artis.
    LinearLayout artistCard(String[] c,int size){
        LinearLayout cell=new LinearLayout(this);
        cell.setOrientation(LinearLayout.VERTICAL);
        cell.setGravity(Gravity.CENTER_HORIZONTAL);
        LinearLayout.LayoutParams clp=new LinearLayout.LayoutParams(dp(size),-2);
        clp.rightMargin=dp(12); cell.setLayoutParams(clp);
        int av=size-28;
        FrameLayout cover=circleBox(c[3],av);
        cell.addView(cover);
        TextView tt=tv(c[0],13,TEXT,true); tt.setSingleLine(true);
        tt.setEllipsize(TextUtils.TruncateAt.END); tt.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams tlp=new LinearLayout.LayoutParams(dp(size-8),-2);
        tlp.topMargin=dp(8); cell.addView(tt,tlp);
        if(!c[1].isEmpty()){
            TextView ta=tv(c[1],11,MUTED,false); ta.setSingleLine(true);
            ta.setEllipsize(TextUtils.TruncateAt.END); ta.setGravity(Gravity.CENTER);
            cell.addView(ta,new LinearLayout.LayoutParams(dp(size-8),-2)); }
        cell.setTag(new Object[]{dp(size),cover,tt,null});
        cell.setOnClickListener(v->openArtist(c[2],c[0],c[3]));
        pressReveal(cell);
        return cell;
    }
    void renderSections(List<Innertube.Section> secs,boolean home){
        // v44: seksi Home ikut toggle List/Card (pref "home_view",
        // dibaca ulang tiap renderHome supaya pilihan baru langsung
        // berlaku). List = baris bernomor, Card = grid multi-baris
        // kartu kotak 1:1; playlist/artis selalu grid vertikal
        // (addBrowseGrid, pola yang sama dengan halaman detail v26).
        // DILARANG lagi revealRow horizontal satu baris di Home
        // (bawahnya kosong = keluhan v26 di halaman detail).
        final boolean homeCardView=store.prefS("home_view","card")
            .equals("card");
        for(Innertube.Section s:secs){
            // di Home, lagu/artis tersembunyi dibuang sebelum header
            // digambar biar tidak ada seksi kosong yatim
            List<Track> songs=new ArrayList<>();
            for(Track t:s.songs)
                if(!filteredOut(t)&&!(home&&hiddenOut(t))) songs.add(t);
            if(!songs.isEmpty()){
                if(!s.title.isEmpty())
                    sectionHeader(s.title,"Putar semua",v->play(songs,0));
                if(homeCardView) addTrackGrid(content,songs);
                else addDetailRows(content,songs);
            }
            if(!s.playlists.isEmpty()){
                if(s.songs.isEmpty()&&!s.title.isEmpty()) sectionTitle(s.title);
                List<String[]> cards=new ArrayList<>();
                for(String[] c:s.playlists){
                    if(home&&c[2].startsWith("UC")
                            &&store.hiddenMapHasArtist(c[2])) continue;
                    if(cards.size()>=20) break;
                    cards.add(c);
                }
                if(!cards.isEmpty()) addBrowseGrid(content,cards);
            }
        }
    }
    void renderBrowse(){
        TextView h=tv("Browse",26,TEXT,true); h.setPadding(0,dp(6),0,dp(2));
        content.addView(h);
        content.addView(tv("Mood & genre dari YouTube Music",13,MUTED,false));
        if(categories==null){ TextView l=tv("Memuat kategori...",15,MUTED,false);
            l.setPadding(0,dp(24),0,0); content.addView(l);
            loadCategories(); return; }
        View gap=new View(this); gap.setLayoutParams(new LinearLayout.LayoutParams(1,dp(16)));
        content.addView(gap);
        int cols=getResources().getDisplayMetrics().widthPixels>dp(700)?4:2;
        for(int i=0;i<categories.size();i+=cols){
            LinearLayout row=new LinearLayout(this);
            for(int j=i;j<Math.min(categories.size(),i+cols);j++){
                Innertube.Category c=categories.get(j);
                int base=c.color!=0?c.color:CARD;
                int dark=Color.rgb(Color.red(base)/4,Color.green(base)/4,Color.blue(base)/4);
                int mid=Color.rgb(Color.red(base)/2,Color.green(base)/2,Color.blue(base)/2);
                FrameLayout cell=new FrameLayout(this);
                GradientDrawable g=new GradientDrawable(
                    GradientDrawable.Orientation.TL_BR,new int[]{mid,dark});
                g.setCornerRadius(dp(16)); cell.setBackground(g);
                clipRounded(cell,16);
                // v31 cover playlist asli full-bleed (lazy+cache persisten),
                // gradient kategori fallback jujur pas belum/gagal datang
                FocalImageView cimg=new FocalImageView(this); cimg.biasX=0.5f;
                cimg.setAlpha(0f);
                cell.addView(cimg,new FrameLayout.LayoutParams(-1,-1));
                String cachedCover=store.prefS("catcover_"+c.params.hashCode(),"");
                if(!cachedCover.isEmpty()){
                    loadCover(cachedCover,cimg); cimg.setAlpha(1f);
                } else {
                    final Innertube.Category fc=c;
                    catPool.submit(()->{ try{
                        String url=Innertube.categoryCover(fc.params,store.cookie());
                        if(!url.isEmpty()){
                            store.setPrefS("catcover_"+fc.params.hashCode(),url);
                            runOnUiThread(()->{ loadCover(url,cimg);
                                cimg.animate().alpha(1f).setDuration(240).setInterpolator(EASE_OUT).start(); });
                        }
                    }catch(Exception ignored){} });
                }
                // gradient warna kategori gelap bawah fade ke cover, no seam
                SmoothFade cfade=new SmoothFade(this,dark,false,0.15f,0.92f,0.35f,1f);
                cell.addView(cfade,new FrameLayout.LayoutParams(-1,-1));
                LinearLayout inner=new LinearLayout(this);
                inner.setOrientation(LinearLayout.VERTICAL);
                inner.setGravity(Gravity.BOTTOM|Gravity.START);
                inner.setPadding(dp(16),dp(14),dp(16),dp(14));
                FrameLayout chip=new FrameLayout(this);
                GradientDrawable chipBg=rounded(0x66000000,10);
                chip.setBackground(chipBg);
                chip.addView(icon(categoryIcon(c.title),0xE6FFFFFF,20),
                    new FrameLayout.LayoutParams(dp(20),dp(20),Gravity.CENTER));
                inner.addView(chip,new LinearLayout.LayoutParams(dp(36),dp(36)));
                TextView t=tv(c.title,16,0xFFFFFFFF,true);
                LinearLayout.LayoutParams tlp=new LinearLayout.LayoutParams(-1,-2);
                tlp.topMargin=dp(8); inner.addView(t,tlp);
                cell.addView(inner,new FrameLayout.LayoutParams(-1,-1));
                LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,dp(narrow()?150:128),1);
                lp.setMargins(0,0,j<i+cols-1?dp(12):0,dp(12));
                cell.setLayoutParams(lp);
                cell.setOnClickListener(v->openBrowse(
                    "FEmusic_moods_and_genres_category",c.params,c.title));
                pressReveal(cell);
                row.addView(cell);
            }
            content.addView(row);
        }
    }
    List<Track> pool(){
        List<Track> out=new ArrayList<>(); Set<String> seen=new HashSet<>();
        for(List<Track> l:store.playlists().values())
            for(Track t:l) if(seen.add(t.key())) out.add(t);
        for(Track t:store.downloads()) if(seen.add(t.key())) out.add(t);
        for(Track t:store.history()) if(seen.add(t.key())) out.add(t);
        if(homeSections!=null) for(Innertube.Section s:homeSections)
            for(Track t:s.songs) if(seen.add(t.key())) out.add(t);
        return out;
    }
    void renderLibrary(){
        TextView h=tv("Library",26,TEXT,true); h.setPadding(0,dp(6),0,dp(2));
        content.addView(h);
        content.addView(tv("Koleksi lu: lokal + akun YouTube",13,MUTED,false));
        View libGap=new View(this);
        libGap.setLayoutParams(new LinearLayout.LayoutParams(1,dp(14)));
        content.addView(libGap);
        LinearLayout chips=new LinearLayout(this);
        String[][] filters={{"Semua","layout"},{"Playlist","queue"},
            {"Album","album"},{"Artis","artist"},{"Podcast","podcast"},
            {"Di perangkat","folder"}};
        for(String[] ff:filters){ String f=ff[0];
            boolean active=libFilter.equals(f);
            LinearLayout b=pill(ff[1],f,active?SAND:PANEL,
                active?0xFF1A1206:TEXT,!active);
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-2,-2);
            lp.rightMargin=dp(8); chips.addView(b,lp);
            b.setOnClickListener(v->{ libFilter=f; render(); });
        }
        content.addView(plainRow(chips));
        if(libFilter.equals("Semua")||libFilter.equals("Playlist")){
            // Kartu Liked + Downloaded
            LinearLayout row=new LinearLayout(this);
            LinearLayout.LayoutParams rowLp=new LinearLayout.LayoutParams(-1,-2);
            rowLp.topMargin=dp(16); rowLp.bottomMargin=dp(4);
            row.setLayoutParams(rowLp);
            LinearLayout likedCard=libCard("heart_fill","Lagu Disukai",
                store.playlists().get("Lagu Disukai").size()+" lagu",v->
                    renderLocalPlaylist("Lagu Disukai",
                        store.playlists().get("Lagu Disukai"),
                        "Playlist lokal kamu"));
            LinearLayout.LayoutParams lcLp=new LinearLayout.LayoutParams(0,dp(104),1);
            lcLp.rightMargin=dp(12); // gap satu token, dulu nempel rapet
            row.addView(likedCard,lcLp);
            row.addView(libCard("download","Downloaded",store.downloads().size()+" lagu offline",v->
                    renderLocalPlaylist("Downloaded",store.downloads(),
                        "Lagu offline di perangkat ini")),
                new LinearLayout.LayoutParams(0,dp(104),1));
            content.addView(row);
            // v37: Lagu disukai + Riwayat putar dari AKUN YouTube
            // (seksi personal homeSections, server asli) — di atas
            // daftar playlist lokal. Server kosong = seksi tidak
            // tampil sama sekali, jangan karang baris kosong.
            if(store.cookie()!=null&&homeSections!=null)
                for(Innertube.Section sec:homeSections){
                    if(!isPersonalSection(sec.title)||sec.songs.isEmpty()) continue;
                    String ttl=sec.title.equals("Lagu disukai")
                        ?"Lagu disukai (akun YouTube)":"Riwayat putar (akun)";
                    final List<Track> full=new ArrayList<>(sec.songs);
                    sectionHeader(ttl,"Lihat semua",v->{
                        Route r=new Route("tracks",ttl,null,null,null,null);
                        r.tracks=full; navigate(r); });
                    addTrackRows(sec.songs.subList(0,
                        Math.min(5,sec.songs.size())));
                }
            // Terakhir diputar (riwayat asli) sebelum daftar playlist
            if(!store.history().isEmpty()){
                sectionTitle("Terakhir diputar");
                addTrackRows(store.history().subList(0,
                    Math.min(5,store.history().size())));
            }
            if(homeSections!=null) for(Innertube.Section sec:homeSections)
                if(sec.title.contains("Playlist YouTube Music")
                        &&!sec.playlists.isEmpty()){
                    sectionTitle("Playlist akun YouTube");
                    for(String[] c:sec.playlists) addPlaylistCard(c);
                }
            Map<String,List<Track>> pls=store.playlists();
            for(Map.Entry<String,List<Track>> e:pls.entrySet()){
                sectionTitle(e.getKey()+"  ·  "+e.getValue().size()+" lagu");
                if(e.getValue().isEmpty())
                    content.addView(tv("Kosong. Menu lagu → Tambah ke playlist.",14,MUTED,false));
                else addTrackRows(e.getValue());
            }
            boolean libEmpty=store.playlists().get("Lagu Disukai").isEmpty()
                &&store.downloads().isEmpty()&&store.history().isEmpty()
                &&store.playlists().size()<=1;
            if(libEmpty){
                LinearLayout empty=new LinearLayout(this);
                empty.setOrientation(LinearLayout.VERTICAL);
                empty.setGravity(Gravity.CENTER);
                empty.setPadding(dp(24),dp(28),dp(24),dp(8));
                ImageView wave=new ImageView(this);
                wave.setImageResource(logoWaveRes());
                empty.addView(wave,new LinearLayout.LayoutParams(dp(84),dp(84)));
                TextView et=tv("Koleksi lu masih kosong",16,TEXT,true);
                et.setGravity(Gravity.CENTER);
                LinearLayout.LayoutParams etlp=new LinearLayout.LayoutParams(-2,-2);
                etlp.topMargin=dp(14); empty.addView(et,etlp);
                TextView es=tv("Sukai lagu, download, atau bikin playlist baru",
                    13,MUTED,false); es.setGravity(Gravity.CENTER);
                LinearLayout.LayoutParams eslp=new LinearLayout.LayoutParams(-2,-2);
                eslp.topMargin=dp(6); empty.addView(es,eslp);
                content.addView(empty);
            }
            LinearLayout addRow=new LinearLayout(this);
            LinearLayout add=pill("plus","Playlist baru",PANEL,TURQ,true);
            add.setOnClickListener(v->createPlaylistDialog());
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-2,-2);
            lp.topMargin=dp(16); addRow.addView(add,lp);
            LinearLayout bld=pill("sparkles","Playlist Builder",PANEL,TURQ,true);
            bld.setOnClickListener(v->startBuilder());
            LinearLayout.LayoutParams blp=new LinearLayout.LayoutParams(-2,-2);
            blp.topMargin=dp(16); blp.leftMargin=dp(12); addRow.addView(bld,blp);
            content.addView(addRow);
        }
        if(libFilter.equals("Album")){
            Map<String,List<Track>> albums=new LinkedHashMap<>();
            for(Track t:pool()) if(!t.album.isEmpty()){
                if(!albums.containsKey(t.album)) albums.put(t.album,new ArrayList<>());
                albums.get(t.album).add(t); }
            if(albums.isEmpty()) content.addView(tv("Belum ada album di koleksi.",14,MUTED,false));
            for(Map.Entry<String,List<Track>> e:albums.entrySet()){
                sectionTitle(e.getKey());
                addTrackRows(e.getValue());
            }
        }
        if(libFilter.equals("Artis")){
            Map<String,List<Track>> artists=new LinkedHashMap<>();
            for(Track t:pool()) if(!t.artist.isEmpty()){
                String a=t.artist.split(",")[0].trim();
                if(!artists.containsKey(a)) artists.put(a,new ArrayList<>());
                artists.get(a).add(t); }
            if(artists.isEmpty()) content.addView(tv("Belum ada artis di koleksi.",14,MUTED,false));
            // lingkaran artis
            LinearLayout arow=new LinearLayout(this);
            for(Map.Entry<String,List<Track>> e:artists.entrySet()){
                LinearLayout cell=new LinearLayout(this);
                cell.setOrientation(LinearLayout.VERTICAL); cell.setGravity(Gravity.CENTER);
                cell.setPadding(dp(6),dp(6),dp(6),dp(6));
                TextView circle=tv(e.getKey().substring(0,1).toUpperCase(),24,SAND,true);
                circle.setGravity(Gravity.CENTER);
                GradientDrawable g=new GradientDrawable(); g.setShape(GradientDrawable.OVAL);
                g.setColor(CARD); circle.setBackground(g);
                cell.addView(circle,new LinearLayout.LayoutParams(dp(72),dp(72)));
                TextView name=tv(e.getKey(),12,TEXT,false); name.setSingleLine(true);
                name.setEllipsize(TextUtils.TruncateAt.END);
                name.setGravity(Gravity.CENTER);
                LinearLayout.LayoutParams nlp=new LinearLayout.LayoutParams(dp(84),-2);
                nlp.topMargin=dp(8); cell.addView(name,nlp);
                cell.setLayoutParams(new LinearLayout.LayoutParams(dp(96),-2));
                List<Track> songs=e.getValue(); String an=e.getKey();
                cell.setOnClickListener(v->{
                    String aid=songs.get(0).artistId;
                    if(aid!=null&&!aid.isEmpty()) openArtist(aid,an,songs.get(0).cover);
                    else { Route r=new Route("tracks",an,null,null,null,null);
                        r.tracks=new ArrayList<>(songs); navigate(r); } });
                arow.addView(cell);
            }
            content.addView(plainRow(arow));
            for(Map.Entry<String,List<Track>> e:artists.entrySet()){
                sectionTitle(e.getKey()); addTrackRows(e.getValue()); }
        }
        if(libFilter.equals("Podcast")){
            content.addView(tv("Memuat podcast populer...",14,MUTED,false));
            new Thread(()->{ try{
                List<String[]> pods=Innertube.podcastSearch("podcast indonesia");
                runOnUiThread(()->{ if(!tab.equals("Library")) return;
                    render(); sectionTitle("Podcast");
                    if(pods.isEmpty()) content.addView(tv("Podcast tidak ketemu.",14,MUTED,false));
                    for(String[] c:pods) addPlaylistCard(c); });
            }catch(Exception e){ setStatus("Podcast gagal: "+e.getMessage()); } }).start();
        }
        if(libFilter.equals("Di perangkat")) loadLocal();
    }
    LinearLayout libCard(String iconName,String title,String sub,View.OnClickListener click){
        LinearLayout card=new LinearLayout(this); card.setOrientation(LinearLayout.VERTICAL);
        card.setBackground(grad(PANEL,CARD,GradientDrawable.Orientation.TL_BR));
        card.setPadding(dp(18),dp(16),dp(18),dp(16));
        card.addView(icon(iconName,SAND,26));
        TextView t=tv(title,16,TEXT,true);
        LinearLayout.LayoutParams tlp=new LinearLayout.LayoutParams(-1,-2);
        tlp.topMargin=dp(10); card.addView(t,tlp);
        card.addView(tv(sub,13,MUTED,false));
        card.setOnClickListener(click); return card;
    }
    void addPlaylistCard(String[] card){
        LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
        row.setBackground(rounded(PANEL,16)); row.setPadding(dp(12),dp(12),dp(16),dp(12));
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);
        lp.bottomMargin=dp(10); row.setLayoutParams(lp);
        row.addView(coverBox(card[3],56,12));
        LinearLayout texts=new LinearLayout(this); texts.setOrientation(LinearLayout.VERTICAL);
        texts.setPadding(dp(14),0,0,0);
        TextView t=tv(card[0],15,TEXT,true); t.setSingleLine(true);
        t.setEllipsize(TextUtils.TruncateAt.END); texts.addView(t);
        TextView s2=tv(card[1],13,MUTED,false); s2.setSingleLine(true);
        s2.setEllipsize(TextUtils.TruncateAt.END); texts.addView(s2);
        row.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
        row.setOnClickListener(v->openBrowse(card[2],null,card[0],card[1],card[3]));
        content.addView(row);
    }
    void addTrackRows(List<Track> tracks){ addTrackRowsTo(content,tracks,false); }
    void addTrackRowsTo(LinearLayout parent,List<Track> tracks,boolean compact){
        for(int i=0;i<tracks.size();i++){
            final int idx=i; Track t=tracks.get(i);
            if(filteredOut(t)) continue;
            boolean playing=svc!=null&&svc.current()!=null
                &&svc.current().key().equals(t.key());
            LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
            row.setBackground(rounded(playing?CARD:PANEL,16));
            row.setPadding(dp(compact?8:10),dp(compact?7:10),dp(8),dp(compact?7:10));
            LinearLayout.LayoutParams rlp=new LinearLayout.LayoutParams(-1,-2);
            rlp.bottomMargin=dp(8); row.setLayoutParams(rlp);
            row.addView(coverBox(t.cover,compact?44:52,10));
            LinearLayout texts=new LinearLayout(this); texts.setOrientation(LinearLayout.VERTICAL);
            texts.setPadding(dp(14),0,dp(8),0);
            TextView title=tv(t.title,15,playing?SAND:TEXT,true); title.setSingleLine(true);
            title.setEllipsize(TextUtils.TruncateAt.END); texts.addView(title);
            String sub=t.artist+(t.durationSec>0?"  ·  "+fmt(t.durationSec):"")
                +(store.isDownloaded(t)?"  ·  offline":"");
            TextView artist=tv(sub,13,MUTED,false); artist.setSingleLine(true);
            artist.setEllipsize(TextUtils.TruncateAt.END); texts.addView(artist);
            row.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
            if(store.isDownloaded(t)) row.addView(icon("download",TURQ,18));
            LinearLayout menu=iconBtn("dots",MUTED,"Menu lagu");
            menu.setOnClickListener(v->trackMenu(t)); row.addView(menu);
            row.setOnClickListener(v->play(tracks,idx));
            parent.addView(row);
        }
    }
    void loadLocal(){
        String perm=Build.VERSION.SDK_INT>=33?Manifest.permission.READ_MEDIA_AUDIO
            :Manifest.permission.READ_EXTERNAL_STORAGE;
        if(checkSelfPermission(perm)!=PackageManager.PERMISSION_GRANTED){
            content.addView(tv("Oasis butuh izin baca audio buat file lokal.",15,TEXT,false));
            Button b=btn("Izinkan",SAND,0xFF1A1206);
            b.setOnClickListener(v->requestPermissions(new String[]{perm},7));
            content.addView(b); return;
        }
        List<Track> out=new ArrayList<>();
        Cursor c=getContentResolver().query(MediaStore.Audio.Media.EXTERNAL_CONTENT_URI,
            new String[]{MediaStore.Audio.Media._ID,MediaStore.Audio.Media.TITLE,
                MediaStore.Audio.Media.ARTIST,MediaStore.Audio.Media.ALBUM,
                MediaStore.Audio.Media.DURATION},
            MediaStore.Audio.Media.IS_MUSIC+"!=0",null,MediaStore.Audio.Media.TITLE+" ASC");
        if(c!=null){ while(c.moveToNext()&&out.size()<500){ Track t=new Track();
            t.title=c.getString(1); t.artist=c.getString(2); t.album=c.getString(3);
            t.durationSec=c.getLong(4)/1000;
            t.localUri=Uri.withAppendedPath(MediaStore.Audio.Media.EXTERNAL_CONTENT_URI,
                String.valueOf(c.getLong(0))).toString();
            out.add(t); } c.close(); }
        if(out.isEmpty()) content.addView(tv("Tidak ada file musik lokal ketemu.",15,MUTED,false));
        else addTrackRows(out);
    }
    public void onRequestPermissionsResult(int req,String[] perms,int[] grants){
        if(req==7) render(); }

    // menu dialog ikon+label satu set, pitch baris rata
    String menuIcon(String label){
        String t=label.toLowerCase();
        if(t.contains("radio")) return "radio";
        if(t.contains("berikutnya")||t.contains("sekarang")) return "step_forward";
        if(t.contains("antrean")&&t.contains("hapus")) return "trash";
        if(t.contains("antrean")) return "list_plus";
        if(t.contains("sukai")||t.contains("disukai")) return "heart";
        if(t.contains("playlist")) return "folder_plus";
        if(t.contains("share")) return "share";
        if(t.contains("artist")) return "artist";
        if(t.contains("album")) return "album";
        if(t.contains("lyric")) return "lyrics";
        if(t.contains("download")) return "download";
        if(t.contains("speed dial")) return "pin";
        if(t.contains("tidak tertarik")||t.contains("jangan tampilkan")
                ||t.contains("sembunyikan")) return "eye_off";
        if(t.contains("tampilkan lagi")) return "refresh";
        if(t.contains("details")) return "info";
        if(t.contains("menu lagu")) return "dots";
        if(t.contains("mati")) return "x";
        if(t.contains("akhir lagu")) return "music";
        if(t.contains("menit")) return "timer";
        if(t.contains("putar")) return "play";
        return "cast"; }
    ArrayAdapter<String> iconAdapter(final String[] items,final int selected){
        return new ArrayAdapter<String>(this,0,items){
            public View getView(int pos,View convert,ViewGroup parent){
                LinearLayout row=new LinearLayout(MainActivity.this);
                row.setGravity(Gravity.CENTER_VERTICAL);
                row.setPadding(dp(16),0,dp(16),0);
                ImageView iv=icon(menuIcon(items[pos]),
                    pos==selected?SAND:TURQ,22);
                LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(dp(22),dp(22));
                lp.rightMargin=dp(14); row.addView(iv,lp);
                row.addView(tv(items[pos],15,TEXT,false),
                    new LinearLayout.LayoutParams(0,-2,1));
                if(pos==selected) row.addView(icon("check",SAND,18));
                return row; } }; }
    // ---------- tidak tertarik / sembunyikan dari Home ----------
    void notInterested(final Track t){
        String[] opts=t.artist.trim().isEmpty()
            ?new String[]{"Sembunyikan lagu ini dari Home"}
            :new String[]{"Sembunyikan lagu ini dari Home",
                "Jangan tampilkan artis "+t.artist+" di Home"};
        dialog().setTrackHeader(t).setTitle("Tidak tertarik")
            .setAdapter(iconAdapter(opts,-1),(d,w)->{
                if(w==0){ store.hideTrack(t);
                    toast("Lagu disembunyikan dari Home"); }
                else { store.hideArtist(t);
                    toast(t.artist+" disembunyikan dari Home"); }
                if(tab.equals("Home")) render();
            }).show(); }
    // ---------- menu lagu ----------
    void trackMenu(Track t){
        List<String> items=new ArrayList<>(Arrays.asList(
            "Putar","Start radio","Putar berikutnya","Tambah ke antrean",
            store.isLiked(t)?"Hapus dari Lagu Disukai":"Sukai",
            "Tambah ke playlist","Share"));
        if(t.artistId!=null&&!t.artistId.isEmpty()) items.add("View artist");
        if(t.albumId!=null&&!t.albumId.isEmpty()) items.add("View album");
        items.add("Lihat lirik");
        if(t.videoId!=null&&!t.videoId.isEmpty()&&!store.isDownloaded(t)) items.add("Download");
        items.add(store.isPinned(t)?"Lepas dari speed dial":"Pin ke speed dial");
        if(store.isHiddenTrack(t)) items.add("Tampilkan lagi lagu ini di Home");
        else items.add("Tidak tertarik");
        if(store.isHiddenArtist(t)) items.add("Tampilkan lagi artis ini di Home");
        else if(!t.artist.trim().isEmpty()) items.add("Jangan tampilkan artis ini di Home");
        items.add("Details");
        String[] arr=items.toArray(new String[0]);
        dialog().setTrackHeader(t)
            .setAdapter(iconAdapter(arr,-1),(d,w)->{
                String a=arr[w];
                if(a.equals("Putar")) play(Arrays.asList(t),0);
                else if(a.contains("radio")) startRadio(t);
                else if(a.contains("berikutnya")){ if(svc!=null) svc.playNext(t);
                    toast("Diputar berikutnya"); }
                else if(a.contains("antrean")){ if(svc!=null) svc.addToQueue(t);
                    toast("Masuk antrean"); }
                else if(a.contains("Sukai")||a.contains("Lagu Disukai")){ boolean l=store.toggleLike(t);
                    toast(l?"Masuk Lagu Disukai":"Keluar dari Lagu Disukai"); refreshBar(); }
                else if(a.contains("playlist")) addToPlaylist(t);
                else if(a.contains("Share")) shareTrack(t);
                else if(a.contains("artist")) openArtist(t.artistId,t.artist,t.cover);
                else if(a.contains("album")) openBrowse(t.albumId,null,t.album,t.artist,t.cover);
                else if(a.contains("lirik")) lyricPreview(t);
                else if(a.contains("Download")) downloadTrack(t);
                else if(a.contains("speed dial")){ boolean p=store.togglePin(t);
                    toast(p?"Dipin ke speed dial":"Dilepas dari speed dial");
                    if(tab.equals("Home")) render(); }
                else if(a.equals("Tidak tertarik")) notInterested(t);
                else if(a.contains("Jangan tampilkan artis")){
                    store.hideArtist(t);
                    toast(t.artist+" disembunyikan dari Home");
                    if(tab.equals("Home")) render(); }
                else if(a.contains("Tampilkan lagi lagu")){
                    store.unhideTrack(t); toast("Lagu tampil lagi di Home");
                    if(tab.equals("Home")) render(); }
                else if(a.contains("Tampilkan lagi artis")){
                    store.unhideArtist(t); toast("Artis tampil lagi di Home");
                    if(tab.equals("Home")) render(); }
                else if(a.contains("Details")) trackDetails(t);
            }).show();
    }
    void addToPlaylist(Track t){
        Map<String,List<Track>> m=store.playlists();
        String[] names=m.keySet().toArray(new String[0]);
        dialog().setTitle("Tambah ke playlist")
            .setAdapter(iconAdapter(names,-1),(d,w)->{
                List<Track> l=m.get(names[w]);
                for(Track x:l) if(x.key().equals(t.key())){ toast("Sudah ada di "+names[w]); return; }
                l.add(t); store.savePlaylists(m); toast("Masuk "+names[w]);
            }).show();
    }
    void shareTrack(Track t){
        String text=t.title+" — "+t.artist
            +(t.videoId!=null&&!t.videoId.isEmpty()
                ?"\nhttps://music.youtube.com/watch?v="+t.videoId:"");
        Intent i=new Intent(Intent.ACTION_SEND).setType("text/plain")
            .putExtra(Intent.EXTRA_TEXT,text);
        startActivity(Intent.createChooser(i,"Share lagu"));
    }
    void trackDetails(Track t){
        String msg="Judul: "+t.title+"\nArtis: "+t.artist
            +(t.album.isEmpty()?"":"\nAlbum: "+t.album)
            +(t.durationSec>0?"\nDurasi: "+fmt(t.durationSec):"")
            +"\nSumber: "+(!t.localUri.isEmpty()?"File lokal / unduhan":"YouTube Music (streaming)")
            +(t.videoId.isEmpty()?"":"\nVideo ID: "+t.videoId)
            +"\nDisukai: "+(store.isLiked(t)?"ya":"tidak")
            +"\nOffline: "+(store.isDownloaded(t)?"ya":"tidak");
        dialog().setTitle("Details").setMessage(msg)
            .setPositiveButton("Tutup",null).show();
    }
    // Romanization audit v28: kemarin cuma buang diakritik (NFD),
    // aksara non-Latin (Hangul/Kana/Hanzi/Kiril/Arab) tidak berubah
    // sama sekali padahal labelnya menjanjikan Latin. Sekarang ICU
    // Any-Latin (Android 10+/API 29), di bawah itu fallback diakritik.
    android.icu.text.Transliterator romanizer=null;
    String romanize(String s){
        if(s==null||!store.pref("romanization",false)) return s;
        try{
            if(android.os.Build.VERSION.SDK_INT>=29){
                if(romanizer==null) romanizer=
                    android.icu.text.Transliterator.getInstance(
                        "Any-Latin; Latin-ASCII");
                return romanizer.transliterate(s); }
        }catch(Exception ignored){}
        return Normalizer.normalize(s,Normalizer.Form.NFD)
            .replaceAll("\\p{M}","");
    }
    int lyricRowH(){
        return store.pref("lyric_translate",false)
            &&shownTranslation!=null?80:56; }
    String lyricsHash(){
        StringBuilder sb=new StringBuilder();
        if(shownLyrics!=null) for(Lyrics.Line l:shownLyrics)
            sb.append(l.text).append('\n');
        return Integer.toHexString(sb.toString().hashCode()); }
    void refreshLyricHead(){
        if(lyricTransPill!=null){
            TextView lab=(TextView)lyricTransPill.getChildAt(2);
            lab.setText(store.pref("lyric_translate",false)
                ?store.prefS("lyric_translate_lang","Indonesia"):"Mati"); }
        if(lyricHeadStatus!=null){
            String st="";
            if(translationLoading) st="Menerjemahkan\u2026";
            else if(store.pref("lyric_translate",false)
                    &&shownTranslation!=null) st="Terjemahan aktif";
            lyricHeadStatus.setText(st); }
    }
    void maybeLoadTranslation(){
        if(svc==null||svc.current()==null||shownLyrics==null
                ||shownLyrics.isEmpty()) return;
        if(!store.pref("lyric_translate",false)){
            if(shownTranslation!=null){ shownTranslation=null;
                translationKey="";
                if(lyricAdapter!=null) lyricAdapter.notifyDataSetChanged(); }
            refreshLyricHead(); return; }
        final Track t=svc.current();
        final String langLabel=store.prefS("lyric_translate_lang","Indonesia");
        final String lang=Translate.codeFor(langLabel);
        final String hash=lyricsHash();
        final String key=t.key()+"|"+lang+"|"+hash;
        if(key.equals(translationKey)&&shownTranslation!=null){
            refreshLyricHead(); return; }
        List<String> cached=store.cachedTranslation(t,lang,hash);
        if(cached!=null&&cached.size()==shownLyrics.size()){
            shownTranslation=cached; translationKey=key;
            if(lyricAdapter!=null) lyricAdapter.notifyDataSetChanged();
            refreshLyricHead(); return; }
        if(translationLoading&&key.equals(translationKey)) return;
        translationKey=key; translationLoading=true; refreshLyricHead();
        final List<Lyrics.Line> linesRef=shownLyrics;
        List<String> texts=new ArrayList<>();
        for(Lyrics.Line l:linesRef) texts.add(l.text);
        new Thread(()->{
            try{
                Translate.Result r=Translate.translate(texts,lang);
                store.cacheTranslation(t,lang,hash,r.lines);
                runOnUiThread(()->{
                    translationLoading=false;
                    if(!key.equals(translationKey)||shownLyrics!=linesRef){
                        refreshLyricHead(); return; }
                    shownTranslation=r.lines;
                    if(lyricAdapter!=null)
                        lyricAdapter.notifyDataSetChanged();
                    if(activeLyric>=0) centerLyric(activeLyric,false);
                    refreshLyricHead();
                    if(r.sameLanguage) toast(
                        "Lirik sudah berbahasa "+langLabel); });
            }catch(Exception e){
                runOnUiThread(()->{
                    translationLoading=false; refreshLyricHead();
                    if(!key.equals(translationErrorKey)){
                        translationErrorKey=key;
                        toast("Terjemahan gagal: layanan tidak "
                            +"terjangkau, coba lagi nanti"); } });
            }
        }).start();
    }
    void showTranslatePicker(){
        LinearLayout box=new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        final OasisDialog[] ref=new OasisDialog[1];
        boolean on=store.pref("lyric_translate",false);
        String cur=store.prefS("lyric_translate_lang","Indonesia");
        List<String> opts=new ArrayList<>(); opts.add("Mati");
        for(String[] l:Translate.LANGS) opts.add(l[0]);
        for(String opt:opts){
            boolean active=opt.equals("Mati")?!on:(on&&opt.equals(cur));
            LinearLayout row=choiceRow(active);
            row.addView(choiceHead(opt,
                opt.equals("Mati")?"Lirik asli saja"
                    :"Terjemahkan lirik ke "+opt,active));
            row.setOnClickListener(v->{
                if(opt.equals("Mati")) store.setPref("lyric_translate",false);
                else{ store.setPref("lyric_translate",true);
                    store.setPrefS("lyric_translate_lang",opt); }
                shownTranslation=null; translationKey="";
                if(lyricAdapter!=null) lyricAdapter.notifyDataSetChanged();
                refreshLyricHead(); maybeLoadTranslation();
                if(ref[0]!=null) ref[0].dismiss(); });
            box.addView(row); }
        ref[0]=dialog().setTitle("Terjemahan lirik").setView(box);
        ref[0].show();
    }
    // Cari lirik manual v28: lirik kosong/salah -> panel judul/artis,
    // kandidat LRCLIB, pilih = mapping kesimpan per lagu.
    void showLyricSearch(final Track t){
        LinearLayout box=new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        EditText inTitle=lyricInput("Judul lagu",Lyrics.clean(t.title));
        EditText inArtist=lyricInput("Artis",
            t.artist.split(",")[0].trim());
        box.addView(inTitle);
        LinearLayout.LayoutParams alp=new LinearLayout.LayoutParams(-1,-2);
        alp.topMargin=dp(8); box.addView(inArtist,alp);
        LinearLayout btnRow=new LinearLayout(this);
        btnRow.setGravity(Gravity.CENTER_VERTICAL);
        LinearLayout.LayoutParams brlp=new LinearLayout.LayoutParams(-1,-2);
        brlp.topMargin=dp(12); box.addView(btnRow,brlp);
        LinearLayout cari=pill("search","Cari di LRCLIB",SAND,0xFF1A1206,false);
        btnRow.addView(cari);
        TextView st=tv("",13,MUTED,false);
        LinearLayout.LayoutParams stlp=new LinearLayout.LayoutParams(0,-2,1);
        stlp.leftMargin=dp(12); btnRow.addView(st,stlp);
        ScrollView scroll=new ScrollView(this);
        scroll.setVerticalScrollBarEnabled(false);
        LinearLayout results=new LinearLayout(this);
        results.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(results);
        LinearLayout.LayoutParams sclp=new LinearLayout.LayoutParams(-1,dp(300));
        sclp.topMargin=dp(12); box.addView(scroll,sclp);
        final OasisDialog[] ref=new OasisDialog[1];
        if(store.lyricMapping(t)>0){
            LinearLayout hapus=pill(null,"Hapus pilihan manual",PANEL,MUTED,true);
            LinearLayout.LayoutParams hlp=new LinearLayout.LayoutParams(-2,-2);
            hlp.topMargin=dp(10); box.addView(hapus,hlp);
            hapus.setOnClickListener(v->{
                store.setLyricMapping(t,0);
                shownTranslation=null; translationKey="";
                if(svc!=null&&svc.current()!=null
                        &&svc.current().key().equals(t.key())){
                    svc.lyrics=null; shownLyrics=null;
                    new Thread(()->{ Lyrics l=Lyrics.fetch(t);
                        runOnUiThread(()->{ svc.lyrics=l;
                            refreshNowPlaying(); }); }).start(); }
                toast("Pilihan manual dihapus, balik otomatis");
                if(ref[0]!=null) ref[0].dismiss(); }); }
        Runnable doSearch=()->{
            String qt=inTitle.getText().toString().trim();
            String qa=inArtist.getText().toString().trim();
            if(qt.isEmpty()){ st.setText("Isi judul dulu"); return; }
            st.setText("Mencari\u2026"); results.removeAllViews();
            new Thread(()->{
                try{
                    List<Lyrics.Candidate> cands=
                        Lyrics.searchCandidates(qt,qa);
                    runOnUiThread(()->{
                        if(cands.isEmpty()){
                            st.setText("Tidak ketemu di LRCLIB. "
                                +"Coba judul/artis lain."); return; }
                        st.setText(cands.size()+" kandidat, ketuk buat pakai");
                        for(Lyrics.Candidate c:cands){
                            LinearLayout row=new LinearLayout(this);
                            row.setOrientation(LinearLayout.VERTICAL);
                            row.setBackground(rounded(CARD,14));
                            row.setPadding(dp(14),dp(10),dp(14),dp(10));
                            LinearLayout.LayoutParams rlp=
                                new LinearLayout.LayoutParams(-1,-2);
                            rlp.bottomMargin=dp(8);
                            TextView h=tv(c.track+" \u2014 "+c.artist,
                                15,TEXT,true);
                            h.setMaxLines(1);
                            h.setEllipsize(TextUtils.TruncateAt.END);
                            row.addView(h);
                            String meta=(c.album.isEmpty()?"":c.album+" \u00b7 ")
                                +(c.duration>0?fmt(c.duration)+" \u00b7 ":"")
                                +(c.synced?"Sinkron":"Polos");
                            row.addView(tv(meta,12,TURQ,false));
                            TextView pv=tv(c.preview,12,MUTED,false);
                            pv.setMaxLines(2);
                            pv.setEllipsize(TextUtils.TruncateAt.END);
                            row.addView(pv);
                            row.setOnClickListener(v->{
                                store.setLyricMapping(t,c.id);
                                shownTranslation=null; translationKey="";
                                if(svc!=null&&svc.current()!=null
                                        &&svc.current().key().equals(t.key())){
                                    svc.lyrics=c.lyrics; shownLyrics=null;
                                    refreshNowPlaying(); }
                                toast("Lirik dipakai: "+c.track);
                                if(ref[0]!=null) ref[0].dismiss(); });
                            results.addView(row,rlp); }
                    });
                }catch(Exception e){
                    runOnUiThread(()->st.setText(
                        "Cari gagal: LRCLIB tidak terjangkau")); }
            }).start(); };
        cari.setOnClickListener(v->doSearch.run());
        inArtist.setOnEditorActionListener((v,a,e)->{
            doSearch.run(); return true; });
        ref[0]=dialog().setTitle("Cari lirik manual").setView(box)
            .setNegativeButton("Tutup",null);
        ref[0].show();
        doSearch.run();
    }
    EditText lyricInput(String hint,String value){
        EditText e=new EditText(this);
        e.setHint(hint); e.setText(value);
        e.setHintTextColor(MUTED); e.setTextColor(TEXT);
        e.setBackground(rounded(CARD,12)); e.setTextSize(14);
        e.setPadding(dp(14),dp(10),dp(14),dp(10)); e.setSingleLine(true);
        e.setImeOptions(android.view.inputmethod.EditorInfo.IME_ACTION_SEARCH);
        return e;
    }
    void lyricPreview(Track t){
        // v31: bukan popout polos kepotong. Lagu yang lagi jalan =
        // Now Playing fullscreen mode Lirik (center+middle, terjemahan,
        // search manual). Lagu lain = putar lalu fullscreen yang sama.
        store.setPrefS("np_mode","Lirik");
        if(svc!=null&&svc.current()!=null&&svc.current().key().equals(t.key())){
            if(nowPlaying!=null){ hideNowPlaying(); }
            showNowPlaying();
        } else { play(Arrays.asList(t),0); showNowPlaying(); }
    }
    void startRadio(Track t){
        if(t.videoId==null||t.videoId.isEmpty()){ toast("Radio butuh lagu streaming"); return; }
        setStatus("Memuat radio "+t.title+"...");
        new Thread(()->{ try{ List<Track> radio=Innertube.radio(t.videoId);
            runOnUiThread(()->{ status.setText("Radio "+t.title+" · "+radio.size()+" lagu");
                Route r=new Route("tracks",t.title+" Radio","Putar radio",
                    t.key(),null,null);
                r.tracks=radio; navigate(r); play(radio,0); });
        }catch(Exception e){ setStatus("Radio gagal: "+e.getMessage()); } }).start();
    }
    void downloadTrack(Track t){
        if(store.isDownloaded(t)){ toast("Sudah offline"); return; }
        setStatus("Mengunduh "+t.title+"...");
        new Thread(()->{ try{
            String q=store.prefS("quality_download","Tinggi");
            long keep=Innertube.maxBitrate;
            Innertube.maxBitrate=q.equals("Hemat")?64000:q.equals("Standar")?128000:0;
            Innertube.Stream s=Innertube.streamUrl(t.videoId);
            Innertube.maxBitrate=keep;
            File dir=new File(getFilesDir(),"downloads"); dir.mkdirs();
            String ext=s.mime.contains("mp4")?".m4a":".audio";
            File out=new File(dir,t.videoId+ext);
            // Range per chunk wajib (GET polos googlevideo = 403)
            long total=0; long a=0;
            FileOutputStream fos=new FileOutputStream(out);
            while(s.contentLength<=0||a<s.contentLength){
                long b=s.contentLength>0
                    ?Math.min(s.contentLength,a+262144)-1:a+262143;
                HttpURLConnection c=(HttpURLConnection)new URL(s.url).openConnection();
                c.setRequestProperty("User-Agent",s.ua!=null?s.ua:Innertube.UA);
                c.setRequestProperty("Range","bytes="+a+"-"+b);
                c.setConnectTimeout(10000); c.setReadTimeout(20000);
                int code=c.getResponseCode();
                if(code!=206&&!(code==200&&a==0))
                    throw new Exception("HTTP "+code);
                InputStream is=c.getInputStream();
                byte[] buf=new byte[65536]; int n; long got=0;
                while((n=is.read(buf))>0){ fos.write(buf,0,n); got+=n; }
                is.close(); c.disconnect();
                if(got==0) break;
                a+=got; total+=got;
                if(got<b-(a-got)+1) break; }
            fos.close();
            if(s.contentLength>0&&total!=s.contentLength)
                throw new Exception("unduhan tidak utuh");
            Track d=t.copy(); d.localUri=out.getAbsolutePath();
            if(s.durationSec>0) d.durationSec=s.durationSec;
            store.addDownload(d);
            final long kb=total/1024;
            runOnUiThread(()->{ status.setText("Offline: "+t.title+" ("+kb+" KB)");
                toast("Download selesai, bisa diputar offline"); });
        }catch(Exception e){ setStatus("Download belum berhasil, coba lagi ya."); } }).start();
    }
    void showCast(){
        MediaRouter router=(MediaRouter)getSystemService(MEDIA_ROUTER_SERVICE);
        List<String> names=new ArrayList<>(); List<MediaRouter.RouteInfo> routes=new ArrayList<>();
        int selectedRoute=-1;
        for(int i=0;i<router.getRouteCount();i++){
            MediaRouter.RouteInfo r=router.getRouteAt(i);
            if((r.getSupportedTypes()&MediaRouter.ROUTE_TYPE_LIVE_AUDIO)!=0){
                if(r==router.getSelectedRoute(MediaRouter.ROUTE_TYPE_LIVE_AUDIO))
                    selectedRoute=routes.size();
                routes.add(r);
                names.add(r.getName().toString()); }
        }
        if(names.isEmpty()) names.add("Tidak ada perangkat audio ketemu");
        dialog().setTitle("Cast / output audio")
            .setMessage("Perangkat yang kelihatan sistem. Transfer cast penuh "
                +"(Chromecast) belum bisa di Oasis — pilih route sistem di sini, "
                +"suara ikut route itu kalau didukung perangkat.")
            .setAdapter(iconAdapter(names.toArray(new String[0]),selectedRoute),(d,w)->{
                if(w<routes.size()){
                    router.selectRoute(MediaRouter.ROUTE_TYPE_LIVE_AUDIO,routes.get(w));
                    toast("Output: "+routes.get(w).getName()); } })
            .setNegativeButton("Tutup",null).show();
    }
    void showSleep(){
        if(svc==null) return;
        String[] opts={"Mati","Akhir lagu ini","15 menit","30 menit","45 menit","60 menit"};
        int sel=svc.sleepEndOfSong?1:svc.sleepMinutesSet==15?2
            :svc.sleepMinutesSet==30?3:svc.sleepMinutesSet==45?4
            :svc.sleepMinutesSet==60?5:0;
        dialog().setTitle("Sleep timer · sekarang "+svc.sleepLabel())
            .setAdapter(iconAdapter(opts,sel),(d,w)->{
                if(w==0) svc.clearSleep();
                else if(w==1) svc.setSleepEndOfSong();
                else svc.setSleepMinutes(new int[]{0,0,15,30,45,60}[w]);
                toast("Sleep timer: "+svc.sleepLabel()); }).show();
    }
    // ---------- queue drag reorder ----------
    void showQueue(){
        if(svc==null||svc.queue.isEmpty()){ toast("Antrean kosong"); return; }
        if(queuePanel!=null){ hideQueue(); return; }
        queuePanel=new LinearLayout(this); queuePanel.setOrientation(LinearLayout.VERTICAL);
        queuePanel.setBackground(grad(PANEL,BG,GradientDrawable.Orientation.TL_BR));
        queuePanel.setPadding(dp(24),dp(20),dp(24),dp(20));
        LinearLayout head=new LinearLayout(this); head.setGravity(Gravity.CENTER_VERTICAL);
        head.addView(tv("Up next",22,TEXT,true));
        View sp=new View(this); head.addView(sp,new LinearLayout.LayoutParams(0,1,1));
        LinearLayout clear=pill("trash","Clear",PANEL,TURQ,true);
        clear.setOnClickListener(v->{ svc.clearQueueUpcoming(); rebuildQueue(); });
        head.addView(clear);
        LinearLayout close=iconBtn("x",TEXT,"Tutup antrean");
        close.setOnClickListener(v->hideQueue());
        LinearLayout.LayoutParams clp=new LinearLayout.LayoutParams(dp(44),dp(44));
        clp.leftMargin=dp(8); head.addView(close,clp);
        queuePanel.addView(head);
        TextView hint=tv("Tahan gagang 6 titik kanan, seret buat urut ulang",13,MUTED,false);
        hint.setPadding(0,dp(4),0,dp(14)); queuePanel.addView(hint);
        ScrollView scroll=new ScrollView(this); scroll.setVerticalScrollBarEnabled(false);
        LinearLayout list=new LinearLayout(this); list.setOrientation(LinearLayout.VERTICAL);
        list.setTag("queuelist"); scroll.addView(list);
        queuePanel.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        // Popout melayang: backdrop redup klik luar = nutup, panel
        // rounded 24 inset rata, bukan layar penuh kotak.
        queueBackdrop=new FrameLayout(this);
        queueBackdrop.setBackgroundColor(0x99000000);
        queueBackdrop.setOnClickListener(v->hideQueue());
        queuePanel.setOnClickListener(v->{});
        GradientDrawable qbg=grad(PANEL,BG,GradientDrawable.Orientation.TL_BR);
        qbg.setCornerRadius(dp(24)); qbg.setStroke(dp(1),0x553ED6C5);
        queuePanel.setBackground(qbg);
        FrameLayout.LayoutParams qlp=new FrameLayout.LayoutParams(
            Math.min(dp(560),getResources().getDisplayMetrics().widthPixels-dp(48)),-1);
        qlp.gravity=Gravity.END; qlp.setMargins(dp(24),dp(24),dp(24),dp(24));
        queueBackdrop.addView(queuePanel,qlp);
        root.addView(queueBackdrop,new FrameLayout.LayoutParams(-1,-1));
        rebuildQueue();
    }
    void hideQueue(){ if(queueBackdrop!=null) root.removeView(queueBackdrop);
        queueBackdrop=null; queuePanel=null; }
    void rebuildQueue(){
        if(queuePanel==null||svc==null) return;
        LinearLayout list=(LinearLayout)queuePanel.findViewWithTag("queuelist");
        if(list==null) return;
        list.removeAllViews();
        for(int i=0;i<svc.queue.size();i++){
            final int idx=i; Track t=svc.queue.get(i);
            LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
            row.setPadding(dp(10),dp(10),dp(8),dp(10));
            row.setBackground(rounded(idx==svc.index?CARD:PANEL,16));
            LinearLayout.LayoutParams rlp=new LinearLayout.LayoutParams(-1,-2);
            rlp.bottomMargin=dp(8); row.setLayoutParams(rlp);
            row.addView(coverBox(t.cover,48,12));
            LinearLayout texts=new LinearLayout(this); texts.setOrientation(LinearLayout.VERTICAL);
            texts.setPadding(dp(10),0,dp(8),0);
            TextView tt=tv(t.title,14,idx==svc.index?SAND:TEXT,true);
            tt.setSingleLine(true); tt.setEllipsize(TextUtils.TruncateAt.END); texts.addView(tt);
            TextView ta=tv(t.artist+(t.durationSec>0?" · "+fmt(t.durationSec):""),12,MUTED,false);
            ta.setSingleLine(true); ta.setEllipsize(TextUtils.TruncateAt.END); texts.addView(ta);
            row.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
            LinearLayout menu=iconBtn("dots",MUTED,"Menu"); menu.setOnClickListener(v->{
                String[] opts={"Putar sekarang","Menu lagu","Hapus dari antrean"};
                dialog().setTitle(t.title).setAdapter(iconAdapter(opts,-1),(d,w)->{
                    if(w==0) play(svc.queue,idx);
                    else if(w==1) trackMenu(t);
                    else { svc.removeQueue(idx); rebuildQueue(); } }).show(); });
            row.addView(menu);
            LinearLayout handle=iconBtn("grip",MUTED,"Seret buat urut ulang");
            row.addView(handle);
            // drag generik v27: rebuildQueue HANYA sesudah jari lepas
            // (di callback), tidak di tengah gerakan.
            attachDragHandle(handle,row,list,(from,to)->{
                svc.moveQueue(from,to); rebuildQueue(); });
            row.setOnClickListener(v->play(svc.queue,idx));
            list.addView(row);
        }
    }

    // ---------- Now Playing fullscreen: cover kiri, lirik kanan ----------
    public class VinylView extends View {
        Bitmap bmp=null; float angle=0; boolean playing=false; long last=0;
        float speed=0; // derajat/detik, dihaluskan ke target pacing
        // Ripple beneran (v29, koreksi Mr Wan "cuma getar doang"):
        // tiap gelombang LAHIR di tepi vinyl, radiusnya membesar
        // monoton keluar sampai tepi wadah, opacity memudar sampai
        // hilang, lalu dibuang. Bukan ring permanen di radius tetap
        // yang cuma geser kecil lalu snap balik (itu getarnya).
        // Gelombang baru lahir mengikuti pacing lagu: tiap ketukan
        // BPM estimasi onset PCM; belum ada BPM, interval dari
        // energi RMS. Pause = tidak ada kelahiran baru, gelombang
        // yang sudah lahir menyelesaikan pudarnya lalu habis.
        class Ripple{
            long born; float lifeMs; float strength; float seed;
            Ripple(long b,float life,float s,float sd){
                born=b; lifeMs=life; strength=s; seed=sd; }
        }
        final java.util.ArrayDeque<Ripple> ripples=new java.util.ArrayDeque<>();
        long nextRippleAt=0; int rippleSeed=0;
        boolean hasRipples(){ return !ripples.isEmpty(); }
        VinylView(Context c){ super(c); }
        protected void onDraw(Canvas cv){
            super.onDraw(cv);
            long now=System.currentTimeMillis();
            // Pacing lagu: BPM estimasi onset PCM (60->30°/dtk,
            // 120->60, 180->90); belum ada BPM pakai energi RMS.
            // Pause: target 0, melambat halus berhenti di sudut akhir.
            float target=0; float bpm=0; float en=0;
            if(svc!=null&&svc.pcm!=null){ bpm=svc.pcm.bpm; en=svc.pcm.energy; }
            if(playing){
                target=bpm>=40?Math.max(24f,Math.min(96f,bpm*0.5f))
                    :36f+36f*en;
            }
            if(last>0){
                float dt=Math.min(0.1f,(now-last)/1000f);
                speed+=(target-speed)*Math.min(1f,dt*1.8f);
                if(!playing&&speed<0.5f) speed=0;
                angle=(angle+speed*dt)%360f;
            }
            last=now;
            float cx=getWidth()/2f, cy=getHeight()/2f;
            float r=Math.min(cx,cy)*0.72f;
            Paint p=new Paint(Paint.ANTI_ALIAS_FLAG);
            // Kelahiran gelombang ikut pacing: ada BPM = tiap
            // ketukan (60000/BPM ms), belum ada = interval energi
            // 900->600ms. Umur gelombang ~2,6 ketukan (min 1400,
            // maks 2600ms) biar sempat membesar sampai tepi wadah
            // dan memudar habis sebelum dibuang. Kekuatan dari
            // energi RMS nyata, dijepit biar lagu pelan tetap
            // kelihatan dan lagu keras tidak menyilaukan.
            if(playing&&now>=nextRippleAt){
                float beatMs=bpm>=40?60000f/Math.min(180f,bpm)
                    :900f-300f*Math.min(1f,en);
                float life=Math.max(1400f,Math.min(2600f,beatMs*2.6f));
                float strength=0.45f+0.55f*Math.min(1f,en*1.4f);
                ripples.addLast(new Ripple(now,life,strength,rippleSeed++*1.37f));
                while(ripples.size()>6) ripples.pollFirst();
                nextRippleAt=now+(long)beatMs;
            }
            if(!playing) nextRippleAt=0; // play lagi = gelombang lahir seketika
            // Gambar gelombang dari yang tertua: radius monoton
            // membesar tepi vinyl -> tepi wadah (ease-out halus),
            // alpha naik cepat di awal lalu memudar smoothstep
            // sampai 0 persis pas umur habis, stroke menipis.
            // Wobble organik TETAP per gelombang (seed), amplitudo
            // mengecil pas membesar — bentuknya tidak bergetar.
            float rMax=Math.min(cx,cy)-dp(3);
            java.util.Iterator<Ripple> it=ripples.iterator();
            while(it.hasNext()){
                Ripple rp=it.next();
                float age=(now-rp.born)/rp.lifeMs;
                if(age>=1f){ it.remove(); continue; }
                if(age<0f) continue;
                float ease=1f-(1f-age)*(1f-age);
                float rr=(r+dp(3))+(rMax-r-dp(3))*ease;
                float fadeIn=Math.min(1f,age/0.08f);
                float fadeOut=1f-age*age*(3f-2f*age); // smoothstep turun
                float alpha=150f*rp.strength*fadeIn*fadeOut;
                if(alpha<1f) continue;
                p.setStyle(Paint.Style.STROKE);
                p.setStrokeWidth((2.5f-1.5f*age)
                    *getResources().getDisplayMetrics().density);
                p.setColor(TURQ); p.setAlpha((int)alpha);
                float wobAmp=0.02f*(1f-age*0.6f);
                Path path=new Path();
                for(int a=0;a<=360;a+=6){
                    double rad=Math.toRadians(a);
                    float wob=1f+wobAmp*(float)Math.sin(rad*3+rp.seed)
                        +wobAmp*0.7f*(float)Math.sin(rad*5-rp.seed*1.3f);
                    float x=cx+(float)Math.cos(rad)*rr*wob;
                    float y=cy+(float)Math.sin(rad)*rr*wob;
                    if(a==0) path.moveTo(x,y); else path.lineTo(x,y);
                }
                path.close(); cv.drawPath(path,p);
            }
            p.setAlpha(255);
            // vinyl: cover lingkaran berputar
            cv.save();
            Path clip=new Path(); clip.addCircle(cx,cy,r,Path.Direction.CW);
            cv.clipPath(clip);
            p.setStyle(Paint.Style.FILL); p.setColor(CARD);
            cv.drawCircle(cx,cy,r,p);
            if(bmp!=null){
                cv.save(); cv.rotate(angle,cx,cy);
                RectF dst=new RectF(cx-r,cy-r,cx+r,cy+r);
                cv.drawBitmap(bmp,null,dst,new Paint(Paint.FILTER_BITMAP_FLAG));
                cv.restore();
            }
            cv.restore();
            p.setStyle(Paint.Style.STROKE); p.setStrokeWidth(dp(2)); p.setColor(TURQ);
            cv.drawCircle(cx,cy,r,p);
            // titik pasir orbit + lubang tengah
            double rad=Math.toRadians(angle-90);
            p.setStyle(Paint.Style.FILL); p.setColor(SAND);
            cv.drawCircle(cx+(float)Math.cos(rad)*r*0.82f,
                cy+(float)Math.sin(rad)*r*0.82f,dp(6),p);
            p.setColor(BG); cv.drawCircle(cx,cy,dp(14),p);
            p.setColor(SAND); cv.drawCircle(cx,cy,dp(5),p);
            // Vinyl/ripple redraw sendiri ~60fps (16ms) hanya pas
            // bergerak; tick utama 100/500ms buat seek/status saja.
            // Dulu vinyl ikut tick 50ms = 20fps, putaran patah-patah.
            if(isAttachedToWindow()&&(playing||speed>0.5f||hasRipples()))
                postInvalidateDelayed(16);
        }
    }
    void showNowPlaying(){
        if(svc==null||svc.current()==null){ toast("Belum ada lagu"); return; }
        if(nowPlaying!=null) return;
        boolean wide=getResources().getDisplayMetrics().widthPixels
            >getResources().getDisplayMetrics().heightPixels;
        // v31 mode tampilan lirik HP: Both/Cover/Lirik via DROPDOWN
        // (bukan pill), persisten np_mode. Landscape Both = split
        // kayak tablet; dropdown tetap override Cover/Lirik saja.
        final String npMode=store.prefS("np_mode","Both");
        // Video = layout Both (vinyl+lirik) + MV samar di belakang.
        final boolean videoMode=npMode.equals("Video");
        final boolean showCover=!npMode.equals("Lirik");
        final boolean showLyric=!npMode.equals("Cover");
        nowPlaying=new LinearLayout(this);
        nowPlaying.setOrientation(wide&&showCover&&showLyric
            ?LinearLayout.HORIZONTAL:LinearLayout.VERTICAL);
        if(videoMode) nowPlaying.setBackgroundColor(Color.TRANSPARENT);
        else nowPlaying.setBackground(grad(PANEL,BG,GradientDrawable.Orientation.TL_BR));
        nowPlaying.setPadding(dp(24),dp(24),dp(24),dp(24));
        LinearLayout left=new LinearLayout(this); left.setOrientation(LinearLayout.VERTICAL);
        left.setGravity(Gravity.CENTER_HORIZONTAL);
        LinearLayout topRow=new LinearLayout(this); topRow.setGravity(Gravity.CENTER_VERTICAL);
        LinearLayout close=iconBtn("x",TEXT,"Tutup");
        close.setOnClickListener(v->hideNowPlaying()); topRow.addView(close);
        LinearLayout modeDrop=dropdown(npMode,
            new String[]{"Both","Cover","Lirik","Video"},choice->{
                store.setPrefS("np_mode",choice);
                hideNowPlaying(); showNowPlaying(); });
        LinearLayout.LayoutParams mdlp=new LinearLayout.LayoutParams(-2,-2);
        mdlp.leftMargin=dp(8); topRow.addView(modeDrop,mdlp);
        if(npMode.equals("Cover")||npMode.equals("Lirik")){
            // dots stadium posisi Cover/Lirik (geometri v18)
            LinearLayout dots=new LinearLayout(this);
            dots.setGravity(Gravity.CENTER_VERTICAL);
            for(String m:new String[]{"Cover","Lirik"}){
                View dot=new View(this);
                GradientDrawable dg=new GradientDrawable();
                dg.setShape(GradientDrawable.RECTANGLE);
                dg.setCornerRadius(dp(4));
                dg.setColor(m.equals(npMode)?SAND:0x668FB3B8);
                dot.setBackground(dg);
                LinearLayout.LayoutParams dlp=new LinearLayout.LayoutParams(
                    dp(m.equals(npMode)?24:8),dp(8));
                dlp.leftMargin=dp(8); dots.addView(dot,dlp);
            }
            topRow.addView(dots);
        }
        View sp=new View(this); topRow.addView(sp,new LinearLayout.LayoutParams(0,1,1));
        LinearLayout cast=iconBtn("cast",MUTED,"Output audio");
        cast.setOnClickListener(v->showCast()); topRow.addView(cast);
        LinearLayout menu=iconBtn("dots",MUTED,"Menu lagu");
        menu.setOnClickListener(v->{ if(svc.current()!=null) trackMenu(svc.current()); });
        topRow.addView(menu);
        left.addView(topRow,new LinearLayout.LayoutParams(-1,-2));
        vinyl=new VinylView(this);
        // Ukuran vinyl dari ruang nyata: sisa tinggi sesudah topRow,
        // judul/artis, seek, kontrol, tools + gap token 16/8.
        int hDp=(int)(getResources().getDisplayMetrics().heightPixels
            /getResources().getDisplayMetrics().density);
        int vsDp=wide?Math.max(200,Math.min(340,hDp-372))
            :npMode.equals("Cover")
                ?Math.max(220,Math.min(330,widthDp()-72))
                :Math.max(150,Math.min(210,Math.min(widthDp()-120,hDp/4)));
        LinearLayout.LayoutParams vlp=new LinearLayout.LayoutParams(dp(vsDp),dp(vsDp));
        vlp.topMargin=dp(8); left.addView(vinyl,vlp);
        TextView title=tv("",22,TEXT,true); title.setGravity(Gravity.CENTER); title.setTag("nptitle");
        title.setMaxLines(1); title.setEllipsize(android.text.TextUtils.TruncateAt.END);
        TextView artist=tv("",15,MUTED,false); artist.setGravity(Gravity.CENTER); artist.setTag("npartist");
        artist.setMaxLines(1); artist.setEllipsize(android.text.TextUtils.TruncateAt.END);
        LinearLayout.LayoutParams tlp=new LinearLayout.LayoutParams(-1,-2);
        tlp.topMargin=dp(16); left.addView(title,tlp);
        LinearLayout.LayoutParams alp=new LinearLayout.LayoutParams(-1,-2);
        alp.topMargin=dp(4); left.addView(artist,alp);
        LinearLayout seekRow=new LinearLayout(this); seekRow.setGravity(Gravity.CENTER_VERTICAL);
        npSeek=new SeekView(); npSeek.style=timelineStyle();
        npPos=tv("0:00",13,MUTED,false);
        seekRow.addView(npPos,new LinearLayout.LayoutParams(dp(40),-2));
        seekRow.addView(npSeek,new LinearLayout.LayoutParams(0,dp(44),1));
        npDur=tv("0:00",13,MUTED,false); npDur.setGravity(Gravity.END);
        seekRow.addView(npDur,new LinearLayout.LayoutParams(dp(40),-2));
        LinearLayout.LayoutParams slp=new LinearLayout.LayoutParams(-1,dp(48));
        slp.topMargin=dp(16); left.addView(seekRow,slp);
        LinearLayout controls=new LinearLayout(this); controls.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams clp=new LinearLayout.LayoutParams(-1,-2);
        clp.topMargin=dp(8);
        LinearLayout shuffle=iconBtn("shuffle",svc.shuffle?TURQ:MUTED,"Acak");
        shuffle.setOnClickListener(v->{ svc.shuffle=!svc.shuffle;
            store.setPref("shuffle",svc.shuffle);
            setIcon(shuffle,"shuffle",svc.shuffle?TURQ:MUTED);
            toast("Shuffle "+(svc.shuffle?"nyala":"mati")); });
        controls.addView(shuffle);
        LinearLayout prev=iconBtn("skip_back",TEXT,"Sebelumnya");
        prev.setOnClickListener(v->svc.prev()); controls.addView(prev);
        FrameLayout playWrap=new FrameLayout(this);
        GradientDrawable circ=new GradientDrawable();
        circ.setShape(GradientDrawable.OVAL); circ.setColor(SAND);
        playWrap.setBackground(circ); playWrap.setContentDescription("Putar / jeda");
        npPlay=icon(svc.playing?"pause":"play",0xFF1A1206,28);
        playWrap.addView(npPlay,new FrameLayout.LayoutParams(dp(28),dp(28),Gravity.CENTER));
        LinearLayout.LayoutParams pwp=new LinearLayout.LayoutParams(dp(64),dp(64));
        pwp.leftMargin=dp(4); pwp.rightMargin=dp(4);
        controls.addView(playWrap,pwp);
        playWrap.setOnClickListener(v->svc.toggle());
        LinearLayout next=iconBtn("skip_forward",TEXT,"Berikutnya");
        next.setOnClickListener(v->svc.next()); controls.addView(next);
        LinearLayout repeat=iconBtn(repeatIcon(),svc.repeat>0?TURQ:MUTED,"Ulang");
        npRepeat=repeat;
        repeat.setOnClickListener(v->{ svc.repeat=(svc.repeat+1)%3;
            store.setPrefI("repeat",svc.repeat);
            updateRepeatIcons();
            toast("Repeat "+new String[]{"mati","semua","satu lagu"}[svc.repeat]); });
        controls.addView(repeat);
        left.addView(controls,clp);
        LinearLayout tools=new LinearLayout(this); tools.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams tolp=new LinearLayout.LayoutParams(-1,-2);
        tolp.topMargin=dp(8);
        boolean liked0=store.isLiked(svc.current());
        LinearLayout heart=toolBtn(liked0?"heart_fill":"heart",
            liked0?SAND:MUTED,"Sukai");
        heart.setOnClickListener(v->{ boolean l=store.toggleLike(svc.current());
            setIcon(heart,l?"heart_fill":"heart",l?SAND:MUTED); refreshBar(); });
        tools.addView(heart);
        LinearLayout queue=toolBtn("queue",MUTED,"Antrean");
        queue.setOnClickListener(v->showQueue()); tools.addView(queue);
        LinearLayout sleep=toolBtn("sleep",MUTED,"Sleep");
        sleep.setOnClickListener(v->showSleep()); tools.addView(sleep);
        LinearLayout radio=toolBtn("radio",MUTED,"Radio");
        radio.setOnClickListener(v->startRadio(svc.current())); tools.addView(radio);
        left.addView(tools,tolp);
        if(!showCover){
            vinyl.setVisibility(View.GONE);
            title.setVisibility(View.GONE);
            artist.setVisibility(View.GONE);
            tools.setVisibility(View.GONE);
        }
        for(int i=0;i<controls.getChildCount();i++){
            View c=controls.getChildAt(i);
            if(c!=playWrap) c.setLayoutParams(
                new LinearLayout.LayoutParams(dp(48),dp(48))); }
        // Lirik portrait: lirik fullscreen di atas, kontrol di bawah.
        // Cover: panel lirik dibuang total. Both portrait: cover atas
        // kartu lirik bawah. Landscape Both: split kiri/kanan.
        if(showCover) nowPlaying.addView(left,wide&&showLyric
            ?new LinearLayout.LayoutParams(0,-1,1)
            :new LinearLayout.LayoutParams(-1,wide?-1:-2));
        LinearLayout right=new LinearLayout(this); right.setOrientation(LinearLayout.VERTICAL);
        right.setBackground(rounded(videoMode?0xB804141B:PANEL,20));
        right.setPadding(dp(20),dp(18),dp(20),dp(18));
        LinearLayout.LayoutParams rlp=wide&&showCover
            ?new LinearLayout.LayoutParams(0,-1,1)
            :new LinearLayout.LayoutParams(-1,0,1);
        if(wide&&showCover) rlp.leftMargin=dp(20);
        else if(showCover) rlp.topMargin=dp(16);
        LinearLayout lyricHead=new LinearLayout(this);
        lyricHead.setGravity(Gravity.CENTER_VERTICAL);
        lyricHead.addView(tv("Lirik",17,TEXT,true));
        lyricHeadStatus=tv("",12,MUTED,false);
        LinearLayout.LayoutParams hslp=new LinearLayout.LayoutParams(0,-2,1);
        hslp.leftMargin=dp(10); lyricHead.addView(lyricHeadStatus,hslp);
        lyricTransPill=pill("languages",
            store.pref("lyric_translate",false)
                ?store.prefS("lyric_translate_lang","Indonesia"):"Mati",
            CARD,TURQ,true);
        lyricTransPill.setPadding(dp(12),dp(6),dp(12),dp(6));
        lyricTransPill.setContentDescription("Terjemahan lirik");
        lyricTransPill.setOnClickListener(v->showTranslatePicker());
        lyricHead.addView(lyricTransPill);
        LinearLayout romanBtn=iconBtn("type",
            store.pref("romanization",false)?TURQ:MUTED,"Romanization");
        romanBtn.setOnClickListener(v->{
            boolean on=!store.pref("romanization",false);
            store.setPref("romanization",on);
            setIcon(romanBtn,"type",on?TURQ:MUTED);
            if(lyricAdapter!=null) lyricAdapter.notifyDataSetChanged();
            toast("Romanization "+(on?"nyala":"mati")); });
        lyricHead.addView(romanBtn);
        LinearLayout lyricSearchBtn=iconBtn("search",MUTED,"Cari lirik manual");
        lyricSearchBtn.setOnClickListener(v->{
            if(svc.current()!=null) showLyricSearch(svc.current()); });
        lyricHead.addView(lyricSearchBtn);
        right.addView(lyricHead);
        FrameLayout lyricWrap=new FrameLayout(this);
        lyricList=new ListView(this); lyricList.setDivider(null);
        lyricList.setBackgroundColor(Color.TRANSPARENT);
        lyricList.setVerticalScrollBarEnabled(false);
        lyricList.setClipToPadding(false);
        // Padding atas/bawah setengah tinggi list: baris pertama dan
        // terakhir pun bisa tepat di tengah vertikal (center+middle),
        // bukan nempel atas/bawah. Tinggi diatur pas layout.
        // Dulu spacer header/footer (View polos) — spacer itu yang
        // nyasar jadi convertView dan meledakkan getView (crash
        // ClassCastException 0.1.44, MainActivity$14 baris 4463).
        // Padding tidak punya view, jadi tidak bisa nyasar.
        lyricList.addOnLayoutChangeListener((v,a,b,c,d,e,f,g,h)->{
            int spH=Math.max(0,(lyricList.getHeight()-dp(lyricRowH()))/2);
            if(lyricList.getPaddingTop()!=spH
                    ||lyricList.getPaddingBottom()!=spH){
                lyricList.setPadding(0,spH,0,spH);
                if(activeLyric>=0) centerLyric(activeLyric,false);
            } });
        lyricWrap.addView(lyricList,new FrameLayout.LayoutParams(-1,-1));
        lyricEmpty=new LinearLayout(this);
        lyricEmpty.setOrientation(LinearLayout.VERTICAL);
        lyricEmpty.setGravity(Gravity.CENTER);
        TextView leText=tv("Lirik belum ada buat lagu ini",15,MUTED,false);
        leText.setGravity(Gravity.CENTER); lyricEmpty.addView(leText);
        TextView leSub=tv("Cari manual di LRCLIB pakai judul/artis lain",
            13,MUTED,false);
        leSub.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams leslp=new LinearLayout.LayoutParams(-2,-2);
        leslp.topMargin=dp(6); lyricEmpty.addView(leSub,leslp);
        LinearLayout leBtn=pill("search","Cari lirik manual",SAND,0xFF1A1206,false);
        LinearLayout.LayoutParams leblp=new LinearLayout.LayoutParams(-2,-2);
        leblp.topMargin=dp(16); lyricEmpty.addView(leBtn,leblp);
        leBtn.setOnClickListener(v->{
            if(svc.current()!=null) showLyricSearch(svc.current()); });
        lyricWrap.addView(lyricEmpty,new FrameLayout.LayoutParams(-1,-1));
        right.addView(lyricWrap,new LinearLayout.LayoutParams(-1,0,1));
        if(showLyric) nowPlaying.addView(right,rlp);
        if(!showCover){
            // dropdown/close tetap di ATAS lirik, seek+kontrol di bawah
            left.removeView(topRow);
            right.addView(topRow,0,new LinearLayout.LayoutParams(-1,-2));
            nowPlaying.addView(left,new LinearLayout.LayoutParams(-1,-2));
        }
        // Swipe kiri-kanan pindah Cover<->Lirik (satu-satu), Both
        // swipe kiri = Lirik, kanan = Cover. Pasang di vinyl + panel
        // lirik; ListView tetap scroll vertikal (ambang horizontal).
        View.OnTouchListener swipe=new View.OnTouchListener(){
            float downX=0,downY=0;
            public boolean onTouch(View v,MotionEvent e){
                if(e.getAction()==MotionEvent.ACTION_DOWN){
                    downX=e.getX(); downY=e.getY(); return false; }
                if(e.getAction()==MotionEvent.ACTION_UP){
                    float dx=e.getX()-downX, dy=e.getY()-downY;
                    if(Math.abs(dx)>dp(72)&&Math.abs(dx)>Math.abs(dy)*1.6f){
                        String next=dx<0?"Lirik":"Cover";
                        if(!next.equals(npMode)){
                            store.setPrefS("np_mode",next);
                            hideNowPlaying(); showNowPlaying();
                            return true;
                        }
                    }
                }
                return false; } };
        vinyl.setOnTouchListener(swipe);
        right.setOnTouchListener(swipe);
        lyricHead.setOnTouchListener(swipe);
        if(videoMode){
            npWrap=new FrameLayout(this);
            npWrap.setBackground(grad(PANEL,BG,GradientDrawable.Orientation.TL_BR));
            npVideo=new TextureView(this);
            npVideo.setAlpha(0.38f); // samar: lirik/vinyl tetap depan
            if(Build.VERSION.SDK_INT>=31)
                npVideo.setRenderEffect(android.graphics.RenderEffect
                    .createBlurEffect(28f,28f,Shader.TileMode.CLAMP));
            npWrap.addView(npVideo,new FrameLayout.LayoutParams(-1,-1));
            View dim=new View(this);
            dim.setBackground(new GradientDrawable(
                GradientDrawable.Orientation.TL_BR,
                new int[]{0x9904141B,0xCC01090C}));
            npWrap.addView(dim,new FrameLayout.LayoutParams(-1,-1));
            videoStatus=tv("",12,MUTED,false);
            videoStatus.setGravity(Gravity.CENTER);
            FrameLayout.LayoutParams vslp=new FrameLayout.LayoutParams(-1,-2,
                Gravity.BOTTOM|Gravity.CENTER_HORIZONTAL);
            vslp.bottomMargin=dp(6);
            npWrap.addView(videoStatus,vslp);
            npWrap.addView(nowPlaying,new FrameLayout.LayoutParams(-1,-1));
            root.addView(npWrap,new FrameLayout.LayoutParams(-1,-1));
            startVideoBg();
        } else {
            root.addView(nowPlaying,new FrameLayout.LayoutParams(-1,-1));
        }
        shownLyrics=null; activeLyric=-1; lyricAdapter=null;
        refreshNowPlaying();
    }
    void stopVideoBg(){ videoGen++;
        if(videoEngine!=null){ videoEngine.release(); videoEngine=null; }
        videoForKey=""; }
    // Cari MV resmi ketat + stream AVC, putar samar di belakang.
    // Nggak ketemu/gagal = status jujur, layout lyric+vinyl tetap.
    void startVideoBg(){
        if(svc==null||svc.current()==null||npVideo==null) return;
        final Track song=svc.current();
        final String key=song.key();
        if(key.equals(videoForKey)&&videoEngine!=null) return;
        stopVideoBg();
        final int g=++videoGen; videoForKey=key;
        if(videoStatus!=null) videoStatus.setText("Nyari MV resmi\u2026");
        final int maxH=store.prefS("video_quality","720p").equals("480p")?480:720;
        new Thread(()->{
            try{
                Track mv=Innertube.findMusicVideo(song);
                if(g!=videoGen) return;
                if(mv==null){ runOnUiThread(()->{
                    if(g==videoGen&&videoStatus!=null)
                        videoStatus.setText("MV resmi nggak ketemu buat lagu ini");
                }); return; }
                Innertube.Stream st=Innertube.videoStream(mv.videoId,maxH);
                if(g!=videoGen) return;
                runOnUiThread(()->{
                    if(g!=videoGen||npVideo==null) return;
                    if(videoStatus!=null) videoStatus.setText(
                        "MV: "+mv.title+" \u00b7 "+st.height+"p");
                    Runnable begin=()->{
                        if(g!=videoGen||npVideo==null
                                ||!npVideo.isAvailable()) return;
                        // Cover-crop 16:9 ke seluruh layar.
                        float vw=st.width>0?st.width:1280;
                        float vh=st.height>0?st.height:720;
                        float scale=Math.max(npVideo.getWidth()/vw,
                            npVideo.getHeight()/vh);
                        Matrix m=new Matrix();
                        m.setScale(vw*scale/npVideo.getWidth(),
                            vh*scale/npVideo.getHeight(),
                            npVideo.getWidth()/2f,npVideo.getHeight()/2f);
                        npVideo.setTransform(m);
                        VideoEngine eng=new VideoEngine();
                        videoEngine=eng;
                        Map<String,String> hdrs=new LinkedHashMap<>();
                        hdrs.put("User-Agent",st.ua);
                        eng.start(st.url,hdrs,st.contentLength,
                            new Surface(npVideo.getSurfaceTexture()),
                            new VideoEngine.Clock(){
                                public long positionMs(){
                                    return svc!=null?svc.position():0; }
                                public boolean playing(){
                                    return svc!=null&&svc.playing; } },
                            new VideoEngine.Cb(){
                                public void onFirstFrame(){}
                                public void onError(String msg){
                                    runOnUiThread(()->{
                                        if(g==videoGen&&videoStatus!=null)
                                            videoStatus.setText(
                                                "MV gagal diputar di perangkat ini");
                                    }); } });
                    };
                    if(npVideo.isAvailable()&&npVideo.getWidth()>0) begin.run();
                    else npVideo.setSurfaceTextureListener(
                        new TextureView.SurfaceTextureListener(){
                            public void onSurfaceTextureAvailable(
                                    SurfaceTexture sf,int w,int h){ begin.run(); }
                            public void onSurfaceTextureSizeChanged(
                                    SurfaceTexture sf,int w,int h){}
                            public boolean onSurfaceTextureDestroyed(
                                    SurfaceTexture sf){ stopVideoBg(); return true; }
                            public void onSurfaceTextureUpdated(
                                    SurfaceTexture sf){} });
                });
            }catch(Exception e){
                runOnUiThread(()->{
                    if(g==videoGen&&videoStatus!=null)
                        videoStatus.setText("MV gagal dimuat, coba lagi nanti");
                }); }
        }).start();
    }
    void hideNowPlaying(){ stopVideoBg();
        if(npWrap!=null){ root.removeView(npWrap); npWrap=null;
            npVideo=null; videoStatus=null; }
        if(nowPlaying!=null){ root.removeView(nowPlaying);
        nowPlaying=null; lyricList=null; shownLyrics=null; lyricAdapter=null;
        vinyl=null; npSeek=null;
        npPos=null; npDur=null; lyricEmpty=null;
        lyricHeadStatus=null; lyricTransPill=null;
        shownTranslation=null; translationKey=""; } }
    public void onBackPressed(){
        if(queuePanel!=null) hideQueue();
        else if(nowPlaying!=null) hideNowPlaying();
        else if(goBack()){ /* history page dulu */ }
        else super.onBackPressed(); }
    void refreshNowPlaying(){
        if(nowPlaying==null||svc==null||svc.current()==null) return;
        Track t=svc.current();
        if(npVideo!=null&&!t.key().equals(videoForKey)) startVideoBg();
        ((TextView)nowPlaying.findViewWithTag("nptitle")).setText(t.title);
        TextView npArtist=(TextView)nowPlaying.findViewWithTag("npartist");
        npArtist.setText(t.artist);
        if(t.artistId!=null&&!t.artistId.isEmpty())
            npArtist.setOnClickListener(v->{ hideNowPlaying();
                openArtist(t.artistId,t.artist,t.cover); });
        if(vinyl!=null) loadCoverBitmap(t.cover,b->{ if(vinyl!=null){ vinyl.bmp=b; vinyl.invalidate(); } });
        if(svc.lyrics!=null&&svc.lyrics.lines!=shownLyrics){
            shownLyrics=svc.lyrics.lines; activeLyric=-1;
            ArrayAdapter<Lyrics.Line> adapter=new ArrayAdapter<Lyrics.Line>(this,0,shownLyrics){
                public View getView(int pos,View convert,ViewGroup parent){
                    LinearLayout row;
                    TextView tv,tr;
                    // Pengaman crash 0.1.44: convertView harus baris
                    // lirik (LinearLayout). View lain yang nyasar jangan
                    // di-cast — bikin baris baru.
                    if(convert instanceof LinearLayout){ row=(LinearLayout)convert;
                        tv=(TextView)row.getChildAt(0);
                        tr=(TextView)row.getChildAt(1); }
                    else{ row=new LinearLayout(MainActivity.this);
                        row.setOrientation(LinearLayout.VERTICAL);
                        row.setGravity(Gravity.CENTER);
                        row.setPadding(dp(16),0,dp(16),0);
                        tv=new TextView(MainActivity.this);
                        tv.setGravity(Gravity.CENTER);
                        tv.setMaxLines(2);
                        tv.setEllipsize(android.text.TextUtils.TruncateAt.END);
                        row.addView(tv);
                        tr=new TextView(MainActivity.this);
                        tr.setGravity(Gravity.CENTER);
                        tr.setMaxLines(2);
                        tr.setEllipsize(android.text.TextUtils.TruncateAt.END);
                        row.addView(tr); }
                    tv.setText(romanize(getItem(pos).text));
                    boolean active=pos==activeLyric;
                    tv.setTextSize(active?20:16);
                    tv.setTextColor(active?SAND:MUTED);
                    tv.setTypeface(null,active?Typeface.BOLD:Typeface.NORMAL);
                    String trans=shownTranslation!=null
                        &&pos<shownTranslation.size()
                        ?shownTranslation.get(pos):"";
                    boolean showTr=store.pref("lyric_translate",false)
                        &&trans!=null&&!trans.isEmpty()
                        &&!trans.equalsIgnoreCase(getItem(pos).text.trim());
                    tr.setVisibility(showTr?View.VISIBLE:View.GONE);
                    if(showTr){ tr.setText(trans);
                        tr.setTextSize(active?15:13);
                        tr.setTextColor(active?TURQ:0xFF5E7E85); }
                    row.setLayoutParams(new AbsListView.LayoutParams(
                        -1,dp(lyricRowH())));
                    row.setBackground(active?rounded(CARD,14):null);
                    return row; } };
            lyricAdapter=adapter;
            lyricList.setAdapter(adapter);
            lyricList.setOnItemClickListener((p,v,pos,id)->{
                if(svc.lyrics.synced&&pos>=0&&pos<shownLyrics.size()) svc.seek(shownLyrics.get(pos).ms); });
        } else if(svc.lyrics==null&&shownLyrics!=null){
            shownLyrics=null; lyricAdapter=null; lyricList.setAdapter(null);
        }
        if(lyricEmpty!=null) lyricEmpty.setVisibility(
            shownLyrics==null||shownLyrics.isEmpty()?View.VISIBLE:View.GONE);
        refreshLyricHead(); maybeLoadTranslation();
    }
    void centerLyric(int idx,boolean smooth){
        if(lyricList==null) return;
        // Tanpa header: posisi = indeks lirik langsung. Offset beda
        // konvensi: setSelectionFromTop dihitung dari tepi padding
        // (0 = tepat di atas padding = tengah), smoothScroll dari
        // tepi atas view (spH = tengah).
        int spH=Math.max(0,(lyricList.getHeight()-dp(lyricRowH()))/2);
        if(smooth) lyricList.smoothScrollToPositionFromTop(idx,spH,280);
        else lyricList.setSelectionFromTop(idx,0);
    }
    void updateActiveLyric(){
        if(shownLyrics==null||shownLyrics.isEmpty()||svc==null) return;
        long pos=svc.position(); int idx=0;
        for(int i=0;i<shownLyrics.size();i++) if(shownLyrics.get(i).ms<=pos) idx=i;
        if(idx!=activeLyric){ activeLyric=idx;
            // Notify lewat adapter asli yang disimpan (lyricAdapter),
            // jangan cast getAdapter().
            if(lyricAdapter!=null) lyricAdapter.notifyDataSetChanged();
            centerLyric(idx,true);
        }
    }
    // ---------- Settings ----------
    void settingHeader(String s){ TextView h=tv(s,14,TURQ,true);
        h.setPadding(0,dp(18),0,dp(6)); content.addView(h); }
    // ikon Settings per baris, satu makna satu ikon
    String settingIcon(String label){
        String t=label.toLowerCase();
        if(t.contains("notif")) return "bell";
        if(t.contains("library")) return "layout";
        if(t.contains("theme")) return "palette";
        if(t.contains("timeline")) return "waveform";
        if(t.contains("screen")) return "monitor";
        if(t.contains("roman")) return "type";
        if(t.contains("cache terjemahan")) return "database";
        if(t.contains("terjemahan")||t.contains("translator")) return "languages";
        if(t.contains("crossfade")) return "waveform";
        if(t.contains("normalize")) return "gauge";
        if(t.contains("mono")) return "volume_1";
        if(t.contains("autoplay")) return "radio";
        if(t.contains("explicit")) return "eye_off";
        if(t.contains("video")) return "video_off";
        if(t.contains("equalizer")) return "sliders";
        if(t.contains("streaming")) return "audio";
        if(t.contains("download")&&t.contains("remove")) return "trash";
        if(t.contains("download")) return "download";
        if(t.contains("cache")) return "database";
        if(t.contains("logout")) return "logout";
        if(t.contains("login")) return "login";
        if(t.contains("update")) return "refresh";
        if(t.contains("license")) return "scale";
        if(t.contains("about")) return "info";
        return "gear"; }
    void rowIcon(LinearLayout row,String label){
        ImageView iv=icon(settingIcon(label),TURQ,22);
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(dp(22),dp(22));
        lp.rightMargin=dp(14); row.addView(iv,lp); }
    void toggleRow(String label,String note,String key,boolean def){
        LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
        row.setBackground(rounded(PANEL,16));
        row.setPadding(dp(18),dp(12),dp(18),dp(12));
        LinearLayout.LayoutParams rlp=new LinearLayout.LayoutParams(-1,-2);
        rlp.bottomMargin=dp(8); row.setLayoutParams(rlp);
        rowIcon(row,label);
        LinearLayout texts=new LinearLayout(this); texts.setOrientation(LinearLayout.VERTICAL);
        texts.addView(tv(label,15,TEXT,false));
        if(note!=null) texts.addView(tv(note,12,MUTED,false));
        row.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
        Switch sw=new Switch(this); sw.setChecked(store.pref(key,def));
        sw.setOnCheckedChangeListener((b,v)->{ store.setPref(key,v);
            if(key.equals("keep_screen")){
                if(v) getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
                else getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON); }
            if((key.equals("normalize")||key.equals("eq_on"))&&svc!=null) svc.applyEffects();
            toast(label+": "+(v?"nyala":"mati")); });
        row.addView(sw); content.addView(row);
    }

    // Popout pilihan Settings: tiap pilihan ada preview/tanda aktif,
    // bukan teks doang (Mr Wan 2026-12-11 03:27 WIB, Timeline seek
    // cuma daftar nama tanpa preview).
    float[] previewPeaks(){
        float[] pk=new float[160];
        for(int i=0;i<pk.length;i++){
            double x=i/(double)pk.length;
            pk[i]=(float)Math.max(0.12,Math.min(1,
                0.45+0.38*Math.sin(x*19)+0.28*Math.sin(x*47+1.3)
                +0.18*Math.sin(x*91))); }
        return pk; }
    LinearLayout choiceRow(boolean active){
        LinearLayout row=new LinearLayout(this);
        row.setOrientation(LinearLayout.VERTICAL);
        row.setBackground(rounded(active?CARD:0x00000000,16));
        if(active){ GradientDrawable g=rounded(CARD,16);
            g.setStroke(dp(1),(TURQ&0x00FFFFFF)|0x66000000);
            row.setBackground(g); }
        row.setPadding(dp(16),dp(12),dp(16),dp(12));
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);
        lp.bottomMargin=dp(8); row.setLayoutParams(lp);
        return row; }
    LinearLayout choiceHead(String label,String desc,boolean active){
        LinearLayout head=new LinearLayout(this);
        head.setGravity(Gravity.CENTER_VERTICAL);
        LinearLayout texts=new LinearLayout(this);
        texts.setOrientation(LinearLayout.VERTICAL);
        texts.addView(tv(label,15,active?TURQ:TEXT,true));
        if(desc!=null) texts.addView(tv(desc,12,MUTED,false));
        head.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
        if(active) head.addView(icon("check",SAND,20));
        return head; }
    void showTimelinePicker(TextView val){
        String[] opts={"Garis","Gelombang","Garis-garis","Gelombang mengalir"};
        String[] descs={"Garis solid kontinu + titik pasir",
            "Waveform simetris dari audio lagu",
            "Bar waveform naik dari bawah",
            "Pita berlapis mengalir ikut irama lagu"};
        String cur=store.prefS("timeline_style","Gelombang mengalir");
        LinearLayout box=new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        final OasisDialog[] ref=new OasisDialog[1];
        for(int i=0;i<opts.length;i++){
            final String opt=opts[i]; boolean active=opt.equals(cur);
            LinearLayout row=choiceRow(active);
            row.addView(choiceHead(opt,descs[i],active));
            SeekView pv=new SeekView(); pv.preview=true;
            pv.style=i; pv.peaks=previewPeaks(); pv.pace=1.15f;
            pv.setContentDescription("Preview timeline "+opt);
            LinearLayout.LayoutParams plp=new LinearLayout.LayoutParams(-1,dp(42));
            plp.topMargin=dp(8); row.addView(pv,plp);
            row.setOnClickListener(v->{
                store.setPrefS("timeline_style",opt);
                val.setText(opt); applyTimelineStyle();
                if(ref[0]!=null) ref[0].dismiss(); });
            box.addView(row); }
        ref[0]=dialog().setTitle("Timeline seek").setView(box);
        ref[0].show(); }
    void showThemePicker(TextView val){
        String[] themes={"Biru teal Oasis","Gelap netral","Pasir terang"};
        String[] descs={"Identitas Oasis: biru teal + pasir",
            "Hitam netral, aksen tetap turquoise",
            "Terang krem pasir, teks gelap"};
        int[][] swatches={{0xFF01090C,0xFF09222C,0xFF3ED6C5,0xFFF2C078},
            {0xFF0A0A0C,0xFF1E1E24,0xFF3ED6C5,0xFFF2C078},
            {0xFFF4EDE0,0xFFFFFFFF,0xFF0E7C6F,0xFFB97A1E}};
        int cur=store.prefI("theme",0);
        LinearLayout box=new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        final OasisDialog[] ref=new OasisDialog[1];
        for(int i=0;i<themes.length;i++){
            final int idx=i; boolean active=i==cur;
            LinearLayout row=choiceRow(active);
            row.addView(choiceHead(themes[i],descs[i],active));
            LinearLayout sw=new LinearLayout(this);
            sw.setGravity(Gravity.CENTER_VERTICAL);
            for(int c:swatches[i]){
                View dot=new View(this);
                GradientDrawable g=new GradientDrawable();
                g.setShape(GradientDrawable.OVAL); g.setColor(c);
                g.setStroke(dp(1),0x33FFFFFF); dot.setBackground(g);
                LinearLayout.LayoutParams dlp=
                    new LinearLayout.LayoutParams(dp(26),dp(26));
                dlp.rightMargin=dp(8); sw.addView(dot,dlp); }
            LinearLayout.LayoutParams slp=new LinearLayout.LayoutParams(-1,-2);
            slp.topMargin=dp(10); row.addView(sw,slp);
            row.setOnClickListener(v->{
                store.setPrefI("theme",idx);
                if(ref[0]!=null) ref[0].dismiss();
                recreate(); });
            box.addView(row); }
        ref[0]=dialog().setTitle("Theme").setView(box);
        ref[0].show(); }
    void showChoicePicker(String label,String key,String[] opts,
            String def,TextView val){
        String cur=store.prefS(key,def);
        LinearLayout box=new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        final OasisDialog[] ref=new OasisDialog[1];
        for(String opt:opts){
            boolean active=opt.equals(cur);
            String desc=null;
            if(opt.equals("Hemat")) desc="Paling irit kuota, suara lebih tipis";
            else if(opt.equals("Standar")) desc="Seimbang kuota dan kualitas";
            else if(opt.equals("Tinggi")) desc="Kualitas terbaik, kuota lebih besar";
            LinearLayout row=choiceRow(active);
            row.addView(choiceHead(opt,desc,active));
            row.setOnClickListener(v->{
                store.setPrefS(key,opt); val.setText(opt);
                if(key.startsWith("quality")) applyQuality();
                if(ref[0]!=null) ref[0].dismiss(); });
            box.addView(row); }
        ref[0]=dialog().setTitle(label).setView(box);
        ref[0].show(); }
    void selectRow(String label,String key,String[] opts,String def){
        LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
        row.setBackground(rounded(PANEL,16));
        row.setPadding(dp(18),dp(14),dp(18),dp(14));
        LinearLayout.LayoutParams rlp=new LinearLayout.LayoutParams(-1,-2);
        rlp.bottomMargin=dp(8); row.setLayoutParams(rlp);
        rowIcon(row,label);
        row.addView(tv(label,15,TEXT,false),new LinearLayout.LayoutParams(0,-2,1));
        TextView val=tv(store.prefS(key,def),14,TURQ,false); row.addView(val);
        ImageView chev=icon("chevron",MUTED,18);
        LinearLayout.LayoutParams clp=new LinearLayout.LayoutParams(dp(18),dp(18));
        clp.leftMargin=dp(6); row.addView(chev,clp);
        row.setOnClickListener(v->{
            if(key.equals("timeline_style")) showTimelinePicker(val);
            else showChoicePicker(label,key,opts,def,val); });
        content.addView(row);
    }
    void actionRow(String label,String note,View.OnClickListener click){
        LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
        row.setBackground(rounded(PANEL,16));
        row.setPadding(dp(18),dp(14),dp(18),dp(14));
        LinearLayout.LayoutParams rlp=new LinearLayout.LayoutParams(-1,-2);
        rlp.bottomMargin=dp(8); row.setLayoutParams(rlp);
        rowIcon(row,label);
        LinearLayout texts=new LinearLayout(this); texts.setOrientation(LinearLayout.VERTICAL);
        texts.addView(tv(label,15,TEXT,false));
        if(note!=null) texts.addView(tv(note,12,MUTED,false));
        row.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
        row.addView(icon("chevron",MUTED,18));
        row.setOnClickListener(click); content.addView(row);
    }
    long dirSize(File f){ if(f==null||!f.exists()) return 0;
        if(f.isFile()) return f.length(); long s=0;
        File[] kids=f.listFiles(); if(kids!=null) for(File k:kids) s+=dirSize(k);
        return s; }
    void deleteDir(File f){ if(f==null||!f.exists()) return;
        if(f.isDirectory()){ File[] kids=f.listFiles();
            if(kids!=null) for(File k:kids) deleteDir(k); }
        f.delete(); }
    void renderSettings(){
        TextView h=tv("Settings",26,TEXT,true); h.setPadding(0,dp(6),0,dp(4));
        content.addView(h);
        settingHeader("Umum");
        toggleRow("Notifications","Notifikasi media pas lagu jalan","notifications",true);
        actionRow("Library tabs","Filter Library: Semua/Playlist/Album/Artis/Podcast/Di perangkat",
            v->navigateTab("Library"));
        settingHeader("Tampilan");
        LinearLayout themeRow=new LinearLayout(this); themeRow.setGravity(Gravity.CENTER_VERTICAL);
        themeRow.setBackground(rounded(PANEL,16));
        themeRow.setPadding(dp(18),dp(14),dp(18),dp(14));
        LinearLayout.LayoutParams thlp=new LinearLayout.LayoutParams(-1,-2);
        thlp.bottomMargin=dp(8); themeRow.setLayoutParams(thlp);
        rowIcon(themeRow,"Theme");
        themeRow.addView(tv("Theme",15,TEXT,false),new LinearLayout.LayoutParams(0,-2,1));
        String[] themes={"Biru teal Oasis","Gelap netral","Pasir terang"};
        TextView themeVal=tv(themes[store.prefI("theme",0)],14,TURQ,false);
        themeRow.addView(themeVal);
        ImageView thChev=icon("chevron",MUTED,18);
        LinearLayout.LayoutParams thclp=new LinearLayout.LayoutParams(dp(18),dp(18));
        thclp.leftMargin=dp(6); themeRow.addView(thChev,thclp);
        themeRow.setOnClickListener(v->showThemePicker(themeVal));
        content.addView(themeRow);
        toggleRow("Keep screen on","Layar tetap nyala selama Oasis kebuka","keep_screen",false);
        selectRow("Timeline seek","timeline_style",
            new String[]{"Garis","Gelombang","Garis-garis","Gelombang mengalir"},"Gelombang mengalir");
        settingHeader("Lirik");
        toggleRow("Romanization","Aksara non-Latin lirik jadi Latin (ICU), diakritik disederhanakan",
            "romanization",false);
        toggleRow("Terjemahan lirik","Baris terjemahan di bawah lirik asli, gratis tanpa key",
            "lyric_translate",false);
        selectRow("Bahasa terjemahan","lyric_translate_lang",
            new String[]{"Indonesia","English","Melayu","Arab","Jepang",
                "Korea","Spanyol","Prancis","Jerman"},"Indonesia");
        actionRow("Hapus cache terjemahan","Terjemahan tersimpan per lagu",
            v->{ store.clearTranslationCache();
                shownTranslation=null; translationKey="";
                toast("Cache terjemahan dihapus"); });
        settingHeader("Rekomendasi");
        actionRow("Lagu & artis disembunyikan",
            "Rekomendasi Home dari YouTube Music (personal kalau login, "
            +"umum kalau tamu) \u00b7 "+store.hiddenCount()+" disembunyikan",
            v->{
                List<String> labels=store.hiddenLabels();
                if(labels.isEmpty()){
                    dialog().setTitle("Lagu & artis disembunyikan")
                        .setMessage("Belum ada yang disembunyikan. "
                            +"Pakai \u201cTidak tertarik\u201d di hero atau menu lagu "
                            +"buat menyembunyikan lagu/artis dari Home.")
                        .setPositiveButton("Oke",null).show();
                } else {
                    StringBuilder sb=new StringBuilder();
                    for(String l:labels) sb.append(l).append("\n");
                    dialog().setTitle("Lagu & artis disembunyikan")
                        .setMessage(sb.toString().trim())
                        .setPositiveButton("Tampilkan semua lagi",(d,w)->{
                            store.clearHidden();
                            toast("Semua tampil lagi di Home"); render(); })
                        .setNegativeButton("Tutup",null).show();
                } });
        settingHeader("Playback");
        toggleRow("Crossfade","Lagu baru fade-in halus (belum overlap dua lagu)",
            "crossfade",false);
        toggleRow("Normalize volume","LoudnessEnhancer Android","normalize",false);
        actionRow("Mono audio","Belum bisa: MediaPlayer Android tidak menyediakan downmix mono",
            v->toast("Mono belum bisa di Oasis Android"));
        toggleRow("Autoplay","Antrean habis → radio lagu sejenis","autoplay",true);
        toggleRow("Hide explicit","Lagu bertanda explicit dilewati/disembunyikan",
            "hide_explicit",false);
        toggleRow("Hide video songs","Oasis audio-only; lagu video disembunyikan dari daftar",
            "hide_video",false);
        toggleRow("Equalizer","Efek equalizer Android, atur band di bawah","eq_on",false);
        actionRow("Atur equalizer","5 band, tersimpan",v->showEqualizer());
        settingHeader("Kualitas audio");
        selectRow("Streaming","quality_stream",
            new String[]{"Hemat","Standar","Tinggi"},"Tinggi");
        selectRow("Download","quality_download",
            new String[]{"Hemat","Standar","Tinggi"},"Tinggi");
        selectRow("Kualitas video MV","video_quality",
            new String[]{"480p","720p"},"720p");
        settingHeader("Storage");
        long cacheKb=dirSize(getCacheDir())/1024;
        long dlKb=dirSize(new File(getFilesDir(),"downloads"))/1024;
        actionRow("Clear cache","Cache sekarang "+cacheKb+" KB",v->{
            deleteDir(getCacheDir()); imgCache.clear(); toast("Cache dibersihkan"); render(); });
        actionRow("Remove all downloads","Unduhan offline "+dlKb+" KB · "
            +store.downloads().size()+" lagu",v->
            dialog().setTitle("Hapus semua unduhan?")
                .setPositiveButton("Hapus",(d,w)->{
                    deleteDir(new File(getFilesDir(),"downloads"));
                    store.clearDownloads(); toast("Unduhan dihapus"); render(); })
                .setNegativeButton("Batal",null).show());
        settingHeader("Akun & update");
        actionRow(store.cookie()!=null?"Logout YouTube":"Login YouTube",
            store.cookie()!=null?"Sesi aktif":"Mode tamu tetap full fitur",v->{
                if(store.cookie()!=null){ store.clearCookie(); loadHome(); render(); }
                else toast("Login dari rail kiri bawah"); });
        toggleRow("Cek update otomatis","Pas Oasis dibuka","auto_update",true);
        actionRow("Check for updates","In-app update Oasis",v->Updater.check(this,true));
        settingHeader("About");
        content.addView(tv(appVersion()+"\nOpen Audio Streaming & Internal Songs\n"
            +"YouTube Music + file lokal. Lirik LRCLIB.\n"
            +"Oasis tidak berafiliasi dengan YouTube/Google. "
            +"Playback memakai antarmuka privat YouTube Music dan bisa berubah "
            +"kalau YouTube mengubahnya.",14,MUTED,false));
        actionRow("About & licenses","Lisensi komponen",v->
            dialog().setTitle("About & licenses")
                .setMessage(appVersion()+" — Open Audio Streaming & Internal Songs\n\n"
                    +"• Lirik: LRCLIB (lrclib.net)\n"
                    +"• Terjemahan lirik: Google Translate (gratis, tanpa key), cadangan MyMemory\n"
                    +"• Streaming: antarmuka privat YouTube Music (innertube)\n"
                    +"• Ikon: Lucide (ISC), stroke rounded\n"
                    +"• Ikon launcher: gelombang resonansi Oasis\n"
                    +"• Equalizer/normalize: efek audio Android\n\n"
                    +"Oasis tidak berafiliasi dengan YouTube atau Google.")
                .setPositiveButton("Tutup",null).show());
    }
    void showEqualizer(){
        if(svc==null){ toast("Putar lagu dulu buat equalizer"); return; }
        android.media.audiofx.Equalizer eq=svc.equalizer();
        if(eq==null){ toast("Equalizer tidak tersedia di perangkat ini"); return; }
        LinearLayout box=new LinearLayout(this); box.setOrientation(LinearLayout.VERTICAL);
        box.setPadding(dp(20),dp(12),dp(20),dp(12));
        short bands=eq.getNumberOfBands();
        short[] range=eq.getBandLevelRange();
        for(short b=0;b<bands;b++){
            final short band=b;
            int hz=eq.getCenterFreq(b)/1000;
            box.addView(tv(hz>=1000?(hz/1000)+" kHz":hz+" Hz",13,TEXT,false));
            SeekBar sb=new SeekBar(this);
            sb.setMax(range[1]-range[0]);
            sb.setProgress(store.prefI("eq_band_"+b,0)-range[0]);
            sb.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener(){
                public void onProgressChanged(SeekBar s,int p,boolean user){
                    if(!user) return;
                    short level=(short)(p+range[0]);
                    store.setPrefI("eq_band_"+band,level);
                    try{ eq.setBandLevel(band,level); }catch(Exception ignored){} }
                public void onStartTrackingTouch(SeekBar s){}
                public void onStopTrackingTouch(SeekBar s){} });
            box.addView(sb);
        }
        dialog().setTitle("Equalizer").setView(box)
            .setPositiveButton("Selesai",null).show();
    }
    // ---------- Profile ----------
    void renderProfile(){
        LinearLayout head=new LinearLayout(this); head.setGravity(Gravity.CENTER_VERTICAL);
        head.setPadding(0,dp(10),0,dp(18));
        if(store.cookie()!=null) loadAccount();
        FrameLayout avatar;
        if(store.cookie()!=null&&!accountPhoto.isEmpty())
            avatar=circleBox(accountPhoto,84); // crop lingkaran 1:1
        else{
            avatar=new FrameLayout(this);
            GradientDrawable circ=new GradientDrawable();
            circ.setShape(GradientDrawable.OVAL); circ.setColor(CARD);
            circ.setStroke(dp(2),TURQ); avatar.setBackground(circ);
            if(store.cookie()!=null&&!accountName.isEmpty()){
                TextView ini=tv(accountName.substring(0,1).toUpperCase(),
                    34,SAND,true); ini.setGravity(Gravity.CENTER);
                avatar.addView(ini,new FrameLayout.LayoutParams(dp(84),dp(84)));
            } else avatar.addView(icon("user",TURQ,40),
                new FrameLayout.LayoutParams(dp(40),dp(40),Gravity.CENTER));
        }
        head.addView(avatar,new LinearLayout.LayoutParams(dp(84),dp(84)));
        LinearLayout texts=new LinearLayout(this); texts.setOrientation(LinearLayout.VERTICAL);
        texts.setPadding(dp(18),0,0,0);
        texts.addView(tv(store.cookie()!=null
            ?(!accountName.isEmpty()?accountName:"Akun YouTube")
            :"Mode tamu",24,TEXT,true));
        texts.addView(tv(store.cookie()!=null
            ?"Akun YouTube · Home personal aktif"
            :"Login buat Home personal, guest tetap full fitur",
            13,MUTED,false));
        head.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
        content.addView(head);
        LinearLayout stats=new LinearLayout(this);
        String[][] st={{"Lagu Disukai",store.playlists().get("Lagu Disukai").size()+""},
            {"Playlist",store.playlists().size()+""},
            {"Offline",store.downloads().size()+""},
            {"Riwayat",store.history().size()+""}};
        for(String[] x:st){
            LinearLayout cell=new LinearLayout(this);
            cell.setOrientation(LinearLayout.VERTICAL); cell.setGravity(Gravity.CENTER);
            cell.setBackground(grad(PANEL,CARD,GradientDrawable.Orientation.TL_BR));
            cell.setPadding(dp(10),dp(16),dp(10),dp(16));
            cell.addView(tv(x[1],22,SAND,true));
            cell.addView(tv(x[0],12,MUTED,false));
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,-2,1);
            lp.rightMargin=dp(10); stats.addView(cell,lp);
        }
        content.addView(stats);
        View gap=new View(this); gap.setLayoutParams(new LinearLayout.LayoutParams(1,dp(18)));
        content.addView(gap);
        actionRow(store.cookie()!=null?"Logout YouTube":"Login YouTube",
            store.cookie()!=null
                ?(!accountName.isEmpty()?accountName+" · kembali ke mode tamu"
                    :"Kembali ke mode tamu")
                :"Satu entri login, sesi di perangkat ini",
            v->{ if(store.cookie()!=null){ store.clearCookie();
                    accountName=""; accountPhoto=""; loadHome(); render(); }
                else showLogin(null); });
        actionRow("Library","Playlist, album, artis, podcast, file lokal",
            v->navigateTab("Library"));
        actionRow("Settings","Tema, playback, kualitas, storage, update",
            v->navigateTab("Settings"));
        sectionTitle("Terakhir diputar");
        if(store.history().isEmpty())
            content.addView(tv("Belum ada riwayat.",14,MUTED,false));
        else addTrackRows(store.history());
    }

    // ---------- Artist page ala Musa, data nyata innertube ----------
    void openArtist(String artistId,String fallbackName,String fallbackCover){
        if(artistId==null||artistId.isEmpty()){ toast("Halaman artis tidak tersedia"); return; }
        navigate(new Route("artist",artistId,fallbackName,fallbackCover,null,null)); }
    void applyArtist(String artistId,String fallbackName,String fallbackCover){
        final int gen=navGen;
        tab="Detail"; updateNav();
        setStatus("Membuka "+fallbackName+"...");
        content.removeAllViews();
        content.addView(tv("Memuat halaman artis...",15,MUTED,false));
        new Thread(()->{ try{
            Innertube.ArtistPage ap=Innertube.artistPage(artistId,store.cookie());
            if(ap.name.isEmpty()) ap.name=fallbackName;
            if(ap.cover.isEmpty()) ap.cover=fallbackCover;
            runOnUiThread(()->{ if(gen!=navGen) return;
                status.setText(ap.name); renderArtist(ap); });
        }catch(Exception e){ setStatus("Artis gagal: "+e.getMessage());
            runOnUiThread(()->{ if(gen!=navGen) return; content.removeAllViews();
                content.addView(tv("Halaman artis gagal dibuka: "+e.getMessage(),
                    15,TEXT,false)); }); } }).start();
    }
    LinearLayout albumCard(String[] c,int size){
        return squareCard(c[3],c[0],c[1],size,
            v->openBrowse(c[2],null,c[0],c[1],c[3]),null);
    }
    void renderArtist(Innertube.ArtistPage ap){
        content.removeAllViews();
        boolean wide=!narrow();
        // Hero foto/cover raksasa + nama tipografi besar di bawah
        FrameLayout hero=new FrameLayout(this);
        clipRounded(hero,22);
        // Satu sistem warna cover bareng hero Home + notifikasi:
        // bg gradasi warna cover -> gelap, fade bawah larut ke warna
        // gradasi yang sama di posisinya (tanpa seam), wash warna cover.
        GradientDrawable heroBg=new GradientDrawable(
            GradientDrawable.Orientation.TOP_BOTTOM,
            new int[]{CoverColor.FALLBACK,
                      CoverColor.dark(CoverColor.FALLBACK)});
        heroBg.setCornerRadius(dp(22));
        hero.setBackground(heroBg);
        FocalImageView heroImg=new FocalImageView(this);
        heroImg.biasX=0.5f; // hero artis subjek tengah
        hero.addView(heroImg,new FrameLayout.LayoutParams(-1,-1));
        loadCover(ap.cover,heroImg);
        SmoothFade heroFade=new SmoothFade(this,CoverColor.FALLBACK,
            false,0.12f,0.92f,0.35f,1f);
        hero.addView(heroFade,new FrameLayout.LayoutParams(-1,-1));
        SmoothFade tealWash=new SmoothFade(this,CoverColor.FALLBACK,
            true,0.4f,0f,0f,0.75f);
        hero.addView(tealWash,new FrameLayout.LayoutParams(-1,-1));
        // wash ikut warna cover juga (tanpa gradasi panel)
        loadCoverBitmap(ap.cover,b->{
            int c=CoverColor.fromBitmap(b);
            coverColorCache.put(ap.cover,c); tealWash.color=c;
            tealWash.invalidate(); });
        LinearLayout heroTexts=new LinearLayout(this);
        heroTexts.setOrientation(LinearLayout.VERTICAL);
        heroTexts.setPadding(dp(26),dp(20),dp(26),dp(22));
        if(!ap.monthly.isEmpty()){
            LinearLayout chip=pill("audio",ap.monthly,0xCC04141B,TURQ,true);
            LinearLayout.LayoutParams chlp=new LinearLayout.LayoutParams(-2,-2);
            chlp.bottomMargin=dp(12); heroTexts.addView(chip,chlp);
        }
        // Nama artis AWALNYA terang (hero cover gelap + fade bawah),
        // ditint paper() pas warna cover ketemu (applyCoverColor
        // di bawah, sekali saja).
        TextView bigName=tv(ap.name,wide?52:38,0xFFE8F4F2,true);
        bigName.setMaxLines(2); bigName.setEllipsize(TextUtils.TruncateAt.END);
        bigName.setLineSpacing(0,0.95f);
        heroTexts.addView(bigName);
        applyCoverColor(ap.cover,heroBg,heroFade,1,
            new TextView[]{bigName},null);
        if(!ap.topSongs.isEmpty()){
            LinearLayout actions=new LinearLayout(this);
            actions.setGravity(Gravity.CENTER_VERTICAL);
            LinearLayout.LayoutParams alp=new LinearLayout.LayoutParams(-2,-2);
            alp.topMargin=dp(16); actions.setLayoutParams(alp);
            LinearLayout play=pill("play","Putar",SAND,0xFF1A1206,false);
            play.setOnClickListener(v->play(ap.topSongs,0)); actions.addView(play);
            LinearLayout shuffle=pill("shuffle","Acak",0xCC04141B,TURQ,true);
            LinearLayout.LayoutParams shp=new LinearLayout.LayoutParams(-2,-2);
            shp.leftMargin=dp(10); actions.addView(shuffle,shp);
            shuffle.setOnClickListener(v->{ List<Track> q=new ArrayList<>(ap.topSongs);
                Collections.shuffle(q); play(q,0); });
            heroTexts.addView(actions);
        }
        hero.addView(heroTexts,new FrameLayout.LayoutParams(-1,-2,
            Gravity.BOTTOM|Gravity.START));
        // Panel kanan: search + profil + About + Top Songs
        LinearLayout panel=new LinearLayout(this);
        panel.setOrientation(LinearLayout.VERTICAL);
        GradientDrawable panelBg=new GradientDrawable(
            GradientDrawable.Orientation.TOP_BOTTOM,
            new int[]{CoverColor.dark(CoverColor.FALLBACK),BG});
        panelBg.setCornerRadius(dp(18));
        panel.setBackground(panelBg);
        panel.setPadding(dp(22),dp(18),dp(22),dp(18));
        if(wide){
            FrameLayout searchWrap=new FrameLayout(this);
            searchWrap.setBackground(rounded(BG,999));
            searchWrap.addView(icon("search",MUTED,17),
                new FrameLayout.LayoutParams(dp(17),dp(17),
                    Gravity.CENTER_VERTICAL|Gravity.START));
            ((FrameLayout.LayoutParams)searchWrap.getChildAt(0).getLayoutParams()).leftMargin=dp(15);
            EditText artistSearch=new EditText(this);
            artistSearch.setHint("Search albums, artists, songs");
            artistSearch.setHintTextColor(MUTED); artistSearch.setTextColor(TEXT);
            artistSearch.setBackground(null); artistSearch.setTextSize(13);
            artistSearch.setPadding(dp(42),0,dp(14),0); artistSearch.setSingleLine(true);
            artistSearch.setImeOptions(
                android.view.inputmethod.EditorInfo.IME_ACTION_SEARCH);
            artistSearch.setOnEditorActionListener((v,a,e)->{
                doSearch(artistSearch.getText().toString()); return true; });
            searchWrap.addView(artistSearch,new FrameLayout.LayoutParams(-1,dp(42)));
            LinearLayout.LayoutParams swlp=new LinearLayout.LayoutParams(-1,dp(42));
            swlp.bottomMargin=dp(20); panel.addView(searchWrap,swlp);
        }
        LinearLayout profile=new LinearLayout(this);
        profile.setGravity(Gravity.CENTER_VERTICAL);
        FrameLayout avatar=circleBox(ap.cover,58);
        profile.addView(avatar,new LinearLayout.LayoutParams(dp(58),dp(58)));
        LinearLayout pTexts=new LinearLayout(this);
        pTexts.setOrientation(LinearLayout.VERTICAL); pTexts.setPadding(dp(14),0,0,0);
        // Nama+sub profil di ATAS panel (zona gelap gradasi cover)
        // -> AWALNYA terang, ditint applyCoverColor sesudah blok ini.
        TextView pName=tv(ap.name,19,0xFFE8F4F2,true); pName.setSingleLine(true);
        pName.setEllipsize(TextUtils.TruncateAt.END); pTexts.addView(pName);
        String sub=!ap.monthly.isEmpty()?ap.monthly
            :!ap.subscribers.isEmpty()?ap.subscribers+" subscriber":"Artis";
        TextView pSub=tv(sub,12,0xFFB9D6D2,false);
        pTexts.addView(pSub);
        profile.addView(pTexts,new LinearLayout.LayoutParams(0,-2,1));
        applyCoverColor(ap.cover,panelBg,null,2,
            new TextView[]{pName,pSub},null);
        if(!ap.subscribers.isEmpty()){
            LinearLayout fol=pill(null,ap.subscribers,BG,TURQ,true);
            profile.addView(fol);
        }
        panel.addView(profile);
        if(!ap.about.isEmpty()){
            TextView aboutHead=tv("About",17,TEXT,true);
            LinearLayout.LayoutParams ahlp=new LinearLayout.LayoutParams(-1,-2);
            ahlp.topMargin=dp(22); ahlp.bottomMargin=dp(8);
            panel.addView(aboutHead,ahlp);
            if(!ap.views.isEmpty()) panel.addView(tv(ap.views,12,SAND,false));
            TextView about=tv(ap.about,13,MUTED,false);
            about.setMaxLines(4); about.setEllipsize(TextUtils.TruncateAt.END);
            about.setLineSpacing(dp(3),1f);
            LinearLayout.LayoutParams ablp=new LinearLayout.LayoutParams(-1,-2);
            ablp.topMargin=dp(6); panel.addView(about,ablp);
            TextView more=tv("More",13,TURQ,true);
            more.setPadding(0,dp(8),0,dp(4));
            more.setOnClickListener(v->{
                boolean expanded=about.getMaxLines()==Integer.MAX_VALUE;
                about.setMaxLines(expanded?4:Integer.MAX_VALUE);
                more.setText(expanded?"More":"Less"); });
            panel.addView(more);
        }
        if(!ap.topSongs.isEmpty()){
            LinearLayout topHead=new LinearLayout(this);
            topHead.setGravity(Gravity.CENTER_VERTICAL);
            LinearLayout.LayoutParams thlp=new LinearLayout.LayoutParams(-1,-2);
            thlp.topMargin=dp(20); thlp.bottomMargin=dp(12);
            topHead.setLayoutParams(thlp);
            topHead.addView(tv("Top Songs",18,TEXT,true),
                new LinearLayout.LayoutParams(0,-2,1));
            LinearLayout shuffle=pill("shuffle","Shuffle",BG,TEXT,false);
            shuffle.setPadding(dp(14),dp(7),dp(14),dp(7));
            shuffle.setOnClickListener(v->{ List<Track> q=new ArrayList<>(ap.topSongs);
                Collections.shuffle(q); play(q,0); });
            topHead.addView(shuffle);
            LinearLayout radio=pill("radio","Radio",BG,TEXT,false);
            radio.setPadding(dp(14),dp(7),dp(14),dp(7));
            LinearLayout.LayoutParams rlp2=new LinearLayout.LayoutParams(-2,-2);
            rlp2.leftMargin=dp(8); topHead.addView(radio,rlp2);
            radio.setOnClickListener(v->startRadio(ap.topSongs.get(0)));
            panel.addView(topHead);
            addTrackRowsTo(panel,ap.topSongs,true);
        }
        if(wide){
            LinearLayout row=new LinearLayout(this);
            row.addView(hero,new LinearLayout.LayoutParams(0,dp(560),1.35f));
            LinearLayout.LayoutParams plp=new LinearLayout.LayoutParams(dp(392),-2);
            plp.leftMargin=dp(18); row.addView(panel,plp);
            content.addView(row);
        } else {
            content.addView(hero,new LinearLayout.LayoutParams(-1,dp(340)));
            LinearLayout.LayoutParams plp=new LinearLayout.LayoutParams(-1,-2);
            plp.topMargin=dp(16); content.addView(panel,plp);
        }
        // Albums grid multi-baris + seksi lain vertikal (v26 audit
        // detail: jangan satu baris slide lalu bawahnya kosong)
        if(!ap.albums.isEmpty()){
            sectionTitle("Albums");
            addBrowseGrid(content,ap.albums);
        }
        boolean cardView=store.prefS("detail_view","list").equals("card");
        for(Innertube.Section sec:ap.other){
            List<Track> extra=new ArrayList<>();
            for(Track t:sec.songs) if(!filteredOut(t)) extra.add(t);
            if(extra.isEmpty()&&sec.playlists.isEmpty()) continue;
            if(!sec.title.isEmpty()) sectionTitle(sec.title);
            if(!extra.isEmpty()){
                if(cardView) addTrackGrid(content,extra);
                else addDetailRows(content,extra); }
            if(!sec.playlists.isEmpty()) addBrowseGrid(content,sec.playlists);
        }
    }

    // Login simpel: WebView Google, cookie SAPISID disimpan terenkripsi.
    void showLogin(Object unused){
        WebView web=new WebView(this);
        web.getSettings().setJavaScriptEnabled(true);
        web.getSettings().setDomStorageEnabled(true);
        android.webkit.CookieManager.getInstance().setAcceptCookie(true);
        android.webkit.CookieManager.getInstance().setAcceptThirdPartyCookies(web,true);
        OasisDialog dialog=dialog()
            .setTitle("Login YouTube").setView(web)
            .setNegativeButton("Nanti saja",null).create();
        web.setWebViewClient(new WebViewClient(){
            public void onPageFinished(WebView view,String url){
                String cookie=android.webkit.CookieManager.getInstance()
                    .getCookie("https://music.youtube.com");
                if(cookie!=null&&(cookie.contains("SAPISID=")
                        ||cookie.contains("__Secure-3PAPISID="))){
                    store.saveCookie(cookie);
                    dialog.dismiss();
                    if(loginLabel!=null) loginLabel.setText("Logout");
                    toast("Login berhasil, memuat Home personal");
                    loadHome(); loadAccount();
                }
            } });
        dialog.show();
        web.loadUrl("https://accounts.google.com/ServiceLogin?service=youtube"+
            "&continue=https://music.youtube.com/");
    }
    protected void onResume(){ super.onResume();
        if(npVideo!=null&&nowPlaying!=null) startVideoBg(); }
    protected void onStop(){ super.onStop();
        // Background: video berhenti, audio lanjut jalan.
        stopVideoBg(); }
    protected void onDestroy(){ stopVideoBg();
        handler.removeCallbacks(tick); super.onDestroy(); }
}
