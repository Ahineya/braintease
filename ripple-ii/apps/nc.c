/* Ripple II Commander. Each panel keeps its own cursor and caches one page;
 * a directory may contain more entries than fit in application memory. */
#include <stdio.h>
#include <ctype.h>
#include <string.h>
#include <mmio.h>
#include "files.h"

#define ROWS 15
enum { UP=256, DOWN, LEFT, RIGHT, PGUP, PGDN, HOME, END, VIEW, COPY, MOVE,
       MKDIR, DELETE_KEY, QUIT };
typedef struct {
    char path[ROS_PATH];
    unsigned current, top;
} Position;
typedef struct {
    Position pos;
    Fat16DirEnt visible[ROWS];
    unsigned total;
} Panel;
typedef struct {
    Position positions[2];
    char names[2][13];
    unsigned active, resume;
} Bookmark;
typedef char BookmarkFits[sizeof(Bookmark) <= sizeof(((RosContext *)0)->cookie) ? 1 : -1];

static RosFile req;
static RosContext ctx;
static Panel panels[2];
static unsigned active;
static int held;
static char message[320];
#define PAPER "\033[0;38;5;195;48;5;17m"
#define HEADER "\033[1;38;5;87;48;5;17m"
#define FOCUS "\033[0;38;5;16;48;5;81m"
#define BAR "\033[0;38;5;16;48;5;252m"
#define NORMAL "\033[0m"

static void say(char *s) { while (*s) putchar(*s++); }
static void cell(char *s, int width) {
    while (*s && width > 0) {
        int c = *s++;
        putchar(c >= 32 && c < 127 ? c : '.');
        --width;
    }
    while (width-- > 0) putchar(' ');
}
static void at(int row, int col) { printf("\033[%d;%dH", row, col); }

static int key(void) {
    int c = held, prefix, code = 0;
    held = 0;
    if (!c) c = getchar();
    if (c != 27 || !mmio_read(MMIO_TTY_IN_STATUS)) return c;
    prefix = getchar();
    if (prefix != '[' && prefix != 'O') { held = prefix; return 27; }
    c = getchar();
    if (prefix == 'O' && c == 'R') return VIEW;
    if (c == 'A') return UP;
    if (c == 'B') return DOWN;
    if (c == 'C') return RIGHT;
    if (c == 'D') return LEFT;
    if (c == 'H') return HOME;
    if (c == 'F') return END;
    if (c == 'Z') return '\t';
    while (c >= '0' && c <= '9') { code = code * 10 + c - '0'; c = getchar(); }
    if (c == '~') {
        switch (code) {
        case 3: case 19: return DELETE_KEY;
        case 5: return PGUP;
        case 6: return PGDN;
        case 13: return VIEW;
        case 15: return COPY;
        case 17: return MOVE;
        case 18: return MKDIR;
        case 21: return QUIT;
        }
    }
    return 0;
}

