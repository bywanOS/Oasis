# Kirim tombol keyboard (Esc / lainnya) ke window Oasis via PostMessage, lalu screenshot.
# pakai: pythonw oasis-key55.py <VK_HEX> <out.bmp>   (Esc = 0x1B)
import ctypes, os, sys, time
from ctypes import wintypes
u32 = ctypes.windll.user32; g32 = ctypes.windll.gdi32
outdir = os.path.join(os.environ["TEMP"], "oasis-audit55")
WM_KEYDOWN, WM_KEYUP = 0x0100, 0x0101
vk = int(sys.argv[1], 16)
out = sys.argv[2]
hwnd = u32.FindWindowW("OasisWindow", None)
print(f"HWND {hwnd} visible={u32.IsWindowVisible(hwnd)}")
if not hwnd:
    sys.exit(1)
u32.PostMessageW(hwnd, WM_KEYDOWN, vk, 0)
time.sleep(0.08)
u32.PostMessageW(hwnd, WM_KEYUP, vk, 0)
time.sleep(2.0)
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
with open(out, "wb") as f: f.write(bfh + bytes(hdr) + buf.raw)
print(f"KEY {vk:#x} sent, PrintWindow={ok} SAVED {out}")
g32.DeleteObject(bmp); g32.DeleteDC(mem); u32.ReleaseDC(hwnd, hdc)
