#include "files.h"
#include "arguments.h"
#include "sys.h"
#include "newfile.h"
#include "disk.h"
#include <ctype.h>
#include <string.h>

static RosContext session;
static RosArguments current_args, child_args;

static int argument_request(RosArguments *q) {
    unsigned i, end = 0;
    if (q->op == ROS_ARGS_GET || q->op == ROS_ARGS_GET_CHILD) {
        memcpy(q, q->op == ROS_ARGS_GET ? &current_args : &child_args, sizeof(*q));
        return 0;
    }
    if (q->count >= ROS_MAX_ARGS) return FS_RANGE;
    for (i = 0; i < q->count; ++i) {
        while (end < ROS_ARG_BYTES && q->strings[end]) ++end;
        if (end++ == ROS_ARG_BYTES) return FS_RANGE;
    }
    q->program[sizeof(q->program)-1] = 0;
    if (q->op == ROS_ARGS_START) {
        memcpy(&current_args, q, sizeof(*q));
        child_args.count = 0;
    } else memcpy(&child_args, q, sizeof(*q));
    return 0;
}
/* q arrives with its absolute guest bank, so pointers in the finished vector
 * remain valid when execution switches back to the application's GP and SB. */
static int startup_vector(RosStartup *q) {
    char *p = q->strings;
    unsigned i;
    strcpy(q->program, current_args.program);
    memcpy(p, current_args.strings, sizeof(q->strings));
    q->argv[0] = q->program;
    for (i = 1; i <= current_args.count; ++i) {
        q->argv[i] = p;
        while (*p) ++p;
        ++p;
    }
    q->argc = i;
    q->argv[i] = 0;
    return 0;
}
static NewFile writer;
static int writing;

void fs_end_program(void) { writing = 0; }

static int sep(int c) { return c == '/' || c == '\\'; }

/* Resolve every parent strictly: the old read-only lookup pads/truncates 8.3. */
static int locate(Fat16Fs *fs, unsigned cwd, char *path, unsigned *parent, char *leaf) {
    Fat16DirEnt ent;
    unsigned n;
    if (path[0] && path[1] == ':') {
        if (toupper(path[0]) != 'C') return FS_NAME;
        path += 2;
    }
    if (sep(*path)) cwd = 0;
    while (sep(*path)) ++path;
    for (;;) {
        n = 0;
        while (*path && !sep(*path)) {
            if (n == 12) return FS_NAME;
            leaf[n++] = *path++;
        }
        leaf[n] = 0;
        if (n && strcmp(leaf, ".") && strcmp(leaf, "..") && !file_valid_name(leaf)) return FS_NAME;
        if (!*path) break;
        if (strcmp(leaf, ".") && (cwd || strcmp(leaf, ".."))) {
            if (fat16_lookup(fs, cwd, leaf, &ent)) return FAT16_ERR_NOTFOUND;
            if (!(ent.attr & FAT16_ATTR_DIR)) return FAT16_ERR_NOTDIR;
            cwd = ent.cluster;
        }
        while (sep(*path)) ++path;
    }
    *parent = cwd;
    return 0;
}

static int stat_leaf(Fat16Fs *fs, unsigned parent, char *name, Fat16DirEnt *ent) {
    if (!*name || !strcmp(name, ".") || (!parent && !strcmp(name, ".."))) {
        memset(ent, 0, sizeof(*ent));
        ent->attr = FAT16_ATTR_DIR;
        ent->cluster = parent;
        return 0;
    }
    return fat16_lookup(fs, parent, name, ent);
}

static int copy_contents(NewFile *dest, Fat16DirEnt *src) {
    unsigned char block[256];
    unsigned c = src->cluster;
    uint32_t remain = src->size;
    while (remain) {
        uint32_t pos, left;
        if (c < 2 || c >= dest->limit) return FS_DISK;
        pos = fat16_cluster_off(&dest->fs, c);
        left = dest->fs.cluster_bytes < remain ? dest->fs.cluster_bytes : remain;
        remain -= left;
        while (left) {
            unsigned n = left > sizeof(block) ? sizeof(block) : (unsigned)left;
            int rc;
            disk_read(pos, block, n);
            rc = file_append(dest, block, n);
            if (rc) return rc;
            left -= n;
            pos += n;
        }
        c = fat16_fat_next(&dest->fs, c);
    }
    return file_publish(dest);
}

static int terminated_path(const char *s) {
    unsigned i;
    for (i = 0; i < ROS_PATH; ++i) if (!s[i]) return 1;
    return 0;
}

