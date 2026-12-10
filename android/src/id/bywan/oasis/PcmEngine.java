package id.bywan.oasis;
import android.media.*;
import java.io.*;
import java.net.*;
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
    public boolean isRunning(){ return running&&!released; }
    public boolean isPaused(){ return paused; }
    // false = thread decoder sudah mati (stop tak terduga): service
    // wajib recover dari posisi terakhir, bukan pura-pura playing.
    public boolean resume(){ if(!running||released) return false;
        paused=false;
        try{ if(track!=null) track.play(); }catch(Exception ignored){}
        return true; }
    public void seek(long ms){ seekToUs=ms*1000; positionUs=ms*1000; }
    public void release(){ released=true; running=false; paused=false;
        try{ if(track!=null){ track.pause(); track.flush(); track.stop(); track.release(); } }
        catch(Exception ignored){} track=null; }
    String mimeHint=null; long contentLengthHint=0;
    // source: URL http(s) atau path file lokal. headers buat http.
    public void start(final String source,final Map<String,String> headers,Cb callback){
        start(source,headers,null,0,callback); }
    public void start(final String source,final Map<String,String> headers,
            String mime,long contentLength,Cb callback){
        start(source,headers,mime,contentLength,0,callback); }
    // startMs: posisi pulih sesudah stop tak terduga / ganti kandidat.
    // Producer langsung lompat segmen berisi posisi itu (seekToUs
    // awal), TIDAK memutar dari 0 lalu seek belakangan.
    public void start(final String source,final Map<String,String> headers,
            String mime,long contentLength,long startMs,Cb callback){
        cb=callback; mimeHint=mime; contentLengthHint=contentLength;
        running=true; paused=false; released=false; preparedFired=false;
        positionUs=Math.max(0,startMs)*1000; durationUs=0;
        seekToUs=startMs>0?startMs*1000:-1;
        energy=0f; bpm=0f; prevRms=0f; fluxAvg=0f; lastOnsetUs=-1; onsets.clear();
        java.util.Arrays.fill(peaks,-1f);
        thread=new Thread(()->decode(source,headers),"oasis-pcm");
        thread.start();
    }
    void decode(String source,Map<String,String> headers){
        // AAC YouTube = fragmented MP4 (ftypdash+moof). MediaExtractor
        // MatePad menolaknya (error -31 semua kandidat, screenshot
        // Mr Wan 2026-12-11 03:26 WIB), jadi jalur utama sekarang
        // demuxer fMP4 sendiri -> MediaCodec AAC. Extractor bawaan
        // tetap buat webm/opus + file lokal non-fragmented.
        try{
            if(source.startsWith("http")){
                if(mimeHint!=null&&mimeHint.contains("mp4")){
                    decodeFmp4Http(source,headers); return; }
            } else {
                byte[] data=java.nio.file.Files.readAllBytes(
                    new File(source).toPath());
                if(isFmp4(data)&&decodeFmp4Bytes(data)) return;
            }
        }catch(Exception e){
            if(running&&!released&&cb!=null)
                cb.onError(e.getClass().getSimpleName()+": "+e.getMessage());
            running=false; return;
        }
        decodeExtractor(source,headers);
    }
    void decodeExtractor(String source,Map<String,String> headers){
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
                .setBufferSizeInBytes(Math.max(minBuf,131072)) // ~0,74 dtk: tahan underrun segmen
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


    // ---------- demuxer fragmented MP4 (AAC) sendiri ----------
    // Parse moov (mp4a+esds -> AudioSpecificConfig, mdhd timescale,
    // trex default) + sidx (tabel segmen) lalu tiap moof/traf/trun
    // diambil sample AAC-nya dan diumpan ke MediaCodec. Streaming:
    // segmen diunduh Range satu-satu sambil lagu jalan (producer),
    // consumer decode+AudioTrack; antrean terbatas = backpressure,
    // unduhan tidak lari mendahului putaran. Seek = lompat segmen.
    static int u32(byte[] d,int o){ return ((d[o]&0xFF)<<24)|((d[o+1]&0xFF)<<16)
        |((d[o+2]&0xFF)<<8)|(d[o+3]&0xFF); }
    static long u64(byte[] d,int o){ return ((long)u32(d,o)<<32)|(u32(d,o+4)&0xFFFFFFFFL); }
    static int u16(byte[] d,int o){ return ((d[o]&0xFF)<<8)|(d[o+1]&0xFF); }
    static String boxType(byte[] d,int o){
        return new String(d,o+4,4,java.nio.charset.StandardCharsets.ISO_8859_1); }
    static long boxSize(byte[] d,int o,int end){
        long sz=u32(d,o)&0xFFFFFFFFL;
        if(sz==1) sz=u64(d,o+8);
        else if(sz==0) sz=end-o;
        return sz; }
    static int boxHeader(byte[] d,int o){ return (u32(d,o)&0xFFFFFFFFL)==1?16:8; }
    boolean isFmp4(byte[] d){
        if(d.length<12||!boxType(d,0).equals("ftyp")) return false;
        int end=Math.min(d.length,1<<20);
        for(int o=0;o+8<=end;){
            long sz=boxSize(d,o,d.length); if(sz<8) break;
            if(boxType(d,o).equals("moof")) return true;
            if(boxType(d,o).equals("mdat")) return false;
            o+=(int)Math.min(sz,d.length-o); }
        return false; }
    static class Fmp4Init{
        long timescale=0,durationUs=0; int sampleRate=44100,channels=2,trackId=-1;
        byte[] asc=null; long trexDur=0,trexSize=0;
        long[] segOff=null,segSize=null,segStartUs=null; long firstMoof=-1; }
    Fmp4Init parseInit(byte[] d,int len) throws Exception {
        Fmp4Init in=new Fmp4Init();
        for(int o=0;o+8<=len;){
            long sz=boxSize(d,o,len); if(sz<8||o+sz>len&&!boxType(d,o).equals("mdat")) break;
            String t=boxType(d,o); int h=boxHeader(d,o);
            if(t.equals("moov")) parseMoov(d,o+h,(int)Math.min(len,o+sz),in);
            else if(t.equals("sidx")) parseSidx(d,o,(int)Math.min(len,o+sz),in);
            else if(t.equals("moof")){ in.firstMoof=o; break; }
            o+=(int)sz; }
        if(in.asc==null||in.timescale<=0)
            throw new Exception("init fMP4 tidak lengkap (asc/timescale)");
        return in; }
    void parseMoov(byte[] d,int start,int end,Fmp4Init in){
        // jalan rekursif container; kumpulkan dari trak audio saja
        // (trak video diabaikan lewat hdlr/mdhd per-trak di bawah).
        for(int o=start;o+8<=end;){
            long sz=boxSize(d,o,end); if(sz<8||o+sz>end) break;
            String t=boxType(d,o); int h=boxHeader(d,o);
            int cs=o+h, ce=(int)(o+sz);
            if(t.equals("mvhd")){
                int v=d[cs]&0xFF;
                long ts=v==1?u32(d,cs+20):u32(d,cs+12);
                long dur=v==1?u64(d,cs+24):(u32(d,cs+16)&0xFFFFFFFFL);
                if(ts>0&&dur>0) in.durationUs=dur*1000000L/ts;
            } else if(t.equals("trak")) parseTrak(d,cs,ce,in);
            else if(t.equals("mvex")){
                for(int p=cs;p+8<=ce;){
                    long s2=boxSize(d,p,ce); if(s2<8||p+s2>ce) break;
                    if(boxType(d,p).equals("trex")){
                        int q=p+boxHeader(d,p)+4;
                        int tid=u32(d,q);
                        if(in.trackId<0||tid==in.trackId){
                            in.trexDur=u32(d,q+8)&0xFFFFFFFFL;
                            in.trexSize=u32(d,q+12)&0xFFFFFFFFL; } }
                    p+=(int)s2; }
            }
            o+=(int)sz; } }
    void parseTrak(byte[] d,int start,int end,Fmp4Init in){
        // cari hdlr dulu: hanya trak 'soun' yang diproses
        boolean audio=false; int tkhdId=-1;
        for(int o=start;o+8<=end;){
            long sz=boxSize(d,o,end); if(sz<8||o+sz>end) break;
            String t=boxType(d,o); int cs=o+boxHeader(d,o);
            if(t.equals("tkhd")) tkhdId=u32(d,cs+((d[cs]&0xFF)==1?20:12));
            if(t.equals("mdia")){
                for(int p=cs;p+8<o+sz;){
                    long s2=boxSize(d,p,(int)(o+sz)); if(s2<8) break;
                    if(boxType(d,p).equals("hdlr"))
                        audio=boxType(d,p+boxHeader(d,p)+4).equals("soun")
                            || new String(d,p+boxHeader(d,p)+8,4,
                                java.nio.charset.StandardCharsets.ISO_8859_1).equals("soun");
                    p+=(int)s2; } }
            o+=(int)sz; }
        if(!audio) return;
        in.trackId=tkhdId;
        walkAudio(d,start,end,in); }
    void walkAudio(byte[] d,int start,int end,Fmp4Init in){
        for(int o=start;o+8<=end;){
            long sz=boxSize(d,o,end); if(sz<8||o+sz>end) break;
            String t=boxType(d,o); int h=boxHeader(d,o);
            int cs=o+h, ce=(int)(o+sz);
            if(t.equals("mdia")||t.equals("minf")||t.equals("stbl"))
                walkAudio(d,cs,ce,in);
            else if(t.equals("mdhd")){
                int v=d[cs]&0xFF;
                in.timescale=v==1?u32(d,cs+20):u32(d,cs+12);
                long dur=v==1?u64(d,cs+24):(u32(d,cs+16)&0xFFFFFFFFL);
                if(in.timescale>0&&dur>0&&in.durationUs<=0)
                    in.durationUs=dur*1000000L/in.timescale;
            } else if(t.equals("stsd")){
                int count=u32(d,cs+4); int p=cs+8;
                for(int i=0;i<count&&p+8<=ce;i++){
                    long s2=boxSize(d,p,ce); if(s2<8) break;
                    if(boxType(d,p).equals("mp4a")){
                        in.channels=u16(d,p+24);
                        in.sampleRate=u32(d,p+32)>>>16;
                        // child box sesudah AudioSampleEntry v0 (36 byte)
                        for(int q=p+36;q+8<p+s2;){
                            long s3=boxSize(d,q,(int)(p+s2)); if(s3<8) break;
                            if(boxType(d,q).equals("esds"))
                                in.asc=parseEsds(d,q+boxHeader(d,q)+4,(int)(q+s3));
                            q+=(int)s3; } }
                    p+=(int)s2; } }
            o+=(int)sz; } }
    byte[] parseEsds(byte[] d,int start,int end){
        int[] pos={start};
        return findAsc(d,pos,end); }
    byte[] findAsc(byte[] d,int[] pos,int end){
        while(pos[0]<end){
            int tag=d[pos[0]++]&0xFF; int len=0; int b;
            do{ if(pos[0]>=end) return null; b=d[pos[0]++]&0xFF;
                len=(len<<7)|(b&0x7F); }while((b&0x80)!=0);
            int payload=pos[0]; int next=Math.min(end,payload+len);
            if(tag==0x05){
                int n=next-payload;
                while(n>2&&d[payload+n-1]==0) n--; // padding nol esds
                byte[] asc=new byte[n];
                System.arraycopy(d,payload,asc,0,n); return asc; }
            if(tag==0x03){ pos[0]=payload+3;
                byte[] r=findAsc(d,pos,next); if(r!=null) return r; }
            else if(tag==0x04){ pos[0]=payload+13;
                byte[] r=findAsc(d,pos,next); if(r!=null) return r; }
            pos[0]=next; }
        return null; }
    void parseSidx(byte[] d,int o,int end,Fmp4Init in){
        int cs=o+boxHeader(d,o); int v=d[cs]&0xFF;
        long ts=u32(d,cs+8)&0xFFFFFFFFL;
        long firstOffset; int p;
        if(v==1){ firstOffset=u64(d,cs+20); p=cs+28; }
        else { firstOffset=u32(d,cs+16)&0xFFFFFFFFL; p=cs+20; }
        int count=u16(d,p+2); p+=4;
        in.segOff=new long[count]; in.segSize=new long[count];
        in.segStartUs=new long[count];
        long off=end+firstOffset; long tUs=0;
        for(int i=0;i<count&&p+12<=end;i++,p+=12){
            long size=u32(d,p)&0x7FFFFFFFL;
            long dur=u32(d,p+4)&0xFFFFFFFFL;
            in.segOff[i]=off; in.segSize[i]=size; in.segStartUs[i]=tUs;
            off+=size; if(ts>0) tUs+=dur*1000000L/ts; }
        if(tUs>0) in.durationUs=tUs; }
    static class Sample{
        long ptsUs; byte[] data; int gen; boolean eos,marker;
        Sample(long p,byte[] d,int g){ ptsUs=p; data=d; gen=g; } }
    // Ekstrak sample AAC dari satu segmen (moof+mdat) ke antrean.
    // skipBeforeUs: sample lebih awal dari ini dilewati (seek).
    boolean enqueueSegment(byte[] seg,long segFileOff,Fmp4Init in,
            java.util.concurrent.ArrayBlockingQueue<Sample> q,int gen,
            long skipBeforeUs) throws Exception {
        for(int o=0;o+8<=seg.length;){
            long sz=boxSize(seg,o,seg.length); if(sz<8||o+sz>seg.length) break;
            if(boxType(seg,o).equals("moof")){
                if(!enqueueMoof(seg,o,(int)sz,segFileOff,in,q,gen,skipBeforeUs))
                    return false; }
            o+=(int)sz; }
        return true; }
    boolean enqueueMoof(byte[] d,int moofOff,int moofSize,long segFileOff,
            Fmp4Init in,java.util.concurrent.ArrayBlockingQueue<Sample> q,
            int gen,long skipBeforeUs) throws Exception {
        int end=moofOff+moofSize;
        for(int o=moofOff+8;o+8<=end;){
            long sz=boxSize(d,o,end); if(sz<8||o+sz>end) break;
            if(boxType(d,o).equals("traf")){
                if(!enqueueTraf(d,o,(int)sz,moofOff,segFileOff,in,q,gen,skipBeforeUs))
                    return false; }
            o+=(int)sz; }
        return true; }
    boolean enqueueTraf(byte[] d,int trafOff,int trafSize,int moofOff,
            long segFileOff,Fmp4Init in,
            java.util.concurrent.ArrayBlockingQueue<Sample> q,int gen,
            long skipBeforeUs) throws Exception {
        int end=trafOff+trafSize;
        long baseOff=-1,defDur=in.trexDur,defSize=in.trexSize,decodeTime=-1;
        boolean defaultBaseMoof=false; int trackId=-1;
        java.util.List<int[]> truns=new java.util.ArrayList<>();
        for(int o=trafOff+8;o+8<=end;){
            long sz=boxSize(d,o,end); if(sz<8||o+sz>end) break;
            String t=boxType(d,o); int cs=o+boxHeader(d,o);
            if(t.equals("tfhd")){
                int flags=u32(d,cs)&0xFFFFFF; int p=cs+4;
                trackId=u32(d,p); p+=4;
                if((flags&0x000001)!=0){ baseOff=u64(d,p); p+=8; }
                if((flags&0x000002)!=0) p+=4;
                if((flags&0x000008)!=0){ defDur=u32(d,p)&0xFFFFFFFFL; p+=4; }
                if((flags&0x000010)!=0){ defSize=u32(d,p)&0xFFFFFFFFL; p+=4; }
                defaultBaseMoof=(flags&0x020000)!=0;
            } else if(t.equals("tfdt")){
                decodeTime=(d[cs]&0xFF)==1?u64(d,cs+4):(u32(d,cs+4)&0xFFFFFFFFL);
            } else if(t.equals("trun")) truns.add(new int[]{o,(int)sz});
            o+=(int)sz; }
        if(in.trackId>=0&&trackId>=0&&trackId!=in.trackId) return true;
        if(decodeTime<0) decodeTime=0;
        long baseRel=baseOff>=0?baseOff-segFileOff:moofOff;
        long cursor=-1;
        for(int[] tr:truns){
            int o=tr[0], cs=o+boxHeader(d,o);
            int flags=u32(d,cs)&0xFFFFFF; int p=cs+4;
            int count=u32(d,p); p+=4;
            long dataOff=-1;
            if((flags&0x000001)!=0){ dataOff=u32(d,p); p+=4; }
            if((flags&0x000004)!=0) p+=4;
            long pos=dataOff>=0?baseRel+dataOff:cursor;
            for(int i=0;i<count;i++){
                long dur=defDur,size=defSize;
                if((flags&0x000100)!=0){ dur=u32(d,p)&0xFFFFFFFFL; p+=4; }
                if((flags&0x000200)!=0){ size=u32(d,p)&0xFFFFFFFFL; p+=4; }
                if((flags&0x000400)!=0) p+=4;
                if((flags&0x000800)!=0) p+=4;
                long ptsUs=decodeTime*1000000L/in.timescale;
                if(pos>=0&&size>0&&pos+size<=d.length&&ptsUs>=skipBeforeUs){
                    byte[] sample=new byte[(int)size];
                    System.arraycopy(d,(int)pos,sample,0,(int)size);
                    if(!offerSample(q,new Sample(ptsUs,sample,gen))) return false; }
                if(pos>=0) pos+=size;
                decodeTime+=dur; }
            cursor=pos; }
        return true; }
    volatile int playGen=0;
    boolean offerSample(java.util.concurrent.ArrayBlockingQueue<Sample> q,
            Sample s) throws Exception {
        while(running&&!released){
            if(seekToUs>=0&&!s.marker) return false; // seek: buang sisa lama
            if(q.offer(s,100,java.util.concurrent.TimeUnit.MILLISECONDS))
                return true; }
        return false; }
    // Unduh Range dengan resume parsial + validasi panjang + retry
    // backoff. Akar stop tiba-tiba v21: satu segmen gagal (jaringan
    // putus sebentar / 403 URL basi / respons kepotong) sesudah 3x
    // retry 300ms langsung membunuh producer -> EOS prematur ->
    // lagu stop, dan jalur pulih lama mulai lagi dari 0. Sekarang
    // byte yang sudah dapat dipertahankan, sisa range diminta ulang
    // dengan jeda 0,5/1/2/4/8/8 dtk. abortOnSeek: seek user
    // membatalkan fetch segmen lama seketika, bukan menunggu timeout.
    byte[] fetchRange(String url,Map<String,String> headers,long a,long b)
            throws Exception {
        return fetchRange(url,headers,a,b,false); }
    byte[] fetchRange(String url,Map<String,String> headers,long a,long b,
            boolean abortOnSeek) throws Exception {
        long want=b-a+1;
        ByteArrayOutputStream acc=new ByteArrayOutputStream();
        Exception last=null;
        long[] delays={500,1000,2000,4000,8000,8000};
        for(int attempt=0;attempt<=delays.length;attempt++){
            if(released||!running) throw new Exception("fetch dibatalkan");
            if(abortOnSeek&&seekToUs>=0) throw new Exception("fetch seek");
            try{
                byte[] part=fetchRangeOnce(url,headers,
                    a+acc.size(),b,want-acc.size());
                acc.write(part);
                if(acc.size()>=want) return acc.toByteArray();
                throw new Exception("range kepotong "+acc.size()+"/"+want);
            }catch(Exception e){
                last=e;
                // 403 = URL mentok 1 MiB / basi, deterministik:
                // retry range yang sama 6x cuma menunda recover
                // ~24 dtk. Gagal cepat, service ambil stream segar
                // dan lanjut dari posisi terakhir.
                if(e.getMessage()!=null&&e.getMessage().contains("HTTP 403"))
                    throw e;
                if(released||!running) throw e;
                if(abortOnSeek&&seekToUs>=0) throw e;
                if(attempt<delays.length){
                    long until=System.currentTimeMillis()+delays[attempt];
                    while(System.currentTimeMillis()<until){
                        if(released||!running) throw e;
                        if(abortOnSeek&&seekToUs>=0) throw e;
                        Thread.sleep(100); } }
            } }
        throw last; }
    byte[] fetchRangeOnce(String url,Map<String,String> headers,long a,long b,
            long cap) throws Exception {
        HttpURLConnection c=(HttpURLConnection)new URL(url).openConnection();
        c.setConnectTimeout(10000); c.setReadTimeout(20000);
        if(headers!=null) for(Map.Entry<String,String> e:headers.entrySet())
            c.setRequestProperty(e.getKey(),e.getValue());
        // WAJIB Range: GET polos ke googlevideo ditolak 403 (probe
        // 2026-12-11), itu akar unduhan cache lama selalu gagal.
        c.setRequestProperty("Range","bytes="+a+"-"+b);
        int code=c.getResponseCode();
        if(code!=206&&!(code==200&&a==0))
            throw new Exception("HTTP "+code+" range "+a);
        InputStream is=c.getInputStream();
        ByteArrayOutputStream out=new ByteArrayOutputStream();
        byte[] buf=new byte[65536]; int n;
        // cap: server yang mengabaikan Range (200) tidak boleh
        // mengunduh seluruh file buat permintaan head/segmen.
        while(out.size()<cap&&(n=is.read(buf,0,
                (int)Math.min(buf.length,cap-out.size())))>0)
            out.write(buf,0,n);
        is.close(); c.disconnect();
        return out.toByteArray(); }
    void decodeFmp4Http(final String url,final Map<String,String> headers)
            throws Exception {
        long total=contentLengthHint;
        long firstEnd=total>0?Math.min(total,262144)-1:262143;
        byte[] head=fetchRange(url,headers,0,firstEnd);
        Fmp4Init in;
        try{ in=parseInit(head,head.length); }
        catch(Exception e){
            head=fetchRange(url,headers,0,total>0?Math.min(total,1048576)-1:1048575);
            in=parseInit(head,head.length); }
        if(in.segOff==null||in.segOff.length==0){
            // tanpa sidx: unduh utuh per chunk Range lalu parse lokal
            ByteArrayOutputStream all=new ByteArrayOutputStream();
            all.write(head);
            long a=head.length;
            while(total<=0||a<total){
                long b=total>0?Math.min(total,a+1048576)-1:a+1048575;
                byte[] chunk=fetchRange(url,headers,a,b);
                if(chunk.length==0) break;
                all.write(chunk); a+=chunk.length;
                if(chunk.length<(b-(a-chunk.length)+1)) break; }
            decodeFmp4Bytes(all.toByteArray()); return; }
        durationUs=in.durationUs;
        final byte[] headF=head; final Fmp4Init inF=in;
        runFmp4(in,()->{
            java.util.concurrent.ArrayBlockingQueue<Sample> q=sampleQueue;
            int idx=0; long skipBefore=0;
            while(running&&!released&&idx<inF.segOff.length){
                long sk=seekToUs;
                if(sk>=0){ seekToUs=-1; playGen++; q.clear();
                    Sample m=new Sample(sk,null,playGen); m.marker=true;
                    if(!offerSampleForce(q,m)) return;
                    idx=0;
                    while(idx+1<inF.segOff.length&&inF.segStartUs[idx+1]<=sk) idx++;
                    skipBefore=sk; continue; }
                long off=inF.segOff[idx], size=inF.segSize[idx];
                byte[] seg;
                try{
                    if(off+size<=headF.length){
                        seg=new byte[(int)size];
                        System.arraycopy(headF,(int)off,seg,0,(int)size);
                    } else seg=fetchRange(url,headers,off,off+size-1,true);
                }catch(Exception e){
                    if(seekToUs>=0&&running&&!released) continue;
                    throw e; }
                boolean ok=enqueueSegment(seg,off,inF,q,playGen,skipBefore);
                skipBefore=0;
                if(!ok) continue; // seek/release di tengah segmen
                idx++; }
            Sample eos=new Sample(0,null,playGen); eos.eos=true;
            offerSampleForce(q,eos); }); }
    boolean offerSampleForce(java.util.concurrent.ArrayBlockingQueue<Sample> q,
            Sample s) throws Exception {
        while(running&&!released){
            if(q.offer(s,100,java.util.concurrent.TimeUnit.MILLISECONDS))
                return true; }
        return false; }
    boolean decodeFmp4Bytes(final byte[] data) throws Exception {
        if(!isFmp4(data)) return false;
        final Fmp4Init in=parseInit(data,Math.min(data.length,1<<21));
        durationUs=in.durationUs;
        runFmp4(in,()->{
            java.util.concurrent.ArrayBlockingQueue<Sample> q=sampleQueue;
            long skipBefore=0;
            while(running&&!released){
                long sk=seekToUs;
                if(sk>=0){ seekToUs=-1; playGen++; q.clear();
                    Sample m=new Sample(sk,null,playGen); m.marker=true;
                    if(!offerSampleForce(q,m)) return;
                    skipBefore=sk; }
                boolean ok=true;
                for(int o=0;o+8<=data.length&&ok;){
                    long sz=boxSize(data,o,data.length);
                    if(sz<8||o+sz>data.length) break;
                    if(boxType(data,o).equals("moof"))
                        ok=enqueueMoof(data,o,(int)sz,0,in,q,playGen,skipBefore);
                    o+=(int)sz; }
                if(!ok) continue; // seek di tengah: ulang dari awal, skip
                break; }
            Sample eos=new Sample(0,null,playGen); eos.eos=true;
            offerSampleForce(q,eos); });
        return true; }
    interface Producer{ void run() throws Exception; }
    java.util.concurrent.ArrayBlockingQueue<Sample> sampleQueue=null;
    void runFmp4(Fmp4Init in,Producer producer) throws Exception {
        sampleQueue=new java.util.concurrent.ArrayBlockingQueue<>(480); // ~11 dtk AAC: fetch segmen berikutnya punya waktu
        playGen=0;
        final Exception[] prodErr={null};
        Thread prod=new Thread(()->{
            try{ producer.run(); }
            catch(Exception e){ prodErr[0]=e;
                Sample eos=new Sample(0,null,playGen); eos.eos=true;
                try{ offerSampleForce(sampleQueue,eos); }
                catch(Exception ignored){} } },"oasis-fmp4-prod");
        prod.start();
        MediaCodec codec=null;
        try{
            int channels=in.channels==1?1:2;
            int chMask=channels==1?AudioFormat.CHANNEL_OUT_MONO
                :AudioFormat.CHANNEL_OUT_STEREO;
            int minBuf=AudioTrack.getMinBufferSize(in.sampleRate,chMask,
                AudioFormat.ENCODING_PCM_16BIT);
            track=new AudioTrack.Builder()
                .setAudioAttributes(new AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build())
                .setAudioFormat(new AudioFormat.Builder()
                    .setSampleRate(in.sampleRate).setChannelMask(chMask)
                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT).build())
                .setBufferSizeInBytes(Math.max(minBuf,131072))
                .setTransferMode(AudioTrack.MODE_STREAM).build();
            track.setVolume(volume);
            MediaFormat fmt=MediaFormat.createAudioFormat(
                "audio/mp4a-latm",in.sampleRate,channels);
            fmt.setByteBuffer("csd-0",ByteBuffer.wrap(in.asc));
            fmt.setInteger(MediaFormat.KEY_MAX_INPUT_SIZE,65536);
            codec=MediaCodec.createDecoderByType("audio/mp4a-latm");
            codec.configure(fmt,null,null,0); codec.start();
            track.play();
            MediaCodec.BufferInfo info=new MediaCodec.BufferInfo();
            boolean eosSent=false,outputDone=false;
            while(running&&!released&&!outputDone){
                if(paused){ Thread.sleep(60); continue; }
                Sample s=sampleQueue.poll(100,
                    java.util.concurrent.TimeUnit.MILLISECONDS);
                if(s!=null){
                    if(s.marker){
                        try{ codec.flush();
                            track.pause(); track.flush();
                            if(!paused) track.play(); }catch(Exception ignored){}
                        positionUs=s.ptsUs; continue; }
                    if(s.eos){ if(s.gen==playGen&&seekToUs<0) eosSent=true; }
                    else if(s.gen==playGen){
                        // umpan satu sample, drain output sambil menunggu
                        boolean fed=false;
                        while(!fed&&running&&!released&&s.gen==playGen&&seekToUs<0){
                            if(paused){ Thread.sleep(60); continue; }
                            int inIdx=codec.dequeueInputBuffer(10000);
                            if(inIdx>=0){
                                ByteBuffer ib=codec.getInputBuffer(inIdx);
                                ib.clear(); ib.put(s.data);
                                codec.queueInputBuffer(inIdx,0,s.data.length,
                                    s.ptsUs,0); fed=true; }
                            if(drainCodec(codec,info)) outputDone=true; }
                        if(s.gen==playGen) positionUs=s.ptsUs; }
                }
                if(eosSent&&!outputDone){
                    int inIdx=codec.dequeueInputBuffer(10000);
                    if(inIdx>=0){ codec.queueInputBuffer(inIdx,0,0,
                            durationUs,MediaCodec.BUFFER_FLAG_END_OF_STREAM);
                        eosSent=false; } }
                if(drainCodec(codec,info)) outputDone=true; }
            if(prodErr[0]!=null&&!preparedFired) throw prodErr[0];
            if(outputDone&&running&&!released){
                if(prodErr[0]!=null&&cb!=null)
                    cb.onError("fMP4: "+prodErr[0].getMessage());
                else if(cb!=null) cb.onCompletion(); }
        }finally{
            running=false;
            try{ if(codec!=null){ codec.stop(); codec.release(); } }
            catch(Exception ignored){} } }
    // Drain output codec ke AudioTrack. Return true kalau EOS keluar.
    boolean drainCodec(MediaCodec codec,MediaCodec.BufferInfo info)
            throws Exception {
        boolean done=false;
        while(true){
            int outIdx=codec.dequeueOutputBuffer(info,0);
            if(outIdx<0) break;
            if(info.size>0){
                ByteBuffer out=codec.getOutputBuffer(outIdx);
                out.position(info.offset);
                out.limit(info.offset+info.size);
                byte[] pcm=new byte[info.size]; out.get(pcm);
                analyzePcm(pcm,info.presentationTimeUs);
                if(!preparedFired){ preparedFired=true;
                    if(cb!=null) cb.onPrepared(); }
                int off=0; int genAtStart=playGen;
                while(off<pcm.length&&running&&!released&&playGen==genAtStart&&seekToUs<0){
                    if(paused){ Thread.sleep(60); continue; }
                    if(track==null) break;
                    int w=track.write(pcm,off,pcm.length-off);
                    if(w<0) throw new Exception("AudioTrack error "+w);
                    off+=w; }
                if(playGen==genAtStart) positionUs=info.presentationTimeUs; }
            codec.releaseOutputBuffer(outIdx,false);
            if((info.flags&MediaCodec.BUFFER_FLAG_END_OF_STREAM)!=0) done=true; }
        return done; }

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