static int join(char *out, char *dir, char *name) {
    if (strlen(dir) + strlen(name) + 2 > ROS_PATH) return FS_NAME;
    strcpy(out, dir);
    if (out[strlen(out)-1] != '\\') strcat(out, "\\");
    strcat(out, name);
    return 0;
}
static void parent(char *path) {
    char *p = strrchr(path, '\\');
    if (!p || p == path) strcpy(path, "\\");
    else *p = 0;
}
static void align(Panel *p) {
    if (!p->total) p->pos.current = 0;
    else if (p->pos.current >= p->total) p->pos.current = p->total - 1;
    if (p->pos.top > p->pos.current) p->pos.top = p->pos.current;
    if (p->pos.current - p->pos.top >= ROWS) p->pos.top = p->pos.current - ROWS + 1;
}
static void cache(Panel *p, Fat16DirEnt *ent) {
    unsigned i = p->total++;
    if (i >= p->pos.top && i - p->pos.top < ROWS)
        memcpy(&p->visible[i-p->pos.top], ent, sizeof(*ent));
}
static void refresh(Panel *p, char *find) {
    unsigned oldtop;
    int rc;
    do {
        oldtop = p->pos.top;
        p->total = 0;
        strcpy(req.src, p->pos.path);
        req.op = FS_FIRST;
        rc = ros_file(&req);
        if (rc < 0) {
            if (!strcmp(p->pos.path, "\\")) { strcpy(message, ros_file_error(rc)); return; }
            parent(p->pos.path);
            refresh(p, "");
            return;
        }
        if (p->pos.path[1]) {
            Fat16DirEnt up;
            memset(&up, 0, sizeof(up));
            strcpy(up.name, "..");
            up.attr = FAT16_ATTR_DIR;
            cache(p, &up);
        }
        while (rc > 0) {
            if (strcmp(req.entry.name, ".") && strcmp(req.entry.name, "..")) {
                if (*find && !strcmp(find, req.entry.name)) p->pos.current = p->total;
                cache(p, &req.entry);
            }
            req.op = FS_NEXT;
            rc = ros_file(&req);
        }
        align(p);
    } while (oldtop != p->pos.top);
}
static Fat16DirEnt *selected(Panel *p) {
    if (!p->total) return NULL;
    return &p->visible[p->pos.current - p->pos.top];
}
static void size_field(uint32_t value) {
    char buf[12];
    int i = sizeof(buf)-1;
    buf[i] = 0;
    do { buf[--i] = '0' + value % 10; value /= 10; } while (value);
    cell(buf+i,21);
}
static void render_panel(unsigned side) {
    Panel *p = &panels[side];
    unsigned i, col = 1 + 40 * side;
    char *path = p->pos.path;
    at(3, col);
    say(side == active ? FOCUS : HEADER);
    say(side == active ? "> C:" : "  C:");
    if (strlen(path) > 35) { say("..."); cell(path + strlen(path)-32, 32); }
    else cell(path, 35);
    say(PAPER);
    at(4, col); say("  Name            Kind / bytes         ");
    for (i = 0; i < ROWS; ++i) {
        unsigned idx = p->pos.top + i;
        Fat16DirEnt *e = &p->visible[i];
        at(5+i, col);
        if (idx < p->total && idx == p->pos.current)
            say(side == active ? FOCUS : HEADER);
        else say(PAPER);
        putchar(idx == p->pos.current && idx < p->total ? '>' : ' ');
        if (idx >= p->total) cell("", 38);
        else {
            putchar(' '); cell(e->name, 16);
            if (e->attr & FAT16_ATTR_DIR) cell("<DIR>",21);
            else size_field(e->size);
        }
    }
    at(20, col); say(HEADER); cell("",39);
    at(20, col+2); printf("%u / %u",p->total ? p->pos.current+1 : 0,p->total);
}
static void status(char *s) {
    at(22,1); say(NORMAL); say("\033[K"); cell(s, 78);
}
static void draw(void) {
    say("\033[?25l"); at(1,1); say(BAR); cell("  Ripple II  /  Commander",79);
    at(2,1); say(PAPER); cell("",79);
    render_panel(0); render_panel(1);
    at(21,1); say(NORMAL); say("\033[K"); say(" Tab  Other panel     Enter  Open     Backspace  Parent     Arrows  Select");
    status(message);
    at(23,1); say(BAR); cell(" F3 View    F5 Copy    F6 Move/Rename    F7 Mkdir    F8 Delete    F10 Quit",79);
    at(24,1); say(NORMAL); say("    V          C          M                 N           D             Q");
}
static int confirm(char *verb, char *name) {
    int c;
    at(22,1); say(NORMAL "\033[K"); say(verb); say(" "); cell(name, 36); say("  [Y/N] ");
    c = key();
    return c == 'y' || c == 'Y';
}
/* Replace the suggested destination simply by typing. Enter accepts it. */
static int prompt(char *title, char *value) {
    unsigned len = strlen(value);
    int fresh = 1, c;
    for (;;) {
        at(22,1); say(NORMAL "\033[K"); say(title); say("  ");
        say(fresh ? FOCUS : NORMAL);
        say(len > 52 ? value + len - 52 : value); say(NORMAL "\033[?25h");
        c = key();
        if (c == '\n' || c == '\r') break;
        if (c == 27) { say("\033[?25l"); return 0; }
        if (c == 8 || c == 127) { if (len) value[--len] = 0; fresh = 0; }
        else if (c >= 32 && c < 127) {
            if (fresh) { value[0] = 0; len = 0; fresh = 0; }
            if (len + 1 < ROS_PATH) { value[len++] = toupper(c); value[len] = 0; }
        }
    }
    say("\033[?25l");
    return len != 0;
}
static void up_dir(Panel *p) {
    char old[13];
    char *last = strrchr(p->pos.path, '\\');
    strcpy(old, last ? last+1 : "");
    parent(p->pos.path);
    p->pos.top = p->pos.current = 0;
    refresh(p, old);
}
static void move_cursor(Panel *p, unsigned index) {
    unsigned old = p->pos.top;
    p->pos.current = index;
    align(p);
    if (old != p->pos.top) refresh(p,"");
}
static void files(int op) {
    Panel *p = &panels[active], *other = &panels[1-active];
    Fat16DirEnt *e = selected(p);
    char src[ROS_PATH], dest[ROS_PATH], typed[ROS_PATH];
    char *name, *folder;
    int rc = 0;
    if (op != FS_MKDIR && (!e || !strcmp(e->name,".."))) return;
    if (op == FS_MKDIR) {
        typed[0] = 0;
        if (!prompt("New directory",typed)) return;
        if (strchr(typed,'/') || strchr(typed,'\\') || strchr(typed,':')) rc = FS_NAME;
        else rc = join(src, p->pos.path, typed);
    } else rc = join(src, p->pos.path, e->name);
    if (rc) { strcpy(message,ros_file_error(rc)); return; }
    if (op == FS_COPY || op == FS_MOVE) {
        if (op == FS_COPY && (e->attr & FAT16_ATTR_DIR)) { strcpy(message,"Copy selects a file. Move also accepts directories."); return; }
        rc = join(typed, other->pos.path, e->name);
        if (rc) { strcpy(message,ros_file_error(rc)); return; }
        if (!prompt(op == FS_COPY ? "Copy to" : "Move/rename to",typed)) return;
        /* A bare replacement name renames beside the source for F6. */
        folder = op == FS_MOVE ? p->pos.path : other->pos.path;
        if (*typed == '\\' || *typed == '/' || typed[1] == ':') strcpy(dest,typed);
        else rc = join(dest,folder,typed);
        if (rc) { strcpy(message,ros_file_error(rc)); return; }
        strcpy(req.dst,dest);
    }
    if (op == FS_DELETE || op == FS_RMDIR)
        if (!confirm("Delete",e->name)) { strcpy(message,"Cancelled"); return; }
    req.op = op; req.replace = 0;
    strcpy(req.src,src);
    rc = ros_file(&req);
    if (rc == FS_EXISTS && (op == FS_COPY || op == FS_MOVE)) {
        if (!confirm("Replace",dest)) { strcpy(message,"Cancelled"); return; }
        req.replace = 1;
        rc = ros_file(&req);
    }
    strcpy(message,ros_file_error(rc));
    if (rc) return;
    refresh(p,op == FS_MKDIR ? typed : "");
    name = (op == FS_COPY || op == FS_MOVE) ? strrchr(dest,'\\') : NULL;
    refresh(other,name ? name+1 : "");
    if (op == FS_MOVE && name) refresh(p,name+1);
}

