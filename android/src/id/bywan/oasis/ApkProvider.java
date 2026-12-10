package id.bywan.oasis;
import android.content.*; import android.database.*; import android.net.*; import android.os.*;
import java.io.*;
public class ApkProvider extends ContentProvider {
    public boolean onCreate(){ return true; }
    public Cursor query(Uri u,String[] p,String s,String[] a,String o){ return null; }
    public String getType(Uri u){ return "application/vnd.android.package-archive"; }
    public Uri insert(Uri u,ContentValues v){ return null; }
    public int delete(Uri u,String s,String[] a){ return 0; }
    public int update(Uri u,ContentValues v,String s,String[] a){ return 0; }
    public ParcelFileDescriptor openFile(Uri u,String mode) throws FileNotFoundException {
        File f=new File(getContext().getCacheDir(),"Oasis-update.apk");
        return ParcelFileDescriptor.open(f,ParcelFileDescriptor.MODE_READ_ONLY);
    }
}
