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

    // --- v2: prefs generik, speed dial, unduhan, riwayat ---
    public boolean pref(String k,boolean d){ return sp.getBoolean(k,d); }
    public void setPref(String k,boolean v){ sp.edit().putBoolean(k,v).apply(); }
    public String prefS(String k,String d){ return sp.getString(k,d); }
    public void setPrefS(String k,String v){ sp.edit().putString(k,v).apply(); }
    public int prefI(String k,int d){ return sp.getInt(k,d); }
    public void setPrefI(String k,int v){ sp.edit().putInt(k,v).apply(); }
    List<Track> trackList(String k){
        List<Track> out=new ArrayList<>();
        try{ JSONArray a=new JSONArray(sp.getString(k,"[]"));
            for(int i=0;i<a.length();i++) out.add(Track.fromJson(a.getJSONObject(i)));
        }catch(Exception ignored){}
        return out;
    }
    void saveTrackList(String k,List<Track> l){
        try{ JSONArray a=new JSONArray(); for(Track t:l) a.put(t.toJson());
            sp.edit().putString(k,a.toString()).apply();
        }catch(Exception ignored){}
    }
    public List<Track> speedDial(){ return trackList("speeddial"); }
    public boolean isPinned(Track t){ for(Track x:speedDial()) if(x.key().equals(t.key())) return true; return false; }
    public boolean togglePin(Track t){ List<Track> l=speedDial(); boolean found=false;
        Iterator<Track> it=l.iterator();
        while(it.hasNext()) if(it.next().key().equals(t.key())){ it.remove(); found=true; }
        if(!found) l.add(0,t.copy());
        saveTrackList("speeddial",l); return !found; }
    public List<Track> downloads(){ return trackList("downloads"); }
    public void addDownload(Track t){ List<Track> l=downloads();
        for(Track x:l) if(x.key().equals(t.key())) return;
        l.add(0,t.copy()); saveTrackList("downloads",l); }
    public void clearDownloads(){ saveTrackList("downloads",new ArrayList<>()); }
    public void saveDownloads(List<Track> l){ saveTrackList("downloads",l); }
    // Antrean persisten (v27): urutan hasil drag gagang 6 titik
    // kesimpan + dipulihkan pas service lahir lagi (pause, tidak
    // auto-play). Index ikut disimpan biar lagu aktif tetap sama.
    public List<Track> savedQueue(){ return trackList("queue"); }
    public void saveQueue(List<Track> q,int idx){
        saveTrackList("queue",q); setPrefI("queue_index",idx); }
    public boolean isDownloaded(Track t){ for(Track x:downloads()) if(x.key().equals(t.key())) return true; return false; }
    public List<Track> history(){ return trackList("history"); }
    public void pushHistory(Track t){ if(t==null) return; List<Track> l=history();
        Iterator<Track> it=l.iterator();
        while(it.hasNext()) if(it.next().key().equals(t.key())) it.remove();
        l.add(0,t.copy()); while(l.size()>30) l.remove(l.size()-1);
        saveTrackList("history",l); }
    public void clearCookie(){ sp.edit().remove("auth").remove("account_name").remove("account_photo").apply(); }

    // --- v21: tidak tertarik / sembunyikan dari Home (persisten lokal) ---
    // Rekomendasi Home datang dari server YouTube Music (personal kalau
    // login, umum kalau tamu); Oasis tidak bisa mengubah servernya,
    // jadi filter lokal ini menyembunyikan lagu/artis pilihan user
    // dari permukaan Home. Search/Library tetap menampilkan (user
    // nyari sendiri), dan bisa dibatalkan di Settings > Rekomendasi.
    JSONObject hiddenMap(String k){
        try{ return new JSONObject(sp.getString(k,"{}")); }
        catch(Exception e){ return new JSONObject(); } }
    void saveHiddenMap(String k,JSONObject o){
        sp.edit().putString(k,o.toString()).apply(); }
    String artistKey(Track t){
        if(t.artistId!=null&&!t.artistId.isEmpty()) return t.artistId;
        return "name:"+t.artist.trim().toLowerCase(); }
    public boolean isHiddenTrack(Track t){
        return hiddenMap("hidden_tracks").has(t.key()); }
    public boolean isHiddenArtist(Track t){
        return !t.artist.trim().isEmpty()
            &&hiddenMap("hidden_artists").has(artistKey(t)); }
    public boolean isHidden(Track t){ return isHiddenTrack(t)||isHiddenArtist(t); }
    public void hideTrack(Track t){
        JSONObject o=hiddenMap("hidden_tracks");
        try{ o.put(t.key(),t.title+" — "+t.artist); }catch(Exception ignored){}
        saveHiddenMap("hidden_tracks",o); }
    public void hideArtist(Track t){
        JSONObject o=hiddenMap("hidden_artists");
        try{ o.put(artistKey(t),t.artist); }catch(Exception ignored){}
        saveHiddenMap("hidden_artists",o); }
    public void unhideTrack(Track t){
        JSONObject o=hiddenMap("hidden_tracks"); o.remove(t.key());
        saveHiddenMap("hidden_tracks",o); }
    public void unhideArtist(Track t){
        JSONObject o=hiddenMap("hidden_artists"); o.remove(artistKey(t));
        saveHiddenMap("hidden_artists",o); }
    public boolean hiddenMapHasArtist(String artistId){
        return hiddenMap("hidden_artists").has(artistId); }
    public int hiddenCount(){
        return hiddenMap("hidden_tracks").length()
            +hiddenMap("hidden_artists").length(); }
    public List<String> hiddenLabels(){
        List<String> out=new ArrayList<>();
        JSONObject a=hiddenMap("hidden_artists"), s=hiddenMap("hidden_tracks");
        Iterator<String> it=a.keys();
        while(it.hasNext()) out.add("Artis: "+a.optString(it.next()));
        it=s.keys();
        while(it.hasNext()) out.add("Lagu: "+s.optString(it.next()));
        Collections.sort(out); return out; }
    public void clearHidden(){
        sp.edit().remove("hidden_tracks").remove("hidden_artists").apply(); }

    // --- v28: mapping lirik manual + cache terjemahan ---
    // User memilih kandidat LRCLIB sendiri (lirik kosong/salah);
    // id-nya disimpan per lagu dan dipakai fetch berikutnya.
    public long lyricMapping(Track t){
        return hiddenMap("lyric_map").optLong(t.key(),0); }
    public void setLyricMapping(Track t,long id){
        JSONObject o=hiddenMap("lyric_map");
        try{ if(id>0) o.put(t.key(),id); else o.remove(t.key()); }
        catch(Exception ignored){}
        saveHiddenMap("lyric_map",o); }
    // Cache terjemahan per lagu+bahasa+isi lirik (hash), maks 24 lagu
    // biar SharedPreferences tidak membengkak. Kunci ikut hash teks
    // supaya ganti kandidat lirik tidak memakai terjemahan lama.
    String transKey(Track t,String lang,String hash){
        return t.key()+"|"+lang+"|"+hash; }
    public List<String> cachedTranslation(Track t,String lang,String hash){
        JSONArray a=hiddenMap("lyric_trans").optJSONArray(transKey(t,lang,hash));
        if(a==null) return null;
        List<String> out=new ArrayList<>();
        for(int i=0;i<a.length();i++) out.add(a.optString(i));
        return out; }
    public void cacheTranslation(Track t,String lang,String hash,
            List<String> lines){
        JSONObject o=hiddenMap("lyric_trans");
        try{ JSONArray a=new JSONArray();
            for(String l:lines) a.put(l);
            o.put(transKey(t,lang,hash),a);
            while(o.length()>24){
                Iterator<String> it=o.keys();
                if(!it.hasNext()) break; o.remove(it.next()); }
        }catch(Exception ignored){}
        saveHiddenMap("lyric_trans",o); }
    public void clearTranslationCache(){
        sp.edit().remove("lyric_trans").apply(); }
}
