package id.bywan.oasis;
import android.media.*;
import java.io.File;
import java.nio.ByteBuffer;
import java.util.*;
// Decoder sendiri MediaExtractor+MediaCodec+AudioTrack.
// Akar error -31 di MatePad: NuPlayer/MediaPlayer menolak stream
// fragmented DASH YouTube (ftypdash+moof) lewat HTTP maupun file
// cache lokal. MediaExtractor bisa parse moof, MediaCodec decode
// AAC/Opus, jadi jalur ini bypass NuPlayer total.
public class PcmEngine {
    public interface Cb{ void onPrepared(); void onCompletion(); void onError(String msg); }
    volatile boolean running=false, paused=false, released=false;
    volatile long positionUs=0, durationUs=0, seekToUs=-1;
    volatile float volume=1f;
    // Pacing vinyl dari audio nyata: energi RMS + BPM estimasi onset.
    // bpm=0 artinya belum cukup onset, jangan dikarang.
    volatile float energy=0f, bpm=0f;
    // Waveform timeline dari PCM nyata: 160 bucket puncak RMS per
    // posisi lagu. -1 = belum ter-decode (tampil datar redup, bukan
    // pola karangan). Streaming terisi progresif pas lagu jalan;
    // file lokal/cache di-scan penuh lewat scanPeaks().
    public static final int PEAKS=160;
    final float[] peaks=new float[PEAKS];
    { java.util.Arrays.fill(peaks,-1f); }
    float prevRms=0f, fluxAvg=0f; long lastOnsetUs=-1;
    final java.util.ArrayDeque<Long> onsets=new java.util.ArrayDeque<>();
    void analyzePcm(byte[] pcm,long ptsUs){
        int n=pcm.length/2; if(n<256) return;
        double sum=0; int step=Math.max(1,n/1024);
        int cnt=0;
        for(int i=0;i<n;i+=step){
            int v=(pcm[2*i]&0xFF)|(pcm[2*i+1]<<8);
            double x=v/32768.0; sum+=x*x; cnt++; }
        float rms=(float)Math.sqrt(sum/Math.max(1,cnt));
        if(durationUs>0&&ptsUs>=0){
            int b=(int)Math.min(PEAKS-1,ptsUs*PEAKS/durationUs);
            float v=Math.min(1f,rms/0.42f);
            if(v>peaks[b]) peaks[b]=v; }
        energy+=(Math.min(1f,rms/0.35f)-energy)*0.08f;
        float flux=Math.max(0f,rms-prevRms); prevRms=rms;
        fluxAvg+=(flux-fluxAvg)*0.05f;
        if(flux>Math.max(0.02f,fluxAvg*2.2f)
                &&(lastOnsetUs<0||ptsUs-lastOnsetUs>240000)){
            lastOnsetUs=ptsUs; onsets.addLast(ptsUs);
            while(!onsets.isEmpty()&&ptsUs-onsets.peekFirst()>10000000)
                onsets.pollFirst();
            if(onsets.size()>=5){
                Long[] a=onsets.toArray(new Long[0]);
                long[] ioi=new long[a.length-1];
                for(int i=1;i<a.length;i++) ioi[i-1]=a[i]-a[i-1];
                java.util.Arrays.sort(ioi);
                double med=ioi[ioi.length/2]/1000000.0;
                if(med>0.2){ double b=60.0/med;
                    while(b<60) b*=2; while(b>180) b/=2;
                    bpm+=(float)(b-bpm)*0.25f; if(bpm<40) bpm=(float)b; }
            }
        }
    }
    AudioTrack track=null; Thread thread=null; Cb cb=null;
    volatile boolean preparedFired=false;
    public int audioSessionId(){ return track!=null?track.getAudioSessionId():0; }
    public long positionMs(){ return positionUs/1000; }
    public long durationMs(){ return durationUs/1000; }
    public void setVolume(float v){ volume=v;
        try{ if(track!=null) track.setVolume(v); }catch(Exception ignored){} }
    public void pause(){ paused=true;
        try{ if(track!=null) track.pause(); }catch(Exception ignored){} }
    public void resume(){ paused=false;
        try{ if(track!=null) track.play(); }catch(Exception ignored){} }
    public void seek(long ms){ seekToUs=ms*1000; positionUs=ms*1000; }
    public void release(){ released=true; running=false; paused=false;
        try{ if(track!=null){ track.pause(); track.flush(); track.stop(); track.release(); } }
        catch(Exception ignored){} track=null; }
    // source: URL http(s) atau path file lokal. headers buat http.
    public void start(final String source,final Map<String,String> headers,Cb callback){
        cb=callback; running=true; paused=false; released=false; preparedFired=false;
        positionUs=0; durationUs=0; seekToUs=-1;
        energy=0f; bpm=0f; prevRms=0f; fluxAvg=0f; lastOnsetUs=-1; onsets.clear();
        java.util.Arrays.fill(peaks,-1f);
        thread=new Thread(()->decode(source,headers),"oasis-pcm");
        thread.start();
    }
    void decode(String source,Map<String,String> headers){
        MediaExtractor ex=new MediaExtractor(); MediaCodec codec=null;
        try{
            if(source.startsWith("http")) ex.setDataSource(source,headers);
            else ex.setDataSource(source);
            int trackIdx=-1; MediaFormat fmt=null;
            for(int i=0;i<ex.getTrackCount();i++){
                MediaFormat f=ex.getTrackFormat(i);
                String mime=f.getString(MediaFormat.KEY_MIME);
                if(mime!=null&&mime.startsWith("audio/")){ trackIdx=i; fmt=f; break; }
            }
            if(trackIdx<0) throw new Exception("tidak ada track audio di stream");
            ex.selectTrack(trackIdx);
            String mime=fmt.getString(MediaFormat.KEY_MIME);
            if(fmt.containsKey(MediaFormat.KEY_DURATION))
                durationUs=fmt.getLong(MediaFormat.KEY_DURATION);
            int sampleRate=fmt.getInteger(MediaFormat.KEY_SAMPLE_RATE);
            int channels=fmt.containsKey(MediaFormat.KEY_CHANNEL_COUNT)
                ?fmt.getInteger(MediaFormat.KEY_CHANNEL_COUNT):2;
            int chMask=channels==1?AudioFormat.CHANNEL_OUT_MONO
                :AudioFormat.CHANNEL_OUT_STEREO;
            int minBuf=AudioTrack.getMinBufferSize(sampleRate,chMask,
                AudioFormat.ENCODING_PCM_16BIT);
            track=new AudioTrack.Builder()
                .setAudioAttributes(new AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build())
                .setAudioFormat(new AudioFormat.Builder()
                    .setSampleRate(sampleRate).setChannelMask(chMask)
                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT).build())
                .setBufferSizeInBytes(Math.max(minBuf,32768)) // buffer kecil = bunyi pertama lebih cepat
                .setTransferMode(AudioTrack.MODE_STREAM).build();
            track.setVolume(volume);
            codec=MediaCodec.createDecoderByType(mime);
            codec.configure(fmt,null,null,0); codec.start();
            track.play();
            // onPrepared ditunda sampai PCM pertama benar-benar ditulis
            // (v13): loading jujur, bukan playing sebelum bunyi.
            MediaCodec.BufferInfo info=new MediaCodec.BufferInfo();
            boolean inputDone=false, outputDone=false;
            while(running&&!released&&!outputDone){
                if(paused){ Thread.sleep(60); continue; }
                long sk=seekToUs;
                if(sk>=0){ seekToUs=-1;
                    ex.seekTo(sk,MediaExtractor.SEEK_TO_CLOSEST_SYNC);
                    codec.flush(); inputDone=false;
                    try{ track.pause(); track.flush(); track.play(); }
                    catch(Exception ignored){}
                }
                if(!inputDone){
                    int inIdx=codec.dequeueInputBuffer(10000);
                    if(inIdx>=0){
                        ByteBuffer in=codec.getInputBuffer(inIdx);
                        int n=ex.readSampleData(in,0);
                        if(n<0){ codec.queueInputBuffer(inIdx,0,0,0,
                                MediaCodec.BUFFER_FLAG_END_OF_STREAM);
                            inputDone=true; }
                        else{ codec.queueInputBuffer(inIdx,0,n,
                                ex.getSampleTime(),0); ex.advance(); }
                    }
                }
                int outIdx=codec.dequeueOutputBuffer(info,10000);
                if(outIdx>=0){
                    if(info.size>0){
                        ByteBuffer out=codec.getOutputBuffer(outIdx);
                        out.position(info.offset);
                        out.limit(info.offset+info.size);
                        byte[] pcm=new byte[info.size]; out.get(pcm);
                        analyzePcm(pcm,info.presentationTimeUs);
                        // Tulis sambil hormati pause/seek/release.
                        int off=0;
                        if(!preparedFired){ preparedFired=true;
                            if(cb!=null) cb.onPrepared(); }
                        while(off<pcm.length&&running&&!released&&seekToUs<0){
                            if(paused){ Thread.sleep(60); continue; }
                            int w=track.write(pcm,off,pcm.length-off);
                            if(w<0) throw new Exception("AudioTrack error "+w);
                            off+=w;
                        }
                        positionUs=info.presentationTimeUs;
                    }
                    codec.releaseOutputBuffer(outIdx,false);
                    if((info.flags&MediaCodec.BUFFER_FLAG_END_OF_STREAM)!=0)
                        outputDone=true;
                } else if(outIdx==MediaCodec.INFO_OUTPUT_FORMAT_CHANGED){
                    // Format output berubah: sample rate/channel bisa beda
                    // dari input (opus). AudioTrack sudah jalan; abaikan
                    // selama PCM 16-bit, posisi tetap dari presentationTime.
                }
            }
            if(outputDone&&running&&!released&&cb!=null) cb.onCompletion();
        }catch(Exception e){
            if(running&&!released&&cb!=null)
                cb.onError(e.getClass().getSimpleName()+": "+e.getMessage());
        }finally{
            running=false;
            try{ if(codec!=null){ codec.stop(); codec.release(); } }catch(Exception ignored){}
            try{ ex.release(); }catch(Exception ignored){}
        }
    }

    // Scan waveform penuh file lokal/cache: decode diam-diam tanpa
    // AudioTrack. Return null kalau durasi/format tidak kebaca.
    public static float[] scanPeaks(String source){
        MediaExtractor ex=new MediaExtractor(); MediaCodec codec=null;
        try{
            ex.setDataSource(source);
            int idx=-1; MediaFormat fmt=null;
            for(int i=0;i<ex.getTrackCount();i++){
                MediaFormat f=ex.getTrackFormat(i);
                String mime=f.getString(MediaFormat.KEY_MIME);
                if(mime!=null&&mime.startsWith("audio/")){ idx=i; fmt=f; break; } }
            if(idx<0||!fmt.containsKey(MediaFormat.KEY_DURATION)) return null;
            long dur=fmt.getLong(MediaFormat.KEY_DURATION);
            if(dur<=0) return null;
            ex.selectTrack(idx);
            codec=MediaCodec.createDecoderByType(fmt.getString(MediaFormat.KEY_MIME));
            codec.configure(fmt,null,null,0); codec.start();
            float[] out=new float[PEAKS]; java.util.Arrays.fill(out,-1f);
            MediaCodec.BufferInfo info=new MediaCodec.BufferInfo();
            boolean inDone=false,outDone=false;
            while(!outDone){
                if(!inDone){ int ii=codec.dequeueInputBuffer(10000);
                    if(ii>=0){ ByteBuffer in=codec.getInputBuffer(ii);
                        int n=ex.readSampleData(in,0);
                        if(n<0){ codec.queueInputBuffer(ii,0,0,0,
                            MediaCodec.BUFFER_FLAG_END_OF_STREAM); inDone=true; }
                        else{ codec.queueInputBuffer(ii,0,n,ex.getSampleTime(),0);
                            ex.advance(); } } }
                int oi=codec.dequeueOutputBuffer(info,10000);
                if(oi>=0){ if(info.size>0){
                        ByteBuffer ob=codec.getOutputBuffer(oi);
                        ob.position(info.offset); ob.limit(info.offset+info.size);
                        byte[] pcm=new byte[info.size]; ob.get(pcm);
                        int n=pcm.length/2; double sum=0; int cnt=0;
                        int step=Math.max(1,n/1024);
                        for(int i=0;i<n;i+=step){
                            int v=(pcm[2*i]&0xFF)|(pcm[2*i+1]<<8);
                            double x=v/32768.0; sum+=x*x; cnt++; }
                        float rms=(float)Math.sqrt(sum/Math.max(1,cnt));
                        int b=(int)Math.min(PEAKS-1,
                            Math.max(0,info.presentationTimeUs)*PEAKS/dur);
                        float v=Math.min(1f,rms/0.42f);
                        if(v>out[b]) out[b]=v; }
                    codec.releaseOutputBuffer(oi,false);
                    if((info.flags&MediaCodec.BUFFER_FLAG_END_OF_STREAM)!=0)
                        outDone=true; } }
            return out;
        }catch(Exception e){ return null; }
        finally{ try{ if(codec!=null){ codec.stop(); codec.release(); } }
            catch(Exception ignored){}
            try{ ex.release(); }catch(Exception ignored){} }
    }
}
