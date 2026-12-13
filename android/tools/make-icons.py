#!/usr/bin/env python3
"""Generate Oasis Android vector icons: Lucide stroke-rounded set (ISC).

Reads lucide-react icon node data from the local Bywan Design workspace
(read-only source), writes native Android vector drawables to res/drawable.
One set, one stroke (2/24), round cap/join. Transport (play/pause/skip)
and heart_fill are filled solid for legibility at small sizes.
"""
import os, re, sys

SRC = os.path.expanduser(
    "~/workspace/ts-spaces/bywan-design/node_modules/lucide-react/dist/esm/icons")
OUT = os.path.join(os.path.dirname(__file__), "..", "res", "drawable")

# drawable name -> lucide icon name
ICONS = {
    "home": "house", "compass": "compass", "library": "library-big",
    "gear": "settings", "user": "circle-user-round", "search": "search",
    "cast": "cast", "volume": "volume-2", "volume_1": "volume-1",
    "volume_x": "volume-x", "skip_back": "skip-back",
    "skip_forward": "skip-forward", "play": "play", "pause": "pause",
    "heart": "heart", "heart_fill": "heart", "lyrics": "mic-vocal",
    "dots": "ellipsis", "shuffle": "shuffle", "repeat": "repeat",
    # v0.1.41: repeat-1 Lucide = panah + angka "1" polos (M11 10h1v4),
    # TANPA lingkaran/badge di sekitar angka 1 — jangan tambah circle.
    "repeat_one": "repeat-1",
    "queue": "list-music", "sleep": "moon-star", "radio": "radio",
    "x": "x", "plus": "plus", "download": "download", "share": "share-2",
    "trash": "trash-2", "check": "check", "history": "history",
    "folder": "folder-open", "music": "music", "grip": "grip-vertical",
    "bell": "bell", "layout": "layout-grid", "palette": "palette",
    "monitor": "monitor-smartphone", "languages": "languages",
    "sparkles": "sparkles", "audio": "audio-lines",
    "waveform": "audio-waveform", "gauge": "circle-gauge",
    "eye_off": "eye-off", "video_off": "video-off",
    "sliders": "sliders-horizontal", "hard_drive": "hard-drive",
    "refresh": "refresh-cw", "info": "info", "scale": "scale",
    "chevron": "chevron-right", "pin": "pin", "disc": "disc-3",
    "album": "album", "list_plus": "list-plus", "list_video": "list-video",
    "step_forward": "step-forward", "leaf": "leaf", "target": "target",
    "zap": "zap", "cloud_rain": "cloud-rain", "dumbbell": "dumbbell",
    "plane": "plane", "smile": "smile", "party": "party-popper",
    "gamepad": "gamepad-2", "guitar": "guitar", "piano": "piano",
    "podcast": "podcast", "timer": "timer", "logout": "log-out",
    "login": "log-in", "database": "database", "folder_plus": "folder-plus",
    "artist": "user-round",
}
FILLED = {"play", "pause", "skip_back", "skip_forward", "heart_fill"}

def nodes(lucide):
    txt = open(os.path.join(SRC, lucide + ".js")).read()
    out = []
    for tag, attrs in re.findall(r'\[\s*"(\w+)",\s*\{([^}]*)\}', txt):
        a = {}
        for k, v in re.findall(r'(\w+):\s*("[^"]*"|[\d.]+)', attrs):
            a[k] = v.strip('"')
        out.append((tag, a))
    if not out:
        sys.exit(f"no nodes parsed for {lucide}")
    return out

def f(v):
    v = float(v)
    return str(int(v)) if v == int(v) else str(v)

def path_data(tag, a):
    if tag == "path":
        return a["d"]
    if tag == "circle":
        cx, cy, r = float(a["cx"]), float(a["cy"]), float(a["r"])
        return (f"M{f(cx-r)},{f(cy)} a{f(r)},{f(r)} 0 1,0 {f(2*r)},0 "
                f"a{f(r)},{f(r)} 0 1,0 {f(-2*r)},0")
    if tag == "ellipse":
        cx, cy = float(a["cx"]), float(a["cy"])
        rx, ry = float(a["rx"]), float(a["ry"])
        return (f"M{f(cx-rx)},{f(cy)} a{f(rx)},{f(ry)} 0 1,0 {f(2*rx)},0 "
                f"a{f(rx)},{f(ry)} 0 1,0 {f(-2*rx)},0")
    if tag == "rect":
        x, y = float(a["x"]), float(a["y"])
        w, h = float(a["width"]), float(a["height"])
        rx = float(a.get("rx", 0))
        if rx == 0:
            return f"M{f(x)},{f(y)} h{f(w)} v{f(h)} h{f(-w)} Z"
        return (f"M{f(x+rx)},{f(y)} h{f(w-2*rx)} a{f(rx)},{f(rx)} 0 0 1 {f(rx)},{f(rx)} "
                f"v{f(h-2*rx)} a{f(rx)},{f(rx)} 0 0 1 {f(-rx)},{f(rx)} "
                f"h{f(-(w-2*rx))} a{f(rx)},{f(rx)} 0 0 1 {f(-rx)},{f(-rx)} "
                f"v{f(-(h-2*rx))} a{f(rx)},{f(rx)} 0 0 1 {f(rx)},{f(-rx)} Z")
    if tag == "line":
        return f"M{a['x1']},{a['y1']} L{a['x2']},{a['y2']}"
    if tag in ("polyline", "polygon"):
        pts = a["points"].replace(",", " ").split()
        d = "M" + " L".join(f"{pts[i]},{pts[i+1]}" for i in range(0, len(pts), 2))
        return d + (" Z" if tag == "polygon" else "")
    sys.exit(f"unknown tag {tag}")

def main():
    os.makedirs(OUT, exist_ok=True)
    for name, lucide in sorted(ICONS.items()):
        paths = []
        for tag, a in nodes(lucide):
            d = path_data(tag, a)
            if name in FILLED and tag != "line":
                paths.append(
                    f'    <path android:pathData="{d}"\n'
                    f'        android:fillColor="#FFFFFF"\n'
                    f'        android:strokeColor="#FFFFFF" android:strokeWidth="1.6"\n'
                    f'        android:strokeLineCap="round" android:strokeLineJoin="round"/>')
            elif name in FILLED:  # skip bar line: thick solid stroke
                paths.append(
                    f'    <path android:pathData="{d}"\n'
                    f'        android:fillColor="#00000000"\n'
                    f'        android:strokeColor="#FFFFFF" android:strokeWidth="2.6"\n'
                    f'        android:strokeLineCap="round" android:strokeLineJoin="round"/>')
            else:
                paths.append(
                    f'    <path android:pathData="{d}"\n'
                    f'        android:fillColor="#00000000"\n'
                    f'        android:strokeColor="#FFFFFF" android:strokeWidth="2"\n'
                    f'        android:strokeLineCap="round" android:strokeLineJoin="round"/>')
        xml = ('<?xml version="1.0" encoding="utf-8"?>\n'
               f'<!-- Lucide "{lucide}" (ISC), stroke rounded, Oasis v5 -->\n'
               '<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
               '    android:width="24dp" android:height="24dp"\n'
               '    android:viewportWidth="24" android:viewportHeight="24">\n'
               + "\n".join(paths) + "\n</vector>\n")
        with open(os.path.join(OUT, f"ic_{name}.xml"), "w") as fh:
            fh.write(xml)
    print(f"{len(ICONS)} vector icons -> {OUT}")

if __name__ == "__main__":
    main()
