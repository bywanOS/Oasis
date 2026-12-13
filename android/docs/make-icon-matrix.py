#!/usr/bin/env python3
"""Render icon matrix proof from the same Lucide nodes used in the APK vectors."""
import math, os, re, sys
sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
import importlib.util
spec = importlib.util.spec_from_file_location(
    "mk", os.path.join(os.path.dirname(__file__), "..", "tools", "make-icons.py"))
mk = importlib.util.module_from_spec(spec); spec.loader.exec_module(mk)
from PIL import Image, ImageDraw, ImageFont

TOKEN = re.compile(r'([MmLlHhVvCcSsQqTtAaZz])|(-?\d*\.?\d+(?:e[-+]?\d+)?)')

def flatten(d):
    toks = [(m.group(1), m.group(2)) for m in TOKEN.finditer(d)]
    i, cmd, cur, start, prev_c = 0, None, (0, 0), (0, 0), None
    polys, poly = [], []
    def nums(n):
        nonlocal i
        out = []
        for _ in range(n):
            while i < len(toks) and toks[i][0]:
                i += 1
            out.append(float(toks[i][1])); i += 1
        return out
    def has_num():
        return i < len(toks) and toks[i][1] is not None
    def add(pt):
        nonlocal cur
        cur = pt; poly.append(pt)
    while i < len(toks):
        if toks[i][0]:
            cmd = toks[i][0]; i += 1
            if cmd in "Zz":
                if poly: poly.append(start); polys.append(poly); poly = []
                cur = start; continue
        if cmd is None: break
        rel = cmd.islower(); c = cmd.upper()
        if c == "M":
            x, y = nums(2)
            if rel: x += cur[0]; y += cur[1]
            if poly: polys.append(poly)
            poly = [(x, y)]; cur = start = (x, y)
            cmd = "l" if rel else "L"; prev_c = None
        elif c == "L":
            x, y = nums(2)
            if rel: x += cur[0]; y += cur[1]
            add((x, y)); prev_c = None
        elif c == "H":
            (x,) = nums(1); add(((cur[0] + x) if rel else x, cur[1])); prev_c = None
        elif c == "V":
            (y,) = nums(1); add((cur[0], (cur[1] + y) if rel else y)); prev_c = None
        elif c in "CS":
            if c == "C":
                x1, y1, x2, y2, x, y = nums(6)
            else:
                x2, y2, x, y = nums(4)
                x1, y1 = (2*cur[0]-prev_c[0], 2*cur[1]-prev_c[1]) if prev_c else cur
                if rel: x1, y1 = x1, y1
            if rel:
                if c == "C": x1 += cur[0]; y1 += cur[1]
                x2 += cur[0]; y2 += cur[1]; x += cur[0]; y += cur[1]
            p0 = cur
            for k in range(1, 25):
                t = k/24; mt = 1-t
                add((mt**3*p0[0]+3*mt*mt*t*x1+3*mt*t*t*x2+t**3*x,
                     mt**3*p0[1]+3*mt*mt*t*y1+3*mt*t*t*y2+t**3*y))
            prev_c = (x2, y2)
        elif c in "QT":
            if c == "Q":
                x1, y1, x, y = nums(4)
                if rel: x1 += cur[0]; y1 += cur[1]; x += cur[0]; y += cur[1]
            else:
                x, y = nums(2)
                if rel: x += cur[0]; y += cur[1]
                x1, y1 = (2*cur[0]-prev_c[0], 2*cur[1]-prev_c[1]) if prev_c else cur
            p0 = cur
            for k in range(1, 25):
                t = k/24; mt = 1-t
                add((mt*mt*p0[0]+2*mt*t*x1+t*t*x, mt*mt*p0[1]+2*mt*t*y1+t*t*y))
            prev_c = (x1, y1)
        elif c == "A":
            rx, ry, _rot, large, sweep, x, y = nums(7)
            if rel: x += cur[0]; y += cur[1]
            # endpoint -> center (no rotation in lucide icons)
            x0, y0 = cur; dx, dy = (x0-x)/2, (y0-y)/2
            lam = dx*dx/(rx*rx) + dy*dy/(ry*ry)
            if lam > 1: rx *= math.sqrt(lam); ry *= math.sqrt(lam)
            num = rx*rx*ry*ry - rx*rx*dy*dy - ry*ry*dx*dx
            den = rx*rx*dy*dy + ry*ry*dx*dx
            co = math.sqrt(max(0, num/den)) if den else 0
            if large == sweep: co = -co
            cx = co*rx*dy/ry + (x0+x)/2; cy = -co*ry*dx/rx + (y0+y)/2
            a0 = math.atan2((y0-cy)/ry, (x0-cx)/rx)
            a1 = math.atan2((y-cy)/ry, (x-cx)/rx)
            da = a1 - a0
            if sweep and da < 0: da += 2*math.pi
            if not sweep and da > 0: da -= 2*math.pi
            for k in range(1, 33):
                a = a0 + da*k/32
                add((cx+rx*math.cos(a), cy+ry*math.sin(a)))
            prev_c = None
        else:
            break
        if not has_num() and i < len(toks) and not toks[i][0]:
            pass
    if poly: polys.append(poly)
    return polys

