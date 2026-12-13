package id.bywan.oasis;
import android.media.*;
import android.view.Surface;
import java.io.*;
import java.net.*;
import java.nio.ByteBuffer;
import java.util.*;
// Decoder video MV sendiri: demuxer fMP4 (avc1/avcC + sidx +
// moof/traf/trun incl. composition offset) -> MediaCodec AVC ->
// Surface TextureView. Audio TIDAK dari sini: lagu tetap diputar
// PcmEngine, video mengikuti jam audio lewat Clock (posisi +
// playing dari PlayerService). MV durasinya bisa beda dari lagu
// (intro/outro), jadi pemetaan = delta: target video =
// videoStart + (posisiAudio - audioStart); seek audio besar =
// video lompat delta yang sama. Background/NP ditutup = stop,
// audio lanjut (perilaku benar buat background samar).
public class VideoEngine {
    public interface Clock{ long positionMs(); boolean playing(); }
    public interface Cb{ void onFirstFrame(); void onError(String msg); }
    volatile boolean running=false, released=false;
    volatile long seekVideoUs=-1;
    Clock clock=null; Cb cb=null;
    long audioStartMs=0, videoStartUs=0, lastAudioMs=-1;
    Thread thread=null;
    public boolean isRunning(){ return running&&!released; }
    public void start(final String url,final Map<String,String> headers,
            final long contentLength,final Surface surface,
            Clock clock,Cb callback){
        this.clock=clock; cb=callback;
        running=true; released=false; seekVideoUs=-1;
        audioStartMs=clock!=null?clock.positionMs():0;
        videoStartUs=audioStartMs*1000L; lastAudioMs=audioStartMs;
        thread=new Thread(()->{
            try{ decode(url,headers,contentLength,surface); }
            catch(Exception e){
                if(running&&!released&&cb!=null)
                    cb.onError(e.getClass().getSimpleName()+": "+e.getMessage());
            } finally{ running=false; }
        },"oasis-video");
        thread.start();
    }
    public void release(){ released=true; running=false; }
    // Target pts video (us) menurut jam audio sekarang.
    long targetUs(){
        if(clock==null) return videoStartUs;
        long pos=clock.positionMs();
        // Seek audio: lompatan posisi >2,5 dtk dari bacaan terakhir
        // yang wajar -> geser pemetaan, video ikut lompat.
        if(lastAudioMs>=0&&Math.abs(pos-lastAudioMs)>2500){
            long deltaMs=pos-lastAudioMs;
            videoStartUs+=deltaMs*1000L;
            seekVideoUs=Math.max(0,videoStartUs+(pos-audioStartMs)*1000L);
        }
        lastAudioMs=pos;
        return Math.max(0,videoStartUs+(pos-audioStartMs)*1000L);
    }
    // ---------- parsing fMP4 video ----------
    static int u32(byte[] d,int o){ return ((d[o]&0xFF)<<24)|((d[o+1]&0xFF)<<16)
        |((d[o+2]&0xFF)<<8)|(d[o+3]&0xFF); }
    static long u64(byte[] d,int o){ return ((long)u32(d,o)<<32)|(u32(d,o+4)&0xFFFFFFFFL); }
    static int u16(byte[] d,int o){ return ((d[o]&0xFF)<<8)|(d[o+1]&0xFF); }
    static String boxType(byte[] d,int o){
        return new String(d,o+4,4,java.nio.charset.StandardCharsets.ISO_8859_1); }
    static long boxSize(byte[] d,int o,int end){
        long sz=u32(d,o)&0xFFFFFFFFL;
        if(sz==1) sz=u64(d,o+8); else if(sz==0) sz=end-o;
        return sz; }
    static int boxHeader(byte[] d,int o){ return (u32(d,o)&0xFFFFFFFFL)==1?16:8; }
    static class Init{
        long timescale=0,durationUs=0; int width=0,height=0,trackId=-1;
        byte[] csd0=null,csd1=null; long trexDur=0,trexSize=0; int trexFlags=0;
        long[] segOff=null,segSize=null,segStartUs=null; }
    Init parseInit(byte[] d,int len) throws Exception {
        Init in=new Init();
        for(int o=0;o+8<=len;){
            long sz=boxSize(d,o,len); if(sz<8) break;
            String t=boxType(d,o); int h=boxHeader(d,o);
            if(t.equals("moov")) parseMoov(d,o+h,(int)Math.min(len,o+sz),in);
            else if(t.equals("sidx")) parseSidx(d,o,(int)Math.min(len,o+sz),in);
            else if(t.equals("moof")) break;
            if(o+sz>len) break;
            o+=(int)sz; }
        if(in.csd0==null||in.timescale<=0||in.width<=0)
            throw new Exception("init video fMP4 tidak lengkap");
        return in; }
    void parseMoov(byte[] d,int start,int end,Init in){
        for(int o=start;o+8<=end;){
            long sz=boxSize(d,o,end); if(sz<8||o+sz>end) break;
            String t=boxType(d,o); int cs=o+boxHeader(d,o), ce=(int)(o+sz);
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
                        if(in.trackId<0||u32(d,q)==in.trackId){
                            in.trexDur=u32(d,q+8)&0xFFFFFFFFL;
                            in.trexSize=u32(d,q+12)&0xFFFFFFFFL;
                            in.trexFlags=u32(d,q+16); } }
                    p+=(int)s2; } }
            o+=(int)sz; } }
    void parseTrak(byte[] d,int start,int end,Init in){
        boolean video=false; int tkhdId=-1;
        for(int o=start;o+8<=end;){
            long sz=boxSize(d,o,end); if(sz<8||o+sz>end) break;
            String t=boxType(d,o); int cs=o+boxHeader(d,o);
            if(t.equals("tkhd")) tkhdId=u32(d,cs+((d[cs]&0xFF)==1?20:12));
            if(t.equals("mdia")){
                for(int p=cs;p+8<o+sz;){
                    long s2=boxSize(d,p,(int)(o+sz)); if(s2<8) break;
                    if(boxType(d,p).equals("hdlr"))
                        video=new String(d,p+boxHeader(d,p)+8,4,
                            java.nio.charset.StandardCharsets.ISO_8859_1).equals("vide");
                    p+=(int)s2; } }
            o+=(int)sz; }
        if(!video) return;
        in.trackId=tkhdId;
        walkVideo(d,start,end,in); }
    void walkVideo(byte[] d,int start,int end,Init in){
        for(int o=start;o+8<=end;){
            long sz=boxSize(d,o,end); if(sz<8||o+sz>end) break;
            String t=boxType(d,o); int cs=o+boxHeader(d,o), ce=(int)(o+sz);
            if(t.equals("mdia")||t.equals("minf")||t.equals("stbl"))
                walkVideo(d,cs,ce,in);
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
                    if(boxType(d,p).equals("avc1")){
                        // VisualSampleEntry: width/height di +32/+34
                        in.width=u16(d,p+32); in.height=u16(d,p+34);
                        for(int q=p+86;q+8<p+s2;){
                            long s3=boxSize(d,q,(int)(p+s2)); if(s3<8) break;
                            if(boxType(d,q).equals("avcC"))
                                parseAvcC(d,q+boxHeader(d,q),(int)(q+s3),in);
                            q+=(int)s3; } }
                    p+=(int)s2; } }
            o+=(int)sz; } }
    void parseAvcC(byte[] d,int start,int end,Init in){
        // AVCDecoderConfigurationRecord: ver,profile,compat,level,
        // 6b111111+lengthSizeMinusOne, 3b111+numSPS, SPS..., numPPS, PPS...
        int p=start+5;
        int numSps=d[p++]&0x1F;
        for(int i=0;i<numSps&&p+2<=end;i++){
            int n=u16(d,p); p+=2;
            if(in.csd0==null&&p+n<=end){
                in.csd0=new byte[n+4];
                in.csd0[3]=1; System.arraycopy(d,p,in.csd0,4,n); }
            p+=n; }
        if(p>=end) return;
        int numPps=d[p++]&0xFF;
        for(int i=0;i<numPps&&p+2<=end;i++){
            int n=u16(d,p); p+=2;
            if(in.csd1==null&&p+n<=end){
                in.csd1=new byte[n+4];
                in.csd1[3]=1; System.arraycopy(d,p,in.csd1,4,n); }
            p+=n; } }
    void parseSidx(byte[] d,int o,int end,Init in){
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
        long ptsUs; byte[] data; int gen; boolean eos,marker,key;
        Sample(long p,byte[] d,int g){ ptsUs=p; data=d; gen=g; } }
    volatile int playGen=0;
    java.util.concurrent.ArrayBlockingQueue<Sample> queue=null;
    boolean offer(Sample s) throws Exception {
        while(running&&!released){
            if(seekVideoUs>=0&&!s.marker) return false;
            if(queue.offer(s,100,java.util.concurrent.TimeUnit.MILLISECONDS))
                return true; }
        return false; }
    boolean offerForce(Sample s) throws Exception {
        while(running&&!released){
            if(queue.offer(s,100,java.util.concurrent.TimeUnit.MILLISECONDS))
                return true; }
        return false; }
    boolean enqueueSegment(byte[] seg,long segFileOff,Init in,int gen,
            long skipBeforeUs) throws Exception {
        for(int o=0;o+8<=seg.length;){
            long sz=boxSize(seg,o,seg.length); if(sz<8||o+sz>seg.length) break;
            if(boxType(seg,o).equals("moof")
                    &&!enqueueMoof(seg,o,(int)sz,segFileOff,in,gen,skipBeforeUs))
                return false;
            o+=(int)sz; }
        return true; }
    boolean enqueueMoof(byte[] d,int moofOff,int moofSize,long segFileOff,
            Init in,int gen,long skipBeforeUs) throws Exception {
        int end=moofOff+moofSize;
        for(int o=moofOff+8;o+8<=end;){
            long sz=boxSize(d,o,end); if(sz<8||o+sz>end) break;
            if(boxType(d,o).equals("traf")
                    &&!enqueueTraf(d,o,(int)sz,moofOff,segFileOff,in,gen,skipBeforeUs))
                return false;
            o+=(int)sz; }
        return true; }
    boolean enqueueTraf(byte[] d,int trafOff,int trafSize,int moofOff,
            long segFileOff,Init in,int gen,long skipBeforeUs) throws Exception {
        int end=trafOff+trafSize;
        long baseOff=-1,defDur=in.trexDur,defSize=in.trexSize,decodeTime=-1;
        int defFlags=in.trexFlags,trackId=-1;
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
                if((flags&0x000020)!=0){ defFlags=u32(d,p); p+=4; }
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
            int version=d[cs]&0xFF;
            int flags=u32(d,cs)&0xFFFFFF; int p=cs+4;
            int count=u32(d,p); p+=4;
            long dataOff=-1; int firstFlags=-1;
            if((flags&0x000001)!=0){ dataOff=u32(d,p); p+=4; }
            if((flags&0x000004)!=0){ firstFlags=u32(d,p); p+=4; }
            long pos=dataOff>=0?baseRel+dataOff:cursor;
            for(int i=0;i<count;i++){
                long dur=defDur,size=defSize; int sflags=defFlags; long cto=0;
                if((flags&0x000100)!=0){ dur=u32(d,p)&0xFFFFFFFFL; p+=4; }
                if((flags&0x000200)!=0){ size=u32(d,p)&0xFFFFFFFFL; p+=4; }
                if((flags&0x000400)!=0){ sflags=u32(d,p); p+=4; }
                if((flags&0x000800)!=0){
                    cto=version==1?u32(d,p):(u32(d,p)&0xFFFFFFFFL); p+=4; }
                if(i==0&&firstFlags>=0) sflags=firstFlags;
                long ptsUs=(decodeTime+cto)*1000000L/in.timescale;
                // Sample sebelum target seek tetap diumpan (decode
                // dari keyframe segmen) tapi ditandai pts lama:
                // consumer membuang render-nya sampai target.
                if(pos>=0&&size>0&&pos+size<=d.length){
                    byte[] sample=new byte[(int)size];
                    System.arraycopy(d,(int)pos,sample,0,(int)size);
                    Sample s=new Sample(ptsUs,sample,gen);
                    s.key=((sflags>>16)&0x3)==2; // sample_depends_on=2
                    if(!offer(s)) return false; }
                if(pos>=0) pos+=size;
                decodeTime+=dur; }
            cursor=pos; }
        return true; }
    byte[] fetchRange(String url,Map<String,String> headers,long a,long b,
            boolean abortOnSeek) throws Exception {
        long want=b-a+1;
        ByteArrayOutputStream acc=new ByteArrayOutputStream();
        Exception last=null;
        long[] delays={500,1000,2000,4000};
        for(int attempt=0;attempt<=delays.length;attempt++){
            if(released||!running) throw new Exception("fetch dibatalkan");
            if(abortOnSeek&&seekVideoUs>=0) throw new Exception("fetch seek");
            try{
                byte[] part=fetchOnce(url,headers,a+acc.size(),b,want-acc.size());
                acc.write(part);
                if(acc.size()>=want) return acc.toByteArray();
                throw new Exception("range kepotong "+acc.size()+"/"+want);
            }catch(Exception e){
                last=e;
                if(e.getMessage()!=null&&e.getMessage().contains("HTTP 403"))
                    throw e;
                if(released||!running) throw e;
                if(abortOnSeek&&seekVideoUs>=0) throw e;
                if(attempt<delays.length){
                    long until=System.currentTimeMillis()+delays[attempt];
                    while(System.currentTimeMillis()<until){
                        if(released||!running) throw e;
                        if(abortOnSeek&&seekVideoUs>=0) throw e;
                        Thread.sleep(100); } }
            } }
        throw last; }
    byte[] fetchOnce(String url,Map<String,String> headers,long a,long b,
            long cap) throws Exception {
        HttpURLConnection c=(HttpURLConnection)new URL(url).openConnection();
        c.setConnectTimeout(10000); c.setReadTimeout(20000);
        if(headers!=null) for(Map.Entry<String,String> e:headers.entrySet())
            c.setRequestProperty(e.getKey(),e.getValue());
        c.setRequestProperty("Range","bytes="+a+"-"+b);
        int code=c.getResponseCode();
        if(code!=206&&!(code==200&&a==0))
            throw new Exception("HTTP "+code+" range "+a);
        InputStream is=c.getInputStream();
        ByteArrayOutputStream out=new ByteArrayOutputStream();
        byte[] buf=new byte[65536]; int n;
        while(out.size()<cap&&(n=is.read(buf,0,
                (int)Math.min(buf.length,cap-out.size())))>0)
            out.write(buf,0,n);
        is.close(); c.disconnect();
        return out.toByteArray(); }
    void decode(final String url,final Map<String,String> headers,
            long total,Surface surface) throws Exception {
        long firstEnd=total>0?Math.min(total,524288)-1:524287;
        byte[] head=fetchRange(url,headers,0,firstEnd,false);
        Init in;
        try{ in=parseInit(head,head.length); }
        catch(Exception e){
            head=fetchRange(url,headers,0,total>0?Math.min(total,1048576)-1:1048575,false);
            in=parseInit(head,head.length); }
        if(in.segOff==null||in.segOff.length==0)
            throw new Exception("video tanpa sidx, tidak didukung");
        final byte[] headF=head; final Init inF=in;
        queue=new java.util.concurrent.ArrayBlockingQueue<>(120);
        playGen=0;
        final Exception[] prodErr={null};
        Thread prod=new Thread(()->{
            try{
                int idx=0;
                // Mulai dari segmen berisi posisi audio sekarang.
                long startUs=targetUs();
                while(idx+1<inF.segOff.length&&inF.segStartUs[idx+1]<=startUs) idx++;
                while(running&&!released&&idx<inF.segOff.length){
                    long sk=seekVideoUs;
                    if(sk>=0){ seekVideoUs=-1; playGen++; queue.clear();
                        Sample m=new Sample(sk,null,playGen); m.marker=true;
                        if(!offerForce(m)) return;
                        idx=0;
                        while(idx+1<inF.segOff.length
                                &&inF.segStartUs[idx+1]<=sk) idx++;
                        continue; }
                    long off=inF.segOff[idx], size=inF.segSize[idx];
                    byte[] seg;
                    try{
                        if(off+size<=headF.length){
                            seg=new byte[(int)size];
                            System.arraycopy(headF,(int)off,seg,0,(int)size);
                        } else seg=fetchRange(url,headers,off,off+size-1,true);
                    }catch(Exception e){
                        if(seekVideoUs>=0&&running&&!released) continue;
                        throw e; }
                    if(!enqueueSegment(seg,off,inF,playGen,0)) continue;
                    idx++; }
                Sample eos=new Sample(0,null,playGen); eos.eos=true;
                offerForce(eos);
            }catch(Exception e){ prodErr[0]=e;
                Sample eos=new Sample(0,null,playGen); eos.eos=true;
                try{ offerForce(eos); }catch(Exception ignored){} }
        },"oasis-video-prod");
        prod.start();
        MediaCodec codec=null;
        try{
            MediaFormat fmt=MediaFormat.createVideoFormat(
                "video/avc",in.width,in.height);
            fmt.setByteBuffer("csd-0",ByteBuffer.wrap(in.csd0));
            if(in.csd1!=null) fmt.setByteBuffer("csd-1",ByteBuffer.wrap(in.csd1));
            fmt.setInteger(MediaFormat.KEY_MAX_INPUT_SIZE,1024*1024);
            codec=MediaCodec.createDecoderByType("video/avc");
            codec.configure(fmt,surface,null,0); codec.start();
            MediaCodec.BufferInfo info=new MediaCodec.BufferInfo();
            boolean eosSent=false,outputDone=false,firstFired=false;
            long renderFromUs=targetUs()-200000;
            while(running&&!released&&!outputDone){
                long tgt=targetUs(); // deteksi seek audio sekalian
                Sample s=queue.poll(30,java.util.concurrent.TimeUnit.MILLISECONDS);
                if(s!=null){
                    if(s.marker){
                        try{ codec.flush(); }catch(Exception ignored){}
                        renderFromUs=s.ptsUs-200000; eosSent=false;
                        continue; }
                    if(s.eos){ if(s.gen==playGen&&seekVideoUs<0) eosSent=true; }
                    else if(s.gen==playGen){
                        boolean fed=false;
                        while(!fed&&running&&!released&&s.gen==playGen&&seekVideoUs<0){
                            int inIdx=codec.dequeueInputBuffer(10000);
                            if(inIdx>=0){
                                ByteBuffer ib=codec.getInputBuffer(inIdx);
                                ib.clear();
                                if(s.data.length>ib.capacity())
                                    throw new Exception("sample video kegedean");
                                ib.put(s.data);
                                codec.queueInputBuffer(inIdx,0,s.data.length,
                                    s.ptsUs,s.key?MediaCodec.BUFFER_FLAG_KEY_FRAME:0);
                                fed=true; }
                            if(drain(codec,info,renderFromUs)) outputDone=true;
                            if(!firstFired&&renderedOnce){ firstFired=true;
                                if(cb!=null) cb.onFirstFrame(); }
                        } } }
                if(eosSent&&!outputDone){
                    int inIdx=codec.dequeueInputBuffer(10000);
                    if(inIdx>=0){ codec.queueInputBuffer(inIdx,0,0,
                            in.durationUs,MediaCodec.BUFFER_FLAG_END_OF_STREAM);
                        eosSent=false; } }
                if(drain(codec,info,renderFromUs)) outputDone=true;
                if(!firstFired&&renderedOnce){ firstFired=true;
                    if(cb!=null) cb.onFirstFrame(); }
                if(prodErr[0]!=null&&!firstFired) throw prodErr[0];
            }
        }finally{
            running=false;
            try{ if(codec!=null){ codec.stop(); codec.release(); } }
            catch(Exception ignored){} } }
    volatile boolean renderedOnce=false;
    // Render frame pas waktunya menurut jam audio: frame masa depan
    // ditahan (output buffer tidak dilepas), frame telat >0,5 dtk
    // dibuang biar ngejar, pause audio = frame ditahan apa adanya.
    boolean drain(MediaCodec codec,MediaCodec.BufferInfo info,long renderFromUs)
            throws Exception {
        while(true){
            int outIdx=codec.dequeueOutputBuffer(info,0);
            if(outIdx<0) return false;
            boolean eos=(info.flags&MediaCodec.BUFFER_FLAG_END_OF_STREAM)!=0;
            if(info.size>0&&info.presentationTimeUs>=renderFromUs){
                // Tunggu sampai jam audio nyusul pts frame (maks
                // per putaran, cek seek/release/pause).
                while(running&&!released&&seekVideoUs<0){
                    long tgt=targetUs();
                    if(clock!=null&&!clock.playing()){
                        Thread.sleep(60); continue; }
                    if(info.presentationTimeUs<=tgt+40000) break;
                    Thread.sleep(Math.min(60,
                        Math.max(5,(info.presentationTimeUs-tgt)/1000)));
                }
                long tgt=targetUs();
                boolean late=info.presentationTimeUs<tgt-500000;
                codec.releaseOutputBuffer(outIdx,!late&&seekVideoUs<0);
                if(!late) renderedOnce=true;
            } else {
                codec.releaseOutputBuffer(outIdx,false);
            }
            if(eos) return true; } }
}
