package id.bywan.oasis;
import org.json.*;
import java.io.*; import java.net.*; import java.security.MessageDigest; import java.util.*;

// Port inti innertube Oasis Windows (src/innertube.rs): search/home/stream.
// Stream VISIONOS duluan + validasi lewat 1 MiB, utamakan audio/mp4 m4a.
public class Innertube {
    static final String KEY="AIzaSyC9XL3ZjWddXya6X74dJoCTL-WEYFDNX30";
    static final String VER="1.20260114.03.00";
    static final String UA="Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
    public static String visitor=null;
    public static long maxBitrate=0; // 0=terbaik, diisi dari Settings kualitas

    static JSONObject post(String url, JSONObject body, Map<String,String> headers) throws Exception {
        HttpURLConnection c=(HttpURLConnection)new URL(url).openConnection();
        c.setRequestMethod("POST"); c.setDoOutput(true);
        c.setConnectTimeout(15000); c.setReadTimeout(20000);
        c.setRequestProperty("Content-Type","application/json");
        for(Map.Entry<String,String> e:headers.entrySet()) c.setRequestProperty(e.getKey(),e.getValue());
        OutputStream os=c.getOutputStream(); os.write(body.toString().getBytes("UTF-8")); os.close();
        InputStream is=c.getResponseCode()<400?c.getInputStream():c.getErrorStream();
        String s=readAll(is);
        return new JSONObject(s);
    }
    static JSONObject postFast(String url, JSONObject body, Map<String,String> headers) throws Exception {
        HttpURLConnection c=(HttpURLConnection)new URL(url).openConnection();
        c.setRequestMethod("POST"); c.setDoOutput(true);
        c.setConnectTimeout(6000); c.setReadTimeout(8000);
        c.setRequestProperty("Content-Type","application/json");
        for(Map.Entry<String,String> e:headers.entrySet()) c.setRequestProperty(e.getKey(),e.getValue());
        OutputStream os=c.getOutputStream(); os.write(body.toString().getBytes("UTF-8")); os.close();
        InputStream is=c.getResponseCode()<400?c.getInputStream():c.getErrorStream();
        return new JSONObject(readAll(is));
    }
    static String readAll(InputStream is) throws Exception {
        ByteArrayOutputStream b=new ByteArrayOutputStream(); byte[] buf=new byte[8192]; int n;
        while((n=is.read(buf))>0) b.write(buf,0,n); is.close();
        return new String(b.toByteArray(),"UTF-8");
    }
    static Map<String,String> webHeaders(String cookie){
        Map<String,String> h=new LinkedHashMap<>();
        h.put("User-Agent",UA); h.put("Origin","https://music.youtube.com");
        h.put("Referer","https://music.youtube.com/");
        h.put("X-YouTube-Client-Name","67"); h.put("X-YouTube-Client-Version",VER);
        if(cookie!=null && !cookie.isEmpty()){
            String auth=authorization(cookie);
            if(auth!=null) h.put("Authorization",auth);
            h.put("Cookie",cookie); h.put("X-Goog-AuthUser","0");
        }
        return h;
    }
    static String authorization(String cookie){
        String sapisid=null;
        for(String part:cookie.split(";")){ String p=part.trim();
            if(p.startsWith("SAPISID=")) sapisid=p.substring(8);
            if(p.startsWith("__Secure-3PAPISID=") && sapisid==null) sapisid=p.substring(17);
        }
        if(sapisid==null) return null;
        long ts=System.currentTimeMillis()/1000;
        try{ MessageDigest md=MessageDigest.getInstance("SHA-1");
            byte[] d=md.digest((ts+" "+sapisid+" https://music.youtube.com").getBytes("UTF-8"));
            StringBuilder sb=new StringBuilder();
            for(byte x:d) sb.append(String.format("%02x",x));
            return "SAPISIDHASH "+ts+"_"+sb;
        }catch(Exception e){ return null; }
    }
    static JSONObject ctx(String hl) throws Exception {
        return new JSONObject().put("client",new JSONObject()
            .put("clientName","WEB_REMIX").put("clientVersion",VER)
            .put("hl",hl).put("gl","ID").put("utcOffsetMinutes",420));
    }
    // visitorData WAJIB ada sebelum player VISIONOS: tanpa itu
    // VISIONOS/IOS LOGIN_REQUIRED, jatuh ke ANDROID_VR yang URL-nya
    // mentok 1 MiB = lagu stop pas ~60 dtk (segmen ke-6, Mr Wan
    // 2026-12-11 03:40 WIB). Tangkap dari SEMUA respons, bukan
    // search saja (main dari Home tidak pernah search = visitor null).
    static void captureVisitor(JSONObject data){
        try{ String v=data.optJSONObject("responseContext")!=null?
            data.getJSONObject("responseContext").optString("visitorData",""):"";
            if(!v.isEmpty()) visitor=v;
        }catch(Exception ignored){} }
    public static List<Track> search(String q) throws Exception {
        JSONObject body=new JSONObject().put("context",ctx("en")).put("query",q)
            .put("params","EgWKAQIIAWoKEAoQAxAEEAkQBQ==");
        JSONObject data=post("https://music.youtube.com/youtubei/v1/search?key="+KEY+"&prettyPrint=false",body,webHeaders(null));
        captureVisitor(data);
        List<Track> out=parseItems(data);
        if(out.isEmpty() && data.has("error"))
            throw new Exception("YouTube Music menolak: "+data.getJSONObject("error").optString("message"));
        return out;
    }
    public static class Section{ public String title=""; public List<Track> songs=new ArrayList<>();
        public List<String[]> playlists=new ArrayList<>(); } // title,subtitle,browseId,cover
    public static List<Section> home(String cookie) throws Exception {
        JSONObject body=new JSONObject().put("context",ctx("id")).put("browseId","FEmusic_home");
        JSONObject data=post("https://music.youtube.com/youtubei/v1/browse?key="+KEY+"&prettyPrint=false",body,webHeaders(cookie));
        captureVisitor(data);
        List<Section> out=parseHome(data);
        if(out.isEmpty()){
            if(data.has("error")) throw new Exception("YouTube Music menolak: "+data.getJSONObject("error").optString("message"));
            throw new Exception("Home kosong dari YouTube Music");
        }
        if(cookie!=null && !cookie.isEmpty()){
            // Playlist library personal, gagal = lewati jujur
            try{ JSONObject b2=new JSONObject().put("context",ctx("id")).put("browseId","FEmusic_liked_playlists");
                JSONObject d2=post("https://music.youtube.com/youtubei/v1/browse?key="+KEY+"&prettyPrint=false",b2,webHeaders(cookie));
                Section s=new Section(); s.title="Playlist YouTube Music kamu";
                collectCards(d2,s.playlists);
                if(!s.playlists.isEmpty()) out.add(s);
            }catch(Exception ignored){}
        }
        return out;
    }
    // Home kaya ala Resona (Mr Wan 02:06 WIB, Home sepi cuma 2 baris):
    // FEmusic_home tamu memang cuma Mix + Playlist trending (probe
    // 2026-12-11). Seksi lain dari halaman server asli yang sama:
    // Explore (Album & single terbaru, Trending, Episode populer) +
    // Charts (Tangga lagu, Genre, Album teratas, Artis teratas).
    // Gagal satu halaman = lewati, jangan karang seksi kosong.
    public static List<Section> homeRich(String cookie) throws Exception {
        List<Section> out=home(cookie);
        Set<String> titles=new HashSet<>();
        for(Section s:out) titles.add(s.title.toLowerCase());
        for(String bid:new String[]{"FEmusic_explore","FEmusic_charts"}){
            try{
                JSONObject body=new JSONObject().put("context",ctx("id")).put("browseId",bid);
                JSONObject data=post("https://music.youtube.com/youtubei/v1/browse?key="+KEY+"&prettyPrint=false",body,webHeaders(cookie));
                captureVisitor(data);
                for(Section s:parseHome(data)){
                    String t=s.title.toLowerCase();
                    if(t.contains("jenis musik")||t.contains("video musik")) continue;
                    if(s.songs.isEmpty()&&s.playlists.isEmpty()) continue;
                    if(!titles.add(t)) continue;
                    out.add(s);
                }
            }catch(Exception ignored){}
        }
        return out;
    }
    // --- v37 Home personal vs tamu (Mr Wan 2026-12-13): Home login
    // selama ini didominasi seksi generik karena satu-satunya data
    // akun yang diambil cuma "Playlist YouTube Music kamu" —
    // tidak ada Lagu disukai server (VLLM) dan tidak ada Riwayat
    // putar server (FEmusic_history). homePersonal ambil dulu
    // keduanya (gagal/kosong = lewati jujur, bukan karang), lalu
    // homeRich yang sudah ada; seksi personal PALING ATAS, judul
    // seksi di-dedupe. Kalau personal semua gagal DAN homeRich
    // juga gagal/kosong, throw jujur (bukan Home kosong palsu).
    static List<Track> browseTracks(String browseId,String cookie,int max) throws Exception {
        JSONObject body=new JSONObject().put("context",ctx("id")).put("browseId",browseId);
        JSONObject data=post("https://music.youtube.com/youtubei/v1/browse?key="+KEY+"&prettyPrint=false",body,webHeaders(cookie));
        captureVisitor(data);
        List<Track> out=parseItems(data);
        if(out.size()>max) out=new ArrayList<>(out.subList(0,max));
        return out;
    }
    public static List<Section> homePersonal(String cookie) throws Exception {
        List<Section> out=new ArrayList<>();
        Set<String> titles=new HashSet<>();
        try{ List<Track> liked=browseTracks("VLLM",cookie,50);
            if(!liked.isEmpty()){
                Section s=new Section(); s.title="Lagu disukai"; s.songs=liked;
                out.add(s); titles.add(s.title.toLowerCase()); }
        }catch(Exception ignored){}
        try{ List<Track> hist=browseTracks("FEmusic_history",cookie,50);
            if(!hist.isEmpty()){
                Section s=new Section(); s.title="Riwayat putar"; s.songs=hist;
                out.add(s); titles.add(s.title.toLowerCase()); }
        }catch(Exception ignored){}
        Exception richErr=null;
        try{
            for(Section s:homeRich(cookie)){
                String t=s.title==null?"":s.title.toLowerCase();
                if(!t.isEmpty()&&!titles.add(t)) continue;
                out.add(s);
            }
        }catch(Exception e){ richErr=e; }
        if(out.isEmpty())
            throw richErr!=null?richErr:new Exception("Home kosong dari YouTube Music");
        return out;
    }
    public static List<Track> playlistTracks(String browseId,String cookie) throws Exception {
        JSONObject body=new JSONObject().put("context",ctx("id")).put("browseId",browseId);
        JSONObject data=post("https://music.youtube.com/youtubei/v1/browse?key="+KEY+"&prettyPrint=false",body,webHeaders(cookie));
        List<Track> out=parseItems(data);
        if(out.size()>50) out=out.subList(0,50);
        if(out.isEmpty()) throw new Exception("Playlist ini kosong atau tidak kebuka");
        return out;
    }
    static List<Section> parseHome(JSONObject data){
        List<JSONObject> shelves=new ArrayList<>(); collectShelves(data,shelves);
        List<Section> out=new ArrayList<>();
        for(JSONObject shelf:shelves){
            Section s=new Section();
            try{ JSONArray runs=shelf.getJSONObject("header")
                .getJSONObject("musicCarouselShelfBasicHeaderRenderer")
                .getJSONObject("title").getJSONArray("runs");
                StringBuilder sb=new StringBuilder();
                for(int i=0;i<runs.length();i++) sb.append(runs.getJSONObject(i).optString("text"));
                s.title=sb.toString().trim();
            }catch(Exception ignored){}
            JSONArray contents=shelf.optJSONArray("contents");
            if(contents!=null) for(int i=0;i<contents.length();i++){
                JSONObject item=contents.optJSONObject(i); if(item==null) continue;
                if(item.has("musicResponsiveListItemRenderer")){
                    JSONObject r=item.optJSONObject("musicResponsiveListItemRenderer");
                    Track t=parseItem(r);
                    if(t!=null && !contains(s.songs,t)) s.songs.add(t);
                    else if(t==null){
                        // Album/artis teratas: tanpa videoId, kartunya
                        // browseEndpoint (MPRE album / UC artis)
                        String[] c=parseResponsiveCard(r);
                        if(c!=null) s.playlists.add(c);
                    }
                } else if(item.has("musicMultiRowListItemRenderer")){
                    Track t=parseMultiRow(item.optJSONObject("musicMultiRowListItemRenderer"));
                    if(t!=null && !contains(s.songs,t)) s.songs.add(t);
                } else if(item.has("musicTwoRowItemRenderer")){
                    String[] c=parseCard(item.optJSONObject("musicTwoRowItemRenderer"));
                    if(c!=null) s.playlists.add(c);
                }
            }
            if(!s.songs.isEmpty()||!s.playlists.isEmpty()) out.add(s);
        }
        return out;
    }
    static boolean contains(List<Track> l,Track t){ for(Track x:l) if(x.key().equals(t.key())) return true; return false; }
    static void collectShelves(Object v,List<JSONObject> out){
        if(v instanceof JSONObject){ JSONObject o=(JSONObject)v;
            if(o.has("musicCarouselShelfRenderer")){ out.add(o.optJSONObject("musicCarouselShelfRenderer")); return; }
            Iterator<String> it=o.keys(); while(it.hasNext()) collectShelves(o.opt(it.next()),out);
        } else if(v instanceof JSONArray){ JSONArray a=(JSONArray)v;
            for(int i=0;i<a.length();i++) collectShelves(a.opt(i),out); }
    }
    static void collectCards(Object v,List<String[]> out){
        if(v instanceof JSONObject){ JSONObject o=(JSONObject)v;
            if(o.has("musicTwoRowItemRenderer")){
                String[] c=parseCard(o.optJSONObject("musicTwoRowItemRenderer"));
                if(c!=null){ boolean dup=false; for(String[] x:out) if(x[2].equals(c[2])) dup=true;
                    if(!dup) out.add(c); }
            }
            Iterator<String> it=o.keys(); while(it.hasNext()) collectCards(o.opt(it.next()),out);
        } else if(v instanceof JSONArray){ JSONArray a=(JSONArray)v;
            for(int i=0;i<a.length();i++) collectCards(a.opt(i),out); }
    }
    static String[] parseResponsiveCard(JSONObject item){
        try{
            String bid="";
            JSONObject ep=item.optJSONObject("navigationEndpoint");
            if(ep!=null&&ep.optJSONObject("browseEndpoint")!=null)
                bid=ep.getJSONObject("browseEndpoint").optString("browseId");
            JSONArray cols=item.getJSONArray("flexColumns");
            if(bid.isEmpty()){
                // cari browseId di runs kolom pertama/kedua
                for(int i=0;i<Math.min(2,cols.length())&&bid.isEmpty();i++){
                    JSONArray runs=cols.getJSONObject(i)
                        .getJSONObject("musicResponsiveListItemFlexColumnRenderer")
                        .getJSONObject("text").getJSONArray("runs");
                    for(int j=0;j<runs.length();j++){
                        JSONObject e=runs.getJSONObject(j).optJSONObject("navigationEndpoint");
                        if(e!=null&&e.optJSONObject("browseEndpoint")!=null){
                            bid=e.getJSONObject("browseEndpoint").optString("browseId");
                            if(!bid.isEmpty()) break; }
                    }
                }
            }
            if(bid.isEmpty()) return null;
            String title=colRuns(cols,0).trim(); if(title.isEmpty()) return null;
            String sub=cols.length()>1?colRuns(cols,1).trim():"";
            String cover="";
            try{ JSONArray th=item.getJSONObject("thumbnail")
                    .getJSONObject("musicThumbnailRenderer").getJSONObject("thumbnail")
                    .getJSONArray("thumbnails");
                cover=sized(th.getJSONObject(th.length()-1).optString("url"),544);
            }catch(Exception ignored){}
            return new String[]{title,sub,bid,cover};
        }catch(Exception e){ return null; }
    }
    static String runsText(JSONObject o,String path){
        try{ Object cur=o; for(String p:path.split("/")) cur=((JSONObject)cur).get(p);
            JSONArray runs=(JSONArray)cur; StringBuilder sb=new StringBuilder();
            for(int i=0;i<runs.length();i++) sb.append(runs.getJSONObject(i).optString("text"));
            return sb.toString();
        }catch(Exception e){ return ""; }
    }
    static String[] parseCard(JSONObject item){
        try{ String bid=item.getJSONObject("navigationEndpoint").getJSONObject("browseEndpoint").getString("browseId");
            if(bid.isEmpty()) return null;
            String title=runsText(item,"title/runs").trim(); if(title.isEmpty()) return null;
            String cover="";
            try{ JSONArray th=item.getJSONObject("thumbnailRenderer").getJSONObject("musicThumbnailRenderer")
                .getJSONObject("thumbnail").getJSONArray("thumbnails");
                cover=sized(th.getJSONObject(th.length()-1).optString("url"),544);
            }catch(Exception ignored){}
            return new String[]{title,runsText(item,"subtitle/runs").trim(),bid,cover};
        }catch(Exception e){ return null; }
    }
    public static List<Track> parseItems(JSONObject data){
        List<JSONObject> items=new ArrayList<>(); collectItems(data,items);
        List<Track> out=new ArrayList<>();
        for(JSONObject it:items){ Track t=it.has("_track")
            ?Track.fromJson(it.optJSONObject("_track")):parseItem(it);
            if(t!=null && !contains(out,t)) out.add(t); }
        return out;
    }
    static void collectItems(Object v,List<JSONObject> out){
        if(v instanceof JSONObject){ JSONObject o=(JSONObject)v;
            if(o.has("musicResponsiveListItemRenderer")) out.add(o.optJSONObject("musicResponsiveListItemRenderer"));
            if(o.has("musicMultiRowListItemRenderer")){
                Track mt=parseMultiRow(o.optJSONObject("musicMultiRowListItemRenderer"));
                if(mt!=null){ JSONObject wrap=new JSONObject();
                    try{ wrap.put("_track",mt.toJson()); }catch(Exception ignored){}
                    out.add(wrap); }
            }
            Iterator<String> it=o.keys(); while(it.hasNext()) collectItems(o.opt(it.next()),out);
        } else if(v instanceof JSONArray){ JSONArray a=(JSONArray)v;
            for(int i=0;i<a.length();i++) collectItems(a.opt(i),out); }
    }
    static String colRuns(JSONArray cols,int i){
        try{ JSONArray runs=cols.getJSONObject(i).getJSONObject("musicResponsiveListItemFlexColumnRenderer")
            .getJSONObject("text").getJSONArray("runs");
            StringBuilder sb=new StringBuilder();
            for(int j=0;j<runs.length();j++) sb.append(runs.getJSONObject(j).optString("text"));
            return sb.toString();
        }catch(Exception e){ return ""; }
    }
    static long parseDur(String s){
        String[] p=s.trim().split(":"); if(p.length<2||p.length>3) return 0;
        try{ long v=0; for(String x:p){ if(x.length()>2) return 0; v=v*60+Long.parseLong(x); } return v;
        }catch(Exception e){ return 0; }
    }
    static String sized(String url,int size){
        if(url==null||url.isEmpty()) return "";
        return url.replaceAll("=w\\d+-h\\d+","=w"+size+"-h"+size);
    }
    static Track parseItem(JSONObject item){
        try{ String vid=item.getJSONObject("playlistItemData").getString("videoId");
            JSONArray cols=item.getJSONArray("flexColumns");
            String title=colRuns(cols,0).trim(); if(title.isEmpty()) return null;
            Track t=new Track(); t.title=title; t.videoId=vid;
            String joined=colRuns(cols,1);
            String[] sub=joined.split("•");
            for(int i=0;i<sub.length;i++){ String part=sub[i].trim(); if(part.isEmpty()) continue;
                long d=parseDur(part);
                if(d>0) t.durationSec=d;
                else if(part.contains("pemutaran")||part.contains("views")||part.contains("plays")) continue;
                else if(t.artist.isEmpty()) t.artist=part;
                else if(t.album.isEmpty()) t.album=part;
            }
            if(t.album.isEmpty()) t.album=colRuns(cols,2).trim();
            try{ JSONArray runs=cols.getJSONObject(1)
                .getJSONObject("musicResponsiveListItemFlexColumnRenderer")
                .getJSONObject("text").getJSONArray("runs");
                for(int j=0;j<runs.length();j++){
                    JSONObject ep=runs.getJSONObject(j).optJSONObject("navigationEndpoint");
                    if(ep==null) continue;
                    JSONObject be=ep.optJSONObject("browseEndpoint"); if(be==null) continue;
                    String bid=be.optString("browseId");
                    if(bid.startsWith("UC")&&t.artistId.isEmpty()) t.artistId=bid;
                    else if(bid.startsWith("MPRE")&&t.albumId.isEmpty()) t.albumId=bid;
                }
            }catch(Exception ignored){}
            if(t.durationSec==0){
                JSONArray fixed=item.optJSONArray("fixedColumns");
                if(fixed!=null) for(int i=0;i<fixed.length();i++){
                    try{ JSONArray runs=fixed.getJSONObject(i)
                        .getJSONObject("musicResponsiveListItemFixedColumnRenderer")
                        .getJSONObject("text").getJSONArray("runs");
                        StringBuilder sb=new StringBuilder();
                        for(int j=0;j<runs.length();j++) sb.append(runs.getJSONObject(j).optString("text"));
                        long d=parseDur(sb.toString().trim().replace('.',':'));
                        if(d>0){ t.durationSec=d; break; }
                    }catch(Exception ignored){}
                }
            }
            try{ JSONArray th=item.getJSONObject("thumbnail").getJSONObject("musicThumbnailRenderer")
                .getJSONObject("thumbnail").getJSONArray("thumbnails");
                t.cover=sized(th.getJSONObject(th.length()-1).optString("url"),544);
            }catch(Exception ignored){}
            return t;
        }catch(Exception e){ return null; }
    }

