#!/usr/bin/env python3
"""Liest nur das lokale Klondike-Paket 2.155.1 (715). Felddeutungen siehe Bericht."""
import argparse
import re
import struct
import zipfile
from collections import Counter
from struct import unpack_from

DEFAULT = "inspiration/Klondike.app/WrappedBundle/bundle.zip"


def check(ok, where):
    if not ok:
        raise ValueError(f"Unerwartetes Datenformat bei {where}")


def label(buf, pos):
    size, = unpack_from(">H", buf, pos)
    end = pos + 2 + size
    check(end <= len(buf), pos)
    return buf[pos + 2:end].decode(), end


def count(buf, pos):
    """Stückzahl in 7-Bit-Gruppen, niederwertige Gruppe zuerst."""
    n = 0
    for i in range(5):
        byte = buf[pos + i]
        n |= (byte & 127) << (7 * i)
        if byte < 128:
            return n, pos + i + 1
    raise ValueError(f"Ungültige Stückzahl bei {pos}")


def images(archive, refs):
    sizes, masks, formats = {}, {}, Counter()
    for path in archive.namelist():
        if not path.endswith((".png", ".hm")):
            continue
        with archive.open(path) as stream:
            buf = stream.read(1024)
        if path.endswith(".hm"):
            check(buf.startswith(b"MASK"), path)
            masks[path] = unpack_from(">II", buf, 4)
        elif buf.startswith(b"\xabKTX 20\xbb\r\n\x1a\n"):
            formats["KTX2"] += 1
            formats["Basis Universal 2.10"] += int(b"Basis Universal 2.10" in buf)
            sizes[path] = unpack_from("<II", buf, 20)
        else:
            check(buf.startswith(b"\x89PNG\r\n\x1a\n") and buf[12:16] == b"IHDR", path)
            formats["PNG"] += 1
            sizes[path] = unpack_from(">II", buf, 16)
    hits = {key[7:]: target for key, target in refs.items() if key.startswith("hitmap:")}
    for key, target in hits.items():
        check(sizes[refs[key]] == masks[target], key)
    print(f"{len(sizes)} .png, {dict(formats)}")
    print(f"{len(hits)} passende Bildmaße bei {len(set(hits.values()))} MASK-Dateien")
    return sizes


def catalog(buf, sizes, refs):
    check(buf[:2] == b"\x55\x95", "tlst")
    n, pos = count(buf, 3)
    motifs, atlases = {}, set()
    for _ in range(n):
        check(buf[pos:pos + 2] == b"\x7c\xd7", pos)
        atlas, pos = label(buf, pos + 2)
        name, pos = label(buf, pos)
        h, w, x, y = unpack_from(">4I", buf, pos)
        aw, ah = sizes[refs[atlas]]
        check(0 < w <= aw - x and 0 < h <= ah - y, name)
        motifs[name] = w, h
        atlases.add(atlas)
        pos += 32
    check(pos == len(buf) and len(motifs) == n, "Katalogende")
    return motifs, atlases


def default_state(buf, cells):
    n, pos = count(buf, 0)
    entries = []
    for _ in range(n):
        check(buf[pos:pos + 3] == b"\x19\x68\x06", pos)
        x, y = unpack_from(">i3xi", buf, pos + 3)
        check(buf[pos + 7:pos + 10] == bytes(3) and buf[pos + 14] == 0, pos)
        name, pos = label(buf, pos + 15)
        check(buf[pos:pos + 9] == bytes(9), name)
        entries.append((name, x, y))
        pos += 9
    check(pos == len(buf), "Ende des Ausgangszustands")

    def surfaces(prefix, transpose=False):
        return Counter(cells.get((y, x) if transpose else (x, y), "außen")
                       for name, x, y in entries if name.startswith(prefix))

    print(f"  Ausgangszustand mit {n} Einträgen und {len(set(e[0] for e in entries))} Namen")
    for prefix in ("d_cloud_", "d_water_decor_", "stone_path_", "train_stopper_0"):
        print(f"  {prefix}", dict(surfaces(prefix)))
    group = ("tt_snow", "bg_flower", "stone_path")
    print("  Schnee, Blumen und Wegsteine", dict(surfaces(group)),
          "bei Achsentausch", dict(surfaces(group, True)))


def terrain(buf, pos, state):
    # Nach dem letzten Motiv stehen Breite, Rechteckblock, Höhe und Typentabelle.
    width, = unpack_from(">I", buf, pos + 26)
    n, start = count(buf, pos + 30)
    stop = start + n * 22
    height, types = unpack_from(">IB", buf, stop + 9)
    check(0 < width * height <= 1_000_000, "Kartengröße")
    names, pos = {}, stop + 14
    for _ in range(types):
        code, = unpack_from(">H", buf, pos + 5)
        names[code], end = label(buf, pos + 9)
        pos = end + 1
    check(pos == len(buf) and len(names) == types, "Typentabelle")
    cells, areas = {}, Counter()
    for pos in range(start, stop, 22):
        marker, code, h, w, x, y = unpack_from(">H5I", buf, pos)
        check(marker == 0x8B92 and 0 < w <= width - x and 0 < h <= height - y, pos)
        cells.update(((i, j), names[code]) for i in range(x, x + w) for j in range(y, y + h))
        areas[names[code]] += w * h
    check(len(cells) == sum(areas.values()) == width * height, "Lücke oder Überlappung")
    print(f"  {width} × {height}, {n} Rechtecke ab Byte {start}", {k: areas[k] for k in names.values()})
    if state is not None:
        default_state(state, cells)
    return buf[start:stop]


