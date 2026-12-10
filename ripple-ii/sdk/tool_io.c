/* Seekable input and transactional sequential output for the portable tools. */
#include <ctype.h>
#include <stdlib.h>
#include <string.h>
#include "tools.h"
#include "files.h"

struct tool_file {
    RosFile io;
    unsigned long pos, size;
    unsigned used, index;
    int writing, error;
};

static int request(FILE *f, unsigned op) {
    f->io.op = op;
    return ros_file(&f->io);
}

FILE *fopen(const char *name, const char *mode) {
    RosContext ctx;
    FILE *f;
    int rc;
    if (strlen(name) >= ROS_PATH) return NULL;
    f = allocate_zeroed(sizeof(*f));
    ctx.op = FS_CONTEXT_GET;
    if (ros_context(&ctx)) { free(f); return NULL; }
    strcpy(f->io.src, ctx.cwd);
    rc = request(f, FS_STAT);
    if (rc >= 0) {
        f->io.cwd = f->io.entry.cluster;
        strcpy(f->io.src, name);
        f->writing = mode[0] == 'w';
        f->io.replace = 1;
        rc = request(f, f->writing ? FS_CREATE : FS_STAT);
        if (!f->writing && rc >= 0) {
            if (f->io.entry.attr & FAT16_ATTR_DIR) rc = FAT16_ERR_ISDIR;
            f->size = f->io.entry.size;
        }
    }
    if (rc < 0) { free(f); return NULL; }
    return f;
}

int getc(FILE *f) {
    int n;
    if (f->error || f->pos >= f->size) return EOF;
    if (f->index == f->used) {
        f->io.offset = f->pos;
        f->io.count = ROS_CHUNK;
        n = request(f, FS_READ);
        if (n <= 0) { f->error = 1; return EOF; }
        f->index = 0;
        f->used = n;
    }
    f->pos++;
    return f->io.data[f->index++];
}

size_t fread(void *dst, size_t size, size_t count, FILE *f) {
    unsigned char *p = dst;
    size_t i, j;
    if (!size) return 0;
    for (i = 0; i < count; i++)
        for (j = 0; j < size; j++) {
            int c = getc(f);
            if (c == EOF) return i;
            *p++ = c;
        }
    return count;
}

int fseek(FILE *f, long off, int origin) {
    if (f->writing || (origin != SEEK_SET && origin != SEEK_END)) return -1;
    if (origin == SEEK_END) {
        if (off > 0 || off < -(long)f->size) return -1;
        off += (long)f->size;
    }
    if (off < 0 || (unsigned long)off > f->size) return -1;
    f->pos = off;
    f->index = f->used = 0;
    return 0;
}
void rewind(FILE *f) { fseek(f, 0, SEEK_SET); }
long ftell(FILE *f) { return (long)f->pos; }
int ferror(FILE *f) { return f->error; }

int fflush(FILE *f) {
    if (f->writing && f->used && !f->error) {
        f->io.count = f->used;
        if (request(f, FS_WRITE) < 0) f->error = 1;
        f->used = 0;
    }
    return f->error ? -1 : 0;
}
int putc(int c, FILE *f) {
    if (f->used == ROS_CHUNK && fflush(f)) return EOF;
    if (f->error) return EOF;
    f->io.data[f->used++] = (unsigned char)c;
    f->pos++;
    return (unsigned char)c;
}
int fputs(const char *s, FILE *f) {
    while (*s) if (putc(*s++, f) == EOF) return EOF;
    return 0;
}
int fclose(FILE *f) {
    int rc = 0;
    if (f->writing) {
        rc = fflush(f);
        if (rc) request(f, FS_ABORT);
        else rc = request(f, FS_CLOSE);
    }
    free(f);
    return rc;
}

long tool_integer(const char *text) {
    const char *s = text;
    unsigned long n = 0, limit;
    int digit, base = 10, negative = *s == '-';
    if (negative || *s == '+') s++;
    if (*s == '0') {
        base = 8;
        if (s[1] == 'x' || s[1] == 'X') { base = 16; s += 2; }
    }
    limit = negative ? 2147483648UL : 2147483647UL;
    if (!*s) fatal("invalid integer '%s'", text);
    while (*s) {
        int c = toupper((unsigned char)*s++);
        digit = c >= '0' && c <= '9' ? c-'0' : c >= 'A' && c <= 'F' ? c-'A'+10 : -1;
        if (digit < 0 || digit >= base || n > (limit - digit) / base)
            fatal("invalid integer '%s'", text);
        n = n * base + digit;
    }
    return negative ? (long)(0UL-n) : (long)n;
}

int tool_extension(const char *src, const char *ext) {
    const char *p = strrchr(src, '.');
    if (!p) return 0;
    p++;
    while (*ext) {
        if (toupper((unsigned char)*p++) != *ext++) return 0;
    }
    return *p == 0;
}

void tool_path(char *dest, const char *src, const char *extension) {
    char *dot;
    if (strlen(src) >= ROS_PATH) fatal("path too long");
    strcpy(dest, src);
    dot = strrchr(dest, '.');
    strcpy(dot + 1, extension); /* Callers require a three-character extension. */
}
