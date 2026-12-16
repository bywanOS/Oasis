# Uji flyout tray Oasis lewat jalur shell ASLI (tanpa cursor fisik).
# v2: log ditulis bertahap + traceback ditangkap, supaya gagal pun ketahuan.
import ctypes, sys, time, struct, traceback
from ctypes import wintypes

u32 = ctypes.windll.user32
k32 = ctypes.windll.kernel32
g32 = ctypes.windll.gdi32
ps = ctypes.windll.psapi

out_bmp, out_log = sys.argv[1], sys.argv[2]
LOGF = open(out_log, "w", buffering=1)
def L(s):
    LOGF.write(str(s) + "\n"); print(s)

WM_USER = 0x0400
TB_BUTTONCOUNT = WM_USER + 24
TB_GETBUTTON = WM_USER + 23
TB_GETITEMRECT = WM_USER + 29
TB_GETBUTTONTEXT = WM_USER + 75
WM_LBUTTONDOWN, WM_LBUTTONUP = 0x0201, 0x0202

try:
    # --- cari PID Oasis via EnumWindows + QueryFullProcessImageNameW ---
    pid = None
    found = []
    def enum_cb(h, _):
        p = wintypes.DWORD()
        u32.GetWindowThreadProcessId(h, ctypes.byref(p))
        hp = k32.OpenProcess(0x0400 | 0x0010, False, p.value)
        name = ""
        if hp:
            buf = ctypes.create_unicode_buffer(260)
            if k32.QueryFullProcessImageNameW(hp, 0, buf, ctypes.byref(wintypes.DWORD(260))):
                name = buf.value
            k32.CloseHandle(hp)
        if name.lower().endswith("oasis.exe"):
            ln = u32.GetWindowTextLengthW(h)
            b = ctypes.create_unicode_buffer(ln + 1)
            u32.GetWindowTextW(h, b, ln + 1)
            cls = ctypes.create_unicode_buffer(64)
            u32.GetClassNameW(h, cls, 64)
            found.append((h, cls.value, b.value, bool(u32.IsWindowVisible(h))))
            return True
        return True
    cb = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)(enum_cb)
    u32.EnumWindows(cb, 0)
    for w in found:
        L("oasis_win hwnd=%d class=%s title=%r visible=%s" % w)
    L("oasis_windows=%d" % len(found))

    # --- toolbar tray ---
    def find_child(parent, cls):
        return u32.FindWindowExW(parent, None, cls, None)
    tray = u32.FindWindowW("Shell_TrayWnd", None)
    L("Shell_TrayWnd=%d" % (tray or 0))
    notify = find_child(tray, "TrayNotifyWnd") if tray else 0
    pager = find_child(notify, "SysPager") if notify else 0
    toolbars = []
    if pager:
        h = 0
        while True:
            h = u32.FindWindowExW(pager, h, "ToolbarWindow32", None)
            if not h:
                break
            toolbars.append(h)
    L("toolbars=%s" % toolbars)

    clicked = False
    for tb in toolbars:
        n = u32.SendMessageW(tb, TB_BUTTONCOUNT, 0, 0)
        L("toolbar %d buttons=%d" % (tb, n))
        tpid = wintypes.DWORD()
        u32.GetWindowThreadProcessId(tb, ctypes.byref(tpid))
        hproc = k32.OpenProcess(0x001F0FFF, False, tpid.value)
        if not hproc:
            L("  openprocess gagal"); continue
        buf = k32.VirtualAllocEx(hproc, None, 4096, 0x1000, 0x04)
        if not buf:
            L("  virtualalloc gagal"); k32.CloseHandle(hproc); continue
        for i in range(n):
            k32.WriteProcessMemory(hproc, buf, b"\x00" * 32, 32, None)
            u32.SendMessageW(tb, TB_GETBUTTON, i, buf)
            raw = ctypes.create_string_buffer(32)
            k32.ReadProcessMemory(hproc, buf, raw, 32, None)
            iBitmap, idCommand = struct.unpack_from("<ii", raw, 0)
            k32.WriteProcessMemory(hproc, buf, b"\x00" * 512, 512, None)
            cnt = u32.SendMessageW(tb, TB_GETBUTTONTEXT, idCommand, buf)
            txt = ""
            if cnt and cnt > 0:
                rbuf = ctypes.create_string_buffer(512)
                k32.ReadProcessMemory(hproc, buf, rbuf, 512, None)
                txt = rbuf.raw[:cnt * 2].decode("utf-16-le", "ignore")
            L("  btn %d id=%d text=%r" % (i, idCommand, txt))
            if txt.strip().lower() == "oasis":
                k32.WriteProcessMemory(hproc, buf, b"\x00" * 16, 16, None)
                u32.SendMessageW(tb, TB_GETITEMRECT, i, buf)
                rbuf = ctypes.create_string_buffer(16)
                k32.ReadProcessMemory(hproc, buf, rbuf, 16, None)
                left, top, right, bottom = struct.unpack("<iiii", rbuf.raw)
                cx, cy = (left + right) // 2, (top + bottom) // 2
                L("  OASIS rect=(%d,%d,%d,%d) center=(%d,%d)" % (left, top, right, bottom, cx, cy))
                lp = (cy << 16) | (cx & 0xFFFF)
                u32.PostMessageW(tb, WM_LBUTTONDOWN, 1, lp)
                time.sleep(0.08)
                u32.PostMessageW(tb, WM_LBUTTONUP, 0, lp)
                L("  CLICKED tray icon via toolbar")
                clicked = True
                break
        k32.VirtualFreeEx(hproc, buf, 0, 0x8000)
        k32.CloseHandle(hproc)
        if clicked:
            break

    if not clicked:
        # Win11 26H2: tidak ada SysPager/ToolbarWindow32 (tray XAML),
        # jadi tidak ada tombol toolbar yang bisa diklik via pesan.
        # Jalur yang tersisa: kirim WM_TRAY persis seperti yang
        # shell kirim ke app (WM_APP+3, lParam=WM_LBUTTONUP).
        # Ini menguji handler + render flyout di app; hit-test shell
        # sendiri tidak ikut teruji (dicatat jujur di laporan).
        L("FALLBACK: tidak ada toolbar tray di Win11 26H2, kirim WM_TRAY sintetis")
        main = 0
        for (h, cls, title, vis) in found:
            if cls == "OasisWindow":
                main = h
        L("  main hwnd=%d" % (main or 0))
        if main:
            u32.PostMessageW(main, 0x8000 + 3, 0, 0x0202)
            L("  posted WM_TRAY LBUTTONUP (synthetic tray click)")
            clicked = "synthetic"

    time.sleep(2.0)
    fw = u32.FindWindowW("OasisTrayFlyout", None)
    L("flyout_hwnd=%d" % (fw or 0))
    saved = False
    if fw:
        L("flyout_visible=%s iconic=%s" % (bool(u32.IsWindowVisible(fw)), bool(u32.IsIconic(fw))))
        r = wintypes.RECT()
        u32.GetWindowRect(fw, ctypes.byref(r))
        w, h = r.right - r.left, r.bottom - r.top
        L("flyout_rect=(%d,%d,%d,%d) %dx%d" % (r.left, r.top, r.right, r.bottom, w, h))
        hdc = u32.GetWindowDC(fw)
        mem = g32.CreateCompatibleDC(hdc)
        bmp = g32.CreateCompatibleBitmap(hdc, w, h)
        g32.SelectObject(mem, bmp)
        ok = u32.PrintWindow(fw, mem, 2)
        L("PrintWindow=%s" % ok)
        class BIH(ctypes.Structure):
            _fields_ = [("biSize", wintypes.DWORD), ("biWidth", wintypes.LONG),
                        ("biHeight", wintypes.LONG), ("biPlanes", wintypes.WORD),
                        ("biBitCount", wintypes.WORD), ("biCompression", wintypes.DWORD),
                        ("biSizeImage", wintypes.DWORD), ("biXPelsPerMeter", wintypes.LONG),
                        ("biYPelsPerMeter", wintypes.LONG), ("biClrUsed", wintypes.DWORD),
                        ("biClrImportant", wintypes.DWORD)]
        hdr = BIH(ctypes.sizeof(BIH), w, -h, 1, 32, 0, 0, 0, 0, 0, 0)
        buf = ctypes.create_string_buffer(w * h * 4)
        g32.GetDIBits(mem, bmp, 0, h, buf, ctypes.byref(hdr), 0)
        bfh = b"BM" + (54 + len(buf)).to_bytes(4, "little") + b"\x00\x00\x00\x00" + (54).to_bytes(4, "little")
        with open(out_bmp, "wb") as f:
            f.write(bfh + bytes(hdr) + buf.raw)
        L("SAVED %s %dx%d" % (out_bmp, w, h))
        saved = True
        g32.DeleteObject(bmp); g32.DeleteDC(mem); u32.ReleaseDC(fw, hdc)
    else:
        L("flyout TIDAK muncul")
    L("DONE clicked=%s saved=%s" % (clicked, saved))
except Exception:
    L("EXCEPTION:\n" + traceback.format_exc())
LOGF.close()
