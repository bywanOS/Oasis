# Tes klik bertahap: Play#1, Play#2, lalu Penuh — masing-masing 1 klik + screenshot.
# Membedakan "klik pertama dimakan aktivasi" vs "input tidak sampai".
# Log ke test55.txt, screenshot test55-play1.bmp / test55-play2.bmp / test55-penuh.bmp
import ctypes, os, sys, time
from ctypes import wintypes
u32 = ctypes.windll.user32; g32 = ctypes.windll.gdi32
outdir = os.path.join(os.environ["TEMP"], "oasis-audit55")
WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE = 0x0201, 0x0202, 0x0200
def lp(x, y): return (y << 16) | (x & 0xFFFF)
def find_oasis():
    h = u32.FindWindowW("OasisWindow", None)
    return h if h else 0
def shot(hwnd, name):
    r = wintypes.RECT(); u32.GetWindowRect(hwnd, ctypes.byref(r))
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
    with open(os.path.join(outdir, name), "wb") as f: f.write(bfh + bytes(hdr) + buf.raw)
    g32.DeleteObject(bmp); g32.DeleteDC(mem); u32.ReleaseDC(hwnd, hdc)
    return ok
def click(hwnd, x, y):
    u32.PostMessageW(hwnd, WM_MOUSEMOVE, 0, lp(x, y))
    time.sleep(0.15)
    u32.PostMessageW(hwnd, WM_LBUTTONDOWN, 1, lp(x, y))
    time.sleep(0.08)
    u32.PostMessageW(hwnd, WM_LBUTTONUP, 0, lp(x, y))
hwnd = find_oasis()
lines = ["TIME " + time.strftime("%Y-%m-%d %H:%M:%S"), f"HWND {hwnd} visible={u32.IsWindowVisible(hwnd)} fg={u32.GetForegroundWindow()}"]
if not hwnd:
    open(os.path.join(outdir, "test55.txt"), "w").write("\n".join(lines + ["NO-WINDOW"]))
    sys.exit(1)
click(hwnd, 638, 755)  # Play #1
time.sleep(3.0)
lines.append(f"PLAY1 shot PrintWindow={shot(hwnd, 'test55-play1.bmp')} fg={u32.GetForegroundWindow()}")
click(hwnd, 638, 755)  # Play #2
time.sleep(3.0)
lines.append(f"PLAY2 shot PrintWindow={shot(hwnd, 'test55-play2.bmp')} fg={u32.GetForegroundWindow()}")
click(hwnd, 1141, 551)  # Penuh
time.sleep(2.0)
lines.append(f"PENUH shot PrintWindow={shot(hwnd, 'test55-penuh.bmp')} fg={u32.GetForegroundWindow()}")
open(os.path.join(outdir, "test55.txt"), "w", encoding="utf-8").write("\n".join(lines) + "\n")
print("\n".join(lines))
