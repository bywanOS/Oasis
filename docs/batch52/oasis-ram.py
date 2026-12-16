# RAM Oasis via GetProcessMemoryInfo (pythonw, sesi 1)
import ctypes, sys
from ctypes import wintypes
k32 = ctypes.windll.kernel32; ps = ctypes.windll.psapi
pid = int(sys.argv[1])
class PM(ctypes.Structure):
    _fields_ = [("cb", wintypes.DWORD), ("PageFaultCount", wintypes.DWORD),
                ("PeakWorkingSetSize", ctypes.c_size_t), ("WorkingSetSize", ctypes.c_size_t),
                ("QuotaPeakPagedPoolUsage", ctypes.c_size_t), ("QuotaPagedPoolUsage", ctypes.c_size_t),
                ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t), ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
                ("PagefileUsage", ctypes.c_size_t), ("PeakPagefileUsage", ctypes.c_size_t)]
h = k32.OpenProcess(0x0400 | 0x0010, False, pid)
if not h:
    print("NO-PROCESS"); sys.exit(1)
m = PM(ctypes.sizeof(PM))
ps.GetProcessMemoryInfo(h, ctypes.byref(m), ctypes.sizeof(m))
print(f"RAM pid={pid} WorkingSet={m.WorkingSetSize/1048576:.1f}MB Private={m.PagefileUsage/1048576:.1f}MB PeakWS={m.PeakWorkingSetSize/1048576:.1f}MB")
k32.CloseHandle(h)
