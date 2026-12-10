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
    AudioTrack track=null; Thread thread=null; Cb cb=null;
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
        cb=callback; running=true; paused=false; released=false;
        positionUs=0; durationUs=0; seekToUs=-1;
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
                .setBufferSizeInBytes(Math.max(minBuf*2,65536))
                .setTransferMode(AudioTrack.MODE_STREAM).build();
            track.setVolume(volume);
            codec=MediaCodec.createDecoderByType(mime);
            codec.configure(fmt,null,null,0); codec.start();
            track.play();
            if(cb!=null) cb.onPrepared();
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
                        // Tulis sambil hormati pause/seek/release.
                        int off=0;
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
}
