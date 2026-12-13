package id.bywan.oasis;
import org.json.*; import java.net.*; import java.util.*;
// Terjemahan lirik v28: layanan gratis tanpa API key.
// Utama: endpoint publik Google Translate (client=gtx), terverifikasi
// dari VM 2026-12-11 (multiline utuh, deteksi bahasa sumber jalan).
// Cadangan: MyMemory (gratis tanpa key, kuota harian terbatas —
// probe VM kena 429, jadi hanya fallback per baris).
// Ini antarmuka tidak resmi: bisa berubah/dibatasi sewaktu-waktu,
// kegagalan dilaporkan jujur ke user, tidak dikarang berhasil.
public class Translate {
    public static class Result{
        public List<String> lines; public String sourceLang="";
        public String via=""; public boolean sameLanguage=false;
    }
    public static final String[][] LANGS={
        {"Indonesia","id"},{"English","en"},{"Melayu","ms"},
        {"Arab","ar"},{"Jepang","ja"},{"Korea","ko"},
        {"Spanyol","es"},{"Prancis","fr"},{"Jerman","de"}};
    public static String codeFor(String label){
        for(String[] l:LANGS) if(l[0].equals(label)) return l[1];
        return "id"; }
    static String httpGet(String url) throws Exception {
        HttpURLConnection c=(HttpURLConnection)new URL(url).openConnection();
        c.setRequestProperty("User-Agent","Mozilla/5.0 (Android) Oasis/28");
        c.setConnectTimeout(12000); c.setReadTimeout(20000);
        int code=c.getResponseCode();
        if(code!=200) throw new Exception("HTTP "+code);
        return Innertube.readAll(c.getInputStream());
    }
    // Terjemahkan sekumpulan baris sekaligus (gabung \n, hasil dipecah
    // lagi). Jumlah baris hasil WAJIB sama; kalau beda, chunk itu
    // diterjemahkan per baris biar pemetaan waktu tidak geser.
    public static Result translate(List<String> src,String target)
            throws Exception {
        Result r=new Result(); r.lines=new ArrayList<>();
        List<String> chunk=new ArrayList<>(); int chars=0;
        for(String line:src){
            chunk.add(line); chars+=line.length()+1;
            if(chunk.size()>=30||chars>=1400){
                flush(chunk,target,r); chunk=new ArrayList<>(); chars=0; }
        }
        if(!chunk.isEmpty()) flush(chunk,target,r);
        if(r.lines.size()!=src.size())
            throw new Exception("jumlah baris hasil tidak sama");
        return r;
    }
    static void flush(List<String> chunk,String target,Result r)
            throws Exception {
        // Baris kosong tidak dikirim; posisinya dipertahankan.
        List<Integer> idx=new ArrayList<>(); List<String> texts=new ArrayList<>();
        for(int i=0;i<chunk.size();i++){
            String t=chunk.get(i)==null?"":chunk.get(i).trim();
            if(!t.isEmpty()){ idx.add(i); texts.add(t); } }
        String[] out=new String[chunk.size()];
        Arrays.fill(out,"");
        if(!texts.isEmpty()){
            List<String> done=null;
            try{ done=gtx(texts,target,r); }
            catch(Exception e){
                // Fallback MyMemory per baris (kuota kecil, jujur gagal
                // kalau ikut ditolak).
                done=new ArrayList<>();
                for(String t:texts) done.add(myMemory(t,target));
                r.via="MyMemory"; }
            for(int i=0;i<idx.size();i++) out[idx.get(i)]=done.get(i);
        }
        r.lines.addAll(Arrays.asList(out));
    }
    static List<String> gtx(List<String> texts,String target,Result r)
            throws Exception {
        String q=String.join("\n",texts);
        String url="https://translate.googleapis.com/translate_a/single"
            +"?client=gtx&sl=auto&tl="+target+"&dt=t&q="
            +URLEncoder.encode(q,"UTF-8");
        JSONArray root=new JSONArray(httpGet(url));
        JSONArray segs=root.optJSONArray(0);
        if(segs==null) throw new Exception("respons kosong");
        StringBuilder sb=new StringBuilder();
        for(int i=0;i<segs.length();i++){
            JSONArray s=segs.optJSONArray(i);
            if(s!=null) sb.append(s.optString(0)); }
        if(r.sourceLang.isEmpty()) r.sourceLang=root.optString(2,"");
        if(r.via.isEmpty()) r.via="Google Translate";
        if(target.equals(r.sourceLang)) r.sameLanguage=true;
        String[] parts=sb.toString().split("\n",-1);
        if(parts.length==texts.size())
            return new ArrayList<>(Arrays.asList(parts));
        // Jumlah baris berubah (layanan menggabung baris): ulangi
        // per baris supaya sinkronisasi waktu tetap persis.
        List<String> out=new ArrayList<>();
        for(String t:texts){
            String u="https://translate.googleapis.com/translate_a/single"
                +"?client=gtx&sl=auto&tl="+target+"&dt=t&q="
                +URLEncoder.encode(t,"UTF-8");
            JSONArray rr=new JSONArray(httpGet(u));
            JSONArray ss=rr.optJSONArray(0); StringBuilder b=new StringBuilder();
            if(ss!=null) for(int i=0;i<ss.length();i++){
                JSONArray s=ss.optJSONArray(i);
                if(s!=null) b.append(s.optString(0)); }
            out.add(b.toString().trim()); }
        return out;
    }
    static String myMemory(String text,String target) throws Exception {
        String url="https://api.mymemory.translated.net/get?q="
            +URLEncoder.encode(text,"UTF-8")+"&langpair=autodetect|"+target;
        JSONObject o=new JSONObject(httpGet(url));
        JSONObject d=o.optJSONObject("responseData");
        String t=d!=null?d.optString("translatedText",""):"";
        if(t.isEmpty()||t.toUpperCase().contains("QUERY LENGTH LIMIT")
                ||t.toUpperCase().contains("INVALID"))
            throw new Exception("MyMemory menolak");
        return t;
    }
}
