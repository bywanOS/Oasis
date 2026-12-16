# Klik PostMessage WM_LBUTTONDOWN/UP ke window Oasis (tanpa cursor fisik)
import ctypes, sys
from ctypes import wintypes
u32 = ctypes.windll.user32
x, y = int(sys.argv[1]), int(sys.argv[2])
hwnd = u32.FindWindowW(None, "Oasis")
if not hwnd:
    print("NO-WINDOW"); sys.exit(1)
# pastikan window tidak minimized
if u32.IsIconic(hwnd):
    u32.ShowWindow(hwnd, 9)
l = (y << 16) | (x & 0xFFFF)
WM_LBUTTONDOWN, WM_LBUTTONUP = 0x0201, 0x0202
u32.PostMessageW(hwnd, WM_LBUTTONDOWN, 1, l)
import time; time.sleep(0.08)
u32.PostMessageW(hwnd, WM_LBUTTONUP, 0, l)
print(f"CLICKED ({x},{y}) hwnd={hwnd}")
