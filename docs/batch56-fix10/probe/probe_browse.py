#!/usr/bin/env python3
"""Probe Innertube browse (guest) — Fase 1 batch 10 Oasis 0.1.56.

Mereplikasi persis request desktop src/innertube.rs browse_params():
POST https://music.youtube.com/youtubei/v1/browse?key=WEB_REMIX_KEY
body: context.client WEB_REMIX / WEB_REMIX_VER, hl=id, gl=ID,
utcOffsetMinutes=420, browseId (+params opsional).
Header: UA_WEB, Origin, Referer, X-YouTube-Client-Name 67,
X-YouTube-Client-Version WEB_REMIX_VER. TANPA cookie (tamu).

Output: fixture JSON mentah per endpoint di ../fixtures/ + ringkasan
per seksi (judul, #lagu, #kartu VL/MPRE/UC/lain, #artis distinct,
#kartu artis UC yang dilewati parse_playlist_card desktop).
Pemakaian: python3 probe_browse.py [browseId ...]
Default: FEmusic_home FEmusic_explore FEmusic_charts
FEmusic_moods_and_genres FEmusicExplore FEmusic_liked_playlists
"""
import json
import os
import sys
import urllib.request

KEY = "AIzaSyC9XL3ZjWddXya6X74dJoCTL-WEYFDNX30"
VER = "1.20260114.03.00"
UA = ("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 "
      "(KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
URL = f"https://music.youtube.com/youtubei/v1/browse?key={KEY}&prettyPrint=false"
HERE = os.path.dirname(os.path.abspath(__file__))
FIXDIR = os.path.join(HERE, "..", "fixtures")


def browse(browse_id, params=None):
    body = {"context": {"client": {
        "clientName": "WEB_REMIX", "clientVersion": VER,
        "hl": "id", "gl": "ID", "utcOffsetMinutes": 420}},
        "browseId": browse_id}
    if params:
        body["params"] = params
    req = urllib.request.Request(
        URL, data=json.dumps(body).encode(),
        headers={"User-Agent": UA,
                 "Origin": "https://music.youtube.com",
                 "Referer": "https://music.youtube.com/",
                 "X-YouTube-Client-Name": "67",
                 "X-YouTube-Client-Version": VER,
                 "Content-Type": "application/json"},
        method="POST")
    with urllib.request.urlopen(req, timeout=30) as r:
        return r.status, json.loads(r.read().decode("utf-8", "replace"))


def collect_shelves(v, out):
    if isinstance(v, dict):
        if "musicCarouselShelfRenderer" in v:
            out.append(v["musicCarouselShelfRenderer"])
            return
        for c in v.values():
            collect_shelves(c, out)
    elif isinstance(v, list):
        for c in v:
            collect_shelves(c, out)


def runs_text(node):
    runs = node.get("runs") if isinstance(node, dict) else None
    if isinstance(runs, list):
        return "".join(r.get("text", "") for r in runs if isinstance(r, dict))
    return node.get("simpleText", "") if isinstance(node, dict) else ""


def summarize(data):
    """Hitung per seksi ala parse_home desktop + hitung kartu yang dilewati."""
    shelves = []
    collect_shelves(data, shelves)
    sections = []
    for shelf in shelves:
        title = ""
        try:
            title = runs_text(shelf["header"]
                              ["musicCarouselShelfBasicHeaderRenderer"]["title"])
        except (KeyError, TypeError):
            pass
        songs, cards = [], {"VL": [], "MPRE": [], "UC": [], "OTHER": []}
        artists = set()
        for item in shelf.get("contents", []) or []:
            if not isinstance(item, dict):
                continue
            if "musicResponsiveListItemRenderer" in item:
                r = item["musicResponsiveListItemRenderer"]
                vid = None
                try:
                    vid = (r["overlay"]["musicItemThumbnailOverlayRenderer"]
                           ["content"]["musicPlayButtonRenderer"]
                           ["playNavigationEndpoint"]["watchEndpoint"]["videoId"])
                except (KeyError, TypeError):
                    pass
                if vid:
                    flex = r.get("flexColumns", [])
                    t = runs_text(flex[0]["musicResponsiveListItemFlexColumnRenderer"]
                                  ["text"]) if flex else ""
                    a = runs_text(flex[1]["musicResponsiveListItemFlexColumnRenderer"]
                                  ["text"]) if len(flex) > 1 else ""
                    songs.append({"videoId": vid, "title": t.strip(),
                                  "artist": a.strip()})
                    if a.strip():
                        artists.add(a.strip())
                else:
                    # Kartu responsif tanpa videoId (album/artis teratas,
                    # pola Android parseResponsiveCard).
                    bid = ""
                    try:
                        bid = (r["navigationEndpoint"]["browseEndpoint"]
                               ["browseId"])
                    except (KeyError, TypeError):
                        pass
                    if bid:
                        kind = ("MPRE" if bid.startswith("MPRE") else
                                "UC" if bid.startswith("UC") else "OTHER")
                        cards[kind].append({"browseId": bid, "via": "responsive"})
            elif "musicTwoRowItemRenderer" in item:
                c = item["musicTwoRowItemRenderer"]
                bid = ""
                try:
                    bid = (c["navigationEndpoint"]["browseEndpoint"]
                           ["browseId"])
                except (KeyError, TypeError):
                    pass
                title_c = runs_text(c.get("title", {}))
                sub = runs_text(c.get("subtitle", {}))
                kind = ("VL" if bid.startswith("VL") else
                        "MPRE" if bid.startswith("MPRE") else
                        "UC" if bid.startswith("UC") else "OTHER")
                cards[kind].append({"browseId": bid, "title": title_c.strip(),
                                   "subtitle": sub.strip()})
                if kind == "UC":
                    artists.add(title_c.strip())
            elif "musicMultiRowListItemRenderer" in item:
                # Baris episode podcast (Explore "Episode populer"):
                # videoId ada di overlay watchEndpoint, tipe
                # MUSIC_VIDEO_TYPE_PODCAST_EPISODE. Android parseHome
                # menangani ini via parseMultiRow; desktop parse_home
                # belum (hanya musicResponsiveListItemRenderer).
                r = item["musicMultiRowListItemRenderer"]
                vid = None
                try:
                    vid = (r["overlay"]["musicItemThumbnailOverlayRenderer"]
                           ["content"]["musicPlayButtonRenderer"]
                           ["playNavigationEndpoint"]["watchEndpoint"]["videoId"])
                except (KeyError, TypeError):
                    pass
                if vid:
                    songs.append({"videoId": vid,
                                  "title": runs_text(r.get("title", {})).strip(),
                                  "artist": runs_text(r.get("secondTitle", {})).strip(),
                                  "episode": True})
        sections.append({"title": title.strip(), "songs": songs,
                         "cards": cards, "artists": sorted(artists)})
    return sections


def main():
    bids = sys.argv[1:] or ["FEmusic_home", "FEmusic_explore",
                            "FEmusic_charts", "FEmusic_moods_and_genres",
                            "FEmusicExplore", "FEmusic_liked_playlists"]
    os.makedirs(FIXDIR, exist_ok=True)
    for bid in bids:
        try:
            status, data = browse(bid)
        except Exception as e:
            print(f"== {bid}: REQUEST GAGAL: {e}")
            continue
        fname = f"browse_{bid}.json"
        path = os.path.join(FIXDIR, fname)
        with open(path, "w") as f:
            json.dump(data, f)
        size = os.path.getsize(path)
        err = data.get("error", {}).get("message") if isinstance(data, dict) else None
        visitor = bool(data.get("responseContext", {}).get("visitorData"))
        secs = summarize(data)
        n_song = sum(len(s["songs"]) for s in secs)
        n_card = sum(sum(len(v) for v in s["cards"].values()) for s in secs)
        n_uc_skip = sum(len(s["cards"]["UC"]) for s in secs)
        n_mpre_skip = sum(len(s["cards"]["MPRE"]) for s in secs)
        print(f"== {bid}: HTTP {status} fixture={fname} {size} byte "
              f"visitorData={visitor} error={err!r}")
        print(f"   seksi={len(secs)} lagu={n_song} kartu={n_card} "
              f"(VL={sum(len(s['cards']['VL']) for s in secs)} "
              f"MPRE={n_mpre_skip} UC={n_uc_skip} "
              f"OTHER={sum(len(s['cards']['OTHER']) for s in secs)})")
        for s in secs:
            c = s["cards"]
            n_ep = sum(1 for x in s["songs"] if x.get("episode"))
            print(f"   - {s['title']!r}: lagu={len(s['songs']) - n_ep} "
                  f"episode={n_ep} "
                  f"VL={len(c['VL'])} MPRE={len(c['MPRE'])} UC={len(c['UC'])} "
                  f"OTHER={len(c['OTHER'])} artis_distinct={len(s['artists'])}")


if __name__ == "__main__":
    main()
