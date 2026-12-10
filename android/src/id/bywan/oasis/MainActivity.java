package id.bywan.oasis;
import android.*; import android.app.*; import android.content.*; import android.content.pm.PackageManager;
import android.database.Cursor; import android.graphics.*; import android.graphics.drawable.*;
import android.net.Uri; import android.os.*; import android.provider.MediaStore;
import android.text.*; import android.view.*; import android.webkit.*;
import android.widget.*;
import java.io.*; import java.net.*; import java.util.*; import java.util.concurrent.*;

// UI Oasis Android: biru teal, logo gelombang, Home/Cari/Library/Lokal,
// player bar, Now Playing + lirik center-middle, antrean, playlist/like.
public class MainActivity extends Activity {
    static final int BG=0xFF01090C, PANEL=0xFF04141B, CARD=0xFF09222C,
        TURQ=0xFF3ED6C5, SAND=0xFFF2C078, TEXT=0xFFE8F4F2, MUTED=0xFF8FB3B8;
    Store store; PlayerService svc;
    LinearLayout content, playerBar; TextView status, barTitle, barArtist, playBtn, heartBtn;
    ImageView barCover; SeekBar seek; Handler handler=new Handler(Looper.getMainLooper());
    String tab="Home"; List<Innertube.Section> homeSections=null;
    ExecutorService imgPool=Executors.newFixedThreadPool(4);
    Map<String,Bitmap> imgCache=new LinkedHashMap<String,Bitmap>(32,0.75f,true){
        protected boolean removeEldestEntry(Map.Entry<String,Bitmap> e){ return size()>48; } };
    FrameLayout root; LinearLayout nowPlaying=null; ListView lyricList=null;
    List<Lyrics.Line> shownLyrics=null; int activeLyric=-1;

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

