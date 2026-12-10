#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <ctype.h>
#include <string.h>
#include "ini.h"
#include "fat16.h"
#include "newfile.h"
#include "files.h"
#include "arguments.h"
#include "util.h"
#include "kernel_api.h"
#include "swap.h"
#include "bootmsg.h"

#define PAGE_HEIGHT 22
#define MAX_ARGS ROS_MAX_ARGS
#define LINE_SIZE ROS_LINE_SIZE
#define PATH_PARTS 8

static Fat16Fs g_fs;
static uint16_t g_cwd;
static char g_parts[PATH_PARTS][13];
static int g_nparts;
static int g_page;
static int g_lines;
static int g_abort;
static int redirected;
static int quitting;
static char search_path[LINE_SIZE];

static void print_cwd(void) {
    int i;

    printf("C:");
    if (g_nparts == 0) {
        printf("\\");
    } else {
        i = 0;
        while (i < g_nparts) {
            printf("\\%s", g_parts[i]);
            i = i + 1;
        }
    }
}

static int more_pause(void) {
    int c;

    printf("-- More --");
    c = getchar();
    printf("\r          \r");
    if (c == 'q' || c == 'Q' || c == EOF) {
        return 1;
    }
    return 0;
}

static int more_nl(void) {
    putchar('\n');
    if (!g_page) {
        return 0;
    }
    g_lines = g_lines + 1;
    if (g_lines >= PAGE_HEIGHT) {
        g_lines = 0;
        if (more_pause()) {
            g_abort = 1;
            return 1;
        }
    }
    return 0;
}

static void page_begin(int on) {
    g_page = on && !redirected;
    g_lines = 0;
    g_abort = 0;
}

/* Only unquoted > starts a redirect. Parse it separately from argv so
 * HELLO>OUT.TXT works and scripts can still receive a literal ">". */
static int split_args(const char *line, char **args, char *words, char **output) {
    int n = 0, need_file = 0;
    *output = NULL;
    for (;;) {
        char *start = words;
        int quoted = 0;
        while (*line == ' ' || *line == '\t') ++line;
        if (!*line) break;
        if (*line == '>') {
            if (need_file || *output) return -2;
            need_file = 1;
            ++line;
            continue;
        }
        if (*line == '|') *words++ = *line++;
        else while (*line && (quoted || (*line != ' ' && *line != '\t' && *line != '|' && *line != '>'))) {
            if (*line == '"') { quoted = !quoted; ++line; }
            else *words++ = *line++;
        }
        if (quoted) return -1;
        *words++ = 0;
        if (need_file) {
            if (!*start || !strcmp(start, "|")) return -2;
            *output = start;
            need_file = 0;
        } else {
            if (n == MAX_ARGS) return -1;
            args[n++] = start;
        }
    }
    return need_file || (!n && *output) ? -2 : n;
}

static int redirect(unsigned op, unsigned cwd, char *path) {
    RosFile q;
    int rc;
    q.op = op;
    q.cwd = cwd;
    if (path) strcpy(q.src, path);
    rc = ros_file(&q);
    if (rc) printf("Redirection: %s\n", ros_file_error(rc));
    return rc;
}

static int is_p_flag(char *s) {
    if (s[0] == '/' || s[0] == '-') {
        if ((s[1] == 'p' || s[1] == 'P') && s[2] == 0) {
            return 1;
        }
    }
    return 0;
}

static void help(void) {
    puts("DIR [path/pattern] [/P]  List files matching * or ?");
    puts("CD [path]           Change or show directory");
    puts("TYPE file [| MORE]  Show a text file");
    puts("MORE file           Show a text file, paged");
    puts("COPY src dst        Copy a file (asks before replacing)");
    puts("REN src name        Rename in place; MOVE src dst moves to a folder or path");
    puts("MD path / RD path   Create or remove an empty directory");
    puts("DEL path            Delete a file");
    puts("BASIC [file [args]] Start BASIC. A .BAS file also runs by name.");
    puts("NC                  Open the two-panel file manager");
    puts("CLS                 Clear the screen");
    puts("TAPE GET name       Copy next Ripple I record to a new file");
    puts("PATH [dir;dir...]   Show or change the program search path");
    puts("APPS                Browse the disk program catalog");
    puts("command > file      Write console output to a file");
    puts("HELP                This list");
    puts("EXIT                Leave the shell");
}

