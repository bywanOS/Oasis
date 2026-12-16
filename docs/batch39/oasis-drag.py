# Drag pembatas via PostMessage (mouse down, move steps, up) - tanpa cursor fisik
import ctypes, sys, time
from ctypes import wintypes
u32 = ctypes.windll.user32
x0, y0, x1, y1 = int(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
hwnd = u32.FindWindowW(None, "Oasis")
if not hwnd:
    print("NO-WINDOW"); sys.exit(1)
def lp(x, y): return (y << 16) | (x & 0xFFFF)
WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_LBUTTONUP = 0x0201, 0x0200, 0x0202
u32.PostMessageW(hwnd, WM_LBUTTONDOWN, 1, lp(x0, y0))
time.sleep(0.1)
steps = 12
for i in range(1, steps + 1):
    x = x0 + (x1 - x0) * i // steps
    y = y0 + (y1 - y0) * i // steps
    u32.PostMessageW(hwnd, WM_MOUSEMOVE, 1, lp(x, y))
    time.sleep(0.03)
u32.PostMessageW(hwnd, WM_LBUTTONUP, 0, lp(x1, y1))
print(f"DRAGGED ({x0},{y0})->({x1},{y1})")
