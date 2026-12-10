#ifndef ROS_UTIL_C
#define ROS_UTIL_C

#include "util.h"
#include <stdio.h>
#include <ctype.h>
#include <string.h>
#include "keys.h"

int str_eq_i(const char *a, const char *b) {
    int i;
    int ca;
    int cb;

    i = 0;
    while (1) {
        ca = toupper((int)(unsigned char)a[i]);
        cb = toupper((int)(unsigned char)b[i]);
        if (ca != cb) {
            return 0;
        }
        if (ca == 0) {
            return 1;
        }
        i = i + 1;
    }
}

int is_path_sep(int c) {
    return c == '/' || c == '\\';
}

#define HISTORY_LINES 8
static char history[HISTORY_LINES][ROS_LINE_SIZE];
static int count, next;

int read_line(char *buf, int max, int recall) {
    char draft[ROS_LINE_SIZE];
    int cursor = 0, length = 0, back = 0;
    for (;;) {
        int c = key(), i;
        if (c == EOF || c == '\n' || c == '\r') { putchar('\n'); break; }
        if (c == 3) { length = 0; putchar('\n'); break; }
        if (c == '\t') c = ' ';
        if (recall && (c == UP || c == DOWN)) {
            if ((c == UP && back == count) || (c == DOWN && !back)) continue;
            if (!back) { buf[length] = 0; strcpy(draft, buf); }
            back += c == UP ? 1 : -1;
            for (i = 0; i < cursor; ++i) putchar(8);
            strcpy(buf, back ? history[(next + HISTORY_LINES - back) % HISTORY_LINES] : draft);
            cursor = strlen(buf);
            for (i = 0; i < cursor; ++i) putchar(buf[i]);
            for (i = cursor; i < length; ++i) putchar(' ');
            for (i = cursor; i < length; ++i) putchar(8);
            length = cursor;
        } else if (c == LEFT || c == HOME) {
            while (cursor > 0) {
                putchar(8); --cursor;
                if (c == LEFT) break;
            }
        } else if (c == RIGHT || c == END) {
            while (cursor < length) {
                putchar(buf[cursor++]);
                if (c == RIGHT) break;
            }
        } else if (c == 8 || c == 127 || c == DEL_CHAR) {
            if (c == DEL_CHAR) {
                if (cursor == length) continue;
            } else {
                if (!cursor) continue;
                putchar(8); --cursor;
            }
            --length;
            for (i = cursor; i < length; ++i) {
                buf[i] = buf[i+1]; putchar(buf[i]);
            }
            putchar(' ');
            for (i = cursor; i <= length; ++i) putchar(8);
        } else if (c >= 32 && c < 127 && length < max-1) {
            for (i = length; i > cursor; --i) buf[i] = buf[i-1];
            buf[cursor++] = c;
            ++length;
            for (i = cursor-1; i < length; ++i) putchar(buf[i]);
            for (i = cursor; i < length; ++i) putchar(8);
        }
    }
    buf[length] = 0;
    if (recall && length && (!count || strcmp(buf, history[(next + HISTORY_LINES - 1) % HISTORY_LINES]))) {
        strcpy(history[next], buf);
        next = (next + 1) % HISTORY_LINES;
        if (count < HISTORY_LINES) ++count;
    }
    return length;
}

#endif
