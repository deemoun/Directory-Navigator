#!/usr/bin/env python3
"""Export approved DN artwork. Pillow is needed only to regenerate assets."""
from pathlib import Path
import struct

SIZES = (16, 32, 48, 64, 128, 256, 512, 1024)


def windows_resource(ico):
    reserved, kind, count = struct.unpack_from('<HHH', ico)
    if reserved or kind != 1 or not 1 <= count <= 32:
        raise ValueError('Invalid icon header')

    def record(kind, name, data, flags=0x1030):
        header = struct.pack('<IIHHHHIHHII', len(data), 32, 0xffff, kind,
                             0xffff, name, 0, flags, 0, 0, 0)
        return header + data + b'\0' * (-len(data) % 4)

    result = record(0, 0, b'', 0)
    group = struct.pack('<HHH', 0, 1, count)
    for i in range(count):
        w, h, colors, zero, planes, bits, length, offset = struct.unpack_from('<BBBBHHII', ico, 6 + i * 16)
        if zero or not length or offset < 6 + count * 16 or offset + length > len(ico):
            raise ValueError('Invalid icon image')
        result += record(3, i + 1, ico[offset:offset + length])
        group += struct.pack('<BBBBHHIH', w, h, colors, 0, planes, bits, length, i + 1)
    return result + record(14, 1, group)


def main():
    from PIL import Image
    root = Path(__file__).resolve().parents[1] / 'packaging/icons'
    image = Image.open(root / 'dn-master.png').convert('RGBA')
    for size in SIZES:
        dest = root / f'hicolor/{size}x{size}/apps/directory-navigator.png'
        dest.parent.mkdir(parents=True, exist_ok=True)
        image.resize((size, size), Image.Resampling.NEAREST).save(dest)
    # Pre-size each representation to retain the pixel-art edges in ICO/ICNS too.
    images = [image.resize((s, s), Image.Resampling.NEAREST) for s in SIZES]
    images[5].save(root / 'dn.ico', sizes=[(s, s) for s in SIZES[:6]], append_images=images[:5])
    images[-1].save(root / 'dn.icns', append_images=images[:-1])
    (root / 'dn.res').write_bytes(windows_resource((root / 'dn.ico').read_bytes()))


if __name__ == '__main__':
    main()
