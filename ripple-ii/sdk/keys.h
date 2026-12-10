#ifndef ROS_KEYS_H
#define ROS_KEYS_H
#include <stdio.h>
#include <ros.h>

enum { UP=256, DOWN, LEFT, RIGHT, PGUP, PGDN, HOME, END, KEY_F3, KEY_F4, KEY_F5, KEY_F6,
       KEY_F7, KEY_F8, KEY_F10, DEL_CHAR, KEY_F1, KEY_F2 };
static int held;
static int key(void) {
    int c = held, prefix, code = 0;
    held = 0;
    if (!c) c = getchar();
    if (c != 27) return c;
    prefix = (int)ros_int21(INT21_TRYCHAR, 0, 0, 0);
    if (prefix < 0) return c;
    if (prefix != '[' && prefix != 'O') { held = prefix; return 27; }
    c = getchar();
    while (c >= '0' && c <= '9') { code = code * 10 + c - '0'; c = getchar(); }
    /* Consume CSI modifier parameters before interpreting the final key. */
    while (c >= 0x20 && c <= 0x3f) c = getchar();
    if (prefix == 'O' && c == 'P') return KEY_F1;
    if (prefix == 'O' && c == 'Q') return KEY_F2;
    if (prefix == 'O' && c == 'R') return KEY_F3;
    if (prefix == 'O' && c == 'S') return KEY_F4;
    if (c == 'A') return UP;
    if (c == 'B') return DOWN;
    if (c == 'C') return RIGHT;
    if (c == 'D') return LEFT;
    if (c == 'H') return HOME;
    if (c == 'F') return END;
    if (c == 'Z') return '\t';
    if (c == '~') {
        switch (code) {
        case 3: return DEL_CHAR;
        case 19: return KEY_F8;
        case 1: case 7: return HOME;
        case 4: case 8: return END;
        case 11: return KEY_F1;
        case 12: return KEY_F2;
        case 5: return PGUP;
        case 6: return PGDN;
        case 13: return KEY_F3;
        case 14: return KEY_F4;
        case 15: return KEY_F5;
        case 17: return KEY_F6;
        case 18: return KEY_F7;
        case 21: return KEY_F10;
        }
    }
    return 0;
}

#endif
