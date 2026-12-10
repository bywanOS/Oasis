package id.bywan.oasis;
import android.content.*; import android.security.keystore.*; import android.util.Base64;
import org.json.*; import java.security.KeyStore; import java.util.*;
import javax.crypto.*; import javax.crypto.spec.GCMParameterSpec;
// Playlist lokal + like + sesi login terenkripsi AndroidKeyStore.
public class Store {
    final SharedPreferences sp;
    public Store(Context c){ sp=c.getSharedPreferences("oasis",Context.MODE_PRIVATE); }
    public Map<String,List<Track>> playlists(){
        Map<String,List<Track>> out=new LinkedHashMap<>();
        try{ JSONObject o=new JSONObject(sp.getString("playlists","{}"));
            Iterator<String> it=o.keys();
            while(it.hasNext()){ String name=it.next(); JSONArray a=o.getJSONArray(name);
                List<Track> l=new ArrayList<>();
                for(int i=0;i<a.length();i++) l.add(Track.fromJson(a.getJSONObject(i)));
                out.put(name,l); }
        }catch(Exception ignored){}
        if(!out.containsKey("Lagu Disukai")) out.put("Lagu Disukai",new ArrayList<>());
        return out;
    }
    public void savePlaylists(Map<String,List<Track>> m){
        try{ JSONObject o=new JSONObject();
            for(Map.Entry<String,List<Track>> e:m.entrySet()){
                JSONArray a=new JSONArray();
                for(Track t:e.getValue()) a.put(t.toJson());
                o.put(e.getKey(),a); }
            sp.edit().putString("playlists",o.toString()).apply();
        }catch(Exception ignored){}
    }
    public boolean isLiked(Track t){
        for(Track x:playlists().get("Lagu Disukai")) if(x.key().equals(t.key())) return true;
        return false;
    }
    public boolean toggleLike(Track t){
        Map<String,List<Track>> m=playlists(); List<Track> l=m.get("Lagu Disukai");
        boolean found=false;
        Iterator<Track> it=l.iterator();
        while(it.hasNext()) if(it.next().key().equals(t.key())){ it.remove(); found=true; }
        if(!found) l.add(0,t);
        savePlaylists(m); return !found;
    }
    SecretKey key() throws Exception {
        KeyStore ks=KeyStore.getInstance("AndroidKeyStore"); ks.load(null);
        if(ks.containsAlias("oasis-auth")) return ((KeyStore.SecretKeyEntry)ks.getEntry("oasis-auth",null)).getSecretKey();
        KeyGenerator g=KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES,"AndroidKeyStore");
        g.init(new KeyGenParameterSpec.Builder("oasis-auth",
            KeyProperties.PURPOSE_ENCRYPT|KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build());
        return g.generateKey();
    }
    public void saveCookie(String cookie){
        try{ Cipher c=Cipher.getInstance("AES/GCM/NoPadding"); c.init(Cipher.ENCRYPT_MODE,key());
            byte[] enc=c.doFinal(cookie.getBytes("UTF-8"));
            sp.edit().putString("auth",Base64.encodeToString(c.getIV(),0)+":"+
                Base64.encodeToString(enc,0)).apply();
        }catch(Exception ignored){}
    }
    public String cookie(){
        String s=sp.getString("auth",null); if(s==null) return null;
        try{ String[] p=s.split(":");
            Cipher c=Cipher.getInstance("AES/GCM/NoPadding");
            c.init(Cipher.DECRYPT_MODE,key(),new GCMParameterSpec(128,Base64.decode(p[0],0)));
            return new String(c.doFinal(Base64.decode(p[1],0)),"UTF-8");
        }catch(Exception e){ return null; }
    }
    public void clearCookie(){ sp.edit().remove("auth").apply(); }
}
