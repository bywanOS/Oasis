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
    public static List<Track> search(String q) throws Exception {
        JSONObject body=new JSONObject().put("context",ctx("en")).put("query",q)
            .put("params","EgWKAQIIAWoKEAoQAxAEEAkQBQ==");
        JSONObject data=post("https://music.youtube.com/youtubei/v1/search?key="+KEY+"&prettyPrint=false",body,webHeaders(null));
        String v=data.optJSONObject("responseContext")!=null?
            data.getJSONObject("responseContext").optString("visitorData",""):"";
        if(!v.isEmpty()) visitor=v;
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
                    Track t=parseItem(item.optJSONObject("musicResponsiveListItemRenderer"));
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
    static String runsText(JSONObject o,String path){
        try{ Object cur=o; for(String p:path.split("/")) cur=((JSONObject)cur).get(p);
            JSONArray runs=(JSONArray)cur; StringBuilder sb=new StringBuilder();
            for(int i=0;i<runs.length();i++) sb.append(runs.getJSONObject(i).optString("text"));
            return sb.toString();
        }catch(Exception e){ return ""; }
    }
    static String[] parseCard(JSONObject item){
        try{ String bid=item.getJSONObject("navigationEndpoint").getJSONObject("browseEndpoint").getString("browseId");
            if(!bid.startsWith("VL")) return null;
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
        for(JSONObject it:items){ Track t=parseItem(it);
            if(t!=null && !contains(out,t)) out.add(t); }
        return out;
    }
    static void collectItems(Object v,List<JSONObject> out){
        if(v instanceof JSONObject){ JSONObject o=(JSONObject)v;
            if(o.has("musicResponsiveListItemRenderer")) out.add(o.optJSONObject("musicResponsiveListItemRenderer"));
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
    public static class Stream{ public String url,mime,client; public long durationSec,contentLength; }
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
    static boolean reachesPast1MiB(String url){
        try{ HttpURLConnection c=(HttpURLConnection)new URL(url).openConnection();
            c.setRequestProperty("Range","bytes=1048576-1048576");
            c.setConnectTimeout(10000); c.setReadTimeout(10000);
            int code=c.getResponseCode(); c.disconnect();
            return code==206||code==200;
        }catch(Exception e){ return false; }
    }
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
        JSONObject data=post("https://www.youtube.com/youtubei/v1/player?prettyPrint=false",body,h);
        String status=data.optJSONObject("playabilityStatus")!=null?
            data.getJSONObject("playabilityStatus").optString("status","?"):"?";
        if(!status.equals("OK")){
            String reason=data.getJSONObject("playabilityStatus").optString("reason",status);
            throw new Exception(status+" ("+reason+")");
        }
        JSONArray formats=data.getJSONObject("streamingData").getJSONArray("adaptiveFormats");
        JSONObject best=null; long bestScore=Long.MIN_VALUE;
        for(int i=0;i<formats.length();i++){ JSONObject f=formats.getJSONObject(i);
            String mime=f.optString("mimeType");
            if(!mime.startsWith("audio/")||!f.has("url")) continue;
            long family=mime.startsWith("audio/mp4")?2000000:
                (mime.startsWith("audio/mpeg")||mime.startsWith("audio/ogg"))?1000000:0;
            long score=family+f.optLong("averageBitrate");
            if(score>bestScore){ bestScore=score; best=f; }
        }
        if(best==null) throw new Exception("tidak ada format audio ber-URL langsung");
        Stream s=new Stream(); s.url=best.optString("url"); s.mime=best.optString("mimeType");
        s.client=name; s.contentLength=best.optLong("contentLength");
        try{ s.durationSec=Long.parseLong(data.getJSONObject("videoDetails").optString("lengthSeconds","0"));
        }catch(Exception ignored){}
        return s;
    }
}