    static Track parseMultiRow(JSONObject item){
        try{ Track t=new Track();
            t.title=runsText(item,"title/runs").trim(); if(t.title.isEmpty()) return null;
            t.artist=runsText(item,"subtitle/runs").trim();
            String all=jsonText(item);
            java.util.regex.Matcher m=java.util.regex.Pattern
                .compile("\"videoId\":\"([\\w-]{11})\"").matcher(all);
            if(m.find()) t.videoId=m.group(1); else return null;
            try{ JSONArray th=item.getJSONObject("thumbnail")
                .getJSONObject("musicThumbnailRenderer").getJSONObject("thumbnail")
                .getJSONArray("thumbnails");
                t.cover=th.getJSONObject(th.length()-1).optString("url");
            }catch(Exception ignored){}
            return t;
        }catch(Exception e){ return null; }
    }
    static String jsonText(Object o){ return o==null?"":o.toString(); }
    public static class Stream{ public String url,mime,client,ua; public int itag,width,height; public long durationSec,contentLength; }
    public static Stream streamUrl(String videoId) throws Exception {
        if(visitor==null){ try{ search("music"); }catch(Exception ignored){} }
        String[][] clients={
            {"VISIONOS",UA},
            {"IOS","com.google.ios.youtube/21.02.3 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X)"},
            {"ANDROID_VR","com.google.android.apps.youtube.vr.oculus/1.65.10 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip"}
        };
        String lastErr="stream tidak didapat";
        for(String[] pc:clients){
            try{ Stream s=tryPlayer(pc[0],pc[1],videoId);
                if(s.contentLength>1024*1024 && !reachesPast1MiB(s.url)){
                    lastErr=pc[0]+": URL stream ditolak sesudah 1 MiB"; continue;
                }
                return s;
            }catch(Exception e){ lastErr=pc[0]+": "+e.getMessage(); }
        }
        throw new Exception(lastErr);
    }
    // Cache kandidat per videoId (30 mnt): replay/balik lagu instan,
    // prefetch lagu berikutnya ngisi cache sebelum diklik.
    static final Map<String,Object[]> candCache=
        Collections.synchronizedMap(new LinkedHashMap<String,Object[]>());
    // Semua kandidat format/client buat fallback decoder.
    // Jalur cepat v13 (play tidak responsif): VISIONOS duluan TANPA
    // validasi Range ekstra (client ini terbukti lewat 1 MiB, validasi
    // cuma nambah 1 RTT serial sebelum bunyi) dan tanpa search
    // pemanasan visitor (1 POST ekstra). Client cadangan hanya kalau
    // VISIONOS gagal, di sana validasi Range tetap jalan.
    public static List<Stream> streamCandidates(String videoId) throws Exception {
        return streamCandidates(videoId,false); }
    // force=true buat recover: cache kandidat 30 mnt TIDAK boleh
    // dipakai lagi, URL basi/mentok yang sama akan stop di titik
    // yang sama persis.
    public static List<Stream> streamCandidates(String videoId,boolean force)
            throws Exception {
        if(force) candCache.remove(videoId);
        Object[] hit=candCache.get(videoId);
        if(hit!=null&&System.currentTimeMillis()-(Long)hit[0]<30*60000L)
            return (List<Stream>)hit[1];
        // Pemanasan visitor SEKALI sebelum player (1 POST): tanpa
        // visitorData VISIONOS LOGIN_REQUIRED (probe VM 2026-12-11:
        // tanpa visitor LOGIN_REQUIRED, dengan visitor OK + segmen
        // lewat 1 MiB 206; ANDROID_VR segmen melintasi 1 MiB 403).
        if(visitor==null){ try{ search("music"); }catch(Exception ignored){} }
        String[][] clients={
            {"VISIONOS",UA},
            {"IOS","com.google.ios.youtube/21.02.3 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X)"},
            {"ANDROID_VR","com.google.android.apps.youtube.vr.oculus/1.65.10 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip"}
        };
        List<Stream> out=new ArrayList<>(); String lastErr="stream tidak didapat";
        for(String[] pc:clients){
            try{ lastCandidates=null; Stream first=tryPlayer(pc[0],pc[1],videoId);
                List<Stream> cands=lastCandidates!=null?lastCandidates:
                    new ArrayList<>(Collections.singletonList(first));
                // Validasi lewat 1 MiB buat SEMUA client termasuk
                // VISIONOS: URL mentok = lagu stop deterministik di
                // segmen yang melintasi 1 MiB (~60 dtk itag 140).
                boolean past=first.contentLength<=1024*1024
                    ||reachesPast1MiB(first.url);
                if(past){ out.clear(); out.addAll(cands); break; }
                out.addAll(cands);
                lastErr=pc[0]+": URL stream mentok 1 MiB";
            }catch(Exception e){ lastErr=pc[0]+": "+e.getMessage(); }
        }
        if(out.isEmpty()) throw new Exception(lastErr);
        candCache.put(videoId,new Object[]{System.currentTimeMillis(),out});
        if(candCache.size()>40) candCache.remove(candCache.keySet().iterator().next());
        return out;
    }
    static boolean reachesPast1MiB(String url){
        try{ HttpURLConnection c=(HttpURLConnection)new URL(url).openConnection();
            // Range sebesar segmen (64 KiB) mulai tepat di 1 MiB:
            // probe 1 byte LOLOS 206 di URL mentok (menipu, itu
            // kenapa ANDROID_VR lolos validasi lama), range
            // segmen beneran ditolak 403.
            c.setRequestProperty("Range","bytes=1048576-1114111");
            c.setConnectTimeout(10000); c.setReadTimeout(10000);
            int code=c.getResponseCode(); c.disconnect();
            return code==206;
        }catch(Exception e){ return false; }
    }
    static List<Stream> lastCandidates=null;
    static Stream tryPlayer(String name,String ua,String videoId) throws Exception {
        JSONObject client=new JSONObject().put("hl","en").put("gl","ID").put("utcOffsetMinutes",420);
        if(name.equals("VISIONOS")) client.put("clientName","VISIONOS").put("clientVersion","1.02")
            .put("deviceMake","Apple").put("deviceModel","RealityDevice17,1")
            .put("osName","visionOS").put("osVersion","26.5.23O471");
        else if(name.equals("IOS")) client.put("clientName","IOS").put("clientVersion","21.02.3")
            .put("deviceMake","Apple").put("deviceModel","iPhone16,2")
            .put("osName","iOS").put("osVersion","18.3.2.21D82").put("userAgent",ua);
        else client.put("clientName","ANDROID_VR").put("clientVersion","1.65.10")
            .put("deviceMake","Oculus").put("deviceModel","Quest 3")
            .put("osName","Android").put("osVersion","12L").put("userAgent",ua);
        Map<String,String> h=new LinkedHashMap<>(); h.put("User-Agent",ua);
        if(visitor!=null){ client.put("visitorData",visitor); h.put("X-Goog-Visitor-Id",visitor); }
        JSONObject body=new JSONObject().put("context",new JSONObject().put("client",client))
            .put("videoId",videoId)
            .put("playbackContext",new JSONObject().put("contentPlaybackContext",
                new JSONObject().put("html5Preference","HTML5_PREF_WANTS")))
            .put("racyCheckOk",true).put("contentCheckOk",true);
        JSONObject data=postFast("https://www.youtube.com/youtubei/v1/player?prettyPrint=false",body,h);
        captureVisitor(data);
        String status=data.optJSONObject("playabilityStatus")!=null?
            data.getJSONObject("playabilityStatus").optString("status","?"):"?";
        if(!status.equals("OK")){
            String reason=data.getJSONObject("playabilityStatus").optString("reason",status);
            throw new Exception(status+" ("+reason+")");
        }
        JSONArray formats=data.getJSONObject("streamingData").getJSONArray("adaptiveFormats");
        long dur=0;
        try{ dur=Long.parseLong(data.getJSONObject("videoDetails").optString("lengthSeconds","0"));
        }catch(Exception ignored){}
        // Urutan kandidat Android v20: AAC m4a dulu (140 lalu 139),
        // baru opus webm. AAC fragmented DASH di-demux sendiri oleh
        // PcmEngine (extractor bawaan MatePad menolaknya, error -31
        // berurutan 140/251/139/250 di screenshot Mr Wan 03:26 WIB);
        // opus webm tidak punya demuxer sendiri, jadi cadangan saja.
        int[] pref={140,139,251,250,249};
        List<Stream> out=new ArrayList<>(), overCap=new ArrayList<>();
        for(int want:pref) for(int i=0;i<formats.length();i++){
            JSONObject f=formats.getJSONObject(i);
            if(f.optInt("itag")!=want||!f.has("url")) continue;
            Stream st=new Stream(); st.url=f.optString("url");
            st.mime=f.optString("mimeType"); st.client=name; st.ua=ua;
            st.itag=want; st.contentLength=f.optLong("contentLength");
            st.durationSec=dur;
            // Filter kualitas berlaku semua format, tapi jangan sampai
            // kandidat kosong: yang lewat cap jadi cadangan terakhir.
            if(maxBitrate>0&&f.optLong("averageBitrate")>maxBitrate) overCap.add(st);
            else out.add(st);
        }
        out.addAll(overCap);
        if(out.isEmpty()) throw new Exception("tidak ada format audio ber-URL langsung");
        lastCandidates=out;
        return out.get(0);
    }

