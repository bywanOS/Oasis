# Tampilkan window Oasis TANPA aktivasi/fokus (SW_SHOWNA) lalu screenshot.
# Jalan via pythonw sesi 1. Tulis log ke show55.txt + shot55-shown.bmp
import ctypes, os, sys, time
from ctypes import wintypes
u32 = ctypes.windll.user32; g32 = ctypes.windll.gdi32
outdir = os.path.join(os.environ["TEMP"], "oasis-audit55")
def find_oasis():
    h = u32.FindWindowW("OasisWindow", None)
    if h: return h
    found = []
    def cb(hh, _):
        ln = u32.GetWindowTextLengthW(hh)
        if ln:
            b = ctypes.create_unicode_buffer(ln + 1)
            u32.GetWindowTextW(hh, b, ln + 1)
            if "Oasis" in b.value: found.append(hh)
        return True
    u32.EnumWindows(ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)(cb), 0)
    return found[0] if found else 0
hwnd = find_oasis()
lines = ["TIME " + time.strftime("%Y-%m-%d %H:%M:%S"), f"HWND {hwnd}"]
if not hwnd:
    open(os.path.join(outdir, "show55.txt"), "w").write("\n".join(lines + ["NO-WINDOW"]))
    sys.exit(1)
lines.append(f"BEFORE visible={u32.IsWindowVisible(hwnd)} iconic={u32.IsIconic(hwnd)}")
u32.ShowWindow(hwnd, 8)  # SW_SHOWNA: tampil tanpa aktivasi/fokus
time.sleep(1.0)
lines.append(f"AFTER visible={u32.IsWindowVisible(hwnd)} iconic={u32.IsIconic(hwnd)} fg={u32.GetForegroundWindow()}")
r = wintypes.RECT(); u32.GetWindowRect(hwnd, ctypes.byref(r))
lines.append(f"RECT ({r.left},{r.top},{r.right},{r.bottom}) {r.right-r.left}x{r.bottom-r.top}")
# screenshot PrintWindow
w, h = r.right - r.left, r.bottom - r.top
hdc = u32.GetWindowDC(hwnd)
mem = g32.CreateCompatibleDC(hdc)
bmp = g32.CreateCompatibleBitmap(hdc, w, h)
g32.SelectObject(mem, bmp)
ok = u32.PrintWindow(hwnd, mem, 2)
class BIH(ctypes.Structure):
    _fields_ = [("biSize", wintypes.DWORD), ("biWidth", wintypes.LONG), ("biHeight", wintypes.LONG), ("biPlanes", wintypes.WORD), ("biBitCount", wintypes.WORD), ("biCompression", wintypes.DWORD), ("biSizeImage", wintypes.DWORD), ("biXPelsPerMeter", wintypes.LONG), ("biYPelsPerMeter", wintypes.LONG), ("biClrUsed", wintypes.DWORD), ("biClrImportant", wintypes.DWORD)]
hdr = BIH(ctypes.sizeof(BIH), w, -h, 1, 32, 0, 0, 0, 0, 0, 0)
buf = ctypes.create_string_buffer(w * h * 4)
g32.GetDIBits(mem, bmp, 0, h, buf, ctypes.byref(hdr), 0)
bfh = b"BM" + (54 + len(buf)).to_bytes(4, "little") + b"\x00\x00\x00\x00" + (54).to_bytes(4, "little")
out = os.path.join(outdir, "shot55-shown.bmp")
with open(out, "wb") as f: f.write(bfh + bytes(hdr) + buf.raw)
lines.append(f"PrintWindow={ok} SAVED {out}")
g32.DeleteObject(bmp); g32.DeleteDC(mem); u32.ReleaseDC(hwnd, hdc)
open(os.path.join(outdir, "show55.txt"), "w", encoding="utf-8").write("\n".join(lines) + "\n")
print("\n".join(lines))
