# Urutan aksi Oasis 0.1.54 (pythonw sesi 1) + screenshot PrintWindow
# pakai: pythonw.exe C:\Users\Pongo\oasis-seq54.py <mode> <args...> <out.bmp>
#   shot
#   click x y
#   rclick x y
#   drag x0 y0 x1 y1
#   wheel sx sy delta times      (WM_MOUSEWHEEL, screen coords)
#   hwheel sx sy delta times     (WM_MOUSEHWHEEL, screen coords)
#   dblclick x y
import ctypes, sys, time
from ctypes import wintypes
u32 = ctypes.windll.user32; g32 = ctypes.windll.gdi32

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
WM_RBUTTONDOWN, WM_RBUTTONUP = 0x0204, 0x0205
WM_MOUSEWHEEL, WM_MOUSEHWHEEL = 0x020A, 0x020E

mode = sys.argv[1]
hwnd = find_oasis()
if not hwnd:
    print("NO-WINDOW"); sys.exit(1)
if u32.IsIconic(hwnd):
    u32.ShowWindow(hwnd, 9); time.sleep(0.5)
time.sleep(1.0)
r = wintypes.RECT()
u32.GetWindowRect(hwnd, ctypes.byref(r))
print(f"WINDOW rect=({r.left},{r.top},{r.right},{r.bottom}) {r.right-r.left}x{r.bottom-r.top}")

def click(x, y):
    u32.PostMessageW(hwnd, WM_LBUTTONDOWN, 1, lp(x, y)); time.sleep(0.08)
    u32.PostMessageW(hwnd, WM_LBUTTONUP, 0, lp(x, y)); print(f"CLICKED ({x},{y})")

def rclick(x, y):
    u32.PostMessageW(hwnd, WM_RBUTTONDOWN, 0, lp(x, y)); time.sleep(0.08)
    u32.PostMessageW(hwnd, WM_RBUTTONUP, 0, lp(x, y)); print(f"RCLICKED ({x},{y})")

def drag(x0, y0, x1, y1):
    u32.PostMessageW(hwnd, WM_LBUTTONDOWN, 1, lp(x0, y0)); time.sleep(0.1)
    for i in range(1, 13):
        x = x0 + (x1 - x0) * i // 12; y = y0 + (y1 - y0) * i // 12
        u32.PostMessageW(hwnd, WM_MOUSEMOVE, 1, lp(x, y)); time.sleep(0.03)
    u32.PostMessageW(hwnd, WM_LBUTTONUP, 0, lp(x1, y1)); print(f"DRAGGED ({x0},{y0})->({x1},{y1})")

def wheel(sx, sy, delta, times, msg):
    cx, cy = sx - r.left, sy - r.top
    u32.PostMessageW(hwnd, WM_MOUSEMOVE, 0, lp(cx, cy)); time.sleep(0.2)
    for _ in range(times):
        u32.PostMessageW(hwnd, msg, ((delta & 0xFFFF) << 16), (sy << 16) | (sx & 0xFFFF))
        time.sleep(0.15)
    print(f"WHEEL screen=({sx},{sy}) delta={delta} x{times} msg={hex(msg)}")

if mode == "shot":
    out = sys.argv[2]
elif mode == "click":
    click(int(sys.argv[2]), int(sys.argv[3])); out = sys.argv[4]
elif mode == "rclick":
    rclick(int(sys.argv[2]), int(sys.argv[3])); out = sys.argv[4]
elif mode == "drag":
    drag(int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5])); out = sys.argv[6]
elif mode == "wheel":
    wheel(int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5]), WM_MOUSEWHEEL); out = sys.argv[6]
elif mode == "hwheel":
    wheel(int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5]), WM_MOUSEHWHEEL); out = sys.argv[6]
elif mode == "dblclick":
    click(int(sys.argv[2]), int(sys.argv[3])); time.sleep(0.15)
    click(int(sys.argv[2]), int(sys.argv[3])); out = sys.argv[4]
else:
    print("BAD-MODE"); sys.exit(1)

time.sleep(1.5)
u32.GetWindowRect(hwnd, ctypes.byref(r))
w, h = r.right - r.left, r.bottom - r.top
hdc = u32.GetWindowDC(hwnd)
mem = g32.CreateCompatibleDC(hdc)
bmp = g32.CreateCompatibleBitmap(hdc, w, h)
g32.SelectObject(mem, bmp)
ok = u32.PrintWindow(hwnd, mem, 2)
print("PrintWindow:", ok)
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
print("SAVED", out, w, h)
g32.DeleteObject(bmp); g32.DeleteDC(mem); u32.ReleaseDC(hwnd, hdc)
