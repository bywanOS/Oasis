# Screen recording Oasis (PrintWindow frames -> JPEG) + aksi live, pythonw sesi 1
# Output: C:\Users\Pongo\rec50\fNNNN.jpg (656x400, q72, ~7fps, 45 dtk) + C:\Users\Pongo\rec50.log
import ctypes, os, sys, time
from ctypes import wintypes
u32 = ctypes.windll.user32; g32 = ctypes.windll.gdi32
from PIL import Image
LOG = open("C:\\Users\\Pongo\\rec50.log", "w", buffering=1)
def L(s):
    LOG.write("%.1f %s\n" % (time.time() - T0, s)); print(s)
T0 = time.time()
OUTDIR = "C:\\Users\\Pongo\\rec50"
os.makedirs(OUTDIR, exist_ok=True)
def find_main():
    found = []
    def cb(h, _):
        cls = ctypes.create_unicode_buffer(64)
        u32.GetClassNameW(h, cls, 64)
        if cls.value == "OasisWindow":
            found.append(h)
            return True
        ln = u32.GetWindowTextLengthW(h)
        if ln:
            b = ctypes.create_unicode_buffer(ln + 1)
            u32.GetWindowTextW(h, b, ln + 1)
            if b.value.startswith("Oasis \u2014"):
                found.append(h)
        return True
    u32.EnumWindows(ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)(cb), 0)
    return found[0] if found else 0
HWND = find_main()
if not HWND:
    L("NO-WINDOW"); sys.exit(1)
L("hwnd=%d" % HWND)
if u32.IsIconic(HWND):
    u32.ShowWindow(HWND, 9); time.sleep(0.5)
def lp(x, y): return (y << 16) | (x & 0xFFFF)
WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_LBUTTONUP = 0x0201, 0x0200, 0x0202
def click(x, y, tag):
    u32.PostMessageW(HWND, WM_LBUTTONDOWN, 1, lp(x, y))
    time.sleep(0.08)
    u32.PostMessageW(HWND, WM_LBUTTONUP, 0, lp(x, y))
    L("CLICK %s (%d,%d)" % (tag, x, y))
def drag(x0, y0, x1, y1, tag):
    u32.PostMessageW(HWND, WM_LBUTTONDOWN, 1, lp(x0, y0))
    time.sleep(0.1)
    for i in range(1, 13):
        x = x0 + (x1 - x0) * i // 12
        y = y0 + (y1 - y0) * i // 12
        u32.PostMessageW(HWND, WM_MOUSEMOVE, 1, lp(x, y))
        time.sleep(0.03)
    u32.PostMessageW(HWND, WM_LBUTTONUP, 0, lp(x1, y1))
    L("DRAG %s (%d,%d)->(%d,%d)" % (tag, x0, y0, x1, y1))
def shot(i):
    r = wintypes.RECT()
    u32.GetWindowRect(HWND, ctypes.byref(r))
    w, h = r.right - r.left, r.bottom - r.top
    hdc = u32.GetWindowDC(HWND)
    mem = g32.CreateCompatibleDC(hdc)
    bmp = g32.CreateCompatibleBitmap(hdc, w, h)
    g32.SelectObject(mem, bmp)
    u32.PrintWindow(HWND, mem, 2)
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
    img = Image.frombytes("RGBA", (w, h), buf.raw).convert("RGB")
    img = img.resize((656, 400), Image.LANCZOS)
    img.save("%s\\f%04d.jpg" % (OUTDIR, i), quality=72)
    g32.DeleteObject(bmp); g32.DeleteDC(mem); u32.ReleaseDC(HWND, hdc)
# jadwal aksi (detik sejak mulai)
PLAN = [
    (3.0, "click", (645, 754, "pause")),
    (6.0, "click", (645, 754, "play")),
    (9.0, "drag", (400, 776, 850, 776, "seek")),
    (13.0, "click", (95, 355, "liked")),
    (16.0, "click", (795, 75, "dropdown")),
    (19.0, "click", (775, 157, "list")),
    (22.0, "click", (795, 75, "dropdown2")),
    (24.0, "click", (775, 205, "card")),
    (27.0, "click", (95, 75, "home")),
    (30.0, "drag", (410, 550, 250, 550, "slide-card")),
    (33.0, "drag", (250, 550, 410, 550, "slide-back")),
    (36.0, "click", (1273, 69, "np-hide")),
    (39.0, "click", (1295, 410, "np-show")),
]
DUR = 45.0
INTERVAL = 0.14
i = 0
start = time.time()
next_t = start
pi = 0
while True:
    now = time.time()
    el = now - start
    if el >= DUR:
        break
    while pi < len(PLAN) and el >= PLAN[pi][0]:
        _, kind, args = PLAN[pi]
        if kind == "click":
            click(*args)
        else:
            drag(*args)
        pi += 1
    if now >= next_t:
        try:
            shot(i)
        except Exception as e:
            L("SHOT-FAIL %d %s" % (i, e))
        i += 1
        next_t = now + INTERVAL
    time.sleep(0.01)
L("DONE frames=%d actions=%d/%d" % (i, pi, len(PLAN)))
LOG.close()
