#!/usr/bin/env python3
"""Pure-stdlib PNG pixel probe (no PIL).

Subcommands:
  nonwhite <png> <x0> <y0> <x1> <y1>          non-white pixels in [x0,x1)x[y0,y1)
  diff-region <a> <b> <x0> <y0> <x1> <y1>     differing pixels between two PNGs
  cell-color <png> <row> <col> <rows> <cols> [x0 y0 x1 y1]
                                              centre RGB of a grid cell
  row-gaps <png> <y> <x0> <x1>                number of white runs (>=2 px)
  red-count <png>                             pixels with r>200 & g<80 & b<80
  exists-text-ink <png> <x0> <y0> <x1> <y1>   non-white count (0 => no ink)
"""
import struct
import sys
import zlib

SIG = b"\x89PNG\r\n\x1a\n"


def read_png(path):
    data = open(path, "rb").read()
    if data[:8] != SIG:
        raise SystemExit(f"not a PNG: {path}")
    pos = 8
    width = height = depth = ctype = None
    idat = b""
    while pos + 8 <= len(data):
        (length,) = struct.unpack(">I", data[pos:pos + 4])
        ctag = data[pos + 4:pos + 8]
        chunk = data[pos + 8:pos + 8 + length]
        pos += 12 + length
        if ctag == b"IHDR":
            width, height, depth, ctype, _comp, _filt, interlace = struct.unpack(
                ">IIBBBBB", chunk[:13]
            )
            if depth != 8 or ctype not in (2, 6) or interlace != 0:
                raise SystemExit(f"unsupported PNG format (depth={depth}, ctype={ctype})")
        elif ctag == b"IDAT":
            idat += chunk
        elif ctag == b"IEND":
            break
    if width is None:
        raise SystemExit("missing IHDR")
    bpp = 3 if ctype == 2 else 4
    raw = zlib.decompress(idat)
    stride = width * bpp
    out = bytearray(height * stride)
    prev = bytearray(stride)
    p = 0
    for y in range(height):
        ftype = raw[p]
        p += 1
        line = bytearray(raw[p:p + stride])
        p += stride
        if ftype == 1:  # Sub
            for i in range(bpp, stride):
                line[i] = (line[i] + line[i - bpp]) & 0xFF
        elif ftype == 2:  # Up
            for i in range(stride):
                line[i] = (line[i] + prev[i]) & 0xFF
        elif ftype == 3:  # Average
            for i in range(stride):
                left = line[i - bpp] if i >= bpp else 0
                line[i] = (line[i] + ((left + prev[i]) >> 1)) & 0xFF
        elif ftype == 4:  # Paeth
            for i in range(stride):
                a = line[i - bpp] if i >= bpp else 0
                b = prev[i]
                c = prev[i - bpp] if i >= bpp else 0
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                pred = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                line[i] = (line[i] + pred) & 0xFF
        out[y * stride:(y + 1) * stride] = line
        prev = line
    # normalise to RGB triples
    if bpp == 3:
        rgb = bytes(out)
    else:
        rgb = bytearray(width * height * 3)
        for i in range(width * height):
            rgb[i * 3:i * 3 + 3] = out[i * 4:i * 4 + 3]
        rgb = bytes(rgb)
    return width, height, rgb


def rect_ok(w, h, x0, y0, x1, y1):
    x0 = max(0, min(x0, w)); x1 = max(0, min(x1, w))
    y0 = max(0, min(y0, h)); y1 = max(0, min(y1, h))
    return x0, y0, x1, y1


def is_white(px):
    return px[0] == 255 and px[1] == 255 and px[2] == 255


def main(argv):
    if len(argv) < 2:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    cmd = argv[1]
    if cmd == "nonwhite" or cmd == "exists-text-ink":
        w, h, rgb = read_png(argv[2])
        x0, y0, x1, y1 = rect_ok(w, h, int(argv[3]), int(argv[4]), int(argv[5]), int(argv[6]))
        n = 0
        for y in range(y0, y1):
            base = y * w * 3
            for x in range(x0, x1):
                i = base + x * 3
                if not is_white(rgb[i:i + 3]):
                    n += 1
        print(n)
        return 0
    if cmd == "diff-region":
        w, h, a = read_png(argv[2])
        w2, h2, b = read_png(argv[3])
        if (w, h) != (w2, h2):
            print(-1)
            return 0
        x0, y0, x1, y1 = rect_ok(w, h, int(argv[4]), int(argv[5]), int(argv[6]), int(argv[7]))
        n = 0
        for y in range(y0, y1):
            for x in range(x0, x1):
                i = (y * w + x) * 3
                if a[i:i + 3] != b[i:i + 3]:
                    n += 1
        print(n)
        return 0
    if cmd == "cell-color":
        w, h, rgb = read_png(argv[2])
        row, col, rows, cols = map(int, argv[3:7])
        if len(argv) >= 11:
            x0, y0, x1, y1 = rect_ok(w, h, int(argv[7]), int(argv[8]), int(argv[9]), int(argv[10]))
        else:
            x0, y0, x1, y1 = 0, 0, w, h
        cx = x0 + int((col + 0.5) * (x1 - x0) / cols)
        cy = y0 + int((row + 0.5) * (y1 - y0) / rows)
        i = (cy * w + cx) * 3
        print(f"{rgb[i]} {rgb[i + 1]} {rgb[i + 2]}")
        return 0
    if cmd == "row-gaps":
        w, h, rgb = read_png(argv[2])
        y = int(argv[3])
        x0, x1 = max(0, int(argv[4])), min(w, int(argv[5]))
        gaps = 0
        run = 0
        for x in range(x0, x1):
            i = (y * w + x) * 3
            if is_white(rgb[i:i + 3]):
                run += 1
            else:
                if run >= 2:
                    gaps += 1
                run = 0
        print(gaps)
        return 0
    if cmd == "red-count":
        w, h, rgb = read_png(argv[2])
        n = 0
        for i in range(0, len(rgb), 3):
            if rgb[i] > 200 and rgb[i + 1] < 80 and rgb[i + 2] < 80:
                n += 1
        print(n)
        return 0
    print(f"unknown command: {cmd}", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