    protected void onCreate(Bundle saved){
        super.onCreate(saved);
        store=new Store(this);
        startForegroundService(new Intent(this,PlayerService.class));
        root=new FrameLayout(this); root.setBackgroundColor(BG);
        LinearLayout col=new LinearLayout(this); col.setOrientation(LinearLayout.VERTICAL);
        // Header: logo + Oasis + login
        LinearLayout header=new LinearLayout(this); header.setGravity(Gravity.CENTER_VERTICAL);
        header.setPadding(dp(16),dp(12),dp(16),dp(8));
        ImageView logo=new ImageView(this);
        logo.setImageResource(R.mipmap.ic_launcher);
        header.addView(logo,new LinearLayout.LayoutParams(dp(40),dp(40)));
        TextView name=tv("  Oasis",22,TEXT,true); header.addView(name);
        View spacer=new View(this);
        header.addView(spacer,new LinearLayout.LayoutParams(0,1,1));
        Button login=btn(store.cookie()!=null?"Logout":"Login YouTube",CARD,TURQ);
        login.setOnClickListener(v->{ if(store.cookie()!=null){
                store.clearCookie(); login.setText("Login YouTube");
                toast("Logout, kembali mode tamu"); loadHome(); }
            else showLogin(login); });
        header.addView(login);
        col.addView(header);
        // Search tengah
        LinearLayout searchRow=new LinearLayout(this); searchRow.setPadding(dp(16),0,dp(16),dp(8));
        EditText search=new EditText(this); search.setHint("Cari lagu, artis, album...");
        search.setHintTextColor(MUTED); search.setTextColor(TEXT);
        search.setBackground(rounded(CARD,14)); search.setPadding(dp(16),dp(10),dp(16),dp(10));
        search.setSingleLine(true);
        searchRow.addView(search,new LinearLayout.LayoutParams(0,dp(48),1));
        Button go=btn("Cari",SAND,0xFF1A1206);
        LinearLayout.LayoutParams gp=new LinearLayout.LayoutParams(dp(72),dp(48));
        gp.leftMargin=dp(8); searchRow.addView(go,gp);
        go.setOnClickListener(v->doSearch(search.getText().toString()));
        search.setOnEditorActionListener((v,a,e)->{ doSearch(search.getText().toString()); return true; });
        col.addView(searchRow);
        // Tabs
        LinearLayout tabs=new LinearLayout(this); tabs.setPadding(dp(16),0,dp(16),dp(8));
        for(String t:new String[]{"Home","Library","Lokal","Settings"}){
            Button b=btn(t,CARD,TEXT);
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,dp(40),1);
            lp.rightMargin=dp(8); tabs.addView(b,lp);
            b.setOnClickListener(v->{ tab=t; render(); });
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
        Updater.check(this,false);
        handler.post(tick);
    }
    void bindService(){ svc=PlayerService.instance;
        if(svc!=null) svc.listener=()->runOnUiThread(this::refreshBar);
        refreshBar(); }
    Runnable tick=new Runnable(){ public void run(){
        if(svc==null) bindService();
        refreshSeek(); handler.postDelayed(this,500); } };
    void toast(String s){ Toast.makeText(this,s,Toast.LENGTH_LONG).show(); }
    void setStatus(String s){ runOnUiThread(()->status.setText(s)); }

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
        barArtist=tv("Pilih lagu dari Home atau Cari",13,MUTED,false);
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
        playerBar.setOnClickListener(v->showNowPlaying());
        return playerBar;
    }
    TextView iconBtn(String s){ TextView t=tv(s,22,TEXT,false);
        t.setGravity(Gravity.CENTER); t.setPadding(dp(8),dp(4),dp(8),dp(4)); return t; }
    void refreshBar(){
        if(svc==null) return;
        Track t=svc.current();
        if(t!=null){ barTitle.setText(t.title); barArtist.setText(t.artist);
            heartBtn.setText(store.isLiked(t)?"♥":"♡");
            heartBtn.setTextColor(store.isLiked(t)?SAND:TEXT);
            loadCover(t.cover,barCover);
        }
        playBtn.setText(svc.loading?"…":svc.playing?"⏸":"▶");
        if(svc.error!=null) status.setText(svc.error);
        if(nowPlaying!=null) refreshNowPlaying();
    }
    void refreshSeek(){
        if(svc==null||svc.duration()<=0) return;
        seek.setProgress((int)(svc.position()*1000/svc.duration()));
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
    void loadHome(){
        setStatus(store.cookie()!=null?"Memuat Home personal...":"Memuat rekomendasi umum (mode tamu)...");
        new Thread(()->{ try{
            homeSections=Innertube.home(store.cookie());
            runOnUiThread(()->{ status.setText(store.cookie()!=null?
                "Home personal":"Rekomendasi umum — login buat yang personal"); render(); });
        }catch(Exception e){ setStatus("Home gagal: "+e.getMessage()); } }).start();
    }
    void doSearch(String q){
        if(q.trim().isEmpty()) return;
        tab="Cari"; setStatus("Mencari "+q+"...");
        new Thread(()->{ try{
            List<Track> results=Innertube.search(q.trim());
            runOnUiThread(()->{ status.setText(results.size()+" hasil");
                content.removeAllViews(); addTrackRows(results); });
        }catch(Exception e){ setStatus("Cari gagal: "+e.getMessage()); } }).start();
    }
    void render(){
        content.removeAllViews();
        if(tab.equals("Home")){
            if(homeSections==null){ content.addView(tv("Memuat...",15,MUTED,false)); return; }
            for(Innertube.Section s:homeSections){
                TextView h=tv(s.title,18,TEXT,true); h.setPadding(0,dp(14),0,dp(8));
                content.addView(h);
                if(!s.songs.isEmpty()){
                    Button playAll=btn("▶ Putar semua",SAND,0xFF1A1206);
                    List<Track> songs=s.songs;
                    playAll.setOnClickListener(v->play(songs,0));
                    content.addView(playAll);
                    addTrackRows(s.songs);
                }
                for(String[] card:s.playlists) addPlaylistCard(card);
            }
        } else if(tab.equals("Library")){
            Map<String,List<Track>> pls=store.playlists();
            for(Map.Entry<String,List<Track>> e:pls.entrySet()){
                TextView h=tv(e.getKey()+"  ·  "+e.getValue().size()+" lagu",18,TEXT,true);
                h.setPadding(0,dp(14),0,dp(8)); content.addView(h);
                if(e.getValue().isEmpty())
                    content.addView(tv("Kosong. Ketuk ♥ atau + di lagu buat nambah.",14,MUTED,false));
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
        } else if(tab.equals("Lokal")){
            loadLocal();
        } else if(tab.equals("Settings")){
            content.addView(tv("Settings",20,TEXT,true));
            Button upd=btn("Cek update",CARD,TURQ);
            upd.setOnClickListener(v->Updater.check(this,true));
            content.addView(upd);
            TextView about=tv("\nOasis 1.0\nOpen Audio Streaming & Internal Songs\n"+
                "YouTube Music + file lokal. Lirik LRCLIB.\n"+
                (store.cookie()!=null?"Login YouTube aktif.":"Mode tamu — semua fitur jalan, login buat Home personal."),
                14,MUTED,false);
            content.addView(about);
        }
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
        texts.addView(tv(card[0],15,TEXT,true));
        texts.addView(tv(card[1],13,MUTED,false));
        row.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
        row.setOnClickListener(v->{
            setStatus("Membuka "+card[0]+"...");
            new Thread(()->{ try{
                List<Track> tracks=Innertube.playlistTracks(card[2],store.cookie());
                runOnUiThread(()->{ status.setText(card[0]+" · "+tracks.size()+" lagu");
                    content.removeAllViews();
                    content.addView(tv(card[0],20,TEXT,true));
                    Button playAll=btn("▶ Putar semua",SAND,0xFF1A1206);
                    playAll.setOnClickListener(x->play(tracks,0));
                    content.addView(playAll); addTrackRows(tracks); });
            }catch(Exception e){ setStatus("Playlist gagal: "+e.getMessage()); } }).start();
        });
        content.addView(row);
    }
    void addTrackRows(List<Track> tracks){
        for(int i=0;i<tracks.size();i++){
            final int idx=i; Track t=tracks.get(i);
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
            String sub=t.artist+(t.durationSec>0?"  ·  "+fmt(t.durationSec):"");
            TextView artist=tv(sub,13,MUTED,false); artist.setSingleLine(true);
            artist.setEllipsize(TextUtils.TruncateAt.END); texts.addView(artist);
            row.addView(texts,new LinearLayout.LayoutParams(0,-2,1));
            TextView plus=iconBtn("+"); plus.setTextColor(TURQ);
            plus.setOnClickListener(v->addToPlaylist(t));
            row.addView(plus);
            row.setOnClickListener(v->play(tracks,idx));
            content.addView(row);
        }
    }
    String fmt(long sec){ return (sec/60)+":"+String.format("%02d",sec%60); }
    void play(List<Track> q,int idx){
        if(svc==null) bindService();
        if(svc!=null){ svc.playQueue(q,idx); refreshBar(); }
        else toast("Player belum siap, coba lagi");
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
    void showQueue(){
        if(svc==null||svc.queue.isEmpty()){ toast("Antrean kosong"); return; }
        String[] names=new String[svc.queue.size()];
        for(int i=0;i<names.length;i++)
            names[i]=(i==svc.index?"▶ ":"")+svc.queue.get(i).title+" — "+svc.queue.get(i).artist;
        new AlertDialog.Builder(this).setTitle("Antrean")
            .setItems(names,(d,w)->play(svc.queue,w)).show();
    }
    // Now Playing + lirik center-middle
    void showNowPlaying(){
        if(svc==null||svc.current()==null){ toast("Belum ada lagu"); return; }
        if(nowPlaying!=null) return;
        nowPlaying=new LinearLayout(this); nowPlaying.setOrientation(LinearLayout.VERTICAL);
        nowPlaying.setBackgroundColor(BG); nowPlaying.setPadding(dp(20),dp(16),dp(20),dp(20));
        TextView close=iconBtn("⌄"); close.setGravity(Gravity.LEFT);
        close.setOnClickListener(v->hideNowPlaying());
        nowPlaying.addView(close);
        ImageView cover=new ImageView(this); cover.setScaleType(ImageView.ScaleType.CENTER_CROP);
        cover.setTag("npcover");
        LinearLayout.LayoutParams cp=new LinearLayout.LayoutParams(dp(240),dp(240));
        cp.gravity=Gravity.CENTER_HORIZONTAL; nowPlaying.addView(cover,cp);
        TextView title=tv("",20,TEXT,true); title.setGravity(Gravity.CENTER); title.setTag("nptitle");
        TextView artist=tv("",15,MUTED,false); artist.setGravity(Gravity.CENTER); artist.setTag("npartist");
        nowPlaying.addView(title); nowPlaying.addView(artist);
        lyricList=new ListView(this); lyricList.setDivider(null);
        lyricList.setBackgroundColor(Color.TRANSPARENT);
        nowPlaying.addView(lyricList,new LinearLayout.LayoutParams(-1,0,1));
        root.addView(nowPlaying,new FrameLayout.LayoutParams(-1,-1));
        shownLyrics=null; activeLyric=-1;
        refreshNowPlaying();
    }
    void hideNowPlaying(){ if(nowPlaying!=null){ root.removeView(nowPlaying);
        nowPlaying=null; lyricList=null; shownLyrics=null; } }
    public void onBackPressed(){ if(nowPlaying!=null) hideNowPlaying();
        else super.onBackPressed(); }
    void refreshNowPlaying(){
        if(nowPlaying==null||svc==null||svc.current()==null) return;
        Track t=svc.current();
        ((TextView)nowPlaying.findViewWithTag("nptitle")).setText(t.title);
        ((TextView)nowPlaying.findViewWithTag("npartist")).setText(t.artist);
        loadCover(t.cover,(ImageView)nowPlaying.findViewWithTag("npcover"));
        if(svc.lyrics!=null&&svc.lyrics.lines!=shownLyrics){
            shownLyrics=svc.lyrics.lines; activeLyric=-1;
            ArrayAdapter<Lyrics.Line> adapter=new ArrayAdapter<Lyrics.Line>(this,0,shownLyrics){
                public View getView(int pos,View convert,ViewGroup parent){
                    TextView tv=convert!=null?(TextView)convert:new TextView(MainActivity.this);
                    tv.setText(getItem(pos).text); tv.setGravity(Gravity.CENTER);
                    tv.setPadding(dp(16),dp(10),dp(16),dp(10));
                    boolean active=pos==activeLyric;
                    tv.setTextSize(active?20:16);
                    tv.setTextColor(active?SAND:MUTED);
                    tv.setTypeface(null,active?Typeface.BOLD:Typeface.NORMAL);
                    tv.setBackground(active?rounded(0xFF12303A,14):null);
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
            // Baris aktif tepat tengah vertikal (middle), termasuk pertama/terakhir
            int h=lyricList.getHeight();
            lyricList.setSelectionFromTop(idx,Math.max(0,h/2-dp(28)));
        }
    }
    // Login simpel: WebView Google, cookie SAPISID disimpan terenkripsi.
    // Jujur: Google bisa menolak login WebView; guest tetap full.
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
                String cookie=android.webkit.CookieManager.getInstance().getCookie("https://music.youtube.com");
                if(cookie!=null&&(cookie.contains("SAPISID=")||cookie.contains("__Secure-3PAPISID="))){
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