def inspect_map(key, read, refs, sizes):
    buf = read(key)
    target = "tlst:" + key[5:] + "_decals_set"
    motifs, atlases = catalog(read(target), sizes, refs)
    layers = [m.start() for m in re.finditer(b"\x3e\x6b", buf)]
    check(buf.startswith(b"\xe5\xdc") and layers, key)
    green, placed, groups = Counter(), Counter(), {}
    for j, offset in enumerate(layers):
        name, pos = label(buf, offset + 3)
        n, pos = count(buf, buf.index(b"\xff" * 4, pos) + 4)
        groups[name] = n
        for _ in range(n):
            check(buf[pos:pos + 2] == b"\x78\x9f", pos)
            x, y, h = unpack_from(">3f", buf, pos + 4)
            tile, pos = label(buf, pos + 16)
            link, pos = label(buf, pos + 12)
            w, = unpack_from(">f", buf, pos + 4)
            check(link == target and (w, h) == motifs[tile], tile)
            placed[tile] += 1
            if tile == "isometric_green_tiles_0":
                green[x % (w / 2), y % (h / 2)] += 1
            pos += 8
        if j + 1 < len(layers):
            check(pos + 1 == layers[j + 1], name)
    check(set(placed) == set(motifs) and sum(groups.values()) == buf.count(b"\x78\x9f"), key)
    print(f"{key}  {len(layers)} Ebenen, {sum(placed.values())} Platzierungen, "
          f"{len(motifs)} Motive, Bildatlanten {len(atlases)}")
    state_key = key[5:] + "_default_state"
    block = terrain(buf, pos, read(state_key) if state_key in refs else None)
    if key.endswith("_v5_0"):
        w, h = motifs["isometric_green_tiles_0"]
        check(w == 2 * h and len(green) == 2, "Bildraster")
        (x, y), (u, v) = sorted(green)
        check(u - x == w / 4 and abs(v - y) == h / 4, "Versatz")
        print(f"  Grün {w} × {h}, Teilraster 2:1, Versatz ({u-x:g}, {v-y:g})", dict(green))
        print("  Ebenen", groups, "Atlanten", [sizes[refs[a]] for a in sorted(atlases)])
        for family in ("water", "wave", "water_spot", "d_sand_seaside", "water_stone",
                       "grass_decor", "grass_dec"):
            print(f"  {family}", sum(n for k, n in placed.items() if re.fullmatch(family + r"_\d+", k)))
    return block


def inspect(archive):
    rows = archive.read("desc.txt").decode().splitlines()
    refs = dict(row.rsplit("=", 1) for row in rows)
    files, targets = set(archive.namelist()), set(refs.values())
    check(targets <= files and len(refs) == len(rows) and len(files) == len(archive.infolist()), "desc.txt")
    print(f"{len(files)} Dateien, {len(refs)} Schlüssel, {len(targets)} Ziele")
    categories = Counter(k.split(":", 1)[0] if ":" in k else "ohne Präfix" for k in refs)
    print("Kategorien", dict(categories.most_common()))
    sizes = images(archive, refs)

    def read(key):
        return archive.read(refs[key])

    widgets = {
        f"hud_container_{key}_new": ("b_" + key,)
        for key in ("map", "quests", "market", "storage", "adventure")
    }
    widgets.update(orders_board=("g_orders", "v_need_items_board", "b_deliver"),
                   v_quest_item_single=("t_count",), storage=("g_items",))
    for key, elements in widgets.items():
        buf = read("view:" + key)
        for tag in elements:
            pos = buf.index(struct.pack(">H", len(tag)) + tag.encode()) + 2 + len(tag)
            h, w, x, y = unpack_from(">4i", buf, pos + 23)
            check(buf[pos + 51:pos + 55] == b"\xff" * 4 and min(w, h) > 0, tag)
            print(f"{key} {tag}  {w} × {h}  ({x}, {y})")

    for key in ("comp:b_main_orders", "comp:b_main_chicken_coop"):
        anchors = re.findall(rb"(?:order_|egg_nest_)\d+", read(key))
        print(key, len(set(anchors)), "benannte Positionen")

    tables = {}
    for lang in ("de", "en"):
        buf = read("lockit_" + lang + "_offline")
        size, = unpack_from(">I", buf)
        entries, pos = {}, 4
        for _ in range(size):
            ident, = unpack_from(">I", buf, pos)
            entries[ident], pos = label(buf, pos + 4)
        check(pos == len(buf) and len(entries) == size, lang)
        tables[lang] = entries
    check(tables["de"].keys() == tables["en"].keys(), "Sprachvergleich")
    ids = {int(i) & 0xFFFFFFFF for i in re.findall(rb"-?\d{6,11}", read("dialog:travel_and_close"))}
    check(0x95DAD2F2 in ids and "24" in tables["de"][0x95DAD2F2], "Reisedialog")
    print(len(tables["de"]), "gemeinsame Texte, 24-Stunden-Warnung zugeordnet")

    maps = {k: inspect_map(k, read, refs, sizes) for k in refs if k.startswith("tlmp:")}
    v2 = [b for k, b in maps.items() if k.startswith("tlmp:main_new_v2_")]
    check(len(maps) == 4 and len(v2) == 3 and len(set(v2)) == 1, "v2-Rechteckblöcke")
    print("Die drei v2-Rechteckblöcke sind bytegleich.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("zip", nargs="?", default=DEFAULT)
    try:
        with zipfile.ZipFile(parser.parse_args().zip) as archive:
            inspect(archive)
    except (OSError, ValueError, KeyError, IndexError, struct.error, zipfile.BadZipFile) as exc:
        parser.error(str(exc))