static void cmd_cls(void) {
    int i;

    i = 0;
    while (i < 25) {
        putchar('\n');
        i = i + 1;
    }
}

static int walk_cd(char *path) {
    uint16_t clus;
    int nparts;
    char parts[PATH_PARTS][13];
    int i;
    int n;
    char part[13];
    Fat16DirEnt ent;
    int r;
    int k;

    clus = g_cwd;
    nparts = g_nparts;
    k = 0;
    while (k < g_nparts) {
        i = 0;
        while (g_parts[k][i]) {
            parts[k][i] = g_parts[k][i];
            i = i + 1;
        }
        parts[k][i] = 0;
        k = k + 1;
    }

    i = 0;
    if (path[0] && is_path_sep((int)(unsigned char)path[0])) {
        clus = 0;
        nparts = 0;
        i = 1;
    }

    while (path[i]) {
        while (path[i] && is_path_sep((int)(unsigned char)path[i])) {
            i = i + 1;
        }
        if (!path[i]) {
            break;
        }
        n = 0;
        while (path[i] && !is_path_sep((int)(unsigned char)path[i]) && n < 12) {
            part[n] = path[i];
            n = n + 1;
            i = i + 1;
        }
        if (path[i] && !is_path_sep(path[i])) return FAT16_ERR;
        part[n] = 0;

        if (n == 1 && part[0] == '.') {
            continue;
        }
        if (n == 2 && part[0] == '.' && part[1] == '.') {
            if (clus == 0 || nparts == 0) {
                clus = 0;
                nparts = 0;
                continue;
            }
            r = fat16_lookup(&g_fs, clus, "..", &ent);
            if (r != FAT16_OK) {
                return r;
            }
            clus = ent.cluster;
            nparts = nparts - 1;
            continue;
        }

        r = fat16_lookup(&g_fs, clus, part, &ent);
        if (r != FAT16_OK) {
            return FAT16_ERR_NOTFOUND;
        }
        if ((ent.attr & FAT16_ATTR_DIR) == 0) {
            return FAT16_ERR_NOTDIR;
        }
        clus = ent.cluster;
        if (nparts >= PATH_PARTS) {
            return FAT16_ERR;
        }
        k = 0;
        while (ent.name[k] && k < 12) {
            parts[nparts][k] = ent.name[k];
            k = k + 1;
        }
        parts[nparts][k] = 0;
        nparts = nparts + 1;
    }

    g_cwd = clus;
    g_nparts = nparts;
    k = 0;
    while (k < nparts) {
        i = 0;
        while (parts[k][i]) {
            g_parts[k][i] = parts[k][i];
            i = i + 1;
        }
        g_parts[k][i] = 0;
        k = k + 1;
    }
    return FAT16_OK;
}

static void print_dirent(Fat16DirEnt *ent) {
    char name8[9];
    char ext3[4];
    int i;
    int n;

    if (ent->name[0] == '.' && ent->name[1] == 0) {
        printf(".            <DIR>");
        return;
    }
    if (ent->name[0] == '.' && ent->name[1] == '.' && ent->name[2] == 0) {
        printf("..           <DIR>");
        return;
    }

    i = 0;
    n = 0;
    while (ent->name[i] && ent->name[i] != '.' && n < 8) {
        name8[n] = ent->name[i];
        n = n + 1;
        i = i + 1;
    }
    while (n < 8) {
        name8[n] = ' ';
        n = n + 1;
    }
    name8[8] = 0;

    ext3[0] = ' ';
    ext3[1] = ' ';
    ext3[2] = ' ';
    ext3[3] = 0;
    if (ent->name[i] == '.') {
        i = i + 1;
        n = 0;
        while (ent->name[i] && n < 3) {
            ext3[n] = ent->name[i];
            n = n + 1;
            i = i + 1;
        }
    }

    if (ent->attr & FAT16_ATTR_DIR) {
        printf("%s %s <DIR>", name8, ext3);
    } else {
        printf("%s %s  %lu", name8, ext3, (unsigned long)ent->size);
    }
}

/* Match the name and extension separately when the pattern has a dot.
 * An empty extension matches .* too, so *.* includes extensionless files. */
