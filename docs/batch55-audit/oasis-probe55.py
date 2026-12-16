# Probe jendela: enumerasi semua top-level window (judul, class, pid, rect).
# Jalan via pythonw sesi 1 (schtasks /IT). Tulis %TEMP%\oasis-audit55\probe55.txt
import ctypes, os, time
from ctypes import wintypes
u32 = ctypes.windll.user32
outdir = os.path.join(os.environ["TEMP"], "oasis-audit55")
os.makedirs(outdir, exist_ok=True)
lines = ["TIME " + time.strftime("%Y-%m-%d %H:%M:%S")]
lines.append(f"FindWindowW(Oasis)={u32.FindWindowW(None, 'Oasis')}")
fg = u32.GetForegroundWindow()
ln = u32.GetWindowTextLengthW(fg)
b = ctypes.create_unicode_buffer(ln + 1)
u32.GetWindowTextW(fg, b, ln + 1)
lines.append(f"FOREGROUND hwnd={fg} title={b.value!r}")
rows = []
def cb(h, _):
    ln2 = u32.GetWindowTextLengthW(h)
    title = ""
    if ln2:
        bb = ctypes.create_unicode_buffer(ln2 + 1)
        u32.GetWindowTextW(h, bb, ln2 + 1)
        title = bb.value
    cls = ctypes.create_unicode_buffer(256)
    u32.GetClassNameW(h, cls, 256)
    pid = wintypes.DWORD()
    u32.GetWindowThreadProcessId(h, ctypes.byref(pid))
    r = wintypes.RECT()
    u32.GetWindowRect(h, ctypes.byref(r))
    vis = u32.IsWindowVisible(h)
    if title or cls.value:
        rows.append(f"hwnd={h} pid={pid.value} vis={vis} class={cls.value!r} rect=({r.left},{r.top},{r.right},{r.bottom}) title={title!r}")
    return True
u32.EnumWindows(ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)(cb), 0)
lines.append(f"WINDOWS {len(rows)}")
lines.extend(rows)
with open(os.path.join(outdir, "probe55.txt"), "w", encoding="utf-8") as f:
    f.write("\n".join(lines) + "\n")
print("\n".join(lines[:6]))
print(f"... total {len(rows)} windows, saved probe55.txt")
