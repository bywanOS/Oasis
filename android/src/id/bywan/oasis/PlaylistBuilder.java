package id.bywan.oasis;
import java.util.*;
// Playlist Builder v34: state wizard + logika generate dari Innertube ASLI.
// DILARANG karang lagu: semua lagu dari search()/radio()/browseDetail()
// server YouTube Music, lalu dedupe by Track.key + filter yang sama
// dengan Home (filteredOut + Store.isHidden). Hasil kurang dari yang
// diminta TIDAK diisi lagu asal — ditampilkan jujur + tombol Cari lagi.
public class PlaylistBuilder {
    public static final String[] MOODS={"Santai","Fokus","Semangat","Sedih",
        "Romantis","Tidur","Olahraga","Bepergian"};
    public static final String[] GENRES={"Pop","Indie","R&B","Lofi"};
    public static final String[] ENERGIS={"Slow","Sedang","Ngebut"};
    public static final String[] BAHASAS={"Indonesia","Barat","Campur"};
    public static final String[] ERAS={"2010-an","2020-an","Bebas"};
    public static final int[] COUNTS={10,20,30};
    // State wizard (langkah 1-5 + hasil). Genre/seed boleh kosong.
    public String mood="", seedText="", genre="",
        energi="Sedang", bahasa="Campur", era="Bebas";
    public int count=10;
    public boolean useBackup=false;
    public void reset(){ mood=""; seedText=""; genre=""; energi="Sedang";
        bahasa="Campur"; era="Bebas"; count=10; useBackup=false; }
    static String join(List<String> p){ StringBuilder sb=new StringBuilder();
        for(String s:p){ if(sb.length()>0) sb.append(" "); sb.append(s); }
        return sb.toString(); }
    String energyWord(){
        if(energi.equals("Slow")) return "slow acoustic";
        if(energi.equals("Ngebut")) return "upbeat energetic";
        return ""; }
    String langWord(){
        if(bahasa.equals("Indonesia")) return "indonesia";
        if(bahasa.equals("Barat")) return "western english";
        return ""; }
    String eraWord(){
        if(era.equals("2010-an")) return "2010s";
        if(era.equals("2020-an")) return "2020s";
        return ""; }
    // Kueri utama: mood + genre + bahasa (+ energi/era kalau dipilih).
    public String mainQuery(){
        List<String> p=new ArrayList<>(); p.add("lagu");
        if(!mood.isEmpty()) p.add(mood.toLowerCase());
        if(!genre.isEmpty()) p.add(genre.toLowerCase());
        String e=energyWord(); if(!e.isEmpty()) p.add(e);
        String l=langWord(); if(!l.isEmpty()) p.add(l);
        String er=eraWord(); if(!er.isEmpty()) p.add(er);
        return join(p); }
    // Kueri cadangan (Cari lagi): mood + bahasa saja, tanpa
    // genre/energi/era supaya jangkauan lebih lebar.
    public String backupQuery(){
        List<String> p=new ArrayList<>(); p.add("lagu");
        if(!mood.isEmpty()) p.add(mood.toLowerCase());
        String l=langWord(); if(!l.isEmpty()) p.add(l);
        if(p.size()==1) p.add("populer");
        return join(p); }
    public String defaultName(){
        return "Builder \u2014 "+(mood.isEmpty()?"Campuran":mood)
            +(genre.isEmpty()?"":" "+genre); }
    // Hindari tabrakan nama playlist lokal: tambah (2), (3), ...
    public static String uniqueName(Map<String,List<Track>> existing,String base){
        if(!existing.containsKey(base)) return base;
        int n=2;
        while(existing.containsKey(base+" ("+n+")")) n++;
        return base+" ("+n+")"; }
    // Filter diserahkan caller (MainActivity: !filteredOut && !isHidden)
    // supaya satu aturan filter dipakai di semua permukaan.
    public interface Keep{ boolean keep(Track t); }
    public static class Result{
        public List<Track> tracks=new ArrayList<>();
        public int requested=0, skipped=0; }
    int skipped=0;
    void addAll(List<Track> out,Set<String> seen,List<Track> in,Keep keep){
        if(in==null) return;
        for(Track t:in){
            if(t==null||t.videoId==null||t.videoId.isEmpty()){ skipped++; continue; }
            if(!seen.add(t.key())) continue; // dedupe by Track.key (videoId)
            if(keep!=null&&!keep.keep(t)){ skipped++; continue; }
            out.add(t); } }
    static String norm(String s){
        return s==null?"":s.toLowerCase().replace(" ","").replace("!",""); }
    // Urutan generate (background thread, seperti applySearch):
    // 1. kueri utama  2. seed artis/lagu -> radio tiap benih (maks 3)
    // 3. halaman kategori mood server  4. kueri cadangan kalau masih kurang.
    // TIDAK pre-flight putar (mahal, N x player call): lagu gagal putar
    // ditangani jalur normal PcmEngine/fallback kandidat.
    public Result generate(List<Innertube.Category> categories,String cookie,
            Keep keep) throws Exception {
        Result r=new Result(); r.requested=count; skipped=0;
        Set<String> seen=new HashSet<>();
        List<Track> merged=new ArrayList<>();
        String q=useBackup?backupQuery():mainQuery();
        addAll(merged,seen,Innertube.search(q),keep);
        String seed=seedText==null?"":seedText.trim();
        if(!seed.isEmpty()){
            try{ List<Track> seeds=Innertube.search(seed);
                int n=0;
                for(Track s:seeds){
                    if(n>=3) break;
                    if(s.videoId==null||s.videoId.isEmpty()) continue;
                    n++;
                    try{ addAll(merged,seen,Innertube.radio(s.videoId),keep);
                    }catch(Exception ignored){} }
            }catch(Exception ignored){} }
        if(categories!=null&&!mood.isEmpty()){
            String m=norm(mood);
            for(Innertube.Category c:categories){
                String t=norm(c.title);
                if(t.equals(m)||t.contains(m)||m.contains(t)){
                    try{ Innertube.BrowsePage page=Innertube.browseDetail(
                            "FEmusic_moods_and_genres_category",c.params,cookie);
                        for(Innertube.Section sec:page.sections)
                            addAll(merged,seen,sec.songs,keep);
                    }catch(Exception ignored){}
                    break; } } }
        if(merged.size()<count&&!useBackup){
            try{ addAll(merged,seen,Innertube.search(backupQuery()),keep);
            }catch(Exception ignored){} }
        r.skipped=skipped;
        r.tracks=merged.size()>count
            ?new ArrayList<>(merged.subList(0,count)):merged;
        return r; }
}
