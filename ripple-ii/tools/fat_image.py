"""Read a root file from a Ripple II FAT16 image."""
import struct


def file_bytes(image, name):
    bps, spc, reserved, fats, entries = struct.unpack_from("<HBHBH", image, 11)
    fat_size = struct.unpack_from("<H", image, 22)[0] * bps
    fat = image[reserved * bps:reserved * bps + fat_size]
    root = reserved * bps + fats * fat_size
    assert fat == image[root - fat_size:root]
    data = root + ((entries * 32 + bps - 1) // bps) * bps
    for pos in range(root, root + entries * 32, 32):
        if image[pos] == 0:
            break
        if image[pos:pos + 11] != name:
            continue
        cluster, size = struct.unpack_from("<HI", image, pos + 26)
        raw = bytearray()
        while 2 <= cluster < 0xfff0:
            offset = data + (cluster - 2) * bps * spc
            raw.extend(image[offset:offset + bps * spc])
            cluster = struct.unpack_from("<H", fat, cluster * 2)[0]
            assert len(raw) < size + bps * spc
        assert cluster >= 0xfff8 and len(raw) >= size
        return raw[:size]
    return None
