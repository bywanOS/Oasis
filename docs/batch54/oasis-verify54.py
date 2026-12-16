# Verifikasi Oasis 0.1.54 sesi 1 (pythonw): mode cycle 4x + buka antrean + scroll antrean
# pakai: pythonw.exe C:\Users\Pongo\oasis-verify54.py
# output: C:\Users\Pongo\mode54-{1..4}.bmp, queue54.bmp, queue54-scroll.bmp + oasis-verify54.log
import ctypes, sys, time
from ctypes import wintypes
u32 = ctypes.windll.user32; g32 = ctypes.windll.gdi32
LOG = open("C:\\Users\\Pongo\\oasis-verify54.log", "w", buffering=1)
def L(s):
    LOG.write("%.1f %s\n" % (time.time() - T0, s)); print(s)
T0 = time.time()

def find_oasis():
    found = []
    def cb(h, _):
        cls = ctypes.create_unicode_buffer(64)
        u32.GetClassNameW(h, cls, 64)
        if cls.value == "OasisWindow":
            found.append(h); return True
        ln = u32.GetWindowTextLengthW(h)
        if ln:
            b = ctypes.create_unicode_buffer(ln + 1)
            u32.GetWindowTextW(h, b, ln + 1)
            if b.value.startswith("Oasis"):
                found.append(h)
        return True
    u32.EnumWindows(ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)(cb), 0)
    return found[0] if found else 0

def lp(x, y): return (y << 16) | (x & 0xFFFF)
WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_LBUTTONUP = 0x0201, 0x0200, 0x0202
WM_MOUSEWHEEL = 0x020A

hwnd = find_oasis()
if not hwnd:
    L("NO-WINDOW"); sys.exit(1)
if u32.IsIconic(hwnd):
    u32.ShowWindow(hwnd, 9); time.sleep(0.5)
r = wintypes.RECT()
u32.GetWindowRect(hwnd, ctypes.byref(r))
L("WINDOW rect=(%d,%d,%d,%d) %dx%d" % (r.left, r.top, r.right, r.bottom, r.right-r.left, r.bottom-r.top))
time.sleep(1.0)

def click(x, y, tag):
    u32.PostMessageW(hwnd, WM_LBUTTONDOWN, 1, lp(x, y)); time.sleep(0.08)
    u32.PostMessageW(hwnd, WM_LBUTTONUP, 0, lp(x, y))
    L("CLICK %s (%d,%d)" % (tag, x, y))
    time.sleep(1.2)

def shot(out):
    u32.GetWindowRect(hwnd, ctypes.byref(r))
    w, h = r.right - r.left, r.bottom - r.top
    hdc = u32.GetWindowDC(hwnd)
    mem = g32.CreateCompatibleDC(hdc)
    bmp = g32.CreateCompatibleBitmap(hdc, w, h)
    g32.SelectObject(mem, bmp)
    ok = u32.PrintWindow(hwnd, mem, 2)
    class BIH(ctypes.Structure):
        _fields_ = [("biSize", wintypes.DWORD), ("biWidth", wintypes.LONG),
                    ("biHeight", wintypes.LONG), ("biPlanes", wintypes.WORD),
                    ("biBitCount", wintypes.WORD), ("biCompression", wintypes.DWORD),
                    ("biSizeImage", wintypes.DWORD), ("biXPelsPerMeter", wintypes.LONG),
                    ("biYPelsPerMeter", wintypes.LONG), ("biClrUsed", wintypes.DWORD),
                    ("biClrImportant", wintypes.DWORD)]
    hdr = BIH(ctypes.sizeof(BIH), w, -h, 1, 32, 0, 0, 0, 0, 0, 0)
    buf = ctypes.create_string_buffer(w * h * 4)
    g32.GetDIBits(mem, bmp, 0, h, buf, ctypes.byref(hdr), 0)
    bfh = b"BM" + (54 + len(buf)).to_bytes(4, "little") + b"\x00\x00\x00\x00" + (54).to_bytes(4, "little")
    with open(out, "wb") as f:
        f.write(bfh + bytes(hdr) + buf.raw)
    L("SAVED %s PrintWindow=%s" % (out, ok))
    g32.DeleteObject(bmp); g32.DeleteDC(mem); u32.ReleaseDC(hwnd, hdc)

def wheel_client(cx, cy, delta, times):
    sx, sy = r.left + cx, r.top + cy
    u32.PostMessageW(hwnd, WM_MOUSEMOVE, 0, lp(cx, cy)); time.sleep(0.2)
    for _ in range(times):
        u32.PostMessageW(hwnd, WM_MOUSEWHEEL, ((delta & 0xFFFF) << 16), (sy << 16) | (sx & 0xFFFF))
        time.sleep(0.15)
    L("WHEEL client=(%d,%d) delta=%d x%d" % (cx, cy, delta, times))
    time.sleep(1.2)

# (a) mode cycle: sekarang Shuffle -> klik 4x
for i in range(1, 5):
    click(748, 740, "mode-%d" % i)
    shot("C:\\Users\\Pongo\\mode54-%d.bmp" % i)
# (f) buka antrean
click(1225, 477, "open-queue")
shot("C:\\Users\\Pongo\\queue54.bmp")
# scroll antrean ke bawah (panel kanan, client ~1150,600)
wheel_client(1150, 600, -120, 4)
shot("C:\\Users\\Pongo\\queue54-scroll.bmp")
L("DONE")
LOG.close()
