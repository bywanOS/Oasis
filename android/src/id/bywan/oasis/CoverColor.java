package id.bywan.oasis;
import android.graphics.*;

// SATU sistem warna cover (Mr Wan 2026-12-11 02:25 WIB: hero belum
// kayak notifikasi — warna panel tidak menyesuaikan cover + seam di
// tepi cover). Hero, halaman artis, dan notifikasi semua ekstrak
// warna dari sini: rata-rata sampel cover, saturasi/value dijepit
// biar teks putih kebaca. Panel = gradasi gelap->warna cover, fade
// cover selebar cover persis alpha 1 di tepi cover larut smoothstep
// ke warna gradasi panel di posisi yang sama = tidak ada seam.
class CoverColor{
    static final int FALLBACK=0xFF0B5563; // biru teal Oasis
    static int fromBitmap(Bitmap bmp){
        if(bmp==null) return FALLBACK;
        try{ Bitmap small=Bitmap.createScaledBitmap(bmp,24,24,true);
            long r=0,g=0,b=0; int n=0;
            for(int y=0;y<24;y++) for(int x=0;x<24;x++){
                int c=small.getPixel(x,y);
                r+=Color.red(c); g+=Color.green(c); b+=Color.blue(c); n++; }
            float[] hsv=new float[3];
            Color.RGBToHSV((int)(r/n),(int)(g/n),(int)(b/n),hsv);
            hsv[1]=Math.min(0.85f,Math.max(0.45f,hsv[1]));
            hsv[2]=Math.min(0.55f,Math.max(0.30f,hsv[2]));
            return Color.HSVToColor(hsv);
        }catch(Exception e){ return FALLBACK; }
    }
    // sisi teks: warna cover digelapkan jauh biar judul putih kontras
    static int dark(int color){
        float[] hsv=new float[3];
        Color.colorToHSV(color,hsv);
        hsv[2]*=0.42f;
        return Color.HSVToColor(hsv);
    }
    // aksen terang dari warna cover (artis/outline pill di atas panel)
    static int light(int color){
        return lerp(color,0xFFFFFFFF,0.62f);
    }
    // judul utama di atas panel cover: hampir putih (lerp 0,85),
    // bukan light() 0,62 — di theme Pasir terang judul "Yang
    // Terdalam" gelap (TEXT) di atas panel cokelat gelap tidak
    // terbaca; light() pastel masih tipis buat judul besar.
    static int paper(int color){
        return lerp(color,0xFFFFFFFF,0.85f);
    }
    static int lerp(int a,int b,float t){
        t=Math.max(0f,Math.min(1f,t));
        return Color.rgb(
            Math.round(Color.red(a)+(Color.red(b)-Color.red(a))*t),
            Math.round(Color.green(a)+(Color.green(b)-Color.green(a))*t),
            Math.round(Color.blue(a)+(Color.blue(b)-Color.blue(a))*t));
    }
}
