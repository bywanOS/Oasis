# Read clipboard text via pythonw, write to file (no screen disturbance)
# usage: pythonw oasis-clip55.py <outfile>
import ctypes, sys
u32 = ctypes.windll.user32; k32 = ctypes.windll.kernel32
CF_UNICODETEXT = 13
out = sys.argv[1]
ok = u32.OpenClipboard(0)
if not ok:
    open(out, "w", encoding="utf-8").write("CLIPBOARD OPEN FAILED\n"); print("OPEN FAILED"); sys.exit(1)
h = u32.GetClipboardData(CF_UNICODETEXT)
if not h:
    open(out, "w", encoding="utf-8").write("CLIPBOARD EMPTY\n"); print("EMPTY"); u32.CloseClipboard(); sys.exit(0)
p = k32.GlobalLock(h)
txt = ctypes.wstring_at(p)
k32.GlobalUnlock(h)
u32.CloseClipboard()
open(out, "w", encoding="utf-8").write(txt)
print(f"CLIP len={len(txt)} head={txt[:120]!r}")
