#!/usr/bin/env python3
"""Capture production Surface Gallery frames using its public interfaces."""

import base64
import ipaddress
import json
import socket
import struct
import subprocess
import time
from urllib.parse import urlsplit
import zlib


PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def read_png(data):
    require(data[:8] == PNG_SIGNATURE, "PNG signature failed")
    width, height, channels = None, None, None
    compressed = []
    offset = 8
    closed = False
    while offset + 12 <= len(data):
        size, kind = struct.unpack_from(">I4s", data, offset)
        start, end = offset + 8, offset + 8 + size
        require(end + 4 <= len(data), "PNG chunk was truncated")
        content = data[start:end]
        expected_crc = struct.unpack_from(">I", data, end)[0]
        require(zlib.crc32(kind + content) == expected_crc, "PNG chunk CRC failed")
        offset = end + 4
        if kind == b"IHDR":
            width, height, depth, color, comp, filtering, interlace = struct.unpack(">IIBBBBB", content)
            require(depth == 8 and color in (2, 6)
                    and (comp, filtering, interlace) == (0, 0, 0),
                    "Screenshot must use non-interlaced RGB8 or RGBA8")
            channels = 4 if color == 6 else 3
        elif kind == b"IDAT":
            compressed.append(content)
        elif kind == b"IEND":
            closed = True
            break
    require(closed and offset == len(data) and compressed and width and height,
            "Incomplete PNG")
    decoded = zlib.decompress(b"".join(compressed))
    raw_stride = width * channels
    require(len(decoded) == (raw_stride + 1) * height, "PNG scanline sizes differ")
    previous = bytes(raw_stride)
    rows = []
    for y in range(height):
        origin = y * (raw_stride + 1)
        filter_type = decoded[origin]
        result = bytearray(decoded[origin + 1 : origin + 1 + raw_stride])
        require(filter_type < 5, "Unknown PNG row filter")
        if filter_type:
            for x in range(raw_stride):
                a = result[x - channels] if x >= channels else 0
                b = previous[x]
                c = previous[x - channels] if x >= channels else 0
                if filter_type == 1:
                    predictor = a
                elif filter_type == 2:
                    predictor = b
                elif filter_type == 3:
                    predictor = (a + b) // 2
                else:
                    p = a + b - c
                    distance = (abs(p - a), abs(p - b), abs(p - c))
                    predictor = (a, b, c)[distance.index(min(distance))]
                result[x] = (result[x] + predictor) & 255
        previous = result
        if channels == 3:
            expanded = bytearray(width * 4)
            for x in range(width):
                expanded[x * 4:x * 4 + 3] = result[x * 3:x * 3 + 3]
                expanded[x * 4 + 3] = 255
            rows.append(bytes(expanded))
        else:
            rows.append(bytes(result))
    return width, height, rows


