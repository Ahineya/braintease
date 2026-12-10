#include "newfile.h"
#include "disk.h"
#include "files.h"
#include <string.h>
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
    unsigned preceding_lfn = 0;
    if (dir >= f->limit || dir == 1) return FILE_DISK;
    for (;;) {
        f->tail = dir;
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
                preceding_lfn = 0;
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
                if (i == 11) {
                    f->slot = pos;
                    f->next_end = 0;
                    f->long_name = preceding_lfn;
                    return FILE_EXISTS;
                }
                preceding_lfn = disk_read8(pos + 11) == FAT16_ATTR_LFN;
            }
        }
        if (!dir) break;
        dir = fat16_fat_next(&f->fs, dir);
        if (fat16_is_eof(dir)) break;
        if (dir < 2 || dir >= f->limit || ++steps >= f->limit) return FILE_DISK;
    }
    return f->slot ? 0 : FILE_FULL;
}

int file_probe(NewFile *f, unsigned cwd, const char *name) {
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
    f->first_cluster = 0;
    f->cluster = 1;
    f->parent = cwd;
    f->attr = FAT16_ATTR_ARCHIVE;
    f->old_cluster = f->long_name = 0;
    return find_slot(f, cwd);
}

static unsigned next_free(NewFile *f, unsigned after) {
    unsigned c;
    for (c = after + 1; c < f->limit; ++c)
        if (!fat16_fat_next(&f->fs, c)) return c;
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

static void release_chain(NewFile *f, unsigned c) {
    while (c >= 2 && c < f->limit) {
        unsigned next = fat16_fat_next(&f->fs, c);
        set_fat(&f->fs, c, 0);
        c = next;
    }
}

void file_cancel(NewFile *f) {
    if (f->first_cluster) {
        release_chain(f, f->first_cluster);
        f->first_cluster = 0;
        flush_disk();
    }
}

int file_append(NewFile *f, const unsigned char *data, unsigned count) {
    while (count--) {
        if (!f->cluster_left) {
            unsigned next = next_free(f, f->cluster);
            if (!next) {
                file_cancel(f);
                return FILE_FULL;
            }
            set_fat(&f->fs, next, 0xffff);
            if (f->first_cluster) set_fat(&f->fs, f->cluster, next);
            else f->first_cluster = next;
            f->cluster = next;
            f->write_at = fat16_cluster_off(&f->fs, f->cluster);
            f->cluster_left = f->fs.cluster_bytes;
        }
        disk_write8(f->write_at++, *data++);
        --f->cluster_left;
        ++f->length;
    }
    return 0;
}

int file_valid_name(const char *name) {
    char packed[11];
    return short_name(name, packed) == 0;
}

static void set_word(uint32_t pos, unsigned value) {
    disk_write8(pos, value & 255);
    disk_write8(pos + 1, value >> 8);
}

static void clear_cluster(NewFile *f, unsigned c) {
    uint32_t pos = fat16_cluster_off(&f->fs, c), end = pos + f->fs.cluster_bytes;
    while (pos < end) disk_write8(pos++, 0);
}

int file_prepare(NewFile *f) {
    unsigned c;
    if (f->slot) return 0;
    if (!f->tail) return FILE_FULL;
    c = next_free(f, 1);
    if (!c) return FILE_FULL;
    clear_cluster(f, c);
    if (flush_disk()) return FILE_DISK;
    set_fat(&f->fs, c, 0xffff);
    set_fat(&f->fs, f->tail, c);
    f->slot = fat16_cluster_off(&f->fs, c);
    return flush_disk();
}

int file_begin(NewFile *f, unsigned cwd, const char *name) {
    int rc = file_probe(f, cwd, name);
    return rc == FILE_FULL ? file_prepare(f) : rc;
}

static int writable_entry(NewFile *f) {
    return !f->long_name && !(disk_read8(f->slot + 11) &
        (FAT16_ATTR_READONLY | FAT16_ATTR_SYSTEM | FAT16_ATTR_VOLUME));
}

int file_replace(NewFile *f) {
    if (!writable_entry(f)) return FS_DENIED;
    if (disk_read8(f->slot + 11) & FAT16_ATTR_DIR) return FAT16_ERR_ISDIR;
    f->old_cluster = disk_read16(f->slot + 26);
    return 0;
}

int file_publish(NewFile *f) {
    unsigned first = f->first_cluster, i;
    if (flush_disk()) {
        file_cancel(f);
        return FILE_DISK;
    }
    /* Publish the first name byte last, after the chain and complete entry. */
    if (f->next_end) disk_write8(f->next_end, 0);
    for (i = 1; i < 32; ++i) {
        unsigned value = 0;
        if (i < 11) value = f->name[i];
        if (i == 11) value = f->attr;
        if (i == 26) value = first & 255;
        if (i == 27) value = first >> 8;
        if (i >= 28) value = (unsigned)(f->length >> ((i - 28) * 8)) & 255;
        disk_write8(f->slot + i, value);
    }
    disk_write8(f->slot, f->name[0]);
    f->first_cluster = 0;
    if (flush_disk()) return FILE_DISK;
    if (f->old_cluster) {
        release_chain(f, f->old_cluster);
        return flush_disk();
    }
    return 0;
}

int file_erase(NewFile *f, int directory) {
    unsigned c = disk_read16(f->slot + 26);
    Fat16Dir dir;
    Fat16DirEnt ent;
    if (!writable_entry(f)) return FS_DENIED;
    if (disk_read8(f->slot + 11) & FAT16_ATTR_DIR) {
        if (!directory) return FAT16_ERR_ISDIR;
        fat16_dir_open(&f->fs, c, &dir);
        while (fat16_dir_next(&f->fs, &dir, &ent))
            if (strcmp(ent.name, ".") && strcmp(ent.name, "..")) return FS_NOTEMPTY;
    } else if (directory) return FAT16_ERR_NOTDIR;
    disk_write8(f->slot, 0xe5);
    if (flush_disk()) return FILE_DISK;
    release_chain(f, c);
    return flush_disk();
}

static void dot_entry(uint32_t slot, unsigned cluster, int parent) {
    unsigned i;
    for (i = 0; i < 11; ++i) disk_write8(slot + i, i == 0 || (parent && i == 1) ? '.' : ' ');
    disk_write8(slot + 11, FAT16_ATTR_DIR);
    set_word(slot + 26, cluster);
}

int file_mkdir(NewFile *f) {
    unsigned c = next_free(f, 1), i;
    uint32_t pos;
    if (!c) return FILE_FULL;
    clear_cluster(f, c);
    pos = fat16_cluster_off(&f->fs, c);
    dot_entry(pos, c, 0);
    dot_entry(pos + 32, f->parent, 1);
    if (flush_disk()) return FILE_DISK;
    set_fat(&f->fs, c, 0xffff);
    if (flush_disk()) return FILE_DISK;
    if (f->next_end) disk_write8(f->next_end, 0);
    for (i = 1; i < 32; ++i) disk_write8(f->slot + i, i < 11 ? f->name[i] : 0);
    disk_write8(f->slot + 11, FAT16_ATTR_DIR);
    set_word(f->slot + 26, c);
    disk_write8(f->slot, f->name[0]);
    f->first_cluster = 0;
    return flush_disk();
}

/* The on-disk .. entries determine ancestry, including after a move. */
int file_contains(NewFile *f, unsigned child) {
    unsigned c = disk_read16(f->slot + 26), steps = 0;
    if (!(disk_read8(f->slot + 11) & FAT16_ATTR_DIR)) return 0;
    while (child) {
        if (child == c) return 1;
        if (child < 2 || child >= f->limit || ++steps >= f->limit) return 1;
        child = disk_read16(fat16_cluster_off(&f->fs, child) + 32 + 26);
    }
    return 0;
}

int file_move(NewFile *from, NewFile *to, int exists) {
    unsigned i, c = disk_read16(from->slot + 26);
    int dir = disk_read8(from->slot + 11) & FAT16_ATTR_DIR;
    int rc;
    if (exists && from->slot == to->slot) return FS_SAME;
    if (!writable_entry(from) || file_contains(from, to->parent)) return FS_DENIED;
    if (exists) {
        if (dir) return FS_EXISTS;
        rc = file_replace(to);
        if (rc) return rc;
    }
    if (from->parent == to->parent && !exists) {
        for (i = 0; i < 11; ++i) disk_write8(from->slot + i, to->name[i]);
        return flush_disk();
    }
    rc = file_prepare(to);
    if (rc) return rc;
    if (to->next_end) disk_write8(to->next_end, 0);
    for (i = 1; i < 32; ++i)
        disk_write8(to->slot + i, i < 11 ? to->name[i] : disk_read8(from->slot + i));
    disk_write8(to->slot, to->name[0]);
    if (flush_disk()) return FILE_DISK;
    if (dir) set_word(fat16_cluster_off(&from->fs, c) + 32 + 26, to->parent);
    disk_write8(from->slot, 0xe5);
    if (flush_disk()) return FILE_DISK;
    release_chain(to, to->old_cluster);
    return flush_disk();
}
