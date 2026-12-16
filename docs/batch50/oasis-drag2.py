# Drag lambat + screenshot, pythonw sesi 1
# pakai: pythonw.exe oasis-drag2.py <x0> <y0> <x1> <y1> <steps> <delay_ms> <out.bmp>
import ctypes, sys, time
from ctypes import wintypes
u32 = ctypes.windll.user32; g32 = ctypes.windll.gdi32
def find_oasis():
    hwnd = u32.FindWindowW(None, "Oasis")
    if hwnd: return hwnd
    found = []
    def cb(h, _):
        ln = u32.GetWindowTextLengthW(h)
        if ln:
            b = ctypes.create_unicode_buffer(ln + 1)
            u32.GetWindowTextW(h, b, ln + 1)
            if "Oasis" in b.value: found.append(h)
        return True
    u32.EnumWindows(ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)(cb), 0)
    return found[0] if found else 0
x0, y0, x1, y1, steps, delay, out = int(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5]), int(sys.argv[6]), sys.argv[7]
hwnd = find_oasis()
if not hwnd:
    print("NO-WINDOW"); sys.exit(1)
if u32.IsIconic(hwnd):
    u32.ShowWindow(hwnd, 9); time.sleep(0.5)
def lp(x, y): return (y << 16) | (x & 0xFFFF)
WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_LBUTTONUP = 0x0201, 0x0200, 0x0202
u32.PostMessageW(hwnd, WM_LBUTTONDOWN, 1, lp(x0, y0))
time.sleep(delay / 1000.0)
for i in range(1, steps + 1):
    x = x0 + (x1 - x0) * i // steps
    y = y0 + (y1 - y0) * i // steps
    u32.PostMessageW(hwnd, WM_MOUSEMOVE, 1, lp(x, y))
    time.sleep(delay / 1000.0)
u32.PostMessageW(hwnd, WM_LBUTTONUP, 0, lp(x1, y1))
print(f"DRAGGED2 ({x0},{y0})->({x1},{y1}) steps={steps} delay={delay}ms")
time.sleep(1.5)
r = wintypes.RECT()
u32.GetWindowRect(hwnd, ctypes.byref(r))
w, h = r.right - r.left, r.bottom - r.top
hdc = u32.GetWindowDC(hwnd)
mem = g32.CreateCompatibleDC(hdc)
bmp = g32.CreateCompatibleBitmap(hdc, w, h)
g32.SelectObject(mem, bmp)
u32.PrintWindow(hwnd, mem, 2)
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
with open(out, "wb") as f: f.write(bfh + bytes(hdr) + buf.raw)
print("SAVED", out, w, h)
g32.DeleteObject(bmp); g32.DeleteDC(mem); u32.ReleaseDC(hwnd, hdc)
