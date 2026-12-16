# State snapshot: idle time, foreground window, Oasis PID/start, window rect, settings.json
# Run via pythonw sesi 1 (schtasks /IT). Writes C:\Users\Pongo\AppData\Local\Temp\oasis-audit55\state55.txt
import ctypes, json, os, time
from ctypes import wintypes
u32 = ctypes.windll.user32; k32 = ctypes.windll.kernel32
outdir = os.path.join(os.environ["TEMP"], "oasis-audit55")
os.makedirs(outdir, exist_ok=True)
lines = []
lines.append("TIME " + time.strftime("%Y-%m-%d %H:%M:%S"))
class LASTINPUTINFO(ctypes.Structure):
    _fields_ = [("cbSize", wintypes.UINT), ("dwTime", wintypes.DWORD)]
lii = LASTINPUTINFO(ctypes.sizeof(LASTINPUTINFO))
u32.GetLastInputInfo(ctypes.byref(lii))
idle_ms = (k32.GetTickCount() - lii.dwTime) & 0xFFFFFFFF
lines.append(f"IDLE_MS {idle_ms} IDLE_S {idle_ms/1000:.1f}")
fg = u32.GetForegroundWindow()
ln = u32.GetWindowTextLengthW(fg)
b = ctypes.create_unicode_buffer(ln + 1)
u32.GetWindowTextW(fg, b, ln + 1)
lines.append(f"FOREGROUND hwnd={fg} title={b.value!r}")
# Oasis window
hwnd = u32.FindWindowW("OasisWindow", None) or u32.FindWindowW(None, "Oasis \u2014 Open Audio Streaming & Internal Songs")
lines.append(f"OASIS_HWND {hwnd}")
if hwnd:
    r = wintypes.RECT(); u32.GetWindowRect(hwnd, ctypes.byref(r))
    lines.append(f"OASIS_RECT ({r.left},{r.top},{r.right},{r.bottom}) {r.right-r.left}x{r.bottom-r.top} iconic={u32.IsIconic(hwnd)} visible={u32.IsWindowVisible(hwnd)} style={u32.GetWindowLongW(hwnd, -16):#x}")
    pid = wintypes.DWORD(); u32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
    lines.append(f"OASIS_PID {pid.value}")
# settings.json
sp = os.path.join(os.environ.get("APPDATA", ""), "Oasis", "settings.json")
try:
    with open(sp, encoding="utf-8") as f: s = json.load(f)
    lines.append("SETTINGS window=" + json.dumps(s.get("window")) + " shuffle=" + str(s.get("shuffle")) + " repeat=" + str(s.get("repeat")))
    q = s.get("queue") or s.get("Queue") or []
    lines.append(f"SETTINGS queue_len={len(q) if isinstance(q, list) else q}")
    lines.append("SETTINGS keys=" + ",".join(sorted(s.keys())))
except Exception as e:
    lines.append(f"SETTINGS ERR {e!r}")
# exe hash + version info
import hashlib
exe = r"E:\01. TITIPAN ALWAN\Oasis\Oasis.exe"
try:
    h = hashlib.sha256()
    with open(exe, "rb") as f:
        for ch in iter(lambda: f.read(1 << 20), b""): h.update(ch)
    lines.append(f"EXE sha256={h.hexdigest()} size={os.path.getsize(exe)} mtime={time.strftime('%Y-%m-%d %H:%M:%S', time.localtime(os.path.getmtime(exe)))}")
except Exception as e:
    lines.append(f"EXE ERR {e!r}")
with open(os.path.join(outdir, "state55.txt"), "w", encoding="utf-8") as f:
    f.write("\n".join(lines) + "\n")
print("\n".join(lines))