    // --- v32 mode Video: MV resmi (OMV) sebagai background samar ---
    // Lagu biasa (ATV) stream videonya cuma cover diam; MV resmi itu
    // videoId terpisah MUSIC_VIDEO_TYPE_OMV dan TIDAK ada penunjuk
    // resmi lagu->MV (probe 2026-12-11: counterpart kosong). Jadi
    // cari lewat search filter Video lalu cocokkan KETAT judul+artis
    // +durasi; ragu = null (tombol jujur), jangan muter video asal
    // (sped-up/live/karaoke ikut ke-tag OMV di hasil search).
    static String normTitle(String s){
        if(s==null) return "";
        s=s.toLowerCase(java.util.Locale.ROOT);
        s=s.replaceAll("\\([^)]*\\)"," ").replaceAll("\\[[^\\]]*\\]"," ");
        s=s.replaceAll("official|music video|video clip|mv\\b|lyric.*|audio"," ");
        s=s.replaceAll("[^\\p{L}\\p{N} ]"," ");
        return s.replaceAll("\\s+"," ").trim(); }
    static String normArtist(String s){
        if(s==null) return "";
        s=s.toLowerCase(java.util.Locale.ROOT);
        s=s.replaceAll("\\b(feat|ft|featuring|x|&|and|dan)\\b.*$","");
        s=s.replaceAll("[^\\p{L}\\p{N} ]"," ");
        return s.replaceAll("\\s+"," ").trim(); }
    public static Track findMusicVideo(Track song) throws Exception {
        if(song==null||song.videoId==null||song.videoId.isEmpty()) return null;
        String q=(song.artist+" "+song.title).trim();
        JSONObject body=new JSONObject().put("context",ctx("en")).put("query",q)
            .put("params","EgWKAQIQAWoKEAoQAxAEEAkQBQ==");
        JSONObject data=post("https://music.youtube.com/youtubei/v1/search?key="+KEY+"&prettyPrint=false",body,webHeaders(null));
        captureVisitor(data);
        List<JSONObject> items=new ArrayList<>(); collectItems(data,items);
        String wantT=normTitle(song.title), wantA=normArtist(song.artist);
        Track best=null; long bestScore=Long.MAX_VALUE;
        for(JSONObject it:items){
            String raw=it.toString();
            if(!raw.contains("MUSIC_VIDEO_TYPE_OMV")) continue;
            Track t=parseItem(it); if(t==null) continue;
            if(t.videoId.equals(song.videoId)) continue;
            String lt=t.title.toLowerCase(java.util.Locale.ROOT);
            boolean bad=false;
            for(String w:new String[]{"sped up","sped-up","live","karaoke",
                    "lyric","cover","remix","nightcore","slowed","teaser",
                    "trailer","behind","reaction"})
                if(lt.contains(w)&&!song.title.toLowerCase(
                        java.util.Locale.ROOT).contains(w)) bad=true;
            if(bad) continue;
            String candT=normTitle(t.title);
            // Judul inti wajib sama persis sesudah buang embel-embel,
            // atau judul lagu utuh terkandung di judul MV.
            if(!candT.equals(wantT)&&!candT.contains(wantT)) continue;
            // parseItem video: subtitle "Artis • views • durasi"
            String candA=normArtist(t.artist);
            if(!wantA.isEmpty()&&!candA.equals(wantA)
                    &&!candA.contains(wantA)&&!wantA.contains(candA)) continue;
            long diff=song.durationSec>0&&t.durationSec>0
                ?Math.abs(t.durationSec-song.durationSec):999;
            if(song.durationSec>0&&t.durationSec>0&&diff>45) continue;
            long score=diff+(candT.equals(wantT)?0:20);
            if(score<bestScore){ bestScore=score; best=t; }
        }
        return best; }
    // Stream video AVC MV: 480/720 dari Settings, H.264 hardware
    // decode (VP9/AV1 hemat tapi bisa software decode = panas).
    // VISIONOS duluan + validasi lewat 1 MiB kayak audio.
    public static Stream videoStream(String videoId,int maxHeight) throws Exception {
        if(visitor==null){ try{ search("music"); }catch(Exception ignored){} }
        String[][] clients={
            {"VISIONOS",UA},
            {"IOS","com.google.ios.youtube/21.02.3 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X)"},
            {"ANDROID_VR","com.google.android.apps.youtube.vr.oculus/1.65.10 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip"}
        };
        String lastErr="stream video tidak didapat";
        for(String[] pc:clients){
            try{ Stream s=tryPlayerVideo(pc[0],pc[1],videoId,maxHeight);
                if(s.contentLength>1024*1024&&!reachesPast1MiB(s.url)){
                    lastErr=pc[0]+": URL video mentok 1 MiB"; continue; }
                return s;
            }catch(Exception e){ lastErr=pc[0]+": "+e.getMessage(); } }
        throw new Exception(lastErr); }
    static Stream tryPlayerVideo(String name,String ua,String videoId,
            int maxHeight) throws Exception {
        JSONObject client=new JSONObject().put("hl","en").put("gl","ID").put("utcOffsetMinutes",420);
        if(name.equals("VISIONOS")) client.put("clientName","VISIONOS").put("clientVersion","1.02")
            .put("deviceMake","Apple").put("deviceModel","RealityDevice17,1")
            .put("osName","visionOS").put("osVersion","26.5.23O471");
        else if(name.equals("IOS")) client.put("clientName","IOS").put("clientVersion","21.02.3")
            .put("deviceMake","Apple").put("deviceModel","iPhone16,2")
            .put("osName","iOS").put("osVersion","18.3.2.21D82").put("userAgent",ua);
        else client.put("clientName","ANDROID_VR").put("clientVersion","1.65.10")
            .put("deviceMake","Oculus").put("deviceModel","Quest 3")
            .put("osName","Android").put("osVersion","12L").put("userAgent",ua);
        Map<String,String> h=new LinkedHashMap<>(); h.put("User-Agent",ua);
        if(visitor!=null){ client.put("visitorData",visitor); h.put("X-Goog-Visitor-Id",visitor); }
        JSONObject body=new JSONObject().put("context",new JSONObject().put("client",client))
            .put("videoId",videoId)
            .put("playbackContext",new JSONObject().put("contentPlaybackContext",
                new JSONObject().put("html5Preference","HTML5_PREF_WANTS")))
            .put("racyCheckOk",true).put("contentCheckOk",true);
        JSONObject data=postFast("https://www.youtube.com/youtubei/v1/player?prettyPrint=false",body,h);
        captureVisitor(data);
        String status=data.optJSONObject("playabilityStatus")!=null?
            data.getJSONObject("playabilityStatus").optString("status","?"):"?";
        if(!status.equals("OK")) throw new Exception(status);
        JSONArray formats=data.getJSONObject("streamingData").getJSONArray("adaptiveFormats");
        long dur=0;
        try{ dur=Long.parseLong(data.getJSONObject("videoDetails").optString("lengthSeconds","0"));
        }catch(Exception ignored){}
        Stream best=null,fallback=null;
        for(int i=0;i<formats.length();i++){
            JSONObject f=formats.getJSONObject(i);
            String mime=f.optString("mimeType");
            if(!mime.startsWith("video/mp4")||!mime.contains("avc1")) continue;
            if(!f.has("url")) continue;
            int height=f.optInt("height"), width=f.optInt("width");
            if(height<=0) continue;
            Stream st=new Stream(); st.url=f.optString("url"); st.mime=mime;
            st.client=name; st.ua=ua; st.itag=f.optInt("itag");
            st.width=width; st.height=height;
            st.contentLength=f.optLong("contentLength"); st.durationSec=dur;
            if(height<=maxHeight){
                if(best==null||height>best.height) best=st; }
            else if(fallback==null||height<fallback.height) fallback=st;
        }
        Stream out=best!=null?best:fallback;
        if(out==null) throw new Exception("tidak ada format video AVC ber-URL");
        return out; }

