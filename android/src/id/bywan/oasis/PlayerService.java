package id.bywan.oasis;
import android.app.*; import android.content.*; import android.graphics.*;
import android.media.*; import android.media.session.*; import android.net.Uri; import android.os.*;
import java.io.*; import java.net.*; import java.util.*;
// Foreground service: background playback + media notification + MediaSession.
public class PlayerService extends Service {
    public interface Listener{ void onState(); }
    public static PlayerService instance=null;
    public List<Track> queue=new ArrayList<>();
    public int index=-1; public boolean playing=false, loading=false;
    public String error=null; public Lyrics lyrics=null;
    MediaPlayer mp=null; MediaSession session=null; Listener listener=null;
    Bitmap coverBmp=null; int gen=0;
    public IBinder onBind(Intent i){ return null; }
    public void onCreate(){ super.onCreate(); instance=this;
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
    }
    public int onStartCommand(Intent intent,int flags,int startId){
        if(intent!=null && intent.getAction()!=null){
            switch(intent.getAction()){
                case "play": resume(); break;
                case "pause": pause(); break;
                case "next": next(); break;
                case "prev": prev(); break;
            }
        }
        return START_STICKY;
    }
    public Track current(){ return index>=0&&index<queue.size()?queue.get(index):null; }
    public long position(){ try{ return mp!=null?mp.getCurrentPosition():0; }catch(Exception e){ return 0; } }
    public long duration(){ Track t=current();
        try{ if(mp!=null&&mp.getDuration()>0) return mp.getDuration(); }catch(Exception ignored){}
        return t!=null?t.durationSec*1000:0; }
    public void playQueue(List<Track> q,int idx){
        queue=new ArrayList<>(q); index=idx; playCurrent();
    }
    void playCurrent(){
        Track t=current(); if(t==null) return;
        final int g=++gen; loading=true; error=null; lyrics=null; coverBmp=null; notifyUi(); updateNotification();
        new Thread(()->{
            try{ String source; Map<String,String> headers=new HashMap<>();
                if(!t.localUri.isEmpty()) source=t.localUri;
                else { Innertube.Stream s=Innertube.streamUrl(t.videoId);
                    source=s.url; headers.put("User-Agent",Innertube.UA);
                    if(s.durationSec>0) t.durationSec=s.durationSec; }
                if(g!=gen) return;
                main(()->startPlayer(source,headers,g));
                Lyrics l=Lyrics.fetch(t);
                if(g==gen){ lyrics=l; main(this::notifyUi); }
                if(!t.cover.isEmpty()){
                    try{ HttpURLConnection c=(HttpURLConnection)new URL(t.cover).openConnection();
                        Bitmap b=BitmapFactory.decodeStream(c.getInputStream());
                        if(g==gen){ coverBmp=b; main(()->{ updateNotification(); notifyUi(); }); }
                    }catch(Exception ignored){}
                }
            }catch(Exception e){
                if(g==gen) main(()->{ loading=false; playing=false;
                    error="Stream tidak bisa diputar: "+e.getMessage();
                    notifyUi(); updateNotification(); });
            }
        }).start();
    }
    void main(Runnable r){ new Handler(Looper.getMainLooper()).post(r); }
    void startPlayer(String source,Map<String,String> headers,int g){
        if(g!=gen) return;
        try{ if(mp!=null){ mp.release(); }
            mp=new MediaPlayer();
            mp.setAudioAttributes(new AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_MEDIA)
                .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build());
            if(source.startsWith("content://")) mp.setDataSource(this,Uri.parse(source));
            else mp.setDataSource(this,Uri.parse(source),headers);
            mp.setOnPreparedListener(p->{ loading=false; p.start(); playing=true;
                notifyUi(); updateNotification(); });
            mp.setOnCompletionListener(p->{ playing=false; next(); });
            mp.setOnErrorListener((p,what,extra)->{ loading=false; playing=false;
                error="Stream tidak bisa diputar (error "+what+"/"+extra+")";
                notifyUi(); updateNotification(); return true; });
            mp.prepareAsync();
            startForeground(1,buildNotification());
        }catch(Exception e){ loading=false; playing=false;
            error="Stream tidak bisa diputar: "+e.getMessage(); notifyUi(); }
    }
    public void resume(){ if(mp!=null&&!playing){ mp.start(); playing=true; }
        else if(current()!=null&&mp==null) playCurrent();
        notifyUi(); updateNotification(); }
    public void pause(){ if(mp!=null&&playing){ mp.pause(); playing=false; }
        notifyUi(); updateNotification(); }
    public void toggle(){ if(playing) pause(); else resume(); }
    public void next(){ if(index+1<queue.size()){ index++; playCurrent(); }
        else { playing=false; notifyUi(); updateNotification(); } }
    public void prev(){ if(position()>3000){ seek(0); return; }
        if(index>0){ index--; playCurrent(); } }
    public void seek(long ms){ if(mp!=null) mp.seekTo((int)ms); notifyUi(); }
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
    Notification.Action action(String act,String title,int icon){
        Intent i=new Intent(this,PlayerService.class).setAction(act);
        PendingIntent pi=PendingIntent.getService(this,act.hashCode(),i,
            PendingIntent.FLAG_UPDATE_CURRENT|PendingIntent.FLAG_IMMUTABLE);
        return new Notification.Action.Builder(icon,title,pi).build();
    }
    Notification buildNotification(){
        Track t=current();
        Intent open=new Intent(this,MainActivity.class);
        PendingIntent pi=PendingIntent.getActivity(this,0,open,
            PendingIntent.FLAG_UPDATE_CURRENT|PendingIntent.FLAG_IMMUTABLE);
        Notification.Builder b=new Notification.Builder(this,"oasis-play")
            .setSmallIcon(R.mipmap.ic_launcher)
            .setContentTitle(t!=null?t.title:"Oasis")
            .setContentText(t!=null?t.artist:"Open Audio Streaming & Internal Songs")
            .setContentIntent(pi).setVisibility(Notification.VISIBILITY_PUBLIC)
            .setStyle(new Notification.MediaStyle().setMediaSession(session.getSessionToken())
                .setShowActionsInCompactView(0,1,2))
            .addAction(action("prev","Sebelumnya",android.R.drawable.ic_media_previous))
            .addAction(playing?action("pause","Jeda",android.R.drawable.ic_media_pause)
                :action("play","Putar",android.R.drawable.ic_media_play))
            .addAction(action("next","Berikutnya",android.R.drawable.ic_media_next));
        if(coverBmp!=null) b.setLargeIcon(coverBmp);
        return b.build();
    }
    void updateNotification(){ updateSession();
        if(current()!=null) startForeground(1,buildNotification()); }
    public void onDestroy(){ if(mp!=null) mp.release();
        if(session!=null) session.release(); instance=null; super.onDestroy(); }
}