int fs_request(RosFile *q) {
    Fat16Fs fs;
    NewFile from, to;
    char leaf[13];
    unsigned parent, op = q->op;
    int rc, exists;
    if (op == ROS_ARGS_VECTOR) return startup_vector((RosStartup *)q);
    if (op >= ROS_ARGS_GET && op <= ROS_ARGS_GET_CHILD) return argument_request((RosArguments *)q);
    if (op == FS_CONTEXT_GET || op == FS_CONTEXT_SET || op == FS_CONTEXT_EXEC) {
        if (op == FS_CONTEXT_EXEC) {
            RosContext *ctx = (RosContext *)q;
            RosExecCookie *frame = (RosExecCookie *)ctx->cookie;
            if (writing) return FS_BUSY;
            if (!ctx->child[0] || !terminated_path(ctx->child) || !terminated_path(ctx->cwd) ||
                frame->resume_bank < ROS_IMEM_APP || frame->resume_bank >= 8 ||
                frame->resume_pc >= 64000U || frame->data_banks < 2 ||
                frame->data_banks > 32) return FS_RANGE;
        }
        if (op != FS_CONTEXT_GET) memcpy(&session, q, sizeof(session));
        else memcpy(q, &session, sizeof(session));
        return 0;
    }
    if (op == FS_ABORT) { writing = 0; return 0; }
    if (op == FS_WRITE || op == FS_CLOSE) {
        if (!writing) return FS_DENIED;
        if (op == FS_WRITE) {
            if (q->count > ROS_CHUNK) return FS_RANGE;
            rc = file_append(&writer, q->data, q->count);
            if (rc) writing = 0;
            return rc;
        }
        writing = 0;
        return file_publish(&writer);
    }
    if (fat16_mount(&fs)) return FS_DISK;
    if (op == FS_NEXT) return fat16_dir_next(&fs, &q->cursor, &q->entry);
    rc = locate(&fs, q->cwd, q->src, &parent, leaf);
    if (rc) return rc;
    if (op == FS_STAT || op == FS_READ || op == FS_FIRST) {
        rc = stat_leaf(&fs, parent, leaf, &q->entry);
        if (rc || op == FS_STAT) return rc;
        if (op == FS_FIRST) {
            if (!(q->entry.attr & FAT16_ATTR_DIR)) return FAT16_ERR_NOTDIR;
            fat16_dir_open(&fs, q->entry.cluster, &q->cursor);
            return fat16_dir_next(&fs, &q->cursor, &q->entry);
        }
        if (q->entry.attr & FAT16_ATTR_DIR) return FAT16_ERR_ISDIR;
        if (q->count > ROS_CHUNK) return FS_RANGE;
        return fat16_read_at(&fs, q->entry.cluster, q->entry.size, q->offset, q->data, q->count);
    }
    if (writing) return FS_BUSY;
    if (!file_valid_name(leaf)) return FS_NAME;
    if (op == FS_CREATE || op == FS_MKDIR) {
        rc = file_begin(op == FS_CREATE ? &writer : &to, parent, leaf);
        if (op == FS_CREATE && q->replace && rc == FS_EXISTS) rc = file_replace(&writer);
        if (rc) return rc;
        if (op == FS_MKDIR) return file_mkdir(&to);
        writing = 1;
        return 0;
    }
    rc = file_probe(&from, parent, leaf);
    if (rc != FS_EXISTS) return rc == 0 || rc == FS_FULL ? FAT16_ERR_NOTFOUND : rc;
    if (op == FS_MOVE || op == FS_RMDIR) {
        Fat16DirEnt cwd;
        if (file_contains(&from, q->cwd) ||
            (!fat16_resolve(&fs, 0, session.cwd, &cwd) && file_contains(&from, cwd.cluster)))
            return FS_DENIED;
    }
    if (op == FS_RMDIR || op == FS_DELETE) return file_erase(&from, op == FS_RMDIR);
    if (op != FS_COPY && op != FS_MOVE) return FS_DENIED;
    rc = stat_leaf(&fs, parent, leaf, &q->entry);
    if (rc) return rc;
    if (op == FS_COPY && (q->entry.attr & FAT16_ATTR_DIR)) return FAT16_ERR_ISDIR;
    rc = locate(&fs, q->cwd, q->dst, &parent, leaf);
    if (rc) return rc;
    rc = file_probe(&to, parent, leaf);
    exists = rc == FS_EXISTS;
    if (rc && rc != FS_FULL && !exists) return rc;
    if (exists && from.slot == to.slot) return FS_SAME;
    if (exists && !q->replace) return FS_EXISTS;
    if (op == FS_MOVE) return file_move(&from, &to, exists);
    rc = exists ? file_replace(&to) : file_prepare(&to);
    if (rc) return rc;
    return copy_contents(&to, &q->entry);
}
