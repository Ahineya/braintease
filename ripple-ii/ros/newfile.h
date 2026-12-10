#ifndef RIPPLE_II_NEWFILE_H
#define RIPPLE_II_NEWFILE_H
#include "fat16.h"

/* Each writer owns its staged cluster chain. Until publish,
 * the new file has no visible directory entry. A full subdirectory may grow. */
typedef struct {
    Fat16Fs fs;
    char name[11];
    uint32_t slot, next_end, length, write_at, cluster_left;
    unsigned first_cluster, cluster, limit, parent, tail, old_cluster, attr, long_name;
} NewFile;

enum { FILE_EXISTS = -32, FILE_NAME = -33, FILE_FULL = -34, FILE_DISK = -35 };
int file_probe(NewFile *f, unsigned cwd, const char *name);
int file_prepare(NewFile *f);
int file_contains(NewFile *f, unsigned child);
int file_erase(NewFile *f, int directory);
int file_mkdir(NewFile *f);
int file_move(NewFile *from, NewFile *to, int replace);
int file_replace(NewFile *f);
int file_valid_name(const char *name);
int file_begin(NewFile *file, unsigned cwd, const char *name);
int file_append(NewFile *file, const unsigned char *data, unsigned count);
void file_cancel(NewFile *file);
int file_publish(NewFile *file);
#endif
