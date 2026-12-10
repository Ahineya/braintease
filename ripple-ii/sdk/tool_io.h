#ifndef ROS_TOOL_IO_H
#define ROS_TOOL_IO_H

#include <stdio.h>
#include <stddef.h>

typedef struct tool_file FILE;
#define SEEK_SET 0
#define SEEK_END 2
FILE *fopen(const char *name, const char *mode);
int getc(FILE *f);
int putc(int c, FILE *f);
int fputs(const char *s, FILE *f);
size_t fread(void *dst, size_t size, size_t count, FILE *f);
int fseek(FILE *f, long offset, int origin);
long ftell(FILE *f);
void rewind(FILE *f);
int ferror(FILE *f);
int fflush(FILE *f);
int fclose(FILE *f);
long tool_integer(const char *text);
void tool_path(char *dest, const char *src, const char *extension);
int tool_extension(const char *src, const char *extension);

#endif
