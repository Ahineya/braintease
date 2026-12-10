#ifndef RIPPLE_II_NEWFILE_H
#define RIPPLE_II_NEWFILE_H
#include "fat16.h"

/* Single-task DOS. Data is staged in ascending free clusters. Until publish,
 * both FATs and the directory are untouched, even if the tape ends early. */
typedef struct {
    Fat16Fs fs;
    char name[11];
    uint32_t slot, next_end, length, write_at, cluster_left;
    unsigned cluster, limit;
} NewFile;

enum { FILE_EXISTS = -32, FILE_NAME = -33, FILE_FULL = -34, FILE_DISK = -35 };
int file_begin(NewFile *file, unsigned cwd, const char *name);
int file_append(NewFile *file, const unsigned char *data, unsigned count);
int file_publish(NewFile *file);
#endif