static int match_part(const char *p, const char *end, const char *s, const char *last) {
    const char *star = NULL, *retry = NULL;
    while (s < last) {
        if (p < end && *p == '*') { star = ++p; retry = s; }
        else if (p < end && (*p == '?' || toupper(*p) == toupper(*s))) { ++p; ++s; }
        else if (star) { p = star; s = ++retry; }
        else return 0;
    }
    while (p < end && *p == '*') ++p;
    return p == end;
}

static int matches(char *pattern, char *name) {
    char *dot = strchr(pattern, '.'), *ext = strchr(name, '.');
    char *end = name + strlen(name);
    if (!dot) return match_part(pattern, pattern+strlen(pattern), name, end);
    return match_part(pattern, dot, name, ext ? ext : end) &&
           match_part(dot+1, pattern+strlen(pattern), ext ? ext+1 : end, end);
}

static void cmd_dir(char *path, int page) {
    uint16_t clus;
    Fat16Dir dir;
    Fat16DirEnt ent;
    int files;
    int dirs;
    int r;

    char directory[LINE_SIZE];
    char *pattern = NULL, *leaf, *s;
    if (path && (strchr(path, '*') || strchr(path, '?'))) {
        leaf = path;
        for (s = path; *s; ++s) if (is_path_sep(*s)) leaf = s+1;
        memcpy(directory, path, leaf-path);
        directory[leaf-path] = 0;
        pattern = leaf;
        path = directory;
        if (strchr(path, '*') || strchr(path, '?')) { puts("Invalid directory"); return; }
    }
    page_begin(page);
    clus = g_cwd;
    if (path && path[0]) {
        r = fat16_resolve(&g_fs, g_cwd, path, &ent);
        if (r != FAT16_OK || (ent.attr & FAT16_ATTR_DIR) == 0) {
            puts("Invalid directory");
            return;
        }
        clus = ent.cluster;
    }

    printf(" Volume in drive C is %s", g_fs.label);
    more_nl();
    if (g_abort) {
        return;
    }
    printf(" Directory of ");
    if (path && is_path_sep(path[0])) {
        printf("C:%s", path);
    } else {
        print_cwd();
        if (path && path[0]) printf("%s%s", g_nparts ? "\\" : "", path);
    }
    more_nl();
    if (g_abort) {
        return;
    }
    more_nl();
    if (g_abort) {
        return;
    }

    files = 0;
    dirs = 0;
    fat16_dir_open(&g_fs, clus, &dir);
    while (fat16_dir_next(&g_fs, &dir, &ent)) {
        if (pattern && !matches(pattern, ent.name)) continue;
        print_dirent(&ent);
        if (more_nl()) {
            return;
        }
        if (ent.attr & FAT16_ATTR_DIR) {
            dirs = dirs + 1;
        } else {
            files = files + 1;
        }
    }
    printf("        %d file(s)", files);
    more_nl();
    printf("        %d dir(s)", dirs);
    more_nl();
}

static void cmd_type(char *path, int page) {
    Fat16DirEnt ent;
    int r;
    uint32_t off;
    int n;
    int i;
    uint_least8_t buf[64];
    int c;

    if (!path || !path[0]) {
        puts("Required parameter missing");
        return;
    }
    r = fat16_resolve(&g_fs, g_cwd, path, &ent);
    if (r != FAT16_OK) {
        puts("File not found");
        return;
    }
    if (ent.attr & FAT16_ATTR_DIR) {
        puts("Access denied");
        return;
    }

    page_begin(page);
    off = 0;
    while (off < ent.size) {
        n = fat16_read_at(&g_fs, ent.cluster, ent.size, off, buf, 64);
        if (n <= 0) {
            break;
        }
        i = 0;
        while (i < n) {
            c = buf[i];
            if (c == '\n') {
                if (more_nl()) {
                    return;
                }
            } else if (c == '\r') {
                /* skip CR in CRLF pairs */
            } else {
                putchar(c);
            }
            i = i + 1;
        }
        off = off + (uint32_t)n;
    }
    if (!g_abort) {
        putchar('\n');
    }
}

/* DOS accepts both C:\absolute and C:relative on its single drive. */
static const char *drive_path(const char *path) {
    if (path[0] && path[1] == ':')
        return toupper(path[0]) == 'C' ? path + 2 : NULL;
    return path;
}