/* Return the next unread byte. The viewer always escapes control bytes so a
 * file cannot drive the visitor's terminal. Pages work across sector edges. */
static uint32_t view_page(char *path, uint32_t start, uint32_t size) {
    unsigned row = 0, col = 0;
    int i, n, c;
    uint32_t off = start;
    say(NORMAL "\033[2J\033[H"); say(BAR); cell(path,79); say(NORMAL);
    at(3,1);
    strcpy(req.src,path);
    while (row < 18 && off < size) {
        req.op = FS_READ; req.offset = off; req.count = ROS_CHUNK;
        n = ros_file(&req);
        if (n <= 0) { strcpy(message,"Cannot read this page"); break; }
        for (i = 0; i < n && row < 18; ++i) {
            c = req.data[i]; ++off;
            if (c == '\r') continue;
            if (c == '\n') { ++row; col = 0; at(3+row,1); continue; }
            if (col == 78) {
                col = 0; ++row;
                if (row == 18) { --off; break; }
                at(3+row,1);
            }
            if (c == '\t') {
                do { putchar(' '); ++col; } while (col % 8 && col < 78);
            } else { putchar(c >= 32 && c < 127 ? c : '.'); ++col; }
        }
    }
    at(22,1); printf("Byte %lu of %lu", (unsigned long)start, (unsigned long)size);
    at(23,1); say(BAR); cell(" Space / PgDn  Next page     PgUp  Previous page     Home  Start     Q  Back",79);
    say(NORMAL);
    return off;
}

