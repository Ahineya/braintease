/* Single-document Rift for the Ripple II DOS console. File contents, undo
 * and cursor offsets all live in Rift's portable text engine. */
#include <ctype.h>
#include <string.h>
#include <ripple_unicode.h>
#include "text.h"
#include "files.h"
#include "keys.h"

#define ROWS 20
#define COLS 73
#define BAR "\033[0;38;5;231;48;5;24m"
#define BASE "\033[0;38;5;253;48;5;234m"
#define CLEAR "\033[K"
static TextBuffer *doc;
static RosFile file;
static char filename[ROS_PATH], search[96];
static const char *message = "";
static unsigned long cursor, top, left, goal;
static int insert, existing, repaint = 1;
static unsigned long cells[COLS];
static const unsigned long styles[] = {
    0, 1UL<<21, 2UL<<21, 3UL<<21, 4UL<<21, 5UL<<21, 6UL<<21
};
static const char *const colors[] = {
    BASE, "\033[38;5;109m", "\033[38;5;81m", "\033[38;5;151m",
    "\033[38;5;222m", "\033[38;5;215m", "\033[38;5;183m"
};

static void say(const char *s) { while (*s) putchar(*s++); }
static void number(unsigned long n) {
    if (n >= 10) number(n / 10);
    putchar('0' + (int)(n % 10));
}
static void at(unsigned row, unsigned col) {
    say("\033["); number(row); putchar(';'); number(col); putchar('H');
}
static int fs(unsigned op) { file.op = op; return ros_file(&file); }

static int load(const char *name) {
    RosContext ctx;
    unsigned long size;
    int n;
    ctx.op = FS_CONTEXT_GET;
    if (ros_context(&ctx)) return FS_DISK;
    strcpy(file.src,ctx.cwd);
    n = fs(FS_STAT);
    if (n < 0) return n;
    file.cwd = file.entry.cluster;
    if (!*name) return 0;
    strcpy(filename,name);
    strcpy(file.src,name);
    n = fs(FS_STAT);
    if (n == FAT16_ERR_NOTFOUND) { message = "New file"; return 0; }
    if (n < 0) return n;
    if (file.entry.attr & FAT16_ATTR_DIR) return FAT16_ERR_ISDIR;
    existing = 1;
    size = file.entry.size;
    if (size > TEXT_MAX) { message = "File exceeds 512 KiB"; return -1; }
    file.offset = 0;
    while (file.offset < size) {
        file.count = ROS_CHUNK;
        n = fs(FS_READ);
        if (n <= 0) return FS_DISK;
        if (text_append(doc,file.data,n) < 0) { message = text_error(doc); return -1; }
        file.offset += n;
    }
    text_saved(doc);
    return 0;
}
static void language(void) {
    const char *ext = strrchr(filename,'.');
    unsigned kind = 0;
    if (ext && strlen(ext) == 4 && toupper(ext[1])=='A' && toupper(ext[2])=='S' && toupper(ext[3])=='M') kind = 16;
    else if (ext && strlen(ext) == 2 && (toupper(ext[1])=='C' || toupper(ext[1])=='H')) kind = 1;
    text_language(doc,kind);
}
static int prompt(const char *label, char *out, unsigned limit) {
    unsigned len = 0;
    int c;
    for (;;) {
        at(23,1); say(BAR CLEAR); say(label);
        out[len] = 0; say(out + (len > 54 ? len - 54 : 0));
        c = key();
        if (c == 27) return 0;
        if (c == '\n' || c == '\r') return len > 0;
        if (c == 8 || c == 127) { if (len) --len; }
        else if (c >= 32 && c < 127 && len + 1 < limit) out[len++] = c;
    }
}
static int save(void) {
    unsigned long off = 0, size = text_length(doc);
    char dest[ROS_PATH];
    int rc;
    if (!*filename) {
        if (!prompt("Save as  ",dest,sizeof(dest))) { message = "Save cancelled"; return 0; }
    } else strcpy(dest,filename);
    strcpy(file.src,dest);
    file.replace = existing;
    rc = fs(FS_CREATE);
    if (!rc) {
        while (off < size) {
            file.count = size-off > ROS_CHUNK ? ROS_CHUNK : (unsigned)(size-off);
            if (text_copy(doc,off,file.count,file.data) < 0) { rc = FS_RANGE; break; }
            rc = fs(FS_WRITE);
            if (rc) break;
            off += file.count;
        }
        if (rc) fs(FS_ABORT);
        else rc = fs(FS_CLOSE);
    }
    if (rc) { message = ros_file_error(rc); return 0; }
    strcpy(filename,dest); existing = 1; language();
    text_end(doc,cursor); text_saved(doc); text_begin(doc,cursor);
    message = "Saved";
    return 1;
}