static void read_config(void) {
    Fat16DirEnt ent;
    char text[1025];
    char section[LINE_SIZE + 17];
    IniReader ini;
    int rc;
    if (fat16_lookup(&g_fs, 0, "ROS.INI", &ent) != FAT16_OK) return;
    if ((ent.attr & FAT16_ATTR_DIR) || ent.size >= sizeof(text) ||
        fat16_read_at(&g_fs, ent.cluster, ent.size, 0, (unsigned char *)text, ent.size) != (int)ent.size) {
        puts("Cannot read ROS.INI");
        return;
    }
    ini_init_view(&ini, text, ent.size, section, sizeof(section) - 1, 64);
    while ((rc = ini_next(&ini)) > 0) {
        if (str_eq_i(ini_section(&ini), "shell") && str_eq_i(ini_key(&ini), "path")) {
            if (strlen(ini_value(&ini)) >= sizeof(search_path)) {
                rc = INI_LIMIT;
                break;
            }
            strcpy(search_path, ini_value(&ini));
        }
    }
    if (rc < 0) {
        search_path[0] = 0;
        printf("Invalid ROS.INI at line %lu\n", ini_line(&ini));
    }
}

static int execute(int n, char **words, char *cwd, unsigned depth);

/* A child can replace even its caller's on-disk RXE. Measure the loaded
 * image before entering it and retain the live instructions across EXEC. */
static uint32_t image_length(char *file) {
    Fat16DirEnt ent;
    unsigned char raw[16];
    if (fat16_resolve(&g_fs, 0, file, &ent) ||
        fat16_read_at(&g_fs, ent.cluster, ent.size, 0, raw, sizeof(raw)) != sizeof(raw)) return 0;
    if (memcmp(raw, "RXE1", 4) || (raw[4] | (unsigned)raw[5] << 8) != SWAP_BANK_WORDS) return 0;
    return raw[12] | (uint32_t)raw[13] << 8 | (uint32_t)raw[14] << 16 | (uint32_t)raw[15] << 24;
}

static int exec_command(RosContext *ctx, uint32_t length, unsigned depth) {
    static unsigned next_bank = SWAP_FIRST;
    char *argv[MAX_ARGS], words[LINE_SIZE + MAX_ARGS];
    RosExecCookie *frame = (RosExecCookie *)ctx->cookie;
    unsigned first = next_bank, banks;
    int n, status;
    char *output;
    Fat16DirEnt dir;
    n = split_args(ctx->child, argv, words, &output);
    if (n < 1) return FS_NAME;
    if (depth >= 8 || !length || length > 3UL * SWAP_BANK_WORDS) return FS_RANGE;
    banks = (unsigned)((length + SWAP_PAGE - 1) / SWAP_PAGE) + frame->data_banks;
    if (banks > SWAP_LIMIT - first) return FS_FULL;
    if (output) {
        if (fat16_resolve(&g_fs, 0, ctx->cwd, &dir)) return FS_NAME;
        status = redirect(FS_REDIRECT, dir.cluster, output);
        if (status) return status;
    }
    next_bank += banks;
    swap_image(first, length, frame->data_banks, 0);
    status = execute(n, argv, ctx->cwd, depth + 1);
    swap_image(first, length, frame->data_banks, 1);
    next_bank = first;
    if (output) {
        int rc = redirect(FS_END_REDIRECT, 0, NULL);
        if (rc) return rc;
    }
    return status;
}

/* Commander requests a fresh instance on return. EXEC instead resumes
 * the saved machine at the caller's continuation with its previous RAM. */
static int launch(char *file, char *cwd, unsigned depth, RosArguments *args) {
    RosContext ctx;
    uint32_t length = 0;
    int status, resume = 0;
    memset(&ctx, 0, sizeof(ctx));
    if (strlen(file) >= sizeof(args->program)) return FS_RANGE;
    strcpy(args->program, file);
    strcpy(ctx.cwd, cwd);
    for (;;) {
        args->op = ROS_ARGS_START;
        if (ros_arguments(args)) return FS_RANGE;
        ctx.op = FS_CONTEXT_SET;
        ros_context(&ctx);
        if (resume) {
            RosExecCookie *frame = (RosExecCookie *)ctx.cookie;
            status = k_resume(frame->resume_bank, frame->resume_pc);
        } else {
            length = image_length(file);
            status = k_exec(file);
        }
        ctx.op = FS_CONTEXT_GET;
        ros_context(&ctx);
        if (!ctx.child[0]) break;
        resume = ctx.op == FS_CONTEXT_EXEC;
        if (resume) ctx.status = exec_command(&ctx, length, depth);
        else {
            RosArguments child;
            child.op = ROS_ARGS_GET_CHILD;
            ros_arguments(&child);
            ctx.status = depth < 8 ? launch(ctx.child, ctx.cwd, depth + 1, &child) : FS_FULL;
        }
        ctx.child[0] = 0;
    }
    return status;
}

