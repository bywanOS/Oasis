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
    // Fix v0.1.35 (laporan Mr Wan: hasil Fokus 10 lagu total 6j13mnt,
    // isinya lagu yang sama kayak yang sudah diputar — Jazz Cafe 121mnt,
    // Increase Brain Power 43mnt, 3 Hours Chill Lofi 183mnt):
    // lagu normal itu ~3-5 menit; kompilasi/ambience berjam-jam
    // bukan lagu, jadi dibuang kecuali user memang minta longform.
    public static final long MAX_DUR_SEC=600; // 10 menit
    static final String[] LONG_PATTERNS={"ambience","ambient","study",
        "sleep","brain power","brainpower","coffee shop","cafe music",
        "deep focus","focus music","meditation","relaxing music",
        "hours","hour","3 hours","2 hours","lofi beats to","chill lofi music for",
        "music for work","music for studying","for deep sleep","for work"};
    static final String[] LONG_WANTS={"tidur","sleep","ambience","ambient",
        "study","meditation","jam","hours","hour","longform","panjang"};
    // User memang minta longform kalau mood Tidur, atau seed/genre
    // nyebut tidur/ambience/study/meditasi/berjam-jam. Selain itu
    // cap durasi + pola ambience berlaku penuh.
    public boolean wantsLongform(){
        if(mood!=null&&mood.equalsIgnoreCase("Tidur")) return true;
        String s=((seedText==null?"":seedText)+" "+genre).toLowerCase();
        for(String w:LONG_WANTS) if(s.contains(w)) return true;
        return false; }
    static boolean isAmbience(String title,String artist){
        String s=((title==null?"":title)+" "+(artist==null?"":artist)).toLowerCase();
        for(String p:LONG_PATTERNS) if(s.contains(p)) return true;
        return false; }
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
        public int requested=0, skipped=0;
        public int skippedLong=0, skippedHistory=0, skippedPattern=0; }
    int skipped=0, skippedLong=0, skippedHistory=0, skippedPattern=0;
    Set<String> excludeKeys=new HashSet<>();
    void addAll(List<Track> out,Set<String> seen,List<Track> in,Keep keep){
        if(in==null) return;
        boolean allowLong=wantsLongform();
        for(Track t:in){
            if(t==null||t.videoId==null||t.videoId.isEmpty()){ skipped++; continue; }
            if(!seen.add(t.key())) continue; // dedupe by Track.key (videoId)
            if(keep!=null&&!keep.keep(t)){ skipped++; continue; }
            // (2) Sudah ada di riwayat/antrean/disukai/playlist
            // Builder sebelumnya = bukan lagu baru, buang.
            if(excludeKeys.contains(t.key())){ skipped++; skippedHistory++; continue; }
            // (1) Durasi >10 menit = kompilasi/ambience berjam-jam.
            // Durasi 0 = server tidak kirim, tidak bisa dinilai — lolos.
            if(!allowLong&&t.durationSec>MAX_DUR_SEC){ skipped++; skippedLong++; continue; }
            // (3) Judul pola ambience/study/sleep berjam-jam.
            if(!allowLong&&isAmbience(t.title,t.artist)){ skipped++; skippedPattern++; continue; }
            out.add(t); } }
    static String norm(String s){
        return s==null?"":s.toLowerCase().replace(" ","").replace("!",""); }
    // Urutan generate (background thread, seperti applySearch):
    // 1. kueri utama  2. seed artis/lagu -> radio tiap benih (maks 3)
    // 3. halaman kategori mood server  4. kueri cadangan kalau masih kurang.
    // TIDAK pre-flight putar (mahal, N x player call): lagu gagal putar
    // ditangani jalur normal PcmEngine/fallback kandidat.
    // Kueri tambahan kalau hasil masih kurang (Cari lagi dari
    // sumber lain, bukan isi lagu lama): mood+genre populer,
    // mood populer, genre populer. Kueri yang sudah dicoba tidak didobel.
    public List<String> extraQueries(){
        List<String> out=new ArrayList<>();
        String m=mood==null?"":mood.toLowerCase();
        String g=genre==null?"":genre.toLowerCase();
        if(!m.isEmpty()&&!g.isEmpty()) out.add("lagu "+m+" "+g+" populer");
        if(!m.isEmpty()) out.add("lagu "+m+" populer");
        if(!g.isEmpty()) out.add("lagu "+g+" populer");
        return out; }
    public Result generate(List<Innertube.Category> categories,String cookie,
            Keep keep) throws Exception {
        return generate(categories,cookie,keep,new HashSet<>()); }
    public Result generate(List<Innertube.Category> categories,String cookie,
            Keep keep,Set<String> exclude) throws Exception {
        Result r=new Result(); r.requested=count; skipped=0;
        skippedLong=0; skippedHistory=0; skippedPattern=0;
        excludeKeys=exclude==null?new HashSet<>():exclude;
        Set<String> seen=new HashSet<>();
        Set<String> tried=new HashSet<>();
        List<Track> merged=new ArrayList<>();
        String q=useBackup?backupQuery():mainQuery();
        tried.add(q);
        addAll(merged,seen,Innertube.search(q),keep);
        String seed=seedText==null?"":seedText.trim();
        List<Track> seedTracks=new ArrayList<>();
        if(!seed.isEmpty()){
            try{ seedTracks=Innertube.search(seed); }catch(Exception ignored){}
            int n=0;
            for(Track s:seedTracks){
                if(n>=3) break;
                if(s.videoId==null||s.videoId.isEmpty()) continue;
                n++;
                try{ addAll(merged,seen,Innertube.radio(s.videoId),keep);
                }catch(Exception ignored){} } }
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
            String bq=backupQuery();
            if(tried.add(bq)){
                try{ addAll(merged,seen,Innertube.search(bq),keep);
                }catch(Exception ignored){} } }
        // (5) Masih kurang: radio dari benih ke-4/5 + kueri tambahan,
        // tetap lewat filter yang sama — jangan isi lagu lama.
        if(merged.size()<count){
            int n=0;
            for(Track s:seedTracks){
                if(n>=5) break;
                n++;
                if(n<=3) continue;
                if(s.videoId==null||s.videoId.isEmpty()) continue;
                try{ addAll(merged,seen,Innertube.radio(s.videoId),keep);
                }catch(Exception ignored){} }
            for(String eq:extraQueries()){
                if(merged.size()>=count) break;
                if(!tried.add(eq)) continue;
                try{ addAll(merged,seen,Innertube.search(eq),keep);
                }catch(Exception ignored){} } }
        r.skipped=skipped;
        r.skippedLong=skippedLong; r.skippedHistory=skippedHistory;
        r.skippedPattern=skippedPattern;
        r.tracks=merged.size()>count
            ?new ArrayList<>(merged.subList(0,count)):merged;
        return r; }
}
