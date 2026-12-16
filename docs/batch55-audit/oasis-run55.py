# Runner sesi 1: jalankan state55.py + ram55.py <pid>, gabung ke run55.txt
# Dipakai via schtasks /IT. Argumen: pid oasis (atau 0 = cari dari tasklist).
import os, subprocess, sys, time
PY = r"C:\Users\Pongo\AppData\Local\Programs\Python\Python312\pythonw.exe"
D = os.path.join(os.environ["TEMP"], "oasis-audit55")
out = os.path.join(D, "run55.txt")
lines = ["RUN " + time.strftime("%Y-%m-%d %H:%M:%S")]
for script, args in [("oasis-state55.py", []), ("oasis-ram55.py", [sys.argv[1] if len(sys.argv) > 1 else "19908"])]:
    try:
        r = subprocess.run([PY, os.path.join(D, script)] + args,
                           capture_output=True, text=True, timeout=60)
        lines.append(f"--- {script} rc={r.returncode} ---")
        lines.append((r.stdout or "") + (r.stderr or ""))
    except Exception as e:
        lines.append(f"--- {script} ERR {e!r} ---")
with open(out, "w", encoding="utf-8") as f:
    f.write("\n".join(lines))
print("saved run55.txt")