static void cwd_path(char *path) {
    int i;
    strcpy(path, "\\");
    for (i = 0; i < g_nparts; ++i) {
        if (i) strcat(path, "\\");
        strcat(path, g_parts[i]);
    }
}

static void mutate(int op, int rename, char **args, int n) {
    RosFile q;
    int two = op == FS_COPY || op == FS_MOVE;
    char *src, *dst, *p, *leaf;
    char answer[8];
    int rc;
    if (n != (two ? 3 : 2)) { puts("Wrong number of paths (see HELP)"); return; }
    q.cwd = g_cwd;
    q.replace = 0;
    src = args[1];
    strcpy(q.src, src);
    if (two) {
        dst = args[2];
        leaf = src;
        for (p = src; *p; ++p) if (is_path_sep(*p) || *p == ':') leaf = p + 1;
        if (rename) {
            if (strchr(dst, '\\') || strchr(dst, '/') || strchr(dst, ':')) {
                puts("REN expects a new name. Use MOVE for another folder."); return;
            }
            if (leaf-src + strlen(dst) >= sizeof(q.dst)) { puts("Path too long"); return; }
            memcpy(q.dst, src, leaf-src);
            strcpy(q.dst + (leaf-src), dst);
        } else {
            strcpy(q.src, dst);
            q.op = FS_STAT;
            rc = ros_file(&q);
            strcpy(q.dst, dst);
            if (!rc && (q.entry.attr & FAT16_ATTR_DIR)) {
                if (strlen(dst) + strlen(leaf) + 2 > sizeof(q.dst)) { puts("Path too long"); return; }
                if (*dst && !is_path_sep(dst[strlen(dst)-1]) && dst[strlen(dst)-1] != ':')
                    strcat(q.dst, "\\");
                strcat(q.dst, leaf);
            }
            strcpy(q.src, src);
        }
    }
    q.op = op;
    rc = ros_file(&q);
    if (rc == FS_EXISTS && two && !rename) {
        printf("Replace %s? [Y/N] ", q.dst);
        read_line(answer, sizeof(answer), 0);
        if (!str_eq_i(answer, "Y")) { puts("Cancelled"); return; }
        q.replace = 1;
        rc = ros_file(&q);
    }
    puts(ros_file_error(rc));
}

/* The interpreter receives the resolved script path before the typed arguments. */
static int launch_script(char *file, char *cwd, unsigned depth, RosArguments *args) {
    RosArguments child;
    unsigned used = strlen(file) + 1;
    unsigned i, n, pos = 0;
    if (args->count + 1 >= ROS_MAX_ARGS || used > ROS_ARG_BYTES) {
        puts("Script arguments too long");
        return FS_RANGE;
    }
    strcpy(child.strings, file);
    for (i = 0; i < args->count; ++i) {
        n = strlen(args->strings + pos) + 1;
        if (n > ROS_ARG_BYTES - used) {
            puts("Script arguments too long");
            return FS_RANGE;
        }
        memcpy(child.strings + used, args->strings + pos, n);
        used += n;
        pos += n;
    }
    child.count = args->count + 1;
    return launch("\\APPS\\LANG\\BASIC.RXE", cwd, depth, &child);
}

