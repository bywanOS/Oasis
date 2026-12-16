# Cari toolbar tray: jalanin semua turunan Shell_TrayWnd, tulis kelas + rect.
import ctypes
from ctypes import wintypes
u32 = ctypes.windll.user32
out = open(r"C:\Users\Pongo\oasis-trayfind.txt", "w", buffering=1)
def L(s):
    out.write(str(s) + "\n"); print(s)
def walk(h, depth):
    cls = ctypes.create_unicode_buffer(64)
    u32.GetClassNameW(h, cls, 64)
    ln = u32.GetWindowTextLengthW(h)
    b = ctypes.create_unicode_buffer(ln + 1)
    u32.GetWindowTextW(h, b, ln + 1)
    r = wintypes.RECT()
    u32.GetWindowRect(h, ctypes.byref(r))
    L("%s hwnd=%d class=%s title=%r rect=(%d,%d,%d,%d) vis=%s" % (
        "  " * depth, h, cls.value, b.value, r.left, r.top, r.right, r.bottom,
        bool(u32.IsWindowVisible(h))))
    if cls.value == "ToolbarWindow32":
        n = u32.SendMessageW(h, 0x0400 + 24, 0, 0)
        L("%s  -> buttons=%d" % ("  " * depth, n))
    ch = u32.GetWindow(h, 5)  # GW_CHILD
    while ch:
        walk(ch, depth + 1)
        ch = u32.GetWindow(ch, 2)  # GW_HWNDNEXT
tray = u32.FindWindowW("Shell_TrayWnd", None)
L("Shell_TrayWnd=%d" % (tray or 0))
if tray:
    walk(tray, 0)
out.close()
print("DONE")
