#!/usr/bin/env python3
"""Draw assets/icons/app.png: a window with a sidebar and a lit row.

Uses only the standard library. Shapes are signed distances in a 1024 grid,
so edges are antialiased without supersampling. Change the colors and the
shapes below, or replace the PNG with your own of 1024 by 1024 pixels.
"""
import math, pathlib, struct, zlib

SIZE = 1024
OUT = pathlib.Path(__file__).resolve().parent.parent / "assets/icons/app.png"
TILE, EDGE = (23, 26, 32), (58, 65, 80)
PANE, LAMP, ACTION = (62, 70, 86), (255, 201, 74), (79, 157, 255)

# Left, top, right, bottom, corner radius and color, from back to front.
SHAPES = [
    (244, 268, 432, 756, 36, PANE),
    (480, 268, 780, 756, 36, PANE),
    (278, 312, 398, 352, 20, LAMP),
    (278, 392, 398, 420, 14, (142, 150, 166)),
    (278, 460, 370, 488, 14, (142, 150, 166)),
    (528, 316, 732, 356, 20, (221, 225, 233)),
    (528, 400, 690, 428, 14, (142, 150, 166)),
    (528, 640, 652, 708, 26, ACTION),
]


def box(x, y, left, top, right, bottom, radius):
    dx = abs(x - (left + right) / 2) - (right - left) / 2 + radius
    dy = abs(y - (top + bottom) / 2) - (bottom - top) / 2 + radius
    return math.hypot(max(dx, 0), max(dy, 0)) + min(max(dx, dy), 0) - radius


def blend(under, over, distance):
    cover = max(0, min(1, 0.5 - distance))
    return tuple(u + (o - u) * cover for u, o in zip(under, over))


rows = bytearray()
for j in range(SIZE):
    rows.append(0)
    y = j + 0.5
    near = [shape for shape in SHAPES if shape[1] - 1 < y < shape[3] + 1]
    for i in range(SIZE):
        x = i + 0.5
        tile = box(x, y, 100, 100, 924, 924, 184)
        if tile > 1:
            rows += b"\0\0\0\0"
            continue
        color = blend(EDGE, TILE, tile + 10)
        for *place, fill in near:
            color = blend(color, fill, box(x, y, *place))
        alpha = max(0, min(1, 0.5 - tile))
        rows += bytes(round(c) for c in color) + bytes([round(alpha * 255)])


def chunk(kind, data):
    body = kind + data
    return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))


OUT.write_bytes(b"\x89PNG\r\n\x1a\n"
                + chunk(b"IHDR", struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(bytes(rows), 9)) + chunk(b"IEND", b""))