/* Resolve in the current directory or PATH before invoking an image or script. */
static int try_program(const char *directory, const char *command, RosArguments *args,
                       char *cwd, unsigned depth, int *status) {
    char file[2 * LINE_SIZE + PATH_PARTS * 13 + 8];
    const char *dir = drive_path(directory);
    const char *leaf = command;
    const char *p, *dot;
    char *suffix;
    Fat16DirEnt ent;
    int i;
    if (!dir) return 0;
    for (p = command; *p; ++p)
        if (is_path_sep(*p)) leaf = p + 1;
    dot = strchr(leaf, '.');
    if (!*leaf || (dot && (dot == leaf || dot - leaf > 8 || strlen(dot + 1) > 3 || strchr(dot + 1, '.'))) ||
        (!dot && strlen(leaf) > 8)) return 0;
    file[0] = 0;
    if (!is_path_sep(*dir) && !is_path_sep(*command)) strcpy(file, cwd);
    if (*dir && !is_path_sep(*dir) && *file && !is_path_sep(file[strlen(file)-1])) strcat(file, "\\");
    strcat(file, dir);
    if (!is_path_sep(*command) && (!*file || !is_path_sep(file[strlen(file)-1]))) strcat(file, "\\");
    strcat(file, command);
    suffix = file + strlen(file);
    for (i = 0; i < (dot ? 1 : 4); ++i) {
        if (i == 1) strcpy(suffix, ".RXE");
        if (i == 2) strcpy(suffix, ".COM");
        if (i == 3) strcpy(suffix, ".BAS");
        if (fat16_resolve(&g_fs, 0, file, &ent) == FAT16_OK && !(ent.attr & FAT16_ATTR_DIR)) {
            int script = (dot && str_eq_i(dot, ".BAS")) || i == 3;
            *status = script ? launch_script(file, cwd, depth, args) : launch(file, cwd, depth, args);
            if (*status == FAT16_ERR) puts("Cannot execute file");
            return 1;
        }
    }
    return 0;
}

static int execute(int n, char **words, char *cwd, unsigned depth) {
    RosArguments args;
    int i, status;
    unsigned off = 0, len;
    const char *typed = words[0];
    const char *command = drive_path(typed);
    const char *start, *end, *next;
    char dir[LINE_SIZE];
    args.count = n - 1;
    for (i = 1; i < n; ++i) {
        len = strlen(words[i]) + 1;
        if (len > ROS_ARG_BYTES-off) { puts("Arguments too long"); return FS_RANGE; }
        memcpy(args.strings + off, words[i], len);
        off += len;
    }
    if (command && try_program("", command, &args, cwd, depth, &status)) return status;
    if (command == typed && !strchr(typed, '/') && !strchr(typed, '\\')) {
        start = search_path;
        while (*start) {
            end = start;
            while (*end && *end != ';') ++end;
            next = *end ? end + 1 : end;
            while (start < end && (*start == ' ' || *start == '\t')) ++start;
            while (end > start && (end[-1] == ' ' || end[-1] == '\t')) --end;
            if (end > start) {
                memcpy(dir, start, end - start);
                dir[end - start] = 0;
                if (try_program(dir, typed, &args, cwd, depth, &status)) return status;
            }
            start = next;
        }
    }
    puts("Bad command or file name");
    return FAT16_ERR_NOTFOUND;
}