    // --- v2: kategori mood/genre, radio, browse generik, podcast ---
    public static class Category{ public String title="",params=""; public int color=0; }
    public static List<Category> categories() throws Exception {
        JSONObject body=new JSONObject().put("context",ctx("id"))
            .put("browseId","FEmusic_moods_and_genres");
        JSONObject data=post("https://music.youtube.com/youtubei/v1/browse?key="+KEY+"&prettyPrint=false",body,webHeaders(null));
        List<Category> out=new ArrayList<>(); collectCategories(data,out);
        if(out.isEmpty()) throw new Exception("Kategori kosong dari YouTube Music");
        return out;
    }
    static void collectCategories(Object v,List<Category> out){
        if(v instanceof JSONObject){ JSONObject o=(JSONObject)v;
            JSONObject b=o.optJSONObject("musicNavigationButtonRenderer");
            if(b!=null){ try{ Category c=new Category();
                c.title=b.getJSONObject("buttonText").getJSONArray("runs")
                    .getJSONObject(0).optString("text");
                JSONObject be=b.getJSONObject("clickCommand").getJSONObject("browseEndpoint");
                c.params=be.optString("params");
                c.color=(int)b.optJSONObject("solid").optLong("leftStripeColor");
                if(!c.title.isEmpty()&&!c.params.isEmpty()) out.add(c);
            }catch(Exception ignored){} }
            Iterator<String> it=o.keys(); while(it.hasNext()) collectCategories(o.opt(it.next()),out);
        } else if(v instanceof JSONArray){ JSONArray a=(JSONArray)v;
            for(int i=0;i<a.length();i++) collectCategories(a.opt(i),out); }
    }
    // Header halaman detail (playlist orang/album/podcast): judul,
    // subtitle/pemilik, deskripsi, cover dari renderer header server.
    // Tanpa ini halaman detail cuma judul teks + satu baris slide
    // kartu dan bawahnya kosong (video Mr Wan 2026-12-11 03:58 WIB).
    public static class BrowsePage{
        public String title="",subtitle="",description="",cover="";
        public List<Section> sections=new ArrayList<>(); }
    static String thumbOf(Object v){
        String best=""; int bestW=-1;
        if(v instanceof JSONObject){ JSONObject o=(JSONObject)v;
            JSONArray th=o.optJSONArray("thumbnails");
            if(th!=null) for(int i=0;i<th.length();i++){
                JSONObject t=th.optJSONObject(i); if(t==null) continue;
                int w=t.optInt("width",0);
                if(w>=bestW&&!t.optString("url").isEmpty()){
                    bestW=w; best=t.optString("url"); } }
            Iterator<String> it=o.keys();
            while(it.hasNext()){ String u=thumbOf(o.opt(it.next()));
                if(!u.isEmpty()&&best.isEmpty()) best=u; }
        } else if(v instanceof JSONArray){ JSONArray a=(JSONArray)v;
            for(int i=0;i<a.length();i++){ String u=thumbOf(a.opt(i));
                if(!u.isEmpty()&&best.isEmpty()) best=u; } }
        return best; }
    static void parseDetailHeader(JSONObject data,BrowsePage page){
        JSONObject h=null;
        for(String k:new String[]{"musicDetailHeaderRenderer",
                "musicEditablePlaylistDetailHeaderRenderer",
                "musicImmersiveHeaderRenderer","musicVisualHeaderRenderer",
                "musicResponsiveHeaderRenderer"}){
            h=findObj(data,k); if(h!=null) break; }
        if(h!=null){
            JSONObject inner=findObj(h,"musicDetailHeaderRenderer");
            if(inner!=null&&inner!=h) h=inner;
            page.title=runsOf(h,"title");
            for(String k:new String[]{"subtitle","straplineTextOne",
                    "secondSubtitle"}){
                page.subtitle=runsOf(h,k);
                if(!page.subtitle.isEmpty()) break; }
            page.description=runsOf(h,"description");
            if(page.description.equals(page.subtitle)) page.description="";
            page.cover=sized(thumbOf(h),544);
        }
        if(page.description.isEmpty()){
            JSONObject desc=findObj(data,"musicDescriptionShelfRenderer");
            if(desc!=null) page.description=runsOf(desc,"description"); }
    }
    public static BrowsePage browseDetail(String browseId,String params,
            String cookie) throws Exception {
        JSONObject body=new JSONObject().put("context",ctx("id")).put("browseId",browseId);
        if(params!=null&&!params.isEmpty()) body.put("params",params);
        JSONObject data=post("https://music.youtube.com/youtubei/v1/browse?key="+KEY+"&prettyPrint=false",body,webHeaders(cookie));
        captureVisitor(data);
        BrowsePage page=new BrowsePage();
        parseDetailHeader(data,page);
        List<Section> out=parseHome(data);
        List<Track> items=parseItems(data);
        if(!items.isEmpty()){
            boolean dup=false;
            for(Section sec:out) if(sec.songs.size()==items.size()) dup=true;
            if(!dup){ Section s=new Section(); s.title=""; s.songs=items; out.add(0,s); }
        }
        List<String[]> cards=new ArrayList<>(); collectCards(data,cards);
        if(!cards.isEmpty()){
            Section s=new Section(); s.title="Playlist & album";
            for(String[] c:cards){ boolean seen=false;
                for(Section sec:out) for(String[] x:sec.playlists) if(x[2].equals(c[2])) seen=true;
                if(!seen) s.playlists.add(c); }
            if(!s.playlists.isEmpty()) out.add(s);
        }
        if(out.isEmpty()&&page.title.isEmpty())
            throw new Exception("Halaman ini kosong atau tidak kebuka");
        page.sections=out;
        return page;
    }
    // Akun asli dari sesi login (v31): account_menu server, nama+foto
    // HANYA kalau server kirim, jangan karang. Gagal = array kosong.
    public static String[] account(String cookie) throws Exception {
        if(cookie==null||cookie.isEmpty()) return new String[]{"",""};
        JSONObject body=new JSONObject().put("context",ctx("id"));
        JSONObject data=post("https://music.youtube.com/youtubei/v1/account/account_menu?key="+KEY+"&prettyPrint=false",body,webHeaders(cookie));
        captureVisitor(data);
        JSONObject h=findObj(data,"activeAccountHeaderRenderer");
        if(h==null) h=data;
        String name=runsOf(h,"accountName");
        if(name.isEmpty()) name=runsOf(h,"channelHandle");
        String photo="";
        JSONObject ph=findObj(h,"accountPhoto");
        if(ph!=null) photo=sized(thumbOf(ph),288);
        if(photo.isEmpty()) photo=sized(thumbOf(h),288);
        return new String[]{name,photo};
    }
    // Cover kategori Explore (v31): server kategori cuma judul+warna,
    // cover asli = playlist pertama halaman kategori itu.
    public static String categoryCover(String params,String cookie) throws Exception {
        BrowsePage page=browseDetail("FEmusic_moods_and_genres_category",params,cookie);
        for(Section sec:page.sections){
            for(String[] c:sec.playlists) if(c.length>3&&!c[3].isEmpty()) return c[3];
            for(Track t:sec.songs) if(t.cover!=null&&!t.cover.isEmpty()) return t.cover;
        }
        return "";
    }
    public static List<Section> browsePage(String browseId,String params,String cookie) throws Exception {
        return browseDetail(browseId,params,cookie).sections;
    }
    public static List<Track> radio(String videoId) throws Exception {
        JSONObject body=new JSONObject().put("context",ctx("id"))
            .put("videoId",videoId).put("playlistId","RDAMVM"+videoId)
            .put("params","wAEB").put("isAudioOnly",true);
        JSONObject data=post("https://music.youtube.com/youtubei/v1/next?key="+KEY+"&prettyPrint=false",body,webHeaders(null));
        List<Track> out=parseItems(data);
        if(out.size()>50) out=new ArrayList<>(out.subList(0,50));
        if(out.isEmpty()) throw new Exception("Radio kosong dari YouTube Music");
        return out;
    }
    public static List<String[]> podcastSearch(String q) throws Exception {
        JSONObject body=new JSONObject().put("context",ctx("id")).put("query",q)
            .put("params","EgWKAQJQAWoKEAoQAxAEEAkQBQ==");
        JSONObject data=post("https://music.youtube.com/youtubei/v1/search?key="+KEY+"&prettyPrint=false",body,webHeaders(null));
        List<String[]> out=new ArrayList<>(); collectCards(data,out);
        List<String[]> pods=new ArrayList<>();
        for(String[] c:out) if(c[2].startsWith("MPSP")) pods.add(c);
        return pods.isEmpty()?out:pods;
    }

