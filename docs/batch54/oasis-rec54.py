# Screen recording Oasis 0.1.54 sesi 1 (pythonw) v3: thread capture (frame TETAP jalan saat drag)
# PrintWindow frames BGRA -> ffmpeg stdin -> rec54.mp4 (656x400, 7fps, 40 dtk)
# TANPA PIL. Output: C:\Users\Pongo\rec54.mp4 + C:\Users\Pongo\rec54.log
# Rencana: Home -> slide lambat strip (ScrollCraft) -> mode cycle 4x -> buka Queue -> hide/show panel NP
import ctypes, os, subprocess, sys, threading, time
from ctypes import wintypes
u32 = ctypes.windll.user32; g32 = ctypes.windll.gdi32
LOG = open("C:\\Users\\Pongo\\rec54.log", "w", buffering=1)
def L(s):
    LOG.write("%.1f %s\n" % (time.time() - T0, s)); print(s)
T0 = time.time()
FFMPEG = "C:\\Users\\Pongo\\AppData\\Local\\Microsoft\\WinGet\\Links\\ffmpeg.exe"
OUTMP4 = "C:\\Users\\Pongo\\rec54.mp4"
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
r0 = wintypes.RECT()
u32.GetWindowRect(HWND, ctypes.byref(r0))
W, H = r0.right - r0.left, r0.bottom - r0.top
L("WINDOW %dx%d" % (W, H))
def lp(x, y): return (y << 16) | (x & 0xFFFF)
WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_LBUTTONUP = 0x0201, 0x0200, 0x0202
def click(x, y, tag):
    u32.PostMessageW(HWND, WM_LBUTTONDOWN, 1, lp(x, y))
    time.sleep(0.08)
    u32.PostMessageW(HWND, WM_LBUTTONUP, 0, lp(x, y))
    L("CLICK %s (%d,%d)" % (tag, x, y))
def drag_slow(x0, y0, x1, y1, tag, steps=24, step_delay=0.1):
    u32.PostMessageW(HWND, WM_LBUTTONDOWN, 1, lp(x0, y0))
    time.sleep(0.1)
    for i in range(1, steps + 1):
        x = x0 + (x1 - x0) * i // steps
        y = y0 + (y1 - y0) * i // steps
        u32.PostMessageW(HWND, WM_MOUSEMOVE, 1, lp(x, y))
        time.sleep(step_delay)
    u32.PostMessageW(HWND, WM_LBUTTONUP, 0, lp(x1, y1))
    L("DRAG-SLOW %s (%d,%d)->(%d,%d)" % (tag, x0, y0, x1, y1))
class BIH(ctypes.Structure):
    _fields_ = [("biSize", wintypes.DWORD), ("biWidth", wintypes.LONG),
                ("biHeight", wintypes.LONG), ("biPlanes", wintypes.WORD),
                ("biBitCount", wintypes.WORD), ("biCompression", wintypes.DWORD),
                ("biSizeImage", wintypes.DWORD), ("biXPelsPerMeter", wintypes.LONG),
                ("biYPelsPerMeter", wintypes.LONG), ("biClrUsed", wintypes.DWORD),
                ("biClrImportant", wintypes.DWORD)]
def grab_frame():
    rr = wintypes.RECT()
    u32.GetWindowRect(HWND, ctypes.byref(rr))
    w, h = rr.right - rr.left, rr.bottom - rr.top
    if (w, h) != (W, H):
        return None
    hdc = u32.GetWindowDC(HWND)
    mem = g32.CreateCompatibleDC(hdc)
    bmp = g32.CreateCompatibleBitmap(hdc, w, h)
    g32.SelectObject(mem, bmp)
    u32.PrintWindow(HWND, mem, 2)
    hdr = BIH(ctypes.sizeof(BIH), w, -h, 1, 32, 0, 0, 0, 0, 0, 0)
    buf = ctypes.create_string_buffer(w * h * 4)
    g32.GetDIBits(mem, bmp, 0, h, buf, ctypes.byref(hdr), 0)
    g32.DeleteObject(bmp); g32.DeleteDC(mem); u32.ReleaseDC(HWND, hdc)
    return buf.raw
si = subprocess.STARTUPINFO()
si.dwFlags = subprocess.STARTF_USESHOWWINDOW
si.wShowWindow = 0
ff = subprocess.Popen(
    [FFMPEG, "-y", "-f", "rawvideo", "-pix_fmt", "bgra", "-s", "%dx%d" % (W, H),
     "-r", "7", "-i", "-", "-vf", "scale=656:400", "-c:v", "libx264",
     "-pix_fmt", "yuv420p", "-crf", "23", "-preset", "veryfast", OUTMP4],
    stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    startupinfo=si, creationflags=0x08000000)
L("ffmpeg started pid=%d" % ff.pid)
stop_flag = threading.Event()
frames = [0]
def capture_loop():
    while not stop_flag.is_set():
        t = time.time()
        try:
            raw = grab_frame()
            if raw is not None:
                ff.stdin.write(raw)
                frames[0] += 1
        except Exception as e:
            L("FRAME-FAIL %s" % e)
        dt = 0.143 - (time.time() - t)
        if dt > 0:
            time.sleep(dt)
cap = threading.Thread(target=capture_loop, daemon=True)
cap.start()
PLAN = [
    (2.0, "click", (75, 75, "home")),
    (5.0, "dragslow", (700, 560, 450, 560, "slide-grid")),
    (9.0, "dragslow", (450, 560, 700, 560, "slide-grid-back")),
    (13.0, "click", (767, 740, "mode-1")),
    (16.0, "click", (767, 740, "mode-2")),
    (19.0, "click", (767, 740, "mode-3")),
    (22.0, "click", (767, 740, "mode-4")),
    (25.0, "click", (1225, 477, "open-queue")),
    (29.0, "click", (1265, 69, "np-hide")),
    (33.0, "click", (1298, 410, "np-show")),
]
DUR = 40.0
start = time.time()
pi = 0
try:
    while True:
        el = time.time() - start
        if el >= DUR:
            break
        while pi < len(PLAN) and el >= PLAN[pi][0]:
            _, kind, args = PLAN[pi]
            if kind == "click":
                click(*args)
            else:
                drag_slow(*args)
            pi += 1
        time.sleep(0.02)
finally:
    stop_flag.set()
    cap.join(timeout=5)
    try:
        ff.stdin.close()
    except Exception:
        pass
    ff.wait(timeout=30)
L("DONE frames=%d actions=%d/%d ffmpeg_rc=%s" % (frames[0], pi, len(PLAN), ff.returncode))
LOG.close()
