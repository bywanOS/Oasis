# Double-click + screenshot, pythonw sesi 1
# pakai: pythonw.exe oasis-dbl51.py <x> <y> <out.bmp>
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
x, y, out = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
hwnd = find_oasis()
if not hwnd:
    print("NO-WINDOW"); sys.exit(1)
if u32.IsIconic(hwnd):
    u32.ShowWindow(hwnd, 9); time.sleep(0.5)
def lp(x, y): return (y << 16) | (x & 0xFFFF)
WM_LBUTTONDOWN, WM_LBUTTONUP, WM_LBUTTONDBLCLK = 0x0201, 0x0202, 0x0203
u32.PostMessageW(hwnd, WM_LBUTTONDOWN, 1, lp(x, y)); time.sleep(0.08)
u32.PostMessageW(hwnd, WM_LBUTTONUP, 0, lp(x, y)); time.sleep(0.09)
u32.PostMessageW(hwnd, WM_LBUTTONDBLCLK, 1, lp(x, y)); time.sleep(0.08)
u32.PostMessageW(hwnd, WM_LBUTTONUP, 0, lp(x, y))
print(f"DBLCLICKED ({x},{y})")
time.sleep(1.5)
r = wintypes.RECT()
u32.GetWindowRect(hwnd, ctypes.byref(r))
w, h = r.right - r.left, r.bottom - r.top
print(f"WINDOW rect=({r.left},{r.top},{r.right},{r.bottom}) {w}x{h}")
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
