#!/usr/bin/env python3
"""Generates a crisp Tech Unwind macOS AppIcon.iconset PNG set without external dependencies."""
import math
import os
import struct
import sys
import zlib


def write_png(path, width, height, rgba_bytes):
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    raw = bytearray()
    stride = width * 4
    for y in range(height):
        raw.append(0)
        raw.extend(rgba_bytes[y * stride : (y + 1) * stride])
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)


def render_icon(size):
    buf = bytearray(size * size * 4)
    lime = (200, 242, 58)
    ink = (10, 10, 12)
    r_corner = size * 0.22
    pad = size * 0.06
    inner = size - 2 * pad

    for y in range(size):
        for x in range(size):
            # Rounded square SDF
            cx = abs(x + 0.5 - size * 0.5) - (inner * 0.5 - r_corner)
            cy = abs(y + 0.5 - size * 0.5) - (inner * 0.5 - r_corner)
            d = math.hypot(max(cx, 0.0), max(cy, 0.0)) + min(max(cx, cy), 0.0) - r_corner
            alpha = max(0.0, min(1.0, 0.5 - d))
            if alpha <= 0.0:
                continue

            # Normalized 0..100 coordinates matching Tech Unwind mark
            nx = ((x + 0.5 - pad) / inner) * 100.0
            ny = ((y + 0.5 - pad) / inner) * 100.0

            # U-shape + T-bar + dot
            on_mark = False
            # Top horizontal bar: y in [19.5, 32.5], x in [13, 49]
            if 19.5 <= ny <= 32.5 and 13.0 <= nx <= 49.0:
                on_mark = True
            # Left vertical stem: x in [24.5, 37.5], y in [26, 58]
            if 24.5 <= nx <= 37.5 and 26.0 <= ny <= 58.0:
                on_mark = True
            # Right vertical stem: x in [62.5, 75.5], y in [46, 58]
            if 62.5 <= nx <= 75.5 and 46.0 <= ny <= 58.0:
                on_mark = True
            # Bottom arc centered at (50, 58), inner R=12.5, outer R=25.5, y >= 58
            if ny >= 58.0:
                dist = math.hypot(nx - 50.0, ny - 58.0)
                if 12.5 <= dist <= 25.5:
                    on_mark = True
            # Floating dot at (69, 26), R=8.5
            if math.hypot(nx - 69.0, ny - 26.0) <= 8.5:
                on_mark = True

            r, g, b = ink if on_mark else lime
            idx = (y * size + x) * 4
            buf[idx] = r
            buf[idx + 1] = g
            buf[idx + 2] = b
            buf[idx + 3] = int(round(alpha * 255))
    return bytes(buf)


def main():
    out_dir = sys.argv[1]
    sizes = [
        ("icon_16x16.png", 16),
        ("icon_16x16@2x.png", 32),
        ("icon_32x32.png", 32),
        ("icon_32x32@2x.png", 64),
        ("icon_128x128.png", 128),
        ("icon_128x128@2x.png", 256),
        ("icon_256x256.png", 256),
        ("icon_256x256@2x.png", 512),
        ("icon_512x512.png", 512),
        ("icon_512x512@2x.png", 1024),
    ]
    cache = {}
    for fname, sz in sizes:
        if sz not in cache:
            cache[sz] = render_icon(sz)
        write_png(os.path.join(out_dir, fname), sz, sz, cache[sz])


if __name__ == "__main__":
    main()