static void view(char *path, uint32_t size) {
    uint32_t page = 0, off = 0, next;
    /* Sparse checkpoint ring keeps backward paging fast in everyday files. */
    uint32_t recent[32], target, i;
    for (;;) {
        int c;
        recent[(unsigned)page % 32] = off;
        next = view_page(path,off,size);
        c = key();
        if (c == 27 || c == 'q' || c == 'Q' || c == QUIT) break;
        if (c == HOME) { off = page = 0; }
        else if (c == PGUP || c == UP || c == 'k') {
            if (page) {
                target = --page;
                if (target && recent[(unsigned)target % 32] >= off) {
                    off = 0;
                    for (i = 0; i < target; ++i) off = view_page(path,off,size);
                } else off = target ? recent[(unsigned)target % 32] : 0;
            }
        } else if (next > off && next < size) { off = next; ++page; }
    }
    say("\033[2J\033[H");
}

static int open_entry(Panel *p, int only_view) {
    char path[ROS_PATH];
    Fat16DirEnt *e = selected(p);
    char *ext;
    Bookmark *b;
    if (!e) return 0;
    if (!strcmp(e->name,"..")) { if (!only_view) up_dir(p); return 0; }
    if (join(path,p->pos.path,e->name)) { strcpy(message,"Path too long"); return 0; }
    if (e->attr & FAT16_ATTR_DIR) {
        if (!only_view) {
            strcpy(p->pos.path,path); p->pos.top = p->pos.current = 0; refresh(p,"");
        }
    } else {
        ext = strrchr(e->name,'.');
        if (!only_view && ext && (!strcmp(ext,".RXE") || !strcmp(ext,".COM"))) {
            strcpy(ctx.child,path);
            b = (Bookmark *)ctx.cookie;
            memcpy(b->positions,&panels[0].pos,sizeof(Position));
            memcpy(&b->positions[1],&panels[1].pos,sizeof(Position));
            {
                unsigned side;
                for (side = 0; side < 2; ++side) {
                    Fat16DirEnt *item = selected(&panels[side]);
                    strcpy(b->names[side],item ? item->name : "");
                }
            }
            b->active = active; b->resume = 1;
            ctx.op = FS_CONTEXT_SET; ros_context(&ctx);
            return 1;
        }
        view(path,e->size);
    }
    return 0;
}

int main(void) {
    int c, done = 0;
    Bookmark *b;
    Panel *p;
    Fat16DirEnt *e;
    ctx.op = FS_CONTEXT_GET; ros_context(&ctx);
    b = (Bookmark *)ctx.cookie;
    if (b->resume) {
        memcpy(&panels[0].pos,b->positions,sizeof(Position));
        memcpy(&panels[1].pos,&b->positions[1],sizeof(Position));
        active = b->active;
        if (ctx.status < 0) strcpy(message,"Could not run the selected program");
    } else {
        strcpy(panels[0].pos.path,"\\APPS");
        strcpy(panels[1].pos.path,ctx.cwd[0] ? ctx.cwd : "\\");
    }
    refresh(&panels[0],b->resume ? b->names[0] : "");
    refresh(&panels[1],b->resume ? b->names[1] : "");
    say("\033[?1049h\033[2J\033[H");
    while (!done) {
        draw(); p = &panels[active]; c = key();
        if (c >= 'a' && c <= 'z') c = toupper(c);
        message[0] = 0;
        switch (c) {
        case '\t': active = 1-active; break;
        case LEFT: active = 0; break;
        case RIGHT: active = 1; break;
        case 'K': case UP: if (p->pos.current) move_cursor(p,p->pos.current-1); break;
        case 'J': case DOWN: move_cursor(p,p->pos.current+1); break;
        case HOME: move_cursor(p,0); break;
        case END: if (p->total) move_cursor(p,p->total-1); break;
        case PGUP: move_cursor(p,p->pos.current > ROWS ? p->pos.current-ROWS : 0); break;
        case PGDN: move_cursor(p,p->pos.current+ROWS); break;
        case 8: case 127: up_dir(p); break;
        case '\r': case '\n': done = open_entry(p,0); break;
        case 'V': case VIEW: open_entry(p,1); break;
        case 'C': case COPY: files(FS_COPY); break;
        case 'M': case MOVE: files(FS_MOVE); break;
        case 'N': case MKDIR: files(FS_MKDIR); break;
        case 'D': case DELETE_KEY:
            e = selected(p); if (e) files(e->attr & FAT16_ATTR_DIR ? FS_RMDIR : FS_DELETE);
            break;
        case 'Q': case QUIT: done = 1; break;
        }
    }
    say(NORMAL "\033[?25h\033[?1049l");
    return 0;
}