def draw_icon(dr, name, cx, cy, size, color):
    scale = size/24.0; ox, oy = cx-size/2, cy-size/2
    w = max(2, int(round(2*scale)))
    for tag, a in mk.nodes(mk.ICONS[name]):
        d = mk.path_data(tag, a)
        for poly in flatten(d):
            pts = [(ox+x*scale, oy+y*scale) for x, y in poly]
            if name in mk.FILLED and tag != "line" and len(pts) > 2:
                dr.polygon(pts, fill=color)
                dr.line(pts+[pts[0]], fill=color, width=max(2, w-1), joint="curve")
            elif len(pts) > 1:
                dr.line(pts, fill=color, width=w if tag != "line" or name not in mk.FILLED else w+2,
                        joint="curve")
                for pt in (pts[0], pts[-1]):
                    r = w/2
                    dr.ellipse([pt[0]-r, pt[1]-r, pt[0]+r, pt[1]+r], fill=color)

GROUPS = [
    ("Rail + topbar", [("home","Home",1),("compass","Browse",0),("library","Library",0),
        ("gear","Settings",0),("user","Login",1),("search","Cari",0),
        ("cast","Cast",0),("x","Tutup",2)]),
    ("Player bar + fullscreen", [("skip_back","Prev",2),("play","Play",3),("pause","Pause",3),
        ("skip_forward","Next",2),("shuffle","Acak",1),("repeat","Ulang",0),
        ("heart","Sukai",0),("heart_fill","Disukai",3),("lyrics","Lirik",0),
        ("dots","Menu",0),("volume","Volume",0),("queue","Antrean",0),
        ("sleep","Sleep",0),("radio","Radio",0),("grip","Seret",0),("music","Placeholder",0)]),
    ("Menu lagu", [("step_forward","Berikutnya",1),("list_plus","Antrean+",1),
        ("folder_plus","Playlist+",1),("share","Share",1),("artist","Artis",1),
        ("album","Album",1),("download","Download",1),("pin","Pin",1),
        ("info","Details",1),("trash","Hapus",1),("check","Aktif",3),("timer","Sleep",1)]),
    ("Settings", [("bell","Notif",1),("layout","Library",1),("palette","Theme",1),
        ("monitor","Screen",1),("languages","Roman",1),("sparkles","AI",1),
        ("waveform","Crossfade",1),("gauge","Normalize",1),("volume_1","Mono",1),
        ("eye_off","Explicit",1),("video_off","Video",1),("sliders","EQ",1),
        ("audio","Streaming",1),("database","Cache",1),("hard_drive","Storage",1),
        ("refresh","Update",1),("scale","Lisensi",1),("logout","Logout",1)]),
    ("Mood / genre / library", [("leaf","Santai",1),("target","Fokus",1),("zap","Semangat",1),
        ("cloud_rain","Sedih",1),("dumbbell","Olahraga",1),("plane","Jalan",1),
        ("smile","Senang",1),("party","Parti",1),("gamepad","Gaming",1),
        ("guitar","Rock",1),("piano","Jazz",1),("podcast","Podcast",1),
        ("disc","Album",1),("folder","Perangkat",1),("history","Riwayat",1),("plus","Baru",1)]),
]
COLORS = [(143,179,184),(62,214,197),(232,244,242),(242,192,120)]  # muted turq text sand
BG, PANEL, CARD = (1,9,12), (4,20,27), (9,34,44)
COLS, CELL_W, CELL_H, HEAD = 8, 150, 108, 44
rows = sum(1 + math.ceil(len(g[1])/COLS) for g in GROUPS)
W, H = COLS*CELL_W+32, rows*(CELL_H if False else 0)  # computed below
H = 70
for _, items in GROUPS:
    H += HEAD + math.ceil(len(items)/COLS)*CELL_H + 14
img = Image.new("RGB", (W, H), BG); dr = ImageDraw.Draw(img)
def font(sz, bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf" % ("-Bold" if bold else "")]:
        if os.path.exists(p): return ImageFont.truetype(p, sz)
    return ImageFont.load_default()
dr.text((16, 14), "Oasis APK v5 — ikon Lucide stroke rounded (satu set)", font=font(24, True), fill=COLORS[2])
dr.text((16, 44), "stroke 2/24 · transport filled · aktif turquoise · disukai pasir · nonaktif redup · box 44 pitch 44",
        font=font(15), fill=COLORS[0])
y = 70
for title, items in GROUPS:
    dr.text((16, y+8), title, font=font(18, True), fill=COLORS[1]); y += HEAD
    for idx, (name, label, ci) in enumerate(items):
        cx = 16 + (idx % COLS)*CELL_W; cy = y + (idx//COLS)*CELL_H
        dr.rounded_rectangle([cx+4, cy+4, cx+CELL_W-8, cy+CELL_H-8], 16, fill=PANEL)
        draw_icon(dr, name, cx+CELL_W/2-4, cy+40, 44, COLORS[ci])
        tw = dr.textlength(label, font=font(14))
        dr.text((cx+(CELL_W-8-tw)/2, cy+72), label, font=font(14), fill=COLORS[0])
    y += math.ceil(len(items)/COLS)*CELL_H + 14
out = os.path.join(os.path.dirname(__file__), "icon-matrix-v5.png")
img.save(out); print(out, img.size)
