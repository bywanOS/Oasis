package id.bywan.oasis;
import android.app.*; import android.content.*; import android.graphics.*;
import android.media.*; import android.media.audiofx.*; import android.media.session.*; import android.net.Uri; import android.os.*; import android.widget.RemoteViews;
import java.io.*; import java.net.*; import java.util.*;
// Foreground service: background playback + media notification + MediaSession.
public class PlayerService extends Service {
    public interface Listener{ void onState(); }
    public static PlayerService instance=null;
    public List<Track> queue=new ArrayList<>();
    public int index=-1; public boolean playing=false, loading=false;
    public String error=null; public Lyrics lyrics=null;
    // Detail teknis (itag/kode error) TIDAK ditampilkan ke Mr Wan
    // (screenshot 03:26 WIB: "Format 251 ditolak player (1/-31)..."
    // mentah di status). Masuk log file saja buat bedah berikutnya.
    void techLog(String msg){
        try{ File f=new File(getFilesDir(),"playback.log");
            if(f.length()>262144){ FileWriter t=new FileWriter(f); t.close(); }
            FileWriter w=new FileWriter(f,true);
            w.write(new java.util.Date()+" "+msg+"\n"); w.close();
        }catch(Exception ignored){} }
    // Posisi terakhir yang BENAR-BENAR terdengar. Stop tak terduga
    // (segmen gagal, EOS prematur, thread decoder mati, stall)
    // pulih dari sini, TIDAK dari 0 (keluhan Mr Wan 2026-12-11
    // 03:37 WIB: tiba-tiba stop, play lagi ngulang dari awal).
    long lastPosMs=0; long restorePosMs=0; int recoverAttempts=0;
    boolean focusPaused=false;
    void capturePos(String why){
        long pos=position();
        if(pos>0) lastPosMs=pos;
        techLog(why+" pos="+lastPosMs+" dur="+duration()
            +" playing="+playing+" loading="+loading
            +" track="+(current()!=null?current().title:"-")); }
    static final String ERR_FINAL=
        "Lagu ini belum bisa diputar di tablet ini. Coba lagu lain ya.";
    static final String ERR_TRYING=
        "Format lagu ini susah dibaca, lagi coba cara lain…";
    static final String ERR_RECOVER=
        "Koneksi putus sebentar, menyambung lagi dari posisi terakhir…";
    MediaPlayer mp=null; PcmEngine pcm=null; boolean usePcm=false; boolean mpError=false; boolean pcmFailed=false; MediaSession session=null; Listener listener=null;
    List<Innertube.Stream> candidates=null; int candIdx=0; boolean triedCache=false;
    Track playingTrack=null; AudioManager audioMgr=null;
    public static void installCrashHandler(final Context ctx){
        final Thread.UncaughtExceptionHandler prev=
            Thread.getDefaultUncaughtExceptionHandler();
        Thread.setDefaultUncaughtExceptionHandler((th,e)->{
            try{ File f=new File(ctx.getFilesDir(),"crash.log");
                FileWriter w=new FileWriter(f);
                w.write(new java.util.Date()+"\n"+th.getName()+"\n");
                e.printStackTrace(new PrintWriter(w)); w.close();
            }catch(Exception ignored){}
            if(prev!=null) prev.uncaughtException(th,e);
        });
    }
    Bitmap coverBmp=null; int gen=0;
    // Waveform timeline: puncak PCM nyata lagu sekarang, -1 belum
    // ter-decode. Di-cache per lagu di cacheDir biar replay langsung
    // kelihatan; streaming terisi progresif, file lokal/cache scan penuh.
    float[] wave=new float[PcmEngine.PEAKS];
    String waveKey=null;
    { java.util.Arrays.fill(wave,-1f); }
    public float[] wavePeaks(){
        if(pcm!=null) for(int i=0;i<wave.length;i++)
            if(pcm.peaks[i]>wave[i]) wave[i]=pcm.peaks[i];
        return wave; }
    File waveFile(String key){
        return new File(getCacheDir(),"wave-"+Math.abs(key.hashCode())+".txt"); }
    void loadWave(Track t){
        java.util.Arrays.fill(wave,-1f);
        waveKey=t.videoId.isEmpty()?t.localUri:t.videoId;
        try{ File f=waveFile(waveKey); if(!f.exists()) return;
            String txt=new String(java.nio.file.Files.readAllBytes(f.toPath()),"UTF-8");
            String[] parts=txt.split(",");
            for(int i=0;i<Math.min(wave.length,parts.length);i++)
                wave[i]=Float.parseFloat(parts[i]);
        }catch(Exception ignored){} }
    void saveWave(){
        if(waveKey==null) return; wavePeaks();
        try{ StringBuilder sb=new StringBuilder();
            for(int i=0;i<wave.length;i++){ if(i>0) sb.append(',');
                sb.append(String.format(java.util.Locale.US,"%.3f",wave[i])); }
            java.nio.file.Files.write(waveFile(waveKey).toPath(),
                sb.toString().getBytes("UTF-8"));
        }catch(Exception ignored){} }
    void scanWaveFile(final String path,final int g){
        new Thread(()->{ float[] pk=PcmEngine.scanPeaks(path);
            if(pk!=null&&g==gen) main(()->{ if(g!=gen) return;
                for(int i=0;i<wave.length;i++) if(pk[i]>wave[i]) wave[i]=pk[i];
                saveWave(); notifyUi(); updateNotification(); }); }).start(); }
    int notifCacheColor=0; Bitmap notifCacheCover=null;
    Bitmap fadeExp=null,fadeCol=null,coverExp=null,coverCol=null;
    boolean foregroundStarted=false;
    public boolean shuffle=false; public int repeat=0; // 0 mati 1 semua 2 satu
    public long sleepAtMs=0; public boolean sleepEndOfSong=false; public int sleepMinutesSet=0;
    Handler sleepHandler=new Handler(Looper.getMainLooper());
    Equalizer eq=null; LoudnessEnhancer loud=null;
    Store store=null;
    public String sleepLabel(){ if(sleepEndOfSong) return "Akhir lagu";
        if(sleepAtMs>0) return Math.max(1,(sleepAtMs-System.currentTimeMillis())/60000)+" mnt lagi";
        return "Mati"; }
    public void setSleepMinutes(int min){ sleepEndOfSong=false; sleepMinutesSet=min;
        sleepHandler.removeCallbacksAndMessages(null);
        if(min>0){ sleepAtMs=System.currentTimeMillis()+min*60000L;
            sleepHandler.postDelayed(()->{ sleepAtMs=0; pause(); },min*60000L); }
        else sleepAtMs=0;
        notifyUi(); }
    public void setSleepEndOfSong(){ sleepAtMs=0; sleepEndOfSong=true; sleepMinutesSet=0;
        sleepHandler.removeCallbacksAndMessages(null); notifyUi(); }
    public void clearSleep(){ sleepAtMs=0; sleepEndOfSong=false; sleepMinutesSet=0;
        sleepHandler.removeCallbacksAndMessages(null); notifyUi(); }
    void persistQueue(){ if(store==null) store=new Store(this);
        store.saveQueue(queue,index); }
    public void moveQueue(int from,int to){ if(from<0||to<0||from>=queue.size()||to>=queue.size()) return;
        Track t=queue.remove(from); queue.add(to,t);
        if(index==from) index=to; else if(from<index&&to>=index) index--;
        else if(from>index&&to<=index) index++;
        persistQueue(); notifyUi(); }
    public void removeQueue(int i){ if(i<0||i>=queue.size()) return;
        queue.remove(i); if(i<index) index--;
        else if(i==index){ if(queue.isEmpty()){ index=-1; pause(); }
            else { index=Math.min(index,queue.size()-1); playCurrent(); } }
        persistQueue(); notifyUi(); }
    public void playNext(Track t){ if(index<0){ queue.add(t); index=0; playCurrent(); }
        else queue.add(index+1,t); notifyUi(); }
    public void addToQueue(Track t){ queue.add(t); persistQueue(); notifyUi(); }
    public void clearQueueUpcoming(){ while(queue.size()>index+1) queue.remove(queue.size()-1);
        persistQueue(); notifyUi(); }
    void applyEffects(){ try{ int sid=usePcm&&pcm!=null?pcm.audioSessionId():(mp!=null?mp.getAudioSessionId():0); if(sid==0) return;
        if(store==null) store=new Store(this);
        if(eq!=null){ eq.release(); eq=null; }
        eq=new Equalizer(0,sid); eq.setEnabled(store.pref("eq_on",false));
        for(short b=0;b<eq.getNumberOfBands();b++)
            eq.setBandLevel(b,(short)store.prefI("eq_band_"+b,0));
        if(loud!=null){ loud.release(); loud=null; }
        if(store.pref("normalize",false)){ loud=new LoudnessEnhancer(sid);
            loud.setTargetGain(300); loud.setEnabled(true); }
    }catch(Exception ignored){} }
    public Equalizer equalizer(){ if(eq==null) applyEffects(); return eq; }
    public IBinder onBind(Intent i){ return null; }
    public void onCreate(){ super.onCreate(); instance=this;
        installCrashHandler(this);
        audioMgr=(AudioManager)getSystemService(AUDIO_SERVICE);
        NotificationChannel ch=new NotificationChannel("oasis-play","Oasis",
            NotificationManager.IMPORTANCE_LOW);
        ((NotificationManager)getSystemService(NOTIFICATION_SERVICE)).createNotificationChannel(ch);
        session=new MediaSession(this,"Oasis");
        session.setCallback(new MediaSession.Callback(){
            public void onPlay(){ resume(); }
            public void onPause(){ pause(); }
            public void onSkipToNext(){ next(); }
            public void onSkipToPrevious(){ prev(); }
            public void onSeekTo(long pos){ seek(pos); }
            public void onStop(){ pause(); }
        });
        session.setActive(true);
        // Pulihkan antrean + urutan terakhir (v27), pause saja:
        // user pencet play sendiri, tidak auto-play pas app dibuka.
        try{ if(store==null) store=new Store(this);
            List<Track> saved=store.savedQueue();
            if(!saved.isEmpty()){ queue=saved;
                index=Math.max(0,Math.min(saved.size()-1,
                    store.prefI("queue_index",0))); }
        }catch(Exception ignored){}
        // WAJIB: startForegroundService() dari Activity mengharuskan
        // startForeground() dalam ~5 detik, kalau tidak Android
        // membunuh proses (ForegroundServiceDidNotStartInTimeException)
        // = force close + lagu tidak sempat diputar. Dulu ini baru
        // dipanggil pas lagu jalan, akar crash v1-v3.
        goForeground();
    }
    void goForeground(){
        try{ foregroundStarted=true;
            if(Build.VERSION.SDK_INT>=29)
                startForeground(1,buildNotification(),
                    android.content.pm.ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK);
            else startForeground(1,buildNotification());
        }catch(Exception e){ techLog("notif: "+e.getMessage()); }
    }
    public int onStartCommand(Intent intent,int flags,int startId){
        goForeground();
        if(intent!=null && intent.getAction()!=null){
            switch(intent.getAction()){
                case "play": resume(); break;
                case "pause": pause(); break;
                case "next": next(); break;
                case "prev": prev(); break;
                case "repeat": repeat=(repeat+1)%3;
                    if(store==null) store=new Store(this);
                    store.setPrefI("repeat",repeat);
                    notifyUi(); updateNotification(); break;
                case "like": if(current()!=null){
                    if(store==null) store=new Store(this);
                    store.toggleLike(current());
                    notifyUi(); updateNotification(); } break;
            }
        }
        return START_STICKY;
    }
    public Track current(){ return index>=0&&index<queue.size()?queue.get(index):null; }
    public long position(){ if(usePcm&&pcm!=null) return pcm.positionMs();
        try{ return mp!=null?mp.getCurrentPosition():0; }catch(Exception e){ return 0; } }
    public long duration(){ Track t=current();
        if(usePcm&&pcm!=null&&pcm.durationMs()>0) return pcm.durationMs();
        try{ if(mp!=null&&mp.getDuration()>0) return mp.getDuration(); }catch(Exception ignored){}
        return t!=null?t.durationSec*1000:0; }
    public void playQueue(List<Track> q,int idx){
        queue=new ArrayList<>(q); index=idx; persistQueue(); playCurrent();
    }
    void playCurrent(){ // lagu baru dari user/antrean: memang dari 0
        lastPosMs=0; restorePosMs=0; recoverAttempts=0; focusPaused=false;
        playCurrentInternal(); }
    void playCurrentAt(long ms){ // pulih: posisi dipertahankan
        lastPosMs=Math.max(0,ms); restorePosMs=lastPosMs;
        playCurrentInternal(); }
    void playCurrentInternal(){
        Track t=current(); if(t==null) return;
        if(store==null) store=new Store(this);
        if(store.pref("hide_explicit",false)
            &&(t.title.toLowerCase().contains("explicit")||t.title.contains("[E]"))
            &&index+1<queue.size()){ index++; playCurrent(); return; }
        saveWave();
        final int g=++gen; loading=true; playing=false; error=null;
        loadWave(t);
        lyrics=null; coverBmp=null;
        candidates=null; candIdx=0; triedCache=false; pcmFailed=false; playingTrack=t;
        // Responsif (v13): audio lama berhenti SEKETIKA pas klik, bukan
        // sesudah stream baru siap; loading langsung kelihatan di bar.
        if(pcm!=null){ pcm.release(); pcm=null; }
        if(mp!=null){ try{ mp.release(); }catch(Exception ignored){} mp=null; }
        notifyUi(); updateNotification();
        // Lirik + cover paralel, tidak antre di belakang fetch stream.
        new Thread(()->{ Lyrics l=Lyrics.fetch(t,store!=null?store.lyricMapping(t):0);
            if(g==gen){ lyrics=l; main(this::notifyUi); } }).start();
        if(!t.cover.isEmpty()) new Thread(()->{
            try{ HttpURLConnection c=(HttpURLConnection)new URL(t.cover).openConnection();
                c.setConnectTimeout(6000); c.setReadTimeout(8000);
                Bitmap b=BitmapFactory.decodeStream(c.getInputStream());
                if(g==gen&&b!=null){ coverBmp=b;
                    main(()->{ updateNotification(); notifyUi(); }); }
            }catch(Exception ignored){} }).start();
        new Thread(()->{
            try{ String source; Map<String,String> headers=new HashMap<>();
                if(!t.localUri.isEmpty()) source=t.localUri;
                else { candidates=Innertube.streamCandidates(t.videoId);
                    Innertube.Stream s=candidates.get(0);
                    source=s.url; headers.put("User-Agent",s.ua!=null?s.ua:Innertube.UA);
                    if(s.durationSec>0) t.durationSec=s.durationSec; }
                if(g!=gen) return;
                main(()->startPlayer(source,headers,g));
            }catch(Exception e){
                if(g==gen) main(()->{
                    techLog("stream fetch: "+e.getMessage()
                        +" pos="+lastPosMs);
                    if(lastPosMs>3000&&recoverAttempts<3){
                        scheduleRecover(g,"stream fetch gagal"); return; }
                    loading=false; playing=false;
                    error=ERR_FINAL;
                    notifyUi(); updateNotification(); });
            }
        }).start();
    }
    void main(Runnable r){ new Handler(Looper.getMainLooper()).post(r); }
    void startPlayer(String source,Map<String,String> headers,int g){
        if(g!=gen) return;
        if(source.startsWith("http")||source.contains("oasis-stream-")){
            startPcm(source,headers,g); return; }
        usePcm=false; mpError=false; if(pcm!=null){ pcm.release(); pcm=null; }
        if(source.startsWith("/")) scanWaveFile(source,g);
        try{ if(mp!=null){ mp.release(); }
            mp=new MediaPlayer();
            mp.setAudioAttributes(new AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_MEDIA)
                .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build());
            if(source.startsWith("/")) mp.setDataSource(source);
            else if(source.startsWith("content://")) mp.setDataSource(this,Uri.parse(source));
            else mp.setDataSource(this,Uri.parse(source),headers);
            mp.setOnPreparedListener(p->{ loading=false; applyEffects();
                if(restorePosMs>0){ try{ p.seekTo((int)restorePosMs); }catch(Exception ignored){}
                    techLog("mp pulih di pos="+restorePosMs);
                    lastPosMs=restorePosMs; restorePosMs=0; }
                if(store!=null&&store.pref("crossfade",false)){ p.setVolume(0f,0f); p.start();
                    fadeIn(p); } else p.start();
                playing=true;
                notifyUi(); updateNotification(); });
            mp.setOnCompletionListener(p->{
                if(unexpectedEnd(g)) return;
                playing=false;
                if(sleepEndOfSong){ sleepEndOfSong=false; notifyUi(); updateNotification(); return; }
                if(repeat==2){ seek(0); resume(); return; }
                next(); });
            mp.setOnErrorListener((p,what,extra)->{ mpError=true;
                capturePos("mp error "+what+"/"+extra);
                if(lastPosMs>3000&&recoverAttempts<3){
                    scheduleRecover(g,"mp error"); return true; }
                // Jangan telan: coba kandidat format/client berikutnya,
                // lalu unduh ke cache + putar lokal, baru error jujur.
                if(g==gen&&tryNextCandidate(g,what,extra)) return true;
                loading=false; playing=false;
                techLog("mediaplayer "+what+"/"+extra);
                error=ERR_FINAL;
                notifyUi(); updateNotification(); return true; });
            mp.setOnInfoListener((p,what,extra)->{
                if(what==MediaPlayer.MEDIA_INFO_BUFFERING_START) loading=true;
                if(what==MediaPlayer.MEDIA_INFO_BUFFERING_END) loading=false;
                notifyUi(); return true; });
            mp.setWakeMode(getApplicationContext(),
                PowerManager.PARTIAL_WAKE_LOCK);
            requestAudioFocus();
            mp.prepareAsync();
            goForeground();
        }catch(Exception e){ loading=false; playing=false;
            techLog("startPlayer: "+e.getMessage());
            error=ERR_FINAL; notifyUi(); }
    }

    // Jalur stream: decoder sendiri (error -31 NuPlayer vs fragmented
    // DASH). Gagal di URL -> unduh cache -> decoder lokal -> kandidat
    // berikutnya. Error akhir nyebut tahapnya, bukan generik.
    void startPcm(String source,Map<String,String> headers,int g){
        usePcm=true;
        if(!source.startsWith("http")) scanWaveFile(source,g);
        if(mp!=null){ try{ mp.release(); }catch(Exception ignored){} mp=null; }
        if(pcm!=null) pcm.release();
        pcm=new PcmEngine(); loading=true;
        requestAudioFocus(); goForeground();
        final boolean isHttp=source.startsWith("http");
        Innertube.Stream cur=candidates!=null&&candIdx<candidates.size()
            ?candidates.get(candIdx):null;
        final long startAt=restorePosMs;
        pcm.start(source,headers,
            isHttp&&cur!=null?cur.mime:(source.endsWith(".m4a")?"audio/mp4":null),
            isHttp&&cur!=null?cur.contentLength:0,startAt,new PcmEngine.Cb(){
            public void onPrepared(){ main(()->{ if(g!=gen) return;
                if(startAt>0){ techLog("pcm pulih di pos="+startAt);
                    lastPosMs=startAt; }
                restorePosMs=0;
                loading=false; playing=true; error=null; applyEffects();
                if(store!=null&&store.pref("crossfade",false)&&pcm!=null){
                    pcm.setVolume(0f); fadeInPcm(); }
                notifyUi(); updateNotification(); startProgressTicker(); prefetchNext(); }); }
            public void onCompletion(){ main(()->{ if(g!=gen) return;
                if(unexpectedEnd(g)) return;
                playing=false;
                if(sleepEndOfSong){ sleepEndOfSong=false; notifyUi(); updateNotification(); return; }
                if(repeat==2){ seek(0); resume(); return; }
                next(); }); }
            public void onError(String msg){ main(()->{ if(g!=gen) return;
                capturePos("pcm error: "+msg);
                // Sudah bunyi jauh lalu putus = recover posisi, bukan
                // unduh cache/kandidat berikutnya dari awal.
                if(lastPosMs>3000&&recoverAttempts<3){
                    scheduleRecover(g,"pcm error"); return; }
                if(isHttp&&!triedCache){ downloadThenPlay(g,msg); return; }
                if(tryNextCandidate(g,1,-31)) return;
                loading=false; playing=false;
                pcmFailed=true;
                techLog("pcm: "+msg+" itag="
                    +(candidates!=null&&candIdx<candidates.size()
                        ?candidates.get(candIdx).itag:-1));
                error=ERR_FINAL;
                notifyUi(); updateNotification(); }); }
        });
    }
    // EOS sebelum durasi habis = stop tak terduga (segmen kepotong/
    // producer mati), bukan lagu selesai: recover dari posisi
    // terakhir, jangan next dan jangan ngulang dari awal.
    boolean unexpectedEnd(int g){
        long pos=position(), dur=duration();
        if(pos>0) lastPosMs=pos;
        techLog("completion pos="+pos+" dur="+dur);
        if(dur>0&&lastPosMs>3000&&lastPosMs<dur-4000
                &&recoverAttempts<3){
            scheduleRecover(g,"eos prematur"); return true; }
        return false; }
    void scheduleRecover(int g,String why){
        recoverAttempts++;
        long delay=recoverAttempts==1?1000:recoverAttempts==2?2000:4000;
        loading=true; playing=false; error=ERR_RECOVER;
        techLog("recover #"+recoverAttempts+" ("+why+") dari pos="
            +lastPosMs+" jeda="+delay+"ms");
        notifyUi(); updateNotification();
        new Handler(Looper.getMainLooper()).postDelayed(()->{
            if(g!=gen||current()==null) return;
            recoverStream(g);
        },delay); }
    // URL stream basi adalah penyebab segmen 403 di tengah lagu:
    // ambil kandidat segar lalu mulai PERSIS di posisi terakhir.
    void recoverStream(int g){
        Track t=current(); if(t==null) return;
        if(!t.localUri.isEmpty()){ playCurrentAt(lastPosMs); return; }
        new Thread(()->{
            try{ List<Innertube.Stream> fresh=
                    Innertube.streamCandidates(t.videoId,true); // paksa segar, jangan cache URL mentok
                if(g!=gen) return;
                main(()->{ if(g!=gen) return;
                    candidates=fresh; candIdx=0; triedCache=false;
                    pcmFailed=false; mpError=false;
                    restorePosMs=lastPosMs;
                    Innertube.Stream s=fresh.get(0);
                    Map<String,String> h=new HashMap<>();
                    h.put("User-Agent",s.ua!=null?s.ua:Innertube.UA);
                    techLog("recover stream segar itag="+s.itag
                        +" mulai pos="+restorePosMs);
                    startPlayer(s.url,h,g); });
            }catch(Exception e){
                if(g!=gen) return;
                main(()->{ if(g!=gen) return;
                    techLog("recover fetch gagal: "+e.getMessage());
                    if(recoverAttempts<3) scheduleRecover(g,"fetch segar gagal");
                    else { loading=false; playing=false; pcmFailed=true;
                        error=ERR_FINAL; notifyUi(); updateNotification(); } });
            } }).start(); }
    // Prefetch kandidat lagu berikutnya ke cache: klik next bunyi
    // tanpa nunggu POST player lagi.
    void prefetchNext(){
        if(index+1>=queue.size()) return;
        final Track nx=queue.get(index+1);
        if(nx==null||!nx.localUri.isEmpty()||nx.videoId.isEmpty()) return;
        new Thread(()->{ try{ Innertube.streamCandidates(nx.videoId); }
            catch(Exception ignored){} }).start(); }
    void fadeInPcm(){ final float[] v={0f};
        Handler h=new Handler(Looper.getMainLooper());
        Runnable r=new Runnable(){ public void run(){ v[0]+=0.1f;
            if(pcm!=null) pcm.setVolume(Math.min(1f,v[0]));
            if(v[0]<1f) h.postDelayed(this,120); } };
        h.postDelayed(r,120); }
    void downloadThenPlay(int g,String why){
        if(candidates==null||candidates.isEmpty()) return;
        triedCache=true; loading=true;
        techLog("cache fallback: "+why);
        error=ERR_TRYING;
        notifyUi();
        final Innertube.Stream s=candidates.get(Math.min(candIdx,candidates.size()-1));
        new Thread(()->{ try{
            File out=new File(getCacheDir(),"oasis-stream-"+s.itag+".bin");
            // WAJIB Range per chunk: GET polos googlevideo = 403
            // (probe 2026-12-11), akar cache lama tidak pernah berhasil.
            long total=s.contentLength; long a=0;
            FileOutputStream fos=new FileOutputStream(out);
            while(total<=0||a<total){
                long b=total>0?Math.min(total,a+262144)-1:a+262143;
                byte[] chunk=null; Exception last=null;
                for(int attempt=0;attempt<3&&chunk==null;attempt++){
                    try{ HttpURLConnection c=(HttpURLConnection)
                            new URL(s.url).openConnection();
                        c.setRequestProperty("User-Agent",
                            s.ua!=null?s.ua:Innertube.UA);
                        c.setRequestProperty("Range","bytes="+a+"-"+b);
                        c.setConnectTimeout(10000); c.setReadTimeout(20000);
                        int code=c.getResponseCode();
                        if(code!=206&&!(code==200&&a==0))
                            throw new Exception("HTTP "+code);
                        InputStream is=c.getInputStream();
                        ByteArrayOutputStream bos=new ByteArrayOutputStream();
                        byte[] buf=new byte[65536]; int n;
                        while((n=is.read(buf))>0) bos.write(buf,0,n);
                        is.close(); c.disconnect();
                        chunk=bos.toByteArray();
                    }catch(Exception e){ last=e;
                        Thread.sleep(300*(attempt+1)); } }
                if(chunk==null) throw last;
                if(chunk.length==0) break;
                fos.write(chunk); a+=chunk.length;
                if(chunk.length<b-(a-chunk.length)+1) break; }
            fos.close();
            if(out.length()<1024) throw new Exception("unduhan kosong");
            if(total>0&&out.length()!=total)
                throw new Exception("unduhan tidak utuh "+out.length()+"/"+total);
            if(g==gen) main(()->{ restorePosMs=lastPosMs;
                startPcm(out.getAbsolutePath(),new HashMap<>(),g); });
        }catch(Exception e){ if(g==gen) main(()->{
            techLog("cache download: "+e.getMessage());
            if(tryNextCandidate(g,1,-31)) return;
            loading=false; playing=false;
            error=ERR_FINAL;
            notifyUi(); updateNotification(); }); } }).start();
    }
    boolean tryNextCandidate(int g,int what,int extra){
        if(candidates!=null&&candIdx+1<candidates.size()){
            candIdx++; triedCache=false; Innertube.Stream s=candidates.get(candIdx);
            loading=true;
            techLog("candidate "+candidates.get(candIdx-1).itag
                +" gagal ("+what+"/"+extra+"), coba "+s.itag);
            error=ERR_TRYING;
            notifyUi();
            Map<String,String> h=new HashMap<>();
            h.put("User-Agent",s.ua!=null?s.ua:Innertube.UA);
            restorePosMs=lastPosMs; // ganti kandidat != ngulang dari 0
            main(()->startPlayer(s.url,h,g));
            return true;
        }
        if(!triedCache&&candidates!=null&&!candidates.isEmpty()
                &&playingTrack!=null&&playingTrack.localUri.isEmpty()){
            downloadThenPlay(g,"fallback"); return true; }
        return false;
    }
    void requestAudioFocus(){
        try{ if(audioMgr==null) return;
            if(Build.VERSION.SDK_INT>=26){
                AudioFocusRequest req=new AudioFocusRequest.Builder(
                    AudioManager.AUDIOFOCUS_GAIN)
                    .setAudioAttributes(new AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build())
                    .setOnAudioFocusChangeListener(fc->{
                        if(fc==AudioManager.AUDIOFOCUS_LOSS
                                ||fc==AudioManager.AUDIOFOCUS_LOSS_TRANSIENT){
                            if(playing){ focusPaused=true;
                                capturePos("audio focus hilang"); pause(); } }
                        else if(fc==AudioManager.AUDIOFOCUS_GAIN
                                &&focusPaused){ focusPaused=false;
                            techLog("audio focus balik, resume pos="+lastPosMs);
                            resume(); } }).build();
                audioMgr.requestAudioFocus(req);
            } else audioMgr.requestAudioFocus(null,
                AudioManager.STREAM_MUSIC,AudioManager.AUDIOFOCUS_GAIN);
        }catch(Exception ignored){}
    }
    public void resume(){ focusPaused=false; try{
            if(current()!=null&&(pcmFailed||mpError)){
                // Play sesudah stop tak terduga: lanjut posisi
                // terakhir, BUKAN playCurrent() dari awal.
                recoverAttempts=0;
                techLog("resume sesudah gagal dari pos="+lastPosMs);
                playCurrentAt(lastPosMs); }
            else if(usePcm&&pcm!=null&&!playing){
                if(pcm.resume()){ playing=true; error=null;
                    techLog("resume pcm pos="+position());
                    startProgressTicker(); }
                else { recoverAttempts=0;
                    techLog("resume: thread pcm mati, recover pos="+lastPosMs);
                    playCurrentAt(lastPosMs); } }
            else if(usePcm&&pcm==null&&current()!=null){
                recoverAttempts=0; playCurrentAt(lastPosMs); }
            else if(mp!=null&&!playing){ mp.start(); playing=true; error=null;
                techLog("resume mp pos="+position()); }
            else if(current()!=null&&mp==null&&!usePcm){
                recoverAttempts=0; playCurrentAt(lastPosMs); }
        }catch(Exception e){
            techLog("resume: "+e.getMessage()+" pos="+lastPosMs);
            if(current()!=null){ recoverAttempts=0;
                playCurrentAt(lastPosMs); } else error=ERR_FINAL; }
        notifyUi(); updateNotification(); }
    public void pause(){ saveWave(); capturePos("pause"); try{
            if(usePcm&&pcm!=null&&playing){ pcm.pause(); playing=false; }
            else if(mp!=null&&playing){ mp.pause(); playing=false; }
        }catch(Exception ignored){ playing=false; }
        notifyUi(); updateNotification(); }
    public void toggle(){ if(playing) pause(); else resume(); }
    void fadeIn(final MediaPlayer p){ final float[] v={0f};
        Handler h=new Handler(Looper.getMainLooper());
        Runnable r=new Runnable(){ public void run(){ v[0]+=0.1f;
            try{ p.setVolume(Math.min(1f,v[0]),Math.min(1f,v[0])); }catch(Exception e){ return; }
            if(v[0]<1f) h.postDelayed(this,120); } };
        h.postDelayed(r,120); }
    public void next(){
        if(shuffle&&queue.size()>1){ int n=index;
            while(n==index) n=new Random().nextInt(queue.size());
            index=n; playCurrent(); return; }
        if(index+1<queue.size()){ index++; playCurrent(); }
        else if(repeat==1&&!queue.isEmpty()){ index=0; playCurrent(); }
        else if(store!=null&&store.pref("autoplay",true)&&current()!=null
                &&!current().videoId.isEmpty()){
            final Track seed=current(); loading=true; notifyUi();
            new Thread(()->{ try{ List<Track> radio=Innertube.radio(seed.videoId);
                    main(()->{ int at=queue.size(); queue.addAll(radio);
                        index=at; playCurrent(); });
                }catch(Exception e){ main(()->{ loading=false; playing=false;
                    techLog("radio: "+e.getMessage());
                    error="Radio lagu sejenis lagi tidak bisa dimuat.";
                    notifyUi(); updateNotification(); }); } }).start();
        }
        else { playing=false; notifyUi(); updateNotification(); } }
    public void prev(){ if(position()>3000){ seek(0); return; }
        if(index>0){ index--; playCurrent(); } }
    public void seek(long ms){ lastPosMs=Math.max(0,ms);
        techLog("seek ke pos="+ms);
        try{ if(usePcm&&pcm!=null) pcm.seek(ms);
            else if(mp!=null&&!mpError) mp.seekTo((int)ms);
        }catch(Exception ignored){} notifyUi(); updateNotification(); }
    void notifyUi(){ updateSession(); if(listener!=null) listener.onState(); }
    void updateSession(){
        Track t=current(); if(t==null) return;
        MediaMetadata.Builder mb=new MediaMetadata.Builder()
            .putString(MediaMetadata.METADATA_KEY_TITLE,t.title)
            .putString(MediaMetadata.METADATA_KEY_ARTIST,t.artist)
            .putString(MediaMetadata.METADATA_KEY_ALBUM,t.album)
            .putLong(MediaMetadata.METADATA_KEY_DURATION,duration());
        if(coverBmp!=null) mb.putBitmap(MediaMetadata.METADATA_KEY_ALBUM_ART,coverBmp);
        session.setMetadata(mb.build());
        session.setPlaybackState(new PlaybackState.Builder()
            .setActions(PlaybackState.ACTION_PLAY|PlaybackState.ACTION_PAUSE|
                PlaybackState.ACTION_SKIP_TO_NEXT|PlaybackState.ACTION_SKIP_TO_PREVIOUS|
                PlaybackState.ACTION_SEEK_TO)
            .setState(playing?PlaybackState.STATE_PLAYING:
                loading?PlaybackState.STATE_BUFFERING:PlaybackState.STATE_PAUSED,
                position(),playing?1f:0f).build());
    }
    PendingIntent svcIntent(String act){
        Intent i=new Intent(this,PlayerService.class).setAction(act);
        return PendingIntent.getService(this,act.hashCode(),i,
            PendingIntent.FLAG_UPDATE_CURRENT|PendingIntent.FLAG_IMMUTABLE);
    }
    // Warna kartu dari cover: satu sistem CoverColor bareng hero/artis.
    int coverColor(){ return CoverColor.fromBitmap(coverBmp); }
    // Bitmap notifikasi TANPA rounded sendiri: root layout
    // (notif_card radius 24dp + clipToOutline) yang nge-clip semua
    // sudut. Bitmap rounded di-stretch fitXY ke lebar notifikasi
    // yang berubah = sudut ellipse + kiri tidak pas (v10).
    // Fade notifikasi smoothstep multi-stop (v13): linear 2-stop
    // ninggalin garis seam di ujung fade + bg gradasi vertikal beda
    // warna dari fade solid di tepi kirinya. Sekarang bg solid
    // nine-patch (sudut tetap, tidak stretch ellipse, clipToOutline
    // RemoteViews diabaikan host = rigid) dan fade larut smoothstep
    // dari warna yang persis sama.
    Bitmap cardFade(int color,int w,int h){
        Bitmap bmp=Bitmap.createBitmap(w,h,Bitmap.Config.ARGB_8888);
        Canvas cv=new Canvas(bmp);
        // v0.1.36 (Mr Wan: masih ada seam di notifikasi): fade WAJIB
        // 25 stop smoothstep (dulu 17 — banding di panel murah bikin
        // garis vertikal samar di tengah transisi). Arah tetap:
        // alpha 1 (opaque warna panel) di tepi KIRI cover, larut
        // smoothstep sampai 0 di 72% lebar cover; fade selebar cover
        // persis, panel bg nine-patch putih di-tint warna cover yang
        // SAMA (CoverColor), jadi tidak ada lompat warna di tepi kiri.
        int n=25; int[] cols=new int[n]; float[] pos=new float[n];
        for(int i=0;i<n;i++){ float t=i/(n-1f); pos[i]=t;
            float u=Math.max(0f,Math.min(1f,t/0.72f));
            float sm=u*u*(3f-2f*u);
            cols[i]=((int)((1f-sm)*255f)<<24)|(color&0x00FFFFFF); }
        Paint p=new Paint();
        p.setShader(new LinearGradient(0,0,w,0,cols,pos,Shader.TileMode.CLAMP));
        cv.drawRect(0,0,w,h,p);
        return bmp;
    }
    Bitmap squareCover(Bitmap src,int size,float radiusPx){
        // Kotak utuh fit-center tanpa crop; sudut KANAN rounded
        // radius token di bitmap ukuran persis (tidak di-stretch,
        // tidak ellipse), tepi kiri lurus ketemu fade. Sudut kiri
        // kartu dari nine-patch bg.
        Bitmap out=Bitmap.createBitmap(size,size,Bitmap.Config.ARGB_8888);
        Canvas cv=new Canvas(out);
        Path clip=new Path();
        clip.addRoundRect(new RectF(0,0,size,size),
            new float[]{0,0,radiusPx,radiusPx,radiusPx,radiusPx,0,0},
            Path.Direction.CW);
        cv.clipPath(clip);
        // crop tengah menutup kotak penuh (v21): min = fit, cover 16:9
        // menyisakan band transparan atas/bawah kayak hero kemarin
        float scale=Math.max((float)size/src.getWidth(),
            (float)size/src.getHeight());
        int dw=Math.round(src.getWidth()*scale);
        int dh=Math.round(src.getHeight()*scale);
        Bitmap scaled=Bitmap.createScaledBitmap(src,dw,dh,true);
        cv.drawBitmap(scaled,(size-dw)/2f,(size-dh)/2f,
            new Paint(Paint.ANTI_ALIAS_FLAG|Paint.FILTER_BITMAP_FLAG));
        return out;
    }
    Bitmap waveBitmap(String style,float frac,int h){
        int w=720; Bitmap bmp=Bitmap.createBitmap(w,h,Bitmap.Config.ARGB_8888);
        Canvas cv=new Canvas(bmp); Paint p=new Paint(Paint.ANTI_ALIAS_FLAG);
        float[] pk=wavePeaks();
        if(style.equals("Gelombang mengalir")){
            // Pita berlapis transparan sama kayak SeekView; fase dari
            // posisi lagu biar ikut mengalir tiap ticker 1 dtk.
            int n=110; float[] env=new float[n];
            for(int i=0;i<n;i++){ int c=i*pk.length/n;
                float sum=0; int cnt=0;
                for(int k=-4;k<=4;k++){ int j=c+k;
                    if(j<0||j>=pk.length) continue;
                    if(pk[j]>=0){ sum+=pk[j]; cnt++; } }
                env[i]=cnt>0?Math.min(1f,(float)Math.pow(
                            Math.max(0.05f,sum/cnt)*1.6f,0.7f)):0.12f; }
            for(int pass=0;pass<2;pass++){ float[] sm=new float[n];
                for(int i=0;i<n;i++)
                    sm[i]=(env[Math.max(0,i-1)]+2*env[i]
                        +env[Math.min(n-1,i+1)])/4f; env=sm; }
            double t=position()/1000.0;
            float bpm=pcm!=null?pcm.bpm:0;
            float pace=bpm>=40?Math.max(0.5f,Math.min(2f,bpm/90f)):1f;
            int[] cols={0xFF2D7DFF,0xFF7A5CFF,0xFF14919B,0xFF3ED6C5};
            float[] scale={1f,0.78f,0.6f,0.42f};
            for(int pass=0;pass<2;pass++){
                cv.save();
                if(pass==0) cv.clipRect(frac*w,0,w,h);
                else cv.clipRect(0,0,frac*w,h);
                for(int layer=0;layer<4;layer++){
                    Path path=new Path();
                    double cycles=2.1+layer*0.75;
                    double phase=t*pace*(1.1+layer*0.45)+layer*1.9;
                    for(int dir=0;dir<2;dir++)
                    for(int ii=0;ii<n;ii++){
                        int i=dir==0?ii:n-1-ii;
                        float x=w*i/(n-1f);
                        double taper=0.22+0.78*Math.pow(
                            Math.sin(Math.PI*i/(n-1f)),0.4);
                        double wave=0.52+0.48*Math.abs(Math.sin(
                            phase+2*Math.PI*cycles*i/(n-1f)));
                        float half=(float)(env[i]*taper*wave
                            *h*0.46f*scale[layer]);
                        half=Math.max(1f,half);
                        float off=(float)(Math.sin(phase*0.8
                            +2*Math.PI*(cycles*0.6)*i/(n-1f))
                            *h*0.07f*env[i]);
                        float y=h/2f+off+(dir==0?-half:half);
                        if(dir==0&&ii==0) path.moveTo(x,y);
                        else path.lineTo(x,y); }
                    path.close();
                    p.setStyle(Paint.Style.FILL);
                    int alpha=pass==1?105+layer*16:30+layer*7;
                    p.setColor((alpha<<24)|(cols[layer]&0x00FFFFFF));
                    cv.drawPath(path,p); }
                cv.restore(); }
            p.setStyle(Paint.Style.STROKE); p.setStrokeWidth(2f);
            p.setColor(0x663ED6C5); cv.drawLine(0,h/2f,w,h/2f,p);
            p.setColor(0xFF3ED6C5); cv.drawLine(0,h/2f,w*frac,h/2f,p);
            return bmp; }
        boolean bars=style.equals("Garis-garis");
        int n=90; float bw=(float)w/n;
        for(int i=0;i<n;i++){
            float v=pk[i*pk.length/n];
            float bh=v<0?3f:Math.max(3f,v*(h-4));
            boolean played=(i+0.5f)/n<=frac;
            p.setColor(played?0xFF3ED6C5:0x66FFFFFF);
            float x=i*bw+bw*0.22f, x2=(i+1)*bw-bw*0.22f;
            if(bars) cv.drawRoundRect(x,h-bh,x2,h,2f,2f,p);
            else cv.drawRoundRect(x,(h-bh)/2f,x2,(h+bh)/2f,2f,2f,p); }
        return bmp; }
    static String fmtTime(long ms){ long sec=Math.max(0,ms/1000);
        return (sec/60)+":"+String.format("%02d",sec%60); }
    RemoteViews cardView(int layout,Track t,int color,boolean expanded){
        RemoteViews rv=new RemoteViews(getPackageName(),layout);
        rv.setInt(R.id.notif_bg,"setColorFilter",color);
        int sz=expanded?504:216;
        // Cache bitmap fade/cover: ticker 1 dtk tidak membangun ulang
        // bitmap di main thread (blok UI = play terasa tidak responsif).
        if(notifCacheColor!=color||notifCacheCover!=coverBmp){
            notifCacheColor=color; notifCacheCover=coverBmp;
            fadeExp=cardFade(color,504,504); fadeCol=cardFade(color,216,216);
            coverExp=coverBmp!=null?squareCover(coverBmp,504,72f):null;
            coverCol=coverBmp!=null?squareCover(coverBmp,216,72f):null; }
        rv.setImageViewBitmap(R.id.notif_fade,expanded?fadeExp:fadeCol);
        if(coverBmp!=null) rv.setImageViewBitmap(R.id.notif_cover,
            expanded?coverExp:coverCol);
        else rv.setImageViewResource(R.id.notif_cover,R.drawable.logo_wave);
        rv.setTextViewText(R.id.notif_title,t!=null?t.title:"Oasis");
        rv.setTextViewText(R.id.notif_artist,t!=null?t.artist
            :"Open Audio Streaming & Internal Songs");
        if(expanded) rv.setTextViewText(R.id.notif_app,
            "Oasis"+(t!=null&&!t.album.isEmpty()?" · "+t.album:""));
        long dur=duration(), pos=position();
        rv.setProgressBar(R.id.notif_progress,1000,
            dur>0?(int)Math.min(1000,pos*1000/dur):0,false);
        // Timeline notifikasi ikut gaya Settings: Garis = ProgressBar,
        // Gelombang/Garis-garis/Gelombang mengalir = bitmap puncak PCM
        // nyata (display saja,
        // RemoteViews tidak bisa drag). Belum ter-decode = datar redup.
        if(store==null) store=new Store(this);
        String tl=store.prefS("timeline_style","Gelombang mengalir");
        boolean waveStyle=!tl.equals("Garis");
        rv.setViewVisibility(R.id.notif_progress,
            waveStyle?android.view.View.GONE:android.view.View.VISIBLE);
        rv.setViewVisibility(R.id.notif_wave,
            waveStyle?android.view.View.VISIBLE:android.view.View.GONE);
        if(waveStyle) rv.setImageViewBitmap(R.id.notif_wave,
            waveBitmap(tl,
                dur>0?(float)pos/dur:0f,expanded?56:40));
        if(expanded){ rv.setTextViewText(R.id.notif_pos,fmtTime(pos));
            rv.setTextViewText(R.id.notif_dur,fmtTime(dur)); }
        rv.setImageViewResource(R.id.btn_play,
            playing?R.drawable.ic_pause:R.drawable.ic_play);
        int[] btns={R.id.btn_prev,R.id.btn_play,R.id.btn_next};
        String[] acts={"prev",playing?"pause":"play","next"};
        for(int i=0;i<btns.length;i++){
            rv.setInt(btns[i],"setColorFilter",0xFFFFFFFF);
            rv.setOnClickPendingIntent(btns[i],svcIntent(acts[i])); }
        if(expanded){
            if(store==null) store=new Store(this);
            boolean liked=t!=null&&store.isLiked(t);
            rv.setImageViewResource(R.id.btn_heart,
                liked?R.drawable.ic_heart_fill:R.drawable.ic_heart);
            rv.setInt(R.id.btn_heart,"setColorFilter",
                liked?0xFFF2C078:0xFFFFFFFF);
            rv.setOnClickPendingIntent(R.id.btn_heart,svcIntent("like"));
            // v0.1.41: repeat-one pakai ic_repeat_one (angka "1" polos,
            // TANPA lingkaran di sekitarnya); repeat semua/mati pakai
            // ic_repeat biasa. Ikon di RemoteViews wajib di-set di sini
            // (layout cuma bisa satu src statis).
            rv.setImageViewResource(R.id.btn_repeat,
                repeat==2?R.drawable.ic_repeat_one:R.drawable.ic_repeat);
            rv.setInt(R.id.btn_repeat,"setColorFilter",
                repeat!=0?0xFF3ED6C5:0xB3FFFFFF);
            rv.setOnClickPendingIntent(R.id.btn_repeat,svcIntent("repeat"));
        }
        return rv;
    }
    Notification buildNotification(){
        Track t=current();
        Intent open=new Intent(this,MainActivity.class);
        PendingIntent pi=PendingIntent.getActivity(this,0,open,
            PendingIntent.FLAG_UPDATE_CURRENT|PendingIntent.FLAG_IMMUTABLE);
        int color=coverColor();
        // Kartu custom collapsed+expanded kayak referensi. Catatan jujur:
        // sebagian ROM (HarmonyOS/MatePad) bisa menimpa tampilan media
        // dengan kartu sistemnya sendiri; MediaSession tetap aktif buat
        // kontrol sistem/Bluetooth apa pun tampilannya.
        Notification.Builder b=new Notification.Builder(this,"oasis-play")
            .setSmallIcon(R.drawable.ic_music)
            .setContentTitle(t!=null?t.title:"Oasis")
            .setContentText(t!=null?t.artist:"Open Audio Streaming & Internal Songs")
            .setContentIntent(pi).setVisibility(Notification.VISIBILITY_PUBLIC)
            .setPriority(new Store(this).pref("notifications",true)
                ?Notification.PRIORITY_LOW:Notification.PRIORITY_MIN)
            .setColor(color).setOngoing(playing)
            .setStyle(new Notification.DecoratedCustomViewStyle())
            .setCustomContentView(cardView(R.layout.notif_collapsed,t,color,false))
            .setCustomBigContentView(cardView(R.layout.notif_expanded,t,color,true));
        if(coverBmp!=null) b.setLargeIcon(coverBmp);
        return b.build();
    }

    Handler progressHandler=new Handler(Looper.getMainLooper());
    boolean tickerOn=false; long tickPos=-1; int stallSecs=0,tickCount=0;
    void startProgressTicker(){ if(tickerOn) return; tickerOn=true;
        progressHandler.postDelayed(new Runnable(){ public void run(){
            if(playing&&current()!=null){
                long pos=position(), dur=duration();
                if(pos>0) lastPosMs=pos;
                tickCount++;
                if(tickCount%10==0) techLog("checkpoint pos="+pos
                    +" dur="+dur+" stall="+stallSecs);
                // Stall: UI playing tapi posisi beku (underrun segmen/
                // thread macet). 3 dtk = tampil buffering jujur,
                // 20 dtk = recover stream segar dari posisi terakhir.
                if(tickPos>=0&&Math.abs(pos-tickPos)<200
                        &&(dur<=0||pos<dur-2000)){
                    stallSecs++;
                    if(stallSecs==3){ loading=true; notifyUi(); }
                    if(stallSecs>=20&&recoverAttempts<3){
                        stallSecs=0; tickPos=-1;
                        scheduleRecover(gen,"stall 20dtk");
                        tickerOn=false; return; }
                } else { if(stallSecs>=3&&loading){ loading=false;
                        notifyUi(); } stallSecs=0; }
                tickPos=pos;
                try{ ((NotificationManager)getSystemService(NOTIFICATION_SERVICE))
                    .notify(1,buildNotification()); }catch(Exception ignored){}
                updateSession();
                progressHandler.postDelayed(this,1000);
            } else { tickerOn=false; tickPos=-1; stallSecs=0; }
        }},1000); }
    void updateNotification(){ updateSession();
        if(!foregroundStarted){ goForeground(); return; }
        try{ ((NotificationManager)getSystemService(NOTIFICATION_SERVICE))
            .notify(1,buildNotification()); }catch(Exception ignored){} }
    public void onDestroy(){ try{ stopForeground(true); }catch(Exception ignored){}
        if(mp!=null) mp.release(); if(pcm!=null) pcm.release();
        if(session!=null) session.release(); instance=null; super.onDestroy(); }
}