static void dispatch(int n, char **args) {
    int i;
    int page;
    int more;
    int r;
    char *cmd;
    char *arg = 0;

    cmd = args[0];
    if (str_eq_i(cmd, "exit") || str_eq_i(cmd, "quit") || str_eq_i(cmd, "q")) {
        puts("Goodbye.");
        quitting = 1;
        return;
    }
    if (str_eq_i(cmd, "help") || str_eq_i(cmd, "?")) {
        help();
        return;
    }
    if (str_eq_i(cmd, "cls")) {
        cmd_cls();
        return;
    }

    if (str_eq_i(cmd, "copy")) { mutate(FS_COPY, 0, args, n); return; }
    if (str_eq_i(cmd, "move") || str_eq_i(cmd, "ren") || str_eq_i(cmd, "rename")) {
        mutate(FS_MOVE, !str_eq_i(cmd, "move"), args, n); return;
    }
    if (str_eq_i(cmd, "md") || str_eq_i(cmd, "mkdir")) { mutate(FS_MKDIR, 0, args, n); return; }
    if (str_eq_i(cmd, "rd") || str_eq_i(cmd, "rmdir")) { mutate(FS_RMDIR, 0, args, n); return; }
    if (str_eq_i(cmd, "del") || str_eq_i(cmd, "erase")) { mutate(FS_DELETE, 0, args, n); return; }
    if (str_eq_i(cmd, "path")) {
        if (n == 1) printf("PATH=%s\n", search_path);
        else if (n == 2) strcpy(search_path, str_eq_i(args[1], ";") ? "" : args[1]);
        else puts("Usage: PATH [dir;dir...]");
        return;
    }
    if (str_eq_i(cmd, "apps")) {
        cmd_type("\\APPS.TXT", 1);
        return;
    }
    if (str_eq_i(cmd, "tape")) {
        if (n != 3 || !str_eq_i(args[1], "get")) {
            puts("Usage: TAPE GET NAME.RIT");
            return;
        }
        r = k_tape_get(g_cwd, args[2]);
        if (r == 0) printf("Saved %s\n", args[2]);
        else if (r == FILE_EXISTS) puts("File already exists");
        else if (r == FILE_NAME) puts("Use an 8.3 filename in the current directory");
        else if (r == FILE_FULL) puts("Disk or directory full");
        else if (r == FILE_DISK) puts("Disk error");
        else if (r == -11) puts("Recorder is empty");
        else if (r == -12) puts("Arm Play on the recorder");
        else if (r == -14) puts("End of tape");
        else if (r == -16) puts("Invalid tape record");
        else if (r == -17) puts("Tape checksum error");
        else printf("Tape error %X\n", (unsigned)-r);
        return;
    }

    if (!str_eq_i(cmd, "dir") && !str_eq_i(cmd, "cd") && !str_eq_i(cmd, "chdir") &&
        !str_eq_i(cmd, "type") && !str_eq_i(cmd, "more")) {
        char cwd[ROS_PATH];
        RosContext empty;
        cwd_path(cwd);
        execute(n, args, cwd, 0);
        memset(&empty, 0, sizeof(empty));
        empty.op = FS_CONTEXT_SET;
        ros_context(&empty);
        return;
    }
    page = 0;
    more = 0;
    i = 1;
    while (i < n) {
        if (is_p_flag(args[i])) {
            page = 1;
        } else if (args[i][0] == '|' && args[i][1] == 0) {
            if (i + 1 < n && str_eq_i(args[i + 1], "more")) {
                more = 1;
                i = i + 1;
            }
        } else if (str_eq_i(args[i], "more") && i == n - 1) {
            more = 1;
        } else if (!arg) {
            arg = args[i];
        }
        i = i + 1;
    }

    if (arg) {
        arg = (char *)drive_path(arg);
        if (!arg) { puts("Invalid drive"); return; }
    }
    if (str_eq_i(cmd, "dir")) {
        cmd_dir(arg, page || more);
        return;
    }
    if (str_eq_i(cmd, "cd") || str_eq_i(cmd, "chdir")) {
        if (!arg) {
            print_cwd();
            putchar('\n');
            return;
        }
        i = walk_cd(arg);
        if (i == FAT16_ERR_NOTFOUND) {
            puts("Invalid directory");
        } else if (i == FAT16_ERR_NOTDIR) {
            puts("Invalid directory");
        } else if (i != FAT16_OK) {
            puts("Invalid directory");
        }
        return;
    }
    if (str_eq_i(cmd, "type")) {
        cmd_type(arg, more || page);
        return;
    }
    if (str_eq_i(cmd, "more")) {
        cmd_type(arg, 1);
        return;
    }

}

static void run_line(char *line) {
    char *args[MAX_ARGS], *output;
    char words[LINE_SIZE + MAX_ARGS];
    int n = split_args(line, args, words, &output);
    if (n == -2) { puts("Expected one file after >"); return; }
    if (n < 0) { puts("Too many arguments or unmatched quote"); return; }
    if (!n) return;
    if (output && redirect(FS_REDIRECT, g_cwd, output)) return;
    redirected = output != NULL;
    dispatch(n, args);
    if (output) redirect(FS_END_REDIRECT, 0, NULL);
    redirected = 0;
}

int main(void) {
    char line[LINE_SIZE];
    int r;

    r = fat16_mount(&g_fs);
    if (r != FAT16_OK) {
        puts("Cannot mount FAT16 disk.");
        return 1;
    }

    g_cwd = 0;
    g_nparts = 0;

    boot_banner("Ripple II rOS");
    boot_palette();
    read_config();
    printf("  Volume %s\n", g_fs.label);
    puts("  Type APPS for the program catalog or HELP for commands.");

    while (!quitting) {
        print_cwd();
        printf("> ");
        read_line(line, sizeof(line), 1);
        run_line(line);
    }
    k_exit(0);
    exit(0);
    return 0;
}
