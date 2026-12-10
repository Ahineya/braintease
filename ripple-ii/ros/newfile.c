#include "newfile.h"
#include "disk.h"
#include <ctype.h>
#include <mmio.h>

/* Parse a single FAT short name without truncating it or folding punctuation. */
static int short_name(const char *in, char *out) {
    unsigned base = 0, ext = 0, dot = 0, i;
    int c;
    for (i = 0; i < 11; ++i) out[i] = ' ';
    while ((c = *in++) != 0) {
        if (c == '.') {
            if (dot || !base) return FILE_NAME;
            dot = 1;
            continue;
        }
        if (c <= 32 || c >= 127 || c == '"' || c == '*' || c == '+' ||
            c == ',' || c == '/' || c == ':' || c == ';' || c == '<' ||
            c == '=' || c == '>' || c == '?' || c == '[' || c == '\\' ||
            c == ']' || c == '|') return FILE_NAME;
        if ((!dot && base == 8) || (dot && ext == 3)) return FILE_NAME;
        if (dot) out[8 + ext++] = toupper(c);
        else out[base++] = toupper(c);
    }
    return (!base || (dot && !ext)) ? FILE_NAME : 0;
}

static int find_slot(NewFile *f, unsigned dir) {
    uint32_t pos, end, steps = 0;
    if (dir >= f->limit || dir == 1) return FILE_DISK;
    for (;;) {
        if (dir == 0) {
            pos = f->fs.root_offset;
            end = pos + 32UL * f->fs.root_entries;
        } else {
            pos = fat16_cluster_off(&f->fs, dir);
            end = pos + f->fs.cluster_bytes;
        }
        for (; pos < end; pos += 32) {
            unsigned first = disk_read8(pos);
            if (!first || first == 0xe5) {
                if (!f->slot) f->slot = pos;
                if (!first) {
                    /* The entries after an end marker may contain old names. */
                    if (f->slot == pos) {
                        if (pos + 32 < end) f->next_end = pos + 32;
                        else if (dir) {
                            unsigned next = fat16_fat_next(&f->fs, dir);
                            if (!fat16_is_eof(next)) {
                                if (next < 2 || next >= f->limit) return FILE_DISK;
                                f->next_end = fat16_cluster_off(&f->fs, next);
                            }
                        }
                    }
                    return 0;
                }
            } else {
                unsigned i = 0;
                while (i < 11 && disk_read8(pos + i) == f->name[i]) ++i;
                if (i == 11) return FILE_EXISTS;
            }
        }
        if (!dir) break;
        dir = fat16_fat_next(&f->fs, dir);
        if (fat16_is_eof(dir)) break;
        if (dir < 2 || dir >= f->limit || ++steps >= f->limit) return FILE_DISK;
    }
    return f->slot ? 0 : FILE_FULL;
}

int file_begin(NewFile *f, unsigned cwd, const char *name) {
    uint32_t data_sector, clusters;
    int rc = short_name(name, f->name);
    if (rc) return rc;
    if (fat16_mount(&f->fs) != FAT16_OK) return FILE_DISK;
    data_sector = f->fs.data_offset / f->fs.bytes_per_sec;
    if (data_sector >= f->fs.total_secs) return FILE_DISK;
    clusters = (f->fs.total_secs - data_sector) / f->fs.sec_per_clus;
    if (clusters < 4085 || clusters + 2 > 0xfff0UL ||
        clusters + 2 > (uint32_t)f->fs.secs_per_fat * f->fs.bytes_per_sec / 2) return FILE_DISK;
    f->limit = (unsigned)(clusters + 2);
    f->slot = f->next_end = f->length = f->cluster_left = 0;
    f->cluster = 1;
    return find_slot(f, cwd);
}

static unsigned next_free(NewFile *f, unsigned after) {
    unsigned c;
    for (c = after + 1; c < f->limit; ++c)
        if (!fat16_fat_next(&f->fs, c)) return c;
    return 0;
}

int file_append(NewFile *f, const unsigned char *data, unsigned count) {
    while (count--) {
        if (!f->cluster_left) {
            f->cluster = next_free(f, f->cluster);
            if (!f->cluster) return FILE_FULL;
            f->write_at = fat16_cluster_off(&f->fs, f->cluster);
            f->cluster_left = f->fs.cluster_bytes;
        }
        disk_write8(f->write_at++, *data++);
        --f->cluster_left;
        ++f->length;
    }
    return 0;
}

static void set_fat(Fat16Fs *fs, unsigned cluster, unsigned value) {
    uint32_t pos = fs->fat_offset + 2UL * cluster;
    uint32_t stride = (uint32_t)fs->secs_per_fat * fs->bytes_per_sec;
    unsigned i;
    for (i = 0; i < fs->num_fats; ++i) {
        disk_write8(pos, value & 255);
        disk_write8(pos + 1, value >> 8);
        pos += stride;
    }
}

static int flush_disk(void) {
    storage_commit_all();
    return (mmio_read(MMIO_STORE_CTL) & STORE_CTL_ERROR) ? FILE_DISK : 0;
}

int file_publish(NewFile *f) {
    unsigned first, current, next, i;
    if (flush_disk()) return FILE_DISK;
    first = f->length ? next_free(f, 1) : 0;
    current = first;
    while (current) {
        next = current == f->cluster ? 0 : next_free(f, current);
        if (!next && current != f->cluster) return FILE_DISK;
        set_fat(&f->fs, current, next ? next : 0xffff);
        current = next;
    }
    if (flush_disk()) return FILE_DISK;
    /* Publish the first name byte last, after the chain and complete entry. */
    if (f->next_end) disk_write8(f->next_end, 0);
    for (i = 1; i < 32; ++i) {
        unsigned value = 0;
        if (i < 11) value = f->name[i];
        if (i == 11) value = FAT16_ATTR_ARCHIVE;
        if (i == 26) value = first & 255;
        if (i == 27) value = first >> 8;
        if (i >= 28) value = (unsigned)(f->length >> ((i - 28) * 8)) & 255;
        disk_write8(f->slot + i, value);
    }
    disk_write8(f->slot, f->name[0]);
    return flush_disk();
}
