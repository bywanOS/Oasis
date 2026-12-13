package id.bywan.oasis;
import android.app.*; import android.content.*; import android.net.Uri; import android.os.Build;
import android.provider.Settings; import android.widget.Toast;
import org.json.*; import java.io.*; import java.net.*; import java.security.MessageDigest;
// In-app update dari v1: cek manifest saat buka, popup, unduh APK,
// verifikasi SHA-256, buka installer Android. Host pola bywan.my.id;
// manifest belum dipublish tanpa ACC Mr Wan (cek gagal = diam jujur).
public class Updater {
    public static final String MANIFEST="https://bywan.my.id/oasis/update.json";
    // v0.1.36 (Mr Wan: toast "sudah terbaru" padahal live 0.1.35):
    // GitHub Pages/CDN bisa menyajikan manifest lama sampai 10 menit.
    // Cache-buster per cek + no-cache mematikan cache client & edge.
    static String manifestUrl(){ return MANIFEST+"?t="+System.currentTimeMillis(); }
    public static void check(Activity act,boolean manual){
        new Thread(()->{
            try{ HttpURLConnection c=(HttpURLConnection)new URL(manifestUrl()).openConnection();
                c.setUseCaches(false);
                c.setRequestProperty("Cache-Control","no-cache");
                c.setRequestProperty("Pragma","no-cache");
                c.setConnectTimeout(10000); c.setReadTimeout(10000);
                JSONObject m=new JSONObject(Innertube.readAll(c.getInputStream()));
                // BANDINGKAN versionCode INTEGER — jangan pernah versionName
                // string ("28.0" vs "0.1.35" sebagai string = salah).
                int code=m.getInt("versionCode");
                int mine=act.getPackageManager().getPackageInfo(act.getPackageName(),0).versionCode;
                String myName=act.getPackageManager().getPackageInfo(act.getPackageName(),0).versionName;
                if(code<=mine){ if(manual) toast(act,"Oasis sudah versi terbaru ("
                    +myName+" / "+mine+", live "+m.optString("versionName","?")
                    +" / "+code+")"); return; }
                String name=m.optString("versionName",String.valueOf(code));
                String notes=m.optString("notes","");
                String apk=m.getString("apkUrl"); String sha=m.optString("sha256","");
                act.runOnUiThread(()->{
                    if(act instanceof MainActivity)
                        ((MainActivity)act).dialog()
                            .setTitle("Update Oasis "+name)
                            .setMessage(notes.isEmpty()?"Versi baru tersedia.":notes)
                            .setPositiveButton("Update",(d,w)->download(act,apk,sha))
                            .setNegativeButton("Nanti",null).show();
                });
            }catch(Exception e){
                if(manual) toast(act,"Cek update gagal: "+e.getMessage());
            }
        }).start();
    }
    static void toast(Activity act,String s){
        act.runOnUiThread(()->Toast.makeText(act,s,Toast.LENGTH_LONG).show()); }
    static void download(Activity act,String apkUrl,String sha){
        if(Build.VERSION.SDK_INT>=26 && !act.getPackageManager().canRequestPackageInstalls()){
            toast(act,"Izinkan Oasis install update dulu, lalu cek lagi");
            act.startActivity(new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                Uri.parse("package:"+act.getPackageName())));
            return;
        }
        toast(act,"Mengunduh update...");
        new Thread(()->{
            try{ HttpURLConnection c=(HttpURLConnection)new URL(apkUrl).openConnection();
                c.setConnectTimeout(15000); c.setReadTimeout(60000);
                File out=new File(act.getCacheDir(),"Oasis-update.apk");
                MessageDigest md=MessageDigest.getInstance("SHA-256");
                InputStream is=c.getInputStream(); FileOutputStream fos=new FileOutputStream(out);
                byte[] buf=new byte[65536]; int n;
                while((n=is.read(buf))>0){ fos.write(buf,0,n); md.update(buf,0,n); }
                fos.close(); is.close();
                if(!sha.isEmpty()){
                    StringBuilder sb=new StringBuilder();
                    for(byte x:md.digest()) sb.append(String.format("%02x",x));
                    if(!sb.toString().equalsIgnoreCase(sha)){
                        out.delete();
                        toast(act,"Hash update tidak cocok, dibatalkan");
                        return;
                    }
                }
                Intent i=new Intent(Intent.ACTION_VIEW)
                    .setDataAndType(Uri.parse("content://id.bywan.oasis.files/Oasis-update.apk"),
                        "application/vnd.android.package-archive")
                    .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_ACTIVITY_NEW_TASK);
                act.startActivity(i);
            }catch(Exception e){ toast(act,"Update gagal: "+e.getMessage()); }
        }).start();
    }
}
