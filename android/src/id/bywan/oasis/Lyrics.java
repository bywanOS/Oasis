package id.bywan.oasis;
import org.json.*; import java.net.*; import java.util.*;
public class Lyrics {
    public static class Line{ public long ms; public String text; }
    public List<Line> lines=new ArrayList<>(); public boolean synced=false;
    static String clean(String t){
        String s=t.replaceAll("\\([^)]*\\)"," ").replaceAll("\\[[^]]*\\]"," ");
        for(String cut:new String[]{" feat."," ft."," featuring"," - official"," |"}){
            int i=s.toLowerCase().indexOf(cut); if(i>0) s=s.substring(0,i);
        }
        return s.trim().replaceAll("\\s+"," ");
    }
    static List<Line> parseLrc(String s){
        List<Line> out=new ArrayList<>();
        for(String raw:s.split("\n")){
            java.util.regex.Matcher m=java.util.regex.Pattern
                .compile("\\[(\\d+):(\\d+(?:\\.\\d+)?)\\](.*)").matcher(raw.trim());
            if(m.matches()){ Line l=new Line();
                l.ms=(long)((Long.parseLong(m.group(1))*60+Double.parseDouble(m.group(2)))*1000);
                l.text=m.group(3).trim(); out.add(l); }
        }
        Collections.sort(out,new Comparator<Line>(){ public int compare(Line a,Line b){ return Long.compare(a.ms,b.ms); } });
        return out;
    }
    static JSONObject getJson(String url) throws Exception {
        HttpURLConnection c=(HttpURLConnection)new URL(url).openConnection();
        c.setRequestProperty("User-Agent","Oasis/1.0 (Android)");
        c.setConnectTimeout(12000); c.setReadTimeout(15000);
        return new JSONObject(Innertube.readAll(c.getInputStream()));
    }
    public static Lyrics fetch(Track t){
        try{ String title=clean(t.title);
            String artist=t.artist.split(",")[0].trim();
            if(t.durationSec>5){
                String url="https://lrclib.net/api/get?track_name="+URLEncoder.encode(title,"UTF-8")
                    +"&artist_name="+URLEncoder.encode(artist,"UTF-8")
                    +"&album_name="+URLEncoder.encode(t.album,"UTF-8")
                    +"&duration="+t.durationSec;
                try{ Lyrics l=fromObj(getJson(url),t.durationSec); if(l!=null) return l;
                }catch(Exception ignored){}
            }
            String url="https://lrclib.net/api/search?track_name="+URLEncoder.encode(title,"UTF-8")
                +"&artist_name="+URLEncoder.encode(artist,"UTF-8");
            HttpURLConnection c=(HttpURLConnection)new URL(url).openConnection();
            c.setRequestProperty("User-Agent","Oasis/1.0 (Android)");
            JSONArray arr=new JSONArray(Innertube.readAll(c.getInputStream()));
            JSONObject best=null; long bestDiff=Long.MAX_VALUE;
            for(int i=0;i<arr.length();i++){ JSONObject o=arr.getJSONObject(i);
                if(o.isNull("syncedLyrics")) continue;
                long diff=Math.abs(o.optLong("duration")-t.durationSec);
                if(diff<bestDiff){ bestDiff=diff; best=o; } }
            if(best!=null) return fromObj(best,t.durationSec);
            if(arr.length()>0) return fromObj(arr.getJSONObject(0),t.durationSec);
        }catch(Exception ignored){}
        return null;
    }
    static Lyrics fromObj(JSONObject o,long dur){
        if(o==null) return null;
        String synced=o.optString("syncedLyrics","");
        if(!synced.isEmpty()){ List<Line> lines=parseLrc(synced);
            if(!lines.isEmpty()){ Lyrics l=new Lyrics(); l.lines=lines; l.synced=true; return l; } }
        String plain=o.optString("plainLyrics","");
        if(!plain.isEmpty()){ Lyrics l=new Lyrics(); l.synced=false;
            String[] parts=plain.split("\n"); long step=dur>0?dur*1000/Math.max(1,parts.length):4000;
            for(int i=0;i<parts.length;i++){ Line ln=new Line(); ln.ms=i*step; ln.text=parts[i]; l.lines.add(ln); }
            return l; }
        return null;
    }
}
