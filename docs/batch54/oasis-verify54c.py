# Verifikasi Oasis 0.1.54 sesi 1 (pythonw) ronde 3:
# 1) resume play (apakah seek-klik tadi bikin pause?) 2) seek-klik ulang (600,778)
# 3) hide NP di koordinat benar (1265,69) 4) show NP via tab tepi (1298,410)
# output: resume54.bmp, resume54b.bmp, seek54b.bmp, nphide54b.bmp, npshow54b.bmp + oasis-verify54c.log
import ctypes, sys, time
from ctypes import wintypes
u32 = ctypes.windll.user32; g32 = ctypes.windll.gdi32
LOG = open("C:\\Users\\Pongo\\oasis-verify54c.log", "w", buffering=1)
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

hwnd = find_oasis()
if not hwnd:
    L("NO-WINDOW"); sys.exit(1)
if u32.IsIconic(hwnd):
    u32.ShowWindow(hwnd, 9); time.sleep(0.5)
r = wintypes.RECT()
u32.GetWindowRect(hwnd, ctypes.byref(r))
L("WINDOW rect=(%d,%d,%d,%d) %dx%d" % (r.left, r.top, r.right, r.bottom, r.right-r.left, r.bottom-r.top))
time.sleep(1.0)

def click(x, y, tag, wait=1.2):
    u32.PostMessageW(hwnd, WM_LBUTTONDOWN, 1, lp(x, y)); time.sleep(0.08)
    u32.PostMessageW(hwnd, WM_LBUTTONUP, 0, lp(x, y))
    L("CLICK %s (%d,%d)" % (tag, x, y))
    time.sleep(wait)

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

# 1) resume: klik tombol play (655,740)
click(655, 740, "resume-play")
time.sleep(3.0)
shot("C:\\Users\\Pongo\\resume54.bmp")
# 2) seek-klik ulang di (600,778): ekspektasi posisi ~2:33 dari 6:14
click(600, 778, "seek-click-2")
shot("C:\\Users\\Pongo\\seek54b.bmp")
# kalau pause lagi, nyalakan lagi biar lagu jalan buat Mr Wan
time.sleep(1.0)
shot("C:\\Users\\Pongo\\seek54b-2.bmp")
# 3) hide NP di (1265,69)
click(1265, 69, "np-hide-2")
shot("C:\\Users\\Pongo\\nphide54b.bmp")
# 4) show NP via tab tepi kanan (1298,410)
click(1298, 410, "np-show-2")
shot("C:\\Users\\Pongo\\npshow54b.bmp")
L("DONE")
LOG.close()