    // --- v8: halaman artis (referensi Musa) data nyata innertube ---
    public static class ArtistPage{
        public String name="", cover="", about="", monthly="", subscribers="", views="";
        public List<Track> topSongs=new ArrayList<>();
        public List<String[]> albums=new ArrayList<>(); // title,subtitle,browseId,cover
        public List<Section> other=new ArrayList<>();
    }
    static JSONObject findObj(Object v,String key){
        if(v instanceof JSONObject){ JSONObject o=(JSONObject)v;
            if(o.has(key)) return o.optJSONObject(key);
            Iterator<String> it=o.keys();
            while(it.hasNext()){ JSONObject r=findObj(o.opt(it.next()),key);
                if(r!=null) return r; } }
        else if(v instanceof JSONArray){ JSONArray a=(JSONArray)v;
            for(int i=0;i<a.length();i++){ JSONObject r=findObj(a.opt(i),key);
                if(r!=null) return r; } }
        return null;
    }
    static String runsOf(JSONObject o,String key){
        try{ JSONArray runs=o.getJSONObject(key).getJSONArray("runs");
            StringBuilder sb=new StringBuilder();
            for(int i=0;i<runs.length();i++) sb.append(runs.getJSONObject(i).optString("text"));
            return sb.toString().trim();
        }catch(Exception e){ return ""; }
    }
    public static ArtistPage artistPage(String artistId,String cookie) throws Exception {
        JSONObject body=new JSONObject().put("context",ctx("id")).put("browseId",artistId);
        JSONObject data=post("https://music.youtube.com/youtubei/v1/browse?key="+KEY+"&prettyPrint=false",body,webHeaders(cookie));
        if(data.has("error")) throw new Exception("YouTube Music menolak: "
            +data.getJSONObject("error").optString("message"));
        ArtistPage ap=new ArtistPage();
        JSONObject h=findObj(data,"musicImmersiveHeaderRenderer");
        if(h==null) h=findObj(data,"musicVisualHeaderRenderer");
        if(h!=null){
            ap.name=runsOf(h,"title");
            ap.about=runsOf(h,"description");
            ap.monthly=runsOf(h,"monthlyListenerCount");
            try{ JSONObject sub=h.getJSONObject("subscriptionButton")
                    .getJSONObject("subscribeButtonRenderer");
                ap.subscribers=runsOf(sub,"subscriberCountText");
            }catch(Exception ignored){}
            try{ JSONArray th=h.getJSONObject("thumbnail")
                    .getJSONObject("musicThumbnailRenderer").getJSONObject("thumbnail")
                    .getJSONArray("thumbnails");
                String url=th.getJSONObject(th.length()-1).optString("url");
                // header artis rasio lebar =w1440-h600; minta kotak besar
                ap.cover=url.replaceAll("=w\\d+-h\\d+","=w1080-h1080");
            }catch(Exception ignored){}
        }
        JSONObject desc=findObj(data,"musicDescriptionShelfRenderer");
        if(desc!=null){
            if(ap.about.isEmpty()) ap.about=runsOf(desc,"description");
            ap.views=runsOf(desc,"subheader");
        }
        // Lagu teratas: musicShelfRenderer pertama
        JSONObject shelf=findObj(data,"musicShelfRenderer");
        if(shelf!=null){
            JSONArray contents=shelf.optJSONArray("contents");
            if(contents!=null) for(int i=0;i<contents.length();i++){
                JSONObject item=contents.optJSONObject(i); if(item==null) continue;
                Track t=parseItem(item.optJSONObject("musicResponsiveListItemRenderer"));
                if(t!=null&&!contains(ap.topSongs,t)) ap.topSongs.add(t);
            }
        }
        if(ap.topSongs.isEmpty()) ap.topSongs=parseItems(data);
        if(ap.topSongs.size()>10) ap.topSongs=new ArrayList<>(ap.topSongs.subList(0,10));
        // Album/Single dari carousel, seksi lain apa adanya
        for(Section sec:parseHome(data)){
            String t=sec.title.toLowerCase();
            if(t.contains("album")||t.contains("single")) ap.albums.addAll(sec.playlists);
            else if(!sec.playlists.isEmpty()||!sec.songs.isEmpty()) ap.other.add(sec);
        }
        if(ap.name.isEmpty()&&ap.topSongs.isEmpty())
            throw new Exception("Halaman artis kosong atau tidak kebuka");
        return ap;
    }
}
