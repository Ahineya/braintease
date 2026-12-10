#include "newfile.h"

int tape_op(unsigned op);

static unsigned word_at(const unsigned char *p) {
    return p[0] | (p[1] << 8);
}

/* Each header or block has its own little-endian CRC-16/CCITT-FALSE. */
static int read_packet(unsigned char *p, unsigned length) {
    unsigned crc = 0xffff, i, bit;
    int c;
    for (i = 0; i < length + 2; ++i) {
        c = tape_op(4);
        if (c < 0) return c;
        p[i] = c;
        if (i < length) {
            crc ^= (unsigned)c << 8;
            for (bit = 0; bit < 8; ++bit)
                crc = (crc & 0x8000) ? (crc << 1) ^ 0x1021 : crc << 1;
        }
    }
    return crc == word_at(p + length) ? 0 : -17;
}

static int copy_record(NewFile *file) {
    unsigned char packet[132];
    unsigned sequence = 0, count, space, offset, size;
    uint32_t remaining;
    int rc = read_packet(packet, 12);
    if (rc) return rc;
    if (word_at(packet) != 0x4952 || word_at(packet + 2) != 0x3154) return -16;
    space = word_at(packet + 4);
    offset = word_at(packet + 8);
    count = word_at(packet + 10);
    if (space > 1 || !count || (uint32_t)offset + count > 64000UL) return -16;
    remaining = (uint32_t)count * (space ? 2 : 8);
    rc = file_append(file, packet, 14);
    while (!rc && remaining) {
        size = remaining > 128 ? 128 : (unsigned)remaining;
        rc = read_packet(packet, size + 2);
        if (rc) return rc;
        if (word_at(packet) != sequence++) return -16;
        rc = file_append(file, packet, size + 4);
        remaining -= size;
    }
    return rc;
}

int k_tape_get(unsigned cwd, const char *name) {
    NewFile file;
    int rc = file_begin(&file, cwd, name);
    if (rc) return rc;
    rc = tape_op(1);
    if (rc < 0) return rc;
    rc = copy_record(&file);
    tape_op(3);
    if (rc) { file_cancel(&file); return rc; }
    return file_publish(&file);
}
