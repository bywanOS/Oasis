# Screenshot Oasis window via PrintWindow -> C:\Users\ALWAN\oasis-shot39.bmp
import ctypes, sys
from ctypes import wintypes
u32 = ctypes.windll.user32; g32 = ctypes.windll.gdi32
out = sys.argv[1] if len(sys.argv) > 1 else r"C:\Users\ALWAN\oasis-shot39.bmp"
hwnd = u32.FindWindowW(None, "Oasis")
if not hwnd:
    # cari window yang judulnya mengandung Oasis
    found = []
    def cb(h, _):
        ln = u32.GetWindowTextLengthW(h)
        if ln:
            b = ctypes.create_unicode_buffer(ln + 1)
            u32.GetWindowTextW(h, b, ln + 1)
            if "Oasis" in b.value:
                found.append((h, b.value))
        return True
    u32.EnumWindows(ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)(cb), 0)
    if not found:
        print("NO-WINDOW"); sys.exit(1)
    hwnd = found[0][0]
r = wintypes.RECT()
u32.GetWindowRect(hwnd, ctypes.byref(r))
w, h = r.right - r.left, r.bottom - r.top
print(f"WINDOW hwnd={hwnd} rect=({r.left},{r.top},{r.right},{r.bottom}) {w}x{h}")
hdc = u32.GetWindowDC(hwnd)
mem = g32.CreateCompatibleDC(hdc)
bmp = g32.CreateCompatibleBitmap(hdc, w, h)
g32.SelectObject(mem, bmp)
PW_RENDERFULLCONTENT = 2
ok = u32.PrintWindow(hwnd, mem, PW_RENDERFULLCONTENT)
print("PrintWindow:", ok)
# simpan BMP
class BITMAPINFOHEADER(ctypes.Structure):
    _fields_ = [("biSize", wintypes.DWORD), ("biWidth", wintypes.LONG),
                ("biHeight", wintypes.LONG), ("biPlanes", wintypes.WORD),
                ("biBitCount", wintypes.WORD), ("biCompression", wintypes.DWORD),
                ("biSizeImage", wintypes.DWORD), ("biXPelsPerMeter", wintypes.LONG),
                ("biYPelsPerMeter", wintypes.LONG), ("biClrUsed", wintypes.DWORD),
                ("biClrImportant", wintypes.DWORD)]
hdr = BITMAPINFOHEADER(ctypes.sizeof(BITMAPINFOHEADER), w, -h, 1, 32, 0, 0, 0, 0, 0, 0)
buf = ctypes.create_string_buffer(w * h * 4)
g32.GetDIBits(mem, bmp, 0, h, buf, ctypes.byref(hdr), 0)
bfh = b"BM" + (54 + len(buf)).to_bytes(4, "little") + b"\x00\x00\x00\x00" + (54).to_bytes(4, "little")
bih = bytes(hdr)
with open(out, "wb") as f:
    f.write(bfh + bih + buf.raw)
print("SAVED", out, w, h)
g32.DeleteObject(bmp); g32.DeleteDC(mem); u32.ReleaseDC(hwnd, hdc)
