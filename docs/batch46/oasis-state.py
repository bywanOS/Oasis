# Cek state window Oasis (tanpa klik), tulis hasil ke file teks
import ctypes, sys
from ctypes import wintypes
u32 = ctypes.windll.user32
hwnd = u32.FindWindowW(None, "Oasis")
out = sys.argv[1]
lines = []
lines.append("hwnd=%d" % (hwnd or 0))
if hwnd:
    lines.append("IsWindowVisible=%s" % bool(u32.IsWindowVisible(hwnd)))
    lines.append("IsIconic=%s" % bool(u32.IsIconic(hwnd)))
    lines.append("IsZoomed=%s" % bool(u32.IsZoomed(hwnd)))
    r = wintypes.RECT()
    u32.GetWindowRect(hwnd, ctypes.byref(r))
    lines.append("rect=(%d,%d,%d,%d) %dx%d" % (r.left, r.top, r.right, r.bottom, r.right-r.left, r.bottom-r.top))
    ln = u32.GetWindowTextLengthW(hwnd)
    b = ctypes.create_unicode_buffer(ln + 1)
    u32.GetWindowTextW(hwnd, b, ln + 1)
    lines.append("title=%r" % b.value)
    # hitung juga window kelas OasisTrayFlyout
    fw = u32.FindWindowW("OasisTrayFlyout", None)
    lines.append("flyout_hwnd=%d" % (fw or 0))
    if fw:
        lines.append("flyout_visible=%s" % bool(u32.IsWindowVisible(fw)))
        r2 = wintypes.RECT()
        u32.GetWindowRect(fw, ctypes.byref(r2))
        lines.append("flyout_rect=(%d,%d,%d,%d)" % (r2.left, r2.top, r2.right, r2.bottom))
with open(out, "w") as f:
    f.write("\n".join(lines) + "\n")
print("\n".join(lines))
