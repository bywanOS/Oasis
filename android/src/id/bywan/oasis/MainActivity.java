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
    LinearLayout content, playerBar; TextView status, barTitle, barArtist, playBtn, heartBtn;
    ImageView barCover; SeekBar seek, npSeek; TextView npTime, npPlay;
    Handler handler=new Handler(Looper.getMainLooper());
    String tab="Home", libFilter="Semua";
    List<Innertube.Section> homeSections=null;
    List<Innertube.Category> categories=null;
    ExecutorService imgPool=Executors.newFixedThreadPool(4);
    Map<String,Bitmap> imgCache=new LinkedHashMap<String,Bitmap>(32,0.75f,true){
        protected boolean removeEldestEntry(Map.Entry<String,Bitmap> e){ return size()>64; } };
    FrameLayout root; LinearLayout nowPlaying=null, queuePanel=null;
    ListView lyricList=null; List<Lyrics.Line> shownLyrics=null; int activeLyric=-1;
    VinylView vinyl=null; EditText searchBox;

    int dp(int v){ return (int)(v*getResources().getDisplayMetrics().density); }
    GradientDrawable rounded(int color,int radius){
        GradientDrawable g=new GradientDrawable(); g.setColor(color);
        g.setCornerRadius(dp(radius)); return g; }
    TextView tv(String s,int size,int color,boolean bold){
        TextView t=new TextView(this); t.setText(s); t.setTextSize(size);
        t.setTextColor(color); if(bold) t.setTypeface(null,Typeface.BOLD);
        return t; }
    Button btn(String s,int bg,int fg){
        Button b=new Button(this); b.setText(s); b.setTextColor(fg);
        b.setBackground(rounded(bg,14)); b.setAllCaps(false);
        b.setPadding(dp(16),dp(8),dp(16),dp(8)); return b; }
    TextView iconBtn(String s){ TextView t=tv(s,22,TEXT,false);
        t.setGravity(Gravity.CENTER); t.setPadding(dp(8),dp(4),dp(8),dp(4)); return t; }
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
    void applyQuality(){
        String q=store.prefS("quality_stream","Tinggi");
        Innertube.maxBitrate=q.equals("Hemat")?64000:q.equals("Standar")?128000:0;
    }

    protected void onCreate(Bundle saved){
        super.onCreate(saved);
        store=new Store(this); applyTheme(); applyQuality();
        if(store.pref("keep_screen",false))
            getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        startForegroundService(new Intent(this,PlayerService.class));
        root=new FrameLayout(this); root.setBackgroundColor(BG);
        LinearLayout col=new LinearLayout(this); col.setOrientation(LinearLayout.VERTICAL);
        LinearLayout header=new LinearLayout(this); header.setGravity(Gravity.CENTER_VERTICAL);
        header.setPadding(dp(16),dp(12),dp(16),dp(8));
        ImageView logo=new ImageView(this); logo.setImageResource(R.mipmap.ic_launcher);
        header.addView(logo,new LinearLayout.LayoutParams(dp(40),dp(40)));
        header.addView(tv("  Oasis",22,TEXT,true));
        View spacer=new View(this);
        header.addView(spacer,new LinearLayout.LayoutParams(0,1,1));
        TextView cast=iconBtn("📡"); cast.setContentDescription("Cast");
        cast.setOnClickListener(v->showCast()); header.addView(cast);
        Button login=btn(store.cookie()!=null?"Logout":"Login YouTube",CARD,TURQ);
        login.setOnClickListener(v->{ if(store.cookie()!=null){
                store.clearCookie(); login.setText("Login YouTube");
                toast("Logout, kembali mode tamu"); loadHome(); }
            else showLogin(login); });
        header.addView(login);
        col.addView(header);
        LinearLayout searchRow=new LinearLayout(this); searchRow.setPadding(dp(16),0,dp(16),dp(8));
        searchBox=new EditText(this); searchBox.setHint("Cari lagu, artis, album, podcast...");
        searchBox.setHintTextColor(MUTED); searchBox.setTextColor(TEXT);
        searchBox.setBackground(rounded(CARD,14));
        searchBox.setPadding(dp(16),dp(10),dp(16),dp(10)); searchBox.setSingleLine(true);
        searchRow.addView(searchBox,new LinearLayout.LayoutParams(0,dp(48),1));
        Button go=btn("Cari",SAND,0xFF1A1206);
        LinearLayout.LayoutParams gp=new LinearLayout.LayoutParams(dp(72),dp(48));
        gp.leftMargin=dp(8); searchRow.addView(go,gp);
        go.setOnClickListener(v->doSearch(searchBox.getText().toString()));
        searchBox.setOnEditorActionListener((v,a,e)->{ doSearch(searchBox.getText().toString()); return true; });
        col.addView(searchRow);
        LinearLayout tabs=new LinearLayout(this); tabs.setPadding(dp(16),0,dp(16),dp(8));
        for(String t:new String[]{"Home","Browse","Library","Settings"}){
            Button b=btn(t,CARD,TEXT);
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,dp(40),1);
            lp.rightMargin=dp(8); tabs.addView(b,lp);
            b.setOnClickListener(v->{ tab=t; render();
                if(t.equals("Browse")&&categories==null) loadCategories(); });
        }
        col.addView(tabs);
        status=tv("",13,MUTED,false); status.setPadding(dp(16),0,dp(16),dp(4));
        col.addView(status);
        ScrollView scroll=new ScrollView(this);
        content=new LinearLayout(this); content.setOrientation(LinearLayout.VERTICAL);
        content.setPadding(dp(16),dp(4),dp(16),dp(16));
        scroll.addView(content);
        col.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        col.addView(buildPlayerBar());
        root.addView(col);
        setContentView(root);
        handler.postDelayed(this::bindService,300);
        loadHome();
        if(store.pref("auto_update",true)) Updater.check(this,false);
        handler.post(tick);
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
        handler.postDelayed(this,vinyl!=null&&svc!=null&&svc.playing?50:500); } };

    LinearLayout buildPlayerBar(){
        playerBar=new LinearLayout(this); playerBar.setOrientation(LinearLayout.VERTICAL);
        playerBar.setBackground(rounded(PANEL,18)); playerBar.setPadding(dp(16),dp(10),dp(16),dp(10));
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);
        lp.setMargins(dp(12),dp(4),dp(12),dp(12)); playerBar.setLayoutParams(lp);
        LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
        barCover=new ImageView(this); barCover.setScaleType(ImageView.ScaleType.CENTER_CROP);
        barCover.setBackground(rounded(CARD,8));
        row.addView(barCover,new LinearLayout.LayoutParams(dp(52),dp(52)));
        LinearLayout texts=new LinearLayout(this); texts.setOrientation(LinearLayout.VERTICAL);
        texts.setPadding(dp(12),0,dp(8),0);
        barTitle=tv("Belum ada lagu",15,TEXT,true); barTitle.setSingleLine(true);
        barTitle.setEllipsize(TextUtils.TruncateAt.END);
        barArtist=tv("Pilih lagu dari Home atau Browse",13,MUTED,false);
        barArtist.setSingleLine(true); barArtist.setEllipsize(TextUtils.TruncateAt.END);
        texts.addView(barTitle); texts.addView(barArtist);
        row.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
        heartBtn=iconBtn("♡"); heartBtn.setOnClickListener(v->{
            if(svc!=null&&svc.current()!=null){
                boolean liked=store.toggleLike(svc.current());
                toast(liked?"Masuk Lagu Disukai":"Keluar dari Lagu Disukai"); refreshBar(); } });
        row.addView(heartBtn);
        TextView prev=iconBtn("⏮"); prev.setOnClickListener(v->{ if(svc!=null) svc.prev(); });
        row.addView(prev);
        playBtn=iconBtn("▶"); playBtn.setTextColor(SAND); playBtn.setTextSize(28);
        playBtn.setOnClickListener(v->{ if(svc!=null) svc.toggle(); });
        row.addView(playBtn);
        TextView next=iconBtn("⏭"); next.setOnClickListener(v->{ if(svc!=null) svc.next(); });
        row.addView(next);
        TextView queue=iconBtn("☰"); queue.setOnClickListener(v->showQueue());
        row.addView(queue);
        playerBar.addView(row);
        seek=new SeekBar(this); seek.setMax(1000);
        seek.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener(){
            public void onProgressChanged(SeekBar s,int p,boolean user){}
            public void onStartTrackingTouch(SeekBar s){}
            public void onStopTrackingTouch(SeekBar s){
                if(svc!=null) svc.seek(svc.duration()*s.getProgress()/1000); } });
        playerBar.addView(seek);
        texts.setOnClickListener(v->showNowPlaying());
        barCover.setOnClickListener(v->showNowPlaying());
        return playerBar;
    }
    void refreshBar(){
        if(svc==null) return;
        Track t=svc.current();
        if(t!=null){ barTitle.setText(t.title); barArtist.setText(t.artist);
            boolean liked=store.isLiked(t);
            heartBtn.setText(liked?"♥":"♡");
            heartBtn.setTextColor(liked?SAND:TEXT);
            loadCover(t.cover,barCover);
        }
        playBtn.setText(svc.loading?"…":svc.playing?"⏸":"▶");
        if(npPlay!=null) npPlay.setText(svc.loading?"…":svc.playing?"⏸":"▶");
        if(svc.error!=null) status.setText(svc.error);
        if(nowPlaying!=null) refreshNowPlaying();
        if(queuePanel!=null) rebuildQueue();
    }
    void refreshSeek(){
        if(svc==null||svc.duration()<=0) return;
        int p=(int)(svc.position()*1000/svc.duration());
        seek.setProgress(p);
        if(npSeek!=null){ npSeek.setProgress(p);
            npTime.setText(fmt(svc.position()/1000)+" / "+fmt(svc.duration()/1000)); }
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
    void loadHome(){
        setStatus(store.cookie()!=null?"Memuat Home personal...":"Memuat rekomendasi umum (mode tamu)...");
        new Thread(()->{ try{
            homeSections=Innertube.home(store.cookie());
            runOnUiThread(()->{ status.setText(store.cookie()!=null?
                "Home personal":"Rekomendasi umum — login buat yang personal");
                if(tab.equals("Home")) render(); });
        }catch(Exception e){ setStatus("Home gagal: "+e.getMessage()); } }).start();
    }
    void loadCategories(){
        setStatus("Memuat kategori mood & genre...");
        new Thread(()->{ try{ categories=Innertube.categories();
            runOnUiThread(()->{ status.setText(categories.size()+" kategori");
                if(tab.equals("Browse")) render(); });
        }catch(Exception e){ setStatus("Kategori gagal: "+e.getMessage()); } }).start();
    }
    void doSearch(String q){
        if(q.trim().isEmpty()) return;
        tab="Cari"; setStatus("Mencari "+q+"...");
        new Thread(()->{ try{
            List<Track> results=Innertube.search(q.trim());
            List<String[]> pods=new ArrayList<>();
            try{ pods=Innertube.podcastSearch(q.trim()); }catch(Exception ignored){}
            final List<String[]> fp=pods;
            runOnUiThread(()->{ status.setText(results.size()+" lagu · "+fp.size()+" podcast");
                content.removeAllViews();
                content.addView(tv("Lagu",18,TEXT,true)); addTrackRows(results);
                if(!fp.isEmpty()){ content.addView(tv("Podcast",18,TEXT,true));
                    for(String[] c:fp) addPlaylistCard(c); } });
        }catch(Exception e){ setStatus("Cari gagal: "+e.getMessage()); } }).start();
    }
    void openBrowse(String browseId,String params,String title){
        setStatus("Membuka "+title+"...");
        new Thread(()->{ try{
            List<Innertube.Section> secs=Innertube.browsePage(browseId,params,store.cookie());
            runOnUiThread(()->{ status.setText(title); tab="Detail";
                content.removeAllViews();
                content.addView(tv(title,22,TEXT,true));
                renderSections(secs); });
        }catch(Exception e){ setStatus("Gagal membuka: "+e.getMessage()); } }).start();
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

    // ---------- render ----------
    void render(){
        content.removeAllViews();
        if(tab.equals("Home")) renderHome();
        else if(tab.equals("Browse")) renderBrowse();
        else if(tab.equals("Library")) renderLibrary();
        else if(tab.equals("Settings")) renderSettings();
    }
    void sectionTitle(String s){ TextView h=tv(s,18,TEXT,true);
        h.setPadding(0,dp(16),0,dp(8)); content.addView(h); }
    void renderHome(){
        // Speed dial: pin + riwayat + disukai
        List<Track> dial=new ArrayList<>(); Set<String> seen=new HashSet<>();
        for(Track t:store.speedDial()) if(seen.add(t.key())) dial.add(t);
        for(Track t:store.history()) if(seen.add(t.key())) dial.add(t);
        for(Track t:store.playlists().get("Lagu Disukai")) if(seen.add(t.key())) dial.add(t);
        if(!dial.isEmpty()){
            sectionTitle("Speed dial");
            LinearLayout grid=new LinearLayout(this); grid.setOrientation(LinearLayout.VERTICAL);
            int cols=getResources().getDisplayMetrics().widthPixels>dp(700)?6:4;
            for(int i=0;i<Math.min(dial.size(),cols*2);i+=cols){
                LinearLayout row=new LinearLayout(this);
                for(int j=i;j<Math.min(dial.size(),i+cols);j++){
                    final Track t=dial.get(j); final List<Track> q=dial; final int idx=j;
                    LinearLayout cell=new LinearLayout(this);
                    cell.setOrientation(LinearLayout.VERTICAL); cell.setPadding(dp(4),dp(4),dp(4),dp(4));
                    ImageView iv=new ImageView(this);
                    iv.setScaleType(ImageView.ScaleType.CENTER_CROP);
                    iv.setBackground(rounded(CARD,10)); loadCover(t.cover,iv);
                    cell.addView(iv,new LinearLayout.LayoutParams(-1,dp(72)));
                    TextView tt=tv(t.title,11,TEXT,false); tt.setSingleLine(true);
                    tt.setEllipsize(TextUtils.TruncateAt.END); cell.addView(tt);
                    cell.setOnClickListener(v->play(q,idx));
                    cell.setOnLongClickListener(v->{ trackMenu(t); return true; });
                    row.addView(cell,new LinearLayout.LayoutParams(0,-2,1));
                }
                grid.addView(row);
            }
            content.addView(grid);
        }
        // Chips mood
        sectionTitle("Mood");
        HorizontalScrollView hs=new HorizontalScrollView(this);
        hs.setHorizontalScrollBarEnabled(false);
        LinearLayout chips=new LinearLayout(this);
        for(String mood:new String[]{"Santai","Fokus","Semangat!","Sedih","Romantis",
                "Tidur","Olah Raga","Bepergian","Merasa senang","Parti","Gaming"}){
            Button b=btn(mood,CARD,TURQ);
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-2,dp(38));
            lp.rightMargin=dp(8); chips.addView(b,lp);
            b.setOnClickListener(v->{
                if(categories!=null) for(Innertube.Category c:categories)
                    if(c.title.equals(mood)){ openBrowse(
                        "FEmusic_moods_and_genres_category",c.params,mood); return; }
                doSearch("lagu "+mood.toLowerCase()); });
        }
        hs.addView(chips); content.addView(hs);
        if(categories==null) loadCategories();
        if(homeSections==null){ content.addView(tv("Memuat rekomendasi...",15,MUTED,false)); return; }
        // Featured: lagu pertama seksi pertama
        for(Innertube.Section s:homeSections) if(!s.songs.isEmpty()){
            Track f=s.songs.get(0); List<Track> q=s.songs;
            sectionTitle("Featured");
            LinearLayout card=new LinearLayout(this); card.setGravity(Gravity.CENTER_VERTICAL);
            card.setBackground(rounded(CARD,18)); card.setPadding(dp(16),dp(16),dp(16),dp(16));
            ImageView iv=new ImageView(this); iv.setScaleType(ImageView.ScaleType.CENTER_CROP);
            loadCover(f.cover,iv);
            card.addView(iv,new LinearLayout.LayoutParams(dp(120),dp(120)));
            LinearLayout texts=new LinearLayout(this); texts.setOrientation(LinearLayout.VERTICAL);
            texts.setPadding(dp(16),0,0,0);
            texts.addView(tv(f.title,20,TEXT,true));
            texts.addView(tv(f.artist,15,MUTED,false));
            Button play=btn("▶ Putar",SAND,0xFF1A1206);
            play.setOnClickListener(v->play(q,0)); texts.addView(play);
            card.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
            content.addView(card);
            break;
        }
        renderSections(homeSections);
    }
    void renderSections(List<Innertube.Section> secs){
        for(Innertube.Section s:secs){
            if(!s.title.isEmpty()) sectionTitle(s.title);
            if(!s.songs.isEmpty()){
                // baris horizontal kartu lagu
                HorizontalScrollView hs=new HorizontalScrollView(this);
                hs.setHorizontalScrollBarEnabled(false);
                LinearLayout row=new LinearLayout(this);
                List<Track> songs=s.songs;
                for(int i=0;i<songs.size();i++){
                    final int idx=i; Track t=songs.get(i);
                    if(filteredOut(t)) continue;
                    LinearLayout cell=new LinearLayout(this);
                    cell.setOrientation(LinearLayout.VERTICAL); cell.setPadding(dp(4),dp(4),dp(4),dp(4));
                    ImageView iv=new ImageView(this);
                    iv.setScaleType(ImageView.ScaleType.CENTER_CROP);
                    iv.setBackground(rounded(CARD,10)); loadCover(t.cover,iv);
                    cell.addView(iv,new LinearLayout.LayoutParams(dp(128),dp(128)));
                    TextView tt=tv(t.title,13,TEXT,true); tt.setSingleLine(true);
                    tt.setEllipsize(TextUtils.TruncateAt.END); cell.addView(tt);
                    TextView ta=tv(t.artist,12,MUTED,false); ta.setSingleLine(true);
                    ta.setEllipsize(TextUtils.TruncateAt.END); cell.addView(ta);
                    cell.setLayoutParams(new LinearLayout.LayoutParams(dp(136),-2));
                    cell.setOnClickListener(v->play(songs,idx));
                    cell.setOnLongClickListener(v->{ trackMenu(t); return true; });
                    row.addView(cell);
                }
                hs.addView(row); content.addView(hs);
                Button playAll=btn("▶ Putar semua",CARD,TURQ);
                playAll.setOnClickListener(v->play(songs,0));
                content.addView(playAll);
            }
            if(!s.playlists.isEmpty()){
                HorizontalScrollView hs=new HorizontalScrollView(this);
                hs.setHorizontalScrollBarEnabled(false);
                LinearLayout row=new LinearLayout(this);
                for(String[] c:s.playlists){
                    LinearLayout cell=new LinearLayout(this);
                    cell.setOrientation(LinearLayout.VERTICAL); cell.setPadding(dp(4),dp(4),dp(4),dp(4));
                    ImageView iv=new ImageView(this);
                    iv.setScaleType(ImageView.ScaleType.CENTER_CROP);
                    iv.setBackground(rounded(CARD,10)); loadCover(c[3],iv);
                    cell.addView(iv,new LinearLayout.LayoutParams(dp(128),dp(128)));
                    TextView tt=tv(c[0],13,TEXT,true); tt.setSingleLine(true);
                    tt.setEllipsize(TextUtils.TruncateAt.END); cell.addView(tt);
                    TextView ta=tv(c[1],12,MUTED,false); ta.setSingleLine(true);
                    ta.setEllipsize(TextUtils.TruncateAt.END); cell.addView(ta);
                    cell.setLayoutParams(new LinearLayout.LayoutParams(dp(136),-2));
                    cell.setOnClickListener(v->openBrowse(c[2],null,c[0]));
                    row.addView(cell);
                }
                hs.addView(row); content.addView(hs);
            }
        }
    }
    void renderBrowse(){
        sectionTitle("Browse");
        content.addView(tv("Kategori mood & genre dari YouTube Music",14,MUTED,false));
        if(categories==null){ content.addView(tv("Memuat kategori...",15,MUTED,false));
            loadCategories(); return; }
        int cols=getResources().getDisplayMetrics().widthPixels>dp(700)?4:2;
        for(int i=0;i<categories.size();i+=cols){
            LinearLayout row=new LinearLayout(this);
            for(int j=i;j<Math.min(categories.size(),i+cols);j++){
                Innertube.Category c=categories.get(j);
                int base=c.color!=0?c.color:CARD;
                int dark=Color.rgb(Color.red(base)/3,Color.green(base)/3,Color.blue(base)/3);
                TextView cell=tv(c.title,15,0xFFFFFFFF,true);
                cell.setBackground(rounded(dark,14));
                cell.setPadding(dp(14),dp(18),dp(14),dp(18));
                LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,dp(64),1);
                lp.setMargins(dp(4),dp(4),dp(4),dp(4)); cell.setLayoutParams(lp);
                cell.setOnClickListener(v->openBrowse(
                    "FEmusic_moods_and_genres_category",c.params,c.title));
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
        sectionTitle("Library");
        HorizontalScrollView hs=new HorizontalScrollView(this);
        hs.setHorizontalScrollBarEnabled(false);
        LinearLayout chips=new LinearLayout(this);
        for(String f:new String[]{"Semua","Playlist","Album","Artis","Podcast","Di perangkat"}){
            Button b=btn(f,libFilter.equals(f)?SAND:CARD,libFilter.equals(f)?0xFF1A1206:TEXT);
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-2,dp(38));
            lp.rightMargin=dp(8); chips.addView(b,lp);
            b.setOnClickListener(v->{ libFilter=f; render(); });
        }
        hs.addView(chips); content.addView(hs);
        if(libFilter.equals("Semua")||libFilter.equals("Playlist")){
            // Kartu Liked + Downloaded
            LinearLayout row=new LinearLayout(this);
            row.addView(libCard("♥ Lagu Disukai",
                store.playlists().get("Lagu Disukai").size()+" lagu",v->{
                    content.removeAllViews(); sectionTitle("Lagu Disukai");
                    addTrackRows(store.playlists().get("Lagu Disukai")); }),
                new LinearLayout.LayoutParams(0,dp(88),1));
            row.addView(libCard("⬇ Downloaded",store.downloads().size()+" lagu offline",v->{
                    content.removeAllViews(); sectionTitle("Downloaded");
                    if(store.downloads().isEmpty())
                        content.addView(tv("Belum ada unduhan. Menu lagu → Download.",14,MUTED,false));
                    addTrackRows(store.downloads()); }),
                new LinearLayout.LayoutParams(0,dp(88),1));
            content.addView(row);
            Map<String,List<Track>> pls=store.playlists();
            for(Map.Entry<String,List<Track>> e:pls.entrySet()){
                sectionTitle(e.getKey()+"  ·  "+e.getValue().size()+" lagu");
                if(e.getValue().isEmpty())
                    content.addView(tv("Kosong. Menu lagu → Tambah ke playlist.",14,MUTED,false));
                else addTrackRows(e.getValue());
            }
            Button add=btn("+ Playlist baru",CARD,TURQ);
            add.setOnClickListener(v->{
                EditText input=new EditText(this); input.setHint("Nama playlist");
                new AlertDialog.Builder(this).setTitle("Playlist baru").setView(input)
                    .setPositiveButton("Buat",(d,w)->{
                        String name=input.getText().toString().trim();
                        if(!name.isEmpty()){ Map<String,List<Track>> m=store.playlists();
                            if(!m.containsKey(name)) m.put(name,new ArrayList<>());
                            store.savePlaylists(m); render(); } })
                    .setNegativeButton("Batal",null).show(); });
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,dp(48));
            lp.topMargin=dp(16); content.addView(add,lp);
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
            HorizontalScrollView ahs=new HorizontalScrollView(this);
            ahs.setHorizontalScrollBarEnabled(false);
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
                name.setEllipsize(TextUtils.TruncateAt.END); cell.addView(name);
                cell.setLayoutParams(new LinearLayout.LayoutParams(dp(96),-2));
                List<Track> songs=e.getValue(); String an=e.getKey();
                cell.setOnClickListener(v->{
                    String aid=songs.get(0).artistId;
                    if(aid!=null&&!aid.isEmpty()) openBrowse(aid,null,an);
                    else { content.removeAllViews(); sectionTitle(an); addTrackRows(songs); } });
                arow.addView(cell);
            }
            ahs.addView(arow); content.addView(ahs);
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
    LinearLayout libCard(String title,String sub,View.OnClickListener click){
        LinearLayout card=new LinearLayout(this); card.setOrientation(LinearLayout.VERTICAL);
        card.setBackground(rounded(CARD,14)); card.setPadding(dp(14),dp(14),dp(14),dp(14));
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,dp(88),1);
        lp.setMargins(dp(4),dp(8),dp(4),dp(8)); card.setLayoutParams(lp);
        card.addView(tv(title,16,TEXT,true)); card.addView(tv(sub,13,MUTED,false));
        card.setOnClickListener(click); return card;
    }
    void addPlaylistCard(String[] card){
        LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
        row.setBackground(rounded(CARD,14)); row.setPadding(dp(12),dp(10),dp(12),dp(10));
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);
        lp.bottomMargin=dp(8); row.setLayoutParams(lp);
        ImageView iv=new ImageView(this); iv.setScaleType(ImageView.ScaleType.CENTER_CROP);
        row.addView(iv,new LinearLayout.LayoutParams(dp(56),dp(56)));
        loadCover(card[3],iv);
        LinearLayout texts=new LinearLayout(this); texts.setOrientation(LinearLayout.VERTICAL);
        texts.setPadding(dp(12),0,0,0);
        TextView t=tv(card[0],15,TEXT,true); t.setSingleLine(true);
        t.setEllipsize(TextUtils.TruncateAt.END); texts.addView(t);
        TextView s2=tv(card[1],13,MUTED,false); s2.setSingleLine(true);
        s2.setEllipsize(TextUtils.TruncateAt.END); texts.addView(s2);
        row.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
        row.setOnClickListener(v->openBrowse(card[2],null,card[0]));
        content.addView(row);
    }
    void addTrackRows(List<Track> tracks){
        for(int i=0;i<tracks.size();i++){
            final int idx=i; Track t=tracks.get(i);
            if(filteredOut(t)) continue;
            LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
            row.setPadding(dp(8),dp(8),dp(8),dp(8));
            ImageView iv=new ImageView(this); iv.setScaleType(ImageView.ScaleType.CENTER_CROP);
            iv.setBackground(rounded(CARD,8));
            row.addView(iv,new LinearLayout.LayoutParams(dp(52),dp(52)));
            loadCover(t.cover,iv);
            LinearLayout texts=new LinearLayout(this); texts.setOrientation(LinearLayout.VERTICAL);
            texts.setPadding(dp(12),0,dp(8),0);
            TextView title=tv(t.title,15,TEXT,true); title.setSingleLine(true);
            title.setEllipsize(TextUtils.TruncateAt.END); texts.addView(title);
            String sub=t.artist+(t.durationSec>0?"  ·  "+fmt(t.durationSec):"")
                +(store.isDownloaded(t)?"  ·  ⬇ offline":"");
            TextView artist=tv(sub,13,MUTED,false); artist.setSingleLine(true);
            artist.setEllipsize(TextUtils.TruncateAt.END); texts.addView(artist);
            row.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
            TextView menu=iconBtn("⋮"); menu.setOnClickListener(v->trackMenu(t));
            row.addView(menu);
            row.setOnClickListener(v->play(tracks,idx));
            content.addView(row);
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

    // ---------- menu lagu ----------
    void trackMenu(Track t){
        List<String> items=new ArrayList<>(Arrays.asList(
            "▶ Putar","📻 Start radio","⏭ Putar berikutnya","☰ Tambah ke antrean",
            "♥ "+(store.isLiked(t)?"Hapus dari Lagu Disukai":"Sukai"),
            "＋ Tambah ke playlist","↗ Share"));
        if(t.artistId!=null&&!t.artistId.isEmpty()) items.add("👤 View artist");
        if(t.albumId!=null&&!t.albumId.isEmpty()) items.add("💿 View album");
        items.add("♪ Lyric preview");
        if(t.videoId!=null&&!t.videoId.isEmpty()&&!store.isDownloaded(t)) items.add("⬇ Download");
        items.add("📌 "+(store.isPinned(t)?"Lepas dari speed dial":"Pin ke speed dial"));
        items.add("ℹ Details");
        String[] arr=items.toArray(new String[0]);
        new AlertDialog.Builder(this).setTitle(t.title+" — "+t.artist)
            .setItems(arr,(d,w)->{
                String a=arr[w];
                if(a.startsWith("▶")) play(Arrays.asList(t),0);
                else if(a.contains("radio")) startRadio(t);
                else if(a.contains("berikutnya")){ if(svc!=null) svc.playNext(t);
                    toast("Diputar berikutnya"); }
                else if(a.contains("antrean")){ if(svc!=null) svc.addToQueue(t);
                    toast("Masuk antrean"); }
                else if(a.startsWith("♥")){ boolean l=store.toggleLike(t);
                    toast(l?"Masuk Lagu Disukai":"Keluar dari Lagu Disukai"); refreshBar(); }
                else if(a.contains("playlist")) addToPlaylist(t);
                else if(a.contains("Share")) shareTrack(t);
                else if(a.contains("artist")) openBrowse(t.artistId,null,t.artist);
                else if(a.contains("album")) openBrowse(t.albumId,null,t.album);
                else if(a.contains("Lyric")) lyricPreview(t);
                else if(a.contains("Download")) downloadTrack(t);
                else if(a.startsWith("📌")){ boolean p=store.togglePin(t);
                    toast(p?"Dipin ke speed dial":"Dilepas dari speed dial");
                    if(tab.equals("Home")) render(); }
                else if(a.contains("Details")) trackDetails(t);
            }).show();
    }
    void addToPlaylist(Track t){
        Map<String,List<Track>> m=store.playlists();
        String[] names=m.keySet().toArray(new String[0]);
        new AlertDialog.Builder(this).setTitle("Tambah ke playlist")
            .setItems(names,(d,w)->{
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
        new AlertDialog.Builder(this).setTitle("Details").setMessage(msg)
            .setPositiveButton("Tutup",null).show();
    }
    String romanize(String s){
        if(!store.pref("romanization",false)) return s;
        return Normalizer.normalize(s,Normalizer.Form.NFD)
            .replaceAll("\\p{M}","");
    }
    void lyricPreview(Track t){
        setStatus("Memuat lirik "+t.title+"...");
        new Thread(()->{ Lyrics l=Lyrics.fetch(t);
            runOnUiThread(()->{ status.setText("");
                if(l==null||l.lines.isEmpty()){
                    new AlertDialog.Builder(this).setTitle(t.title)
                        .setMessage("Lirik tidak ketemu di LRCLIB.")
                        .setPositiveButton("Tutup",null).show(); return; }
                StringBuilder sb=new StringBuilder();
                for(int i=0;i<Math.min(12,l.lines.size());i++)
                    sb.append(romanize(l.lines.get(i).text)).append("\n");
                if(l.lines.size()>12) sb.append("…");
                new AlertDialog.Builder(this).setTitle("♪ "+t.title)
                    .setMessage(sb.toString())
                    .setPositiveButton("Tutup",null).show(); });
        }).start();
    }
    void startRadio(Track t){
        if(t.videoId==null||t.videoId.isEmpty()){ toast("Radio butuh lagu streaming"); return; }
        setStatus("Memuat radio "+t.title+"...");
        new Thread(()->{ try{ List<Track> radio=Innertube.radio(t.videoId);
            runOnUiThread(()->{ status.setText("Radio "+t.title+" · "+radio.size()+" lagu");
                tab="Detail"; content.removeAllViews();
                sectionTitle("📻 "+t.title+" Radio");
                Button playAll=btn("▶ Putar radio",SAND,0xFF1A1206);
                playAll.setOnClickListener(v->play(radio,0)); content.addView(playAll);
                addTrackRows(radio); play(radio,0); });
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
            HttpURLConnection c=(HttpURLConnection)new URL(s.url).openConnection();
            c.setRequestProperty("User-Agent",Innertube.UA);
            InputStream is=c.getInputStream(); FileOutputStream fos=new FileOutputStream(out);
            byte[] buf=new byte[65536]; int n; long total=0;
            while((n=is.read(buf))>0){ fos.write(buf,0,n); total+=n; }
            fos.close(); is.close();
            Track d=t.copy(); d.localUri=out.getAbsolutePath();
            if(s.durationSec>0) d.durationSec=s.durationSec;
            store.addDownload(d);
            final long kb=total/1024;
            runOnUiThread(()->{ status.setText("Offline: "+t.title+" ("+kb+" KB)");
                toast("Download selesai, bisa diputar offline"); });
        }catch(Exception e){ setStatus("Download gagal: "+e.getMessage()); } }).start();
    }
    void showCast(){
        MediaRouter router=(MediaRouter)getSystemService(MEDIA_ROUTER_SERVICE);
        List<String> names=new ArrayList<>(); List<MediaRouter.RouteInfo> routes=new ArrayList<>();
        for(int i=0;i<router.getRouteCount();i++){
            MediaRouter.RouteInfo r=router.getRouteAt(i);
            if((r.getSupportedTypes()&MediaRouter.ROUTE_TYPE_LIVE_AUDIO)!=0){
                routes.add(r);
                names.add(r.getName().toString()
                    +(r==router.getSelectedRoute(MediaRouter.ROUTE_TYPE_LIVE_AUDIO)?"  ✓":"")); }
        }
        if(names.isEmpty()) names.add("Tidak ada perangkat audio ketemu");
        new AlertDialog.Builder(this).setTitle("Cast / output audio")
            .setMessage("Perangkat yang kelihatan sistem. Transfer cast penuh "
                +"(Chromecast) belum bisa di Oasis — pilih route sistem di sini, "
                +"suara ikut route itu kalau didukung perangkat.")
            .setItems(names.toArray(new String[0]),(d,w)->{
                if(w<routes.size()){
                    router.selectRoute(MediaRouter.ROUTE_TYPE_LIVE_AUDIO,routes.get(w));
                    toast("Output: "+routes.get(w).getName()); } })
            .setNegativeButton("Tutup",null).show();
    }
    void showSleep(){
        if(svc==null) return;
        String[] opts={"Mati","Akhir lagu ini","15 menit","30 menit","45 menit","60 menit"};
        new AlertDialog.Builder(this).setTitle("🌙 Sleep timer · sekarang "+svc.sleepLabel())
            .setItems(opts,(d,w)->{
                if(w==0) svc.clearSleep();
                else if(w==1) svc.setSleepEndOfSong();
                else svc.setSleepMinutes(new int[]{0,0,15,30,45,60}[w]);
                toast("Sleep timer: "+svc.sleepLabel()); }).show();
    }
    // ---------- queue drag reorder ----------
    void showQueue(){
        if(svc==null||svc.queue.isEmpty()){ toast("Antrean kosong"); return; }
        if(queuePanel!=null){ root.removeView(queuePanel); queuePanel=null; return; }
        queuePanel=new LinearLayout(this); queuePanel.setOrientation(LinearLayout.VERTICAL);
        queuePanel.setBackgroundColor(BG); queuePanel.setPadding(dp(16),dp(16),dp(16),dp(16));
        LinearLayout head=new LinearLayout(this); head.setGravity(Gravity.CENTER_VERTICAL);
        head.addView(tv("Up next",20,TEXT,true));
        View sp=new View(this); head.addView(sp,new LinearLayout.LayoutParams(0,1,1));
        Button clear=btn("Clear",CARD,TURQ);
        clear.setOnClickListener(v->{ svc.clearQueueUpcoming(); rebuildQueue(); });
        head.addView(clear);
        TextView close=iconBtn("✕");
        close.setOnClickListener(v->{ root.removeView(queuePanel); queuePanel=null; });
        head.addView(close);
        queuePanel.addView(head);
        queuePanel.addView(tv("Seret ≡ buat urut ulang, ⋮ buat menu",13,MUTED,false));
        ScrollView scroll=new ScrollView(this);
        LinearLayout list=new LinearLayout(this); list.setOrientation(LinearLayout.VERTICAL);
        list.setTag("queuelist"); scroll.addView(list);
        queuePanel.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        root.addView(queuePanel,new FrameLayout.LayoutParams(-1,-1));
        rebuildQueue();
    }
    void rebuildQueue(){
        if(queuePanel==null||svc==null) return;
        LinearLayout list=(LinearLayout)queuePanel.findViewWithTag("queuelist");
        if(list==null) return;
        list.removeAllViews();
        for(int i=0;i<svc.queue.size();i++){
            final int idx=i; Track t=svc.queue.get(i);
            LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
            row.setPadding(dp(8),dp(8),dp(8),dp(8));
            if(idx==svc.index) row.setBackground(rounded(CARD,12));
            ImageView iv=new ImageView(this); iv.setScaleType(ImageView.ScaleType.CENTER_CROP);
            loadCover(t.cover,iv);
            row.addView(iv,new LinearLayout.LayoutParams(dp(44),dp(44)));
            LinearLayout texts=new LinearLayout(this); texts.setOrientation(LinearLayout.VERTICAL);
            texts.setPadding(dp(10),0,dp(8),0);
            TextView tt=tv((idx==svc.index?"▶ ":"")+t.title,14,idx==svc.index?SAND:TEXT,true);
            tt.setSingleLine(true); tt.setEllipsize(TextUtils.TruncateAt.END); texts.addView(tt);
            TextView ta=tv(t.artist+(t.durationSec>0?" · "+fmt(t.durationSec):""),12,MUTED,false);
            ta.setSingleLine(true); ta.setEllipsize(TextUtils.TruncateAt.END); texts.addView(ta);
            row.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
            TextView menu=iconBtn("⋮"); menu.setOnClickListener(v->{
                String[] opts={"Putar sekarang","Menu lagu","Hapus dari antrean"};
                new AlertDialog.Builder(this).setTitle(t.title).setItems(opts,(d,w)->{
                    if(w==0) play(svc.queue,idx);
                    else if(w==1) trackMenu(t);
                    else { svc.removeQueue(idx); rebuildQueue(); } }).show(); });
            row.addView(menu);
            TextView handle=iconBtn("≡"); handle.setTextColor(MUTED);
            final int[] startY={0}; final int[] cur={idx};
            handle.setOnTouchListener((v,ev)->{
                if(ev.getAction()==MotionEvent.ACTION_DOWN){
                    startY[0]=(int)ev.getRawY(); cur[0]=idx; return true; }
                if(ev.getAction()==MotionEvent.ACTION_MOVE){
                    int dy=(int)ev.getRawY()-startY[0];
                    int steps=dy/dp(60);
                    int target=Math.max(0,Math.min(svc.queue.size()-1,idx+steps));
                    if(target!=cur[0]){ svc.moveQueue(cur[0],target); cur[0]=target;
                        rebuildQueue(); }
                    return true; }
                return false; });
            row.addView(handle);
            row.setOnClickListener(v->play(svc.queue,idx));
            list.addView(row);
        }
    }

    // ---------- Now Playing fullscreen: cover kiri, lirik kanan ----------
    public class VinylView extends View {
        Bitmap bmp=null; float angle=0; boolean playing=false; long last=0;
        VinylView(Context c){ super(c); }
        protected void onDraw(Canvas cv){
            super.onDraw(cv);
            long now=System.currentTimeMillis();
            if(playing&&last>0) angle=(angle+(now-last)*0.06f)%360f; // 60°/dtk
            last=now;
            float cx=getWidth()/2f, cy=getHeight()/2f;
            float r=Math.min(cx,cy)*0.72f;
            Paint p=new Paint(Paint.ANTI_ALIAS_FLAG);
            // riak resonansi tidak beraturan organik
            for(int ring=0;ring<3;ring++){
                float rr=r+dp(10+ring*14)+((now/40+ring*30)%30)/30f*dp(10);
                float alpha=90-ring*28-((now/40+ring*30)%30);
                p.setStyle(Paint.Style.STROKE); p.setStrokeWidth(dp(2));
                p.setColor(TURQ); p.setAlpha(Math.max(0,(int)alpha));
                Path path=new Path();
                for(int a=0;a<=360;a+=6){
                    double rad=Math.toRadians(a);
                    float wob=1f+0.035f*(float)Math.sin(rad*3+ring*1.7)
                        +0.025f*(float)Math.sin(rad*5-ring);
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
        }
    }
    void showNowPlaying(){
        if(svc==null||svc.current()==null){ toast("Belum ada lagu"); return; }
        if(nowPlaying!=null) return;
        boolean wide=getResources().getDisplayMetrics().widthPixels
            >getResources().getDisplayMetrics().heightPixels;
        nowPlaying=new LinearLayout(this);
        nowPlaying.setOrientation(wide?LinearLayout.HORIZONTAL:LinearLayout.VERTICAL);
        nowPlaying.setBackgroundColor(BG); nowPlaying.setPadding(dp(20),dp(16),dp(20),dp(20));
        LinearLayout left=new LinearLayout(this); left.setOrientation(LinearLayout.VERTICAL);
        left.setGravity(Gravity.CENTER_HORIZONTAL);
        LinearLayout topRow=new LinearLayout(this); topRow.setGravity(Gravity.CENTER_VERTICAL);
        TextView close=iconBtn("⌄"); close.setOnClickListener(v->hideNowPlaying());
        topRow.addView(close);
        View sp=new View(this); topRow.addView(sp,new LinearLayout.LayoutParams(0,1,1));
        TextView cast=iconBtn("📡"); cast.setOnClickListener(v->showCast()); topRow.addView(cast);
        TextView menu=iconBtn("⋮");
        menu.setOnClickListener(v->{ if(svc.current()!=null) trackMenu(svc.current()); });
        topRow.addView(menu);
        left.addView(topRow,new LinearLayout.LayoutParams(-1,-2));
        vinyl=new VinylView(this);
        int vs=wide?dp(320):dp(260);
        left.addView(vinyl,new LinearLayout.LayoutParams(vs,vs));
        TextView title=tv("",20,TEXT,true); title.setGravity(Gravity.CENTER); title.setTag("nptitle");
        TextView artist=tv("",15,MUTED,false); artist.setGravity(Gravity.CENTER); artist.setTag("npartist");
        left.addView(title); left.addView(artist);
        npSeek=new SeekBar(this); npSeek.setMax(1000);
        npSeek.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener(){
            public void onProgressChanged(SeekBar s,int p,boolean user){}
            public void onStartTrackingTouch(SeekBar s){}
            public void onStopTrackingTouch(SeekBar s){
                if(svc!=null) svc.seek(svc.duration()*s.getProgress()/1000); } });
        left.addView(npSeek,new LinearLayout.LayoutParams(-1,-2));
        npTime=tv("0:00 / 0:00",13,MUTED,false); npTime.setGravity(Gravity.CENTER);
        left.addView(npTime);
        LinearLayout controls=new LinearLayout(this); controls.setGravity(Gravity.CENTER);
        TextView shuffle=iconBtn("🔀");
        shuffle.setTextColor(svc.shuffle?TURQ:MUTED);
        shuffle.setOnClickListener(v->{ svc.shuffle=!svc.shuffle;
            store.setPref("shuffle",svc.shuffle);
            shuffle.setTextColor(svc.shuffle?TURQ:MUTED);
            toast("Shuffle "+(svc.shuffle?"nyala":"mati")); });
        controls.addView(shuffle);
        TextView prev=iconBtn("⏮"); prev.setOnClickListener(v->svc.prev()); controls.addView(prev);
        npPlay=iconBtn(svc.playing?"⏸":"▶"); npPlay.setTextColor(SAND); npPlay.setTextSize(36);
        npPlay.setOnClickListener(v->svc.toggle()); controls.addView(npPlay);
        TextView next=iconBtn("⏭"); next.setOnClickListener(v->svc.next()); controls.addView(next);
        TextView repeat=iconBtn("🔁");
        repeat.setTextColor(svc.repeat>0?TURQ:MUTED);
        repeat.setOnClickListener(v->{ svc.repeat=(svc.repeat+1)%3;
            store.setPrefI("repeat",svc.repeat);
            repeat.setTextColor(svc.repeat>0?TURQ:MUTED);
            toast("Repeat "+new String[]{"mati","semua","satu lagu"}[svc.repeat]); });
        controls.addView(repeat);
        left.addView(controls);
        LinearLayout tools=new LinearLayout(this); tools.setGravity(Gravity.CENTER);
        TextView heart=iconBtn(store.isLiked(svc.current())?"♥":"♡");
        heart.setTextColor(store.isLiked(svc.current())?SAND:TEXT);
        heart.setOnClickListener(v->{ boolean l=store.toggleLike(svc.current());
            heart.setText(l?"♥":"♡"); heart.setTextColor(l?SAND:TEXT); refreshBar(); });
        tools.addView(heart);
        TextView queue=iconBtn("☰"); queue.setOnClickListener(v->showQueue()); tools.addView(queue);
        TextView sleep=iconBtn("🌙"); sleep.setOnClickListener(v->showSleep()); tools.addView(sleep);
        TextView radio=iconBtn("📻");
        radio.setOnClickListener(v->startRadio(svc.current())); tools.addView(radio);
        left.addView(tools);
        nowPlaying.addView(left,wide
            ?new LinearLayout.LayoutParams(0,-1,1)
            :new LinearLayout.LayoutParams(-1,-2));
        LinearLayout right=new LinearLayout(this); right.setOrientation(LinearLayout.VERTICAL);
        right.addView(tv("Lirik",16,TEXT,true));
        lyricList=new ListView(this); lyricList.setDivider(null);
        lyricList.setBackgroundColor(Color.TRANSPARENT);
        right.addView(lyricList,new LinearLayout.LayoutParams(-1,0,1));
        nowPlaying.addView(right,wide
            ?new LinearLayout.LayoutParams(0,-1,1)
            :new LinearLayout.LayoutParams(-1,0,1));
        root.addView(nowPlaying,new FrameLayout.LayoutParams(-1,-1));
        shownLyrics=null; activeLyric=-1;
        refreshNowPlaying();
    }
    void hideNowPlaying(){ if(nowPlaying!=null){ root.removeView(nowPlaying);
        nowPlaying=null; lyricList=null; shownLyrics=null; vinyl=null; npSeek=null; } }
    public void onBackPressed(){
        if(queuePanel!=null){ root.removeView(queuePanel); queuePanel=null; }
        else if(nowPlaying!=null) hideNowPlaying();
        else super.onBackPressed(); }
    void refreshNowPlaying(){
        if(nowPlaying==null||svc==null||svc.current()==null) return;
        Track t=svc.current();
        ((TextView)nowPlaying.findViewWithTag("nptitle")).setText(t.title);
        ((TextView)nowPlaying.findViewWithTag("npartist")).setText(t.artist);
        if(vinyl!=null) loadCoverBitmap(t.cover,b->{ if(vinyl!=null){ vinyl.bmp=b; vinyl.invalidate(); } });
        if(svc.lyrics!=null&&svc.lyrics.lines!=shownLyrics){
            shownLyrics=svc.lyrics.lines; activeLyric=-1;
            ArrayAdapter<Lyrics.Line> adapter=new ArrayAdapter<Lyrics.Line>(this,0,shownLyrics){
                public View getView(int pos,View convert,ViewGroup parent){
                    TextView tv=convert!=null?(TextView)convert:new TextView(MainActivity.this);
                    tv.setText(romanize(getItem(pos).text)); tv.setGravity(Gravity.CENTER);
                    tv.setPadding(dp(16),dp(10),dp(16),dp(10));
                    boolean active=pos==activeLyric;
                    tv.setTextSize(active?20:16);
                    tv.setTextColor(active?SAND:MUTED);
                    tv.setTypeface(null,active?Typeface.BOLD:Typeface.NORMAL);
                    tv.setBackground(active?rounded(CARD,14):null);
                    return tv; } };
            lyricList.setAdapter(adapter);
            lyricList.setOnItemClickListener((p,v,pos,id)->{
                if(svc.lyrics.synced) svc.seek(shownLyrics.get(pos).ms); });
        } else if(svc.lyrics==null&&shownLyrics!=null){
            shownLyrics=null; lyricList.setAdapter(null);
        }
    }
    void updateActiveLyric(){
        if(shownLyrics==null||shownLyrics.isEmpty()||svc==null) return;
        long pos=svc.position(); int idx=0;
        for(int i=0;i<shownLyrics.size();i++) if(shownLyrics.get(i).ms<=pos) idx=i;
        if(idx!=activeLyric){ activeLyric=idx;
            if(lyricList.getAdapter()!=null)
                ((ArrayAdapter)lyricList.getAdapter()).notifyDataSetChanged();
            int h=lyricList.getHeight();
            lyricList.setSelectionFromTop(idx,Math.max(0,h/2-dp(28)));
        }
    }

    // ---------- Settings ----------
    void settingHeader(String s){ TextView h=tv(s,14,TURQ,true);
        h.setPadding(0,dp(18),0,dp(6)); content.addView(h); }
    void toggleRow(String label,String note,String key,boolean def){
        LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(dp(4),dp(8),dp(4),dp(8));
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
    void selectRow(String label,String key,String[] opts,String def){
        LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(dp(4),dp(10),dp(4),dp(10));
        row.addView(tv(label,15,TEXT,false),new LinearLayout.LayoutParams(0,-2,1));
        TextView val=tv(store.prefS(key,def)+"  ›",14,TURQ,false); row.addView(val);
        row.setOnClickListener(v->new AlertDialog.Builder(this).setTitle(label)
            .setItems(opts,(d,w)->{ store.setPrefS(key,opts[w]); val.setText(opts[w]+"  ›");
                if(key.startsWith("quality")) applyQuality(); }).show());
        content.addView(row);
    }
    void actionRow(String label,String note,View.OnClickListener click){
        LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(dp(4),dp(10),dp(4),dp(10));
        LinearLayout texts=new LinearLayout(this); texts.setOrientation(LinearLayout.VERTICAL);
        texts.addView(tv(label,15,TEXT,false));
        if(note!=null) texts.addView(tv(note,12,MUTED,false));
        row.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
        row.addView(tv("›",16,MUTED,false));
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
        sectionTitle("Settings");
        settingHeader("Umum");
        toggleRow("Notifications","Notifikasi media pas lagu jalan","notifications",true);
        actionRow("Library tabs","Filter Library: Semua/Playlist/Album/Artis/Podcast/Di perangkat",
            v->{ tab="Library"; render(); });
        settingHeader("Tampilan");
        LinearLayout themeRow=new LinearLayout(this); themeRow.setGravity(Gravity.CENTER_VERTICAL);
        themeRow.setPadding(dp(4),dp(10),dp(4),dp(10));
        themeRow.addView(tv("Theme",15,TEXT,false),new LinearLayout.LayoutParams(0,-2,1));
        String[] themes={"Biru teal Oasis","Gelap netral","Pasir terang"};
        themeRow.addView(tv(themes[store.prefI("theme",0)]+"  ›",14,TURQ,false));
        themeRow.setOnClickListener(v->new AlertDialog.Builder(this).setTitle("Theme")
            .setItems(themes,(d,w)->{ store.setPrefI("theme",w); recreate(); }).show());
        content.addView(themeRow);
        toggleRow("Keep screen on","Layar tetap nyala selama Oasis kebuka","keep_screen",false);
        settingHeader("Lirik");
        toggleRow("Romanization","Tanda diakritik lirik disederhanakan ke Latin polos",
            "romanization",false);
        actionRow("AI translator","Belum bisa: belum ada layanan terjemahan yang tersambung",
            v->toast("AI translator belum tersedia di Oasis"));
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
        settingHeader("Storage");
        long cacheKb=dirSize(getCacheDir())/1024;
        long dlKb=dirSize(new File(getFilesDir(),"downloads"))/1024;
        actionRow("Clear cache","Cache sekarang "+cacheKb+" KB",v->{
            deleteDir(getCacheDir()); imgCache.clear(); toast("Cache dibersihkan"); render(); });
        actionRow("Remove all downloads","Unduhan offline "+dlKb+" KB · "
            +store.downloads().size()+" lagu",v->
            new AlertDialog.Builder(this).setTitle("Hapus semua unduhan?")
                .setPositiveButton("Hapus",(d,w)->{
                    deleteDir(new File(getFilesDir(),"downloads"));
                    store.clearDownloads(); toast("Unduhan dihapus"); render(); })
                .setNegativeButton("Batal",null).show());
        settingHeader("Akun & update");
        actionRow(store.cookie()!=null?"Logout YouTube":"Login YouTube",
            store.cookie()!=null?"Sesi aktif":"Mode tamu tetap full fitur",v->{
                if(store.cookie()!=null){ store.clearCookie(); loadHome(); render(); }
                else toast("Login dari tombol di atas"); });
        toggleRow("Cek update otomatis","Pas Oasis dibuka","auto_update",true);
        actionRow("Check for updates","In-app update Oasis",v->Updater.check(this,true));
        settingHeader("About");
        content.addView(tv("Oasis 2.0\nOpen Audio Streaming & Internal Songs\n"
            +"YouTube Music + file lokal. Lirik LRCLIB.\n"
            +"Oasis tidak berafiliasi dengan YouTube/Google. "
            +"Playback memakai antarmuka privat YouTube Music dan bisa berubah "
            +"kalau YouTube mengubahnya.",14,MUTED,false));
        actionRow("About & licenses","Lisensi komponen",v->
            new AlertDialog.Builder(this).setTitle("About & licenses")
                .setMessage("Oasis 2.0 — Open Audio Streaming & Internal Songs\n\n"
                    +"• Lirik: LRCLIB (lrclib.net)\n"
                    +"• Streaming: antarmuka privat YouTube Music (innertube)\n"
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
        new AlertDialog.Builder(this).setTitle("Equalizer").setView(box)
            .setPositiveButton("Selesai",null).show();
    }
    // Login simpel: WebView Google, cookie SAPISID disimpan terenkripsi.
    void showLogin(Button loginBtn){
        WebView web=new WebView(this);
        web.getSettings().setJavaScriptEnabled(true);
        web.getSettings().setDomStorageEnabled(true);
        android.webkit.CookieManager.getInstance().setAcceptCookie(true);
        android.webkit.CookieManager.getInstance().setAcceptThirdPartyCookies(web,true);
        AlertDialog dialog=new AlertDialog.Builder(this)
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
                    loginBtn.setText("Logout");
                    toast("Login berhasil, memuat Home personal");
                    loadHome();
                }
            } });
        dialog.show();
        web.loadUrl("https://accounts.google.com/ServiceLogin?service=youtube"+
            "&continue=https://music.youtube.com/");
    }
    protected void onDestroy(){ handler.removeCallbacks(tick); super.onDestroy(); }
}
