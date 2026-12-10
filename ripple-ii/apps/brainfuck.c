#include <stdio.h>
#include <ros.h>
#include "util.h"

#define TAPE_SIZE 4096
#define PROG_SIZE 2048

static unsigned char tape[TAPE_SIZE];
static char prog[PROG_SIZE];

static void run(char *src) {
    int ptr;
    int pc;
    int nest;
    unsigned steps = 0;
    int i;
    int c;

    i = 0;
    while (i < TAPE_SIZE) {
        tape[i] = 0;
        i = i + 1;
    }

    ptr = 0;
    pc = 0;
    while (src[pc]) {
        if ((++steps & 63) == 0 && ros_int21(INT21_BREAK, 0, 0, 0)) {
            puts("^C");
            return;
        }
        c = (int)(unsigned char)src[pc];
        switch (c) {
        case '>':
            ptr = ptr + 1;
            if (ptr >= TAPE_SIZE) {
                ptr = 0;
            }
            break;
        case '<':
            ptr = ptr - 1;
            if (ptr < 0) {
                ptr = TAPE_SIZE - 1;
            }
            break;
        case '+':
            tape[ptr] = (unsigned char)((tape[ptr] + 1) & 255);
            break;
        case '-':
            tape[ptr] = (unsigned char)((tape[ptr] - 1) & 255);
            break;
        case '.':
            putchar((int)tape[ptr]);
            break;
        case ',':
            c = getchar();
            if (c == 3) {
                puts("^C");
                return;
            }
            tape[ptr] = (unsigned char)(c & 255);
            break;
        case '[':
            if (tape[ptr] == 0) {
                nest = 1;
                pc = pc + 1;
                while (nest && src[pc]) {
                    if (src[pc] == '[') {
                        nest = nest + 1;
                    } else if (src[pc] == ']') {
                        nest = nest - 1;
                    }
                    if (nest) {
                        pc = pc + 1;
                    }
                }
                if (nest) {
                    puts("unmatched [");
                    return;
                }
            }
            break;
        case ']':
            if (tape[ptr] != 0) {
                nest = 1;
                pc = pc - 1;
                while (nest && pc >= 0) {
                    if (src[pc] == ']') {
                        nest = nest + 1;
                    } else if (src[pc] == '[') {
                        nest = nest - 1;
                    }
                    if (nest) {
                        pc = pc - 1;
                    }
                }
                if (nest) {
                    puts("unmatched ]");
                    return;
                }
            }
            break;
        default:
            break;
        }
        pc = pc + 1;
    }
}

int main() {
    puts("Simple Brainfuck interpreter");
    puts("Type a program and press Enter to run.");
    printf("> ");
    if (read_line(prog, PROG_SIZE, 0)) {
        run(prog);
        putchar('\n');
    }
    return 0;
}