static void glyph(uint32_t g) {
    unsigned i,j,n,count;
    unsigned char bytes[4];
    if (g == RU_CONTINUATION) return;
    if (g < 128) { putchar(g >= 32 && g < 127 ? g : '.'); return; }
    count = ru_scalar_count(g);
    for (i=0;i<count;++i) {
        uint32_t scalar = ru_scalar(g,i);
        if (scalar < 160) { putchar('.'); continue; }
        n = ru_encode(scalar,bytes);
        for (j=0;j<n;++j) putchar(bytes[j]);
    }
}
static void paint_line(unsigned y, unsigned long row) {
    unsigned i, style = 0, end = COLS;
    at(2+y,1); say(BASE CLEAR);
    if (row >= text_lines(doc)) return;
    say(colors[1]); number(row+1); at(2+y,7); say(BASE);
    text_render(doc,row,left,COLS,4,styles,0,0,0,cells);
    while (end && cells[end-1]==' ') --end;
    for (i=0;i<end;++i) {
        unsigned next = cells[i] >> 21;
        if (next != style) { say(colors[next]); style = next; }
        glyph(cells[i] & 0x1fffffUL);
    }
}
static void draw(void) {
    unsigned long row = text_row(doc,cursor), col = text_visual(doc,cursor,4);
    unsigned long oldtop = top, oldleft = left, damage[2];
    const char *name = *filename ? filename : "[Untitled]";
    unsigned y;
    if (row < top) top = row;
    else if (row-top >= ROWS) top = row-ROWS+1;
    if (col < left) left = col;
    else if (col-left >= COLS) left = col-COLS+1;
    text_damage(doc,damage);
    say("\033[?25l"); at(1,1); say(BAR CLEAR " Rift   ");
    if (strlen(name)>54) { say("..."); name += strlen(name)-51; }
    say(name); if (text_modified(doc)) say("  [+]");
    for (y=0;y<ROWS;++y)
        if (repaint || top!=oldtop || left!=oldleft || (top+y>=damage[0] && top+y<damage[1])) paint_line(y,top+y);
    at(22,1); say(BAR CLEAR); say(insert ? " INSERT" : " NORMAL");
    say("    Ln "); number(row+1); say("  Col "); number(col+1);
    at(23,1); say(BASE CLEAR); say(message);
    at(24,1); say(BASE CLEAR " F1 Help   F2 Save   F7 Find   i Insert   Esc Normal   :q Quit");
    at(2+(unsigned)(row-top),7+(unsigned)(col-left)); say("\033[?25h");
    repaint = 0;
}
static void help(void) {
    say(BASE "\033[2J\033[H" BAR CLEAR " Rift   /   Keys");
    at(3,3); say(BASE "i  Insert at cursor       a  Append after cursor");
    at(5,3); say("Esc  Normal mode          h j k l  Move (or use arrows)");
    at(7,3); say("Home / End  Line bounds   PgUp / PgDn  Scroll");
    at(9,3); say("x  Delete character       u  Undo      Ctrl-R  Redo");
    at(11,3); say("/  Find text              n  Next match (wraps)");
    at(13,3); say("F2 or :w  Save            :wq  Save and quit");
    at(15,3); say("q or :q  Quit             :q!  Discard changes and quit");
    at(20,3); say("Press any key to return."); key(); repaint = 1;
}
static void move(int k) {
    unsigned long row = text_row(doc,cursor), last = text_lines(doc)-1;
    unsigned step = (k==PGUP || k==PGDN) ? ROWS : 1;
    if (k==UP || k==PGUP || k==DOWN || k==PGDN) {
        if (k==UP || k==PGUP) row = row>step ? row-step : 0;
        else row = last-row>step ? row+step : last;
        cursor=text_column(doc,row,goal,4);
        return;
    }
    if (k==LEFT) cursor=text_previous(doc,cursor);
    if (k==RIGHT) cursor=text_next(doc,cursor);
    if (k==HOME) cursor=text_start(doc,row);
    if (k==END) cursor=text_endline(doc,row);
    goal=text_visual(doc,cursor,4);
}
static void find(int ask) {
    char input[sizeof(search)];
    long result;
    if (ask) {
        if (!prompt("/",input,sizeof(input))) return;
        strcpy(search,input);
    }
    if (!*search) { message="No previous search"; return; }
    result=text_find(doc,cursor,(const unsigned char *)search,strlen(search),0);
    if (result<0) message="No match";
    else { cursor=result; goal=text_visual(doc,cursor,4); }
}
static void replace(unsigned long start, unsigned long count, unsigned char *bytes, unsigned len) {
    if (text_replace(doc,start,count,bytes,len)<0) message=text_error(doc);
    else cursor=start+len;
}
static void edit(int k) {
    unsigned char byte;
    long result;
    if (!insert) text_begin(doc,cursor);
    if (k==DEL_CHAR || (!insert && k=='x')) replace(cursor,text_next(doc,cursor)-cursor,0,0);
    else if (k==8 || k==127) {
        unsigned long prev=text_previous(doc,cursor);
        replace(prev,cursor-prev,0,0);
    } else if (k=='\r' || k=='\n') {
        result=text_newline(doc,cursor,0);
        if (result<0) message=text_error(doc); else cursor=result;
    } else if (k=='\t' || (k>=32 && k<=255)) {
        byte=k; replace(cursor,0,&byte,1);
    }
    if (!insert) text_end(doc,cursor);
    goal=text_visual(doc,cursor,4);
}
static int quit(void) {
    int c;
    if (!text_modified(doc)) return 1;
    at(23,1); say(BAR CLEAR " Unsaved changes   S Save   D Discard   Esc Cancel");
    c=key();
    if (c=='d' || c=='D') return 1;
    if (c=='s' || c=='S') return save();
    return 0;
}
static int command(void) {
    char cmd[16];
    if (!prompt(":",cmd,sizeof(cmd))) return 0;
    if (!strcmp(cmd,"w")) save();
    else if (!strcmp(cmd,"wq")) return save();
    else if (!strcmp(cmd,"q")) return quit();
    else if (!strcmp(cmd,"q!")) return 1;
    else message="Use :w, :q, :wq or :q!";
    return 0;
}
int main(int argc, char **argv) {
    int k,rc,done=0;
    long pos;
    if (argc>2) { puts("Usage: RIFT [file]"); return 1; }
    doc=text_new();
    if (!doc) { puts("Rift: out of memory"); return 1; }
    rc=load(argc==2 ? argv[1] : "");
    if (rc) { say("Rift: "); puts(*message ? message : ros_file_error(rc)); text_free(doc); return 1; }
    language();
    say("\033[?1049h" BASE "\033[2J");
    while (!done) {
        draw(); k=key(); message="";
        if (k>=UP && k<=END) move(k);
        else if (k==KEY_F1) help();
        else if (k==KEY_F2 || k==19) save();
        else if (k==KEY_F7) find(1);
        else if (k==KEY_F10 || k==17) done=quit();
        else if (insert) {
            if (k==27) { text_end(doc,cursor); insert=0; }
            else edit(k);
        } else if (k=='i' || k=='a') {
            if (k=='a' && cursor<text_endline(doc,text_row(doc,cursor))) move(RIGHT);
            text_begin(doc,cursor); insert=1;
        } else if (k=='h') move(LEFT);
        else if (k=='j') move(DOWN);
        else if (k=='k') move(UP);
        else if (k=='l') move(RIGHT);
        else if (k=='x' || k==DEL_CHAR) edit(k);
        else if (k=='u' || k==18) {
            pos=k=='u' ? text_undo(doc) : text_redo(doc);
            if (pos>=0) { cursor=pos; goal=text_visual(doc,cursor,4); }
            else message=k=='u' ? "Nothing to undo" : "Nothing to redo";
        } else if (k=='/' || k=='n') find(k=='/');
        else if (k==':') done=command();
        else if (k=='q') done=quit();
    }
    say("\033[0m\033[?25h\033[?1049l");
    text_free(doc); return 0;
}
