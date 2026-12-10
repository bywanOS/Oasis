package id.bywan.oasis;
import org.json.*;
public class Track {
    public String title="", artist="", album="", cover="", videoId="", localUri="";
    public String artistId="", albumId="";
    public long durationSec=0;
    public String key(){ return videoId.isEmpty()? localUri : videoId; }
    public JSONObject toJson(){ try{ JSONObject o=new JSONObject();
        o.put("t",title);o.put("a",artist);o.put("al",album);o.put("c",cover);
        o.put("v",videoId);o.put("l",localUri);o.put("d",durationSec);
        o.put("ai",artistId);o.put("ali",albumId); return o;
    }catch(Exception e){ return new JSONObject(); } }
    public static Track fromJson(JSONObject o){ Track t=new Track();
        t.title=o.optString("t");t.artist=o.optString("a");t.album=o.optString("al");
        t.cover=o.optString("c");t.videoId=o.optString("v");t.localUri=o.optString("l");
        t.durationSec=o.optLong("d");t.artistId=o.optString("ai");t.albumId=o.optString("ali");
        return t; }
    public Track copy(){ return fromJson(toJson()); }
}
