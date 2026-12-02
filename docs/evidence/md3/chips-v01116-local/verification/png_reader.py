#!/usr/bin/env python3
"""Small standard-library PNG reader for original Surface screenshots."""

import struct
import zlib


PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read_png(data):
    require(data[:8] == PNG_SIGNATURE, "PNG signature differs")
    width = height = channels = None
    compressed = []
    offset = 8
    ended = False
    while offset + 12 <= len(data):
        size, kind = struct.unpack_from(">I4s", data, offset)
        start, end = offset + 8, offset + 8 + size
        require(end + 4 <= len(data), "PNG chunk is truncated")
        content = data[start:end]
        crc = struct.unpack_from(">I", data, end)[0]
        require(zlib.crc32(kind + content) == crc, "PNG chunk CRC differs")
        offset = end + 4
        if kind == b"IHDR":
            require(width is None and len(content) == 13, "PNG IHDR is duplicated or malformed")
            width, height, depth, color, compression, filtering, interlace = struct.unpack(
                ">IIBBBBB", content
            )
            require(depth == 8 and color in (2, 6)
                    and (compression, filtering, interlace) == (0, 0, 0),
                    "PNG must be non-interlaced RGB8 or RGBA8")
            channels = 4 if color == 6 else 3
        elif kind == b"IDAT":
            compressed.append(content)
        elif kind == b"IEND":
            ended = True
            break
    require(ended and offset == len(data) and compressed and width and height and channels,
            "PNG is incomplete")
    raw = zlib.decompress(b"".join(compressed))
    stride = width * channels
    require(len(raw) == (stride + 1) * height, "PNG scanline sizes differ")
    previous = bytes(stride)
    rows = []
    for y in range(height):
        begin = y * (stride + 1)
        filter_type = raw[begin]
        scanline = bytearray(raw[begin + 1:begin + 1 + stride])
        require(filter_type <= 4, "PNG filter is unknown")
        if filter_type:
            for x in range(stride):
                left = scanline[x - channels] if x >= channels else 0
                above = previous[x]
                upper_left = previous[x - channels] if x >= channels else 0
                if filter_type == 1:
                    predictor = left
                elif filter_type == 2:
                    predictor = above
                elif filter_type == 3:
                    predictor = (left + above) // 2
                else:
                    estimate = left + above - upper_left
                    distances = (abs(estimate - left), abs(estimate - above),
                                 abs(estimate - upper_left))
                    predictor = (left, above, upper_left)[distances.index(min(distances))]
                scanline[x] = (scanline[x] + predictor) & 255
        previous = scanline
        if channels == 3:
            rgba = bytearray(width * 4)
            for x in range(width):
                rgba[x * 4:x * 4 + 3] = scanline[x * 3:x * 3 + 3]
                rgba[x * 4 + 3] = 255
            rows.append(bytes(rgba))
        else:
            rows.append(bytes(scanline))
    return width, height, rows
