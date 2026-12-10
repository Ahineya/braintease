/* SPDX-License-Identifier: MIT */
#ifndef RIPPLE_INI_H
#define RIPPLE_INI_H
#include <stddef.h>
/* Ordered, bounded INI reader. Strings are borrowed until next()/free().
 * No inline comments or escapes; matching outer quotes are removed. */
typedef struct IniReader IniReader;
#define INI_SYNTAX -1
#define INI_LIMIT -2
#define INI_MEMORY -3
IniReader *ini_reader(const char *text, size_t length);
/* Explicit application budgets; defaults above remain 64 Ki cells, 1024 per
 * line and 256 assignments. Limits count addressable input cells, not storage
 * bytes. Zero permits no input/line content/assignments respectively. */
IniReader *ini_reader_with_limits(const char *text, size_t length,
    size_t max_input, size_t max_line, unsigned long max_entries);
/* Caller-owned reader for systems without a heap. Supply length + 1 writable
 * cells in text, and max_line + 1 in section. ini_next edits text in place.
 * The buffers and reader must outlive iteration; never pass them to ini_free. */
struct IniReader {
    char *text, *position, *end, *key, *value;
    char *section;
    size_t max_line;
    unsigned long max_entries, line, entries;
    int error;
};
void ini_init_view(IniReader *reader, char *text, size_t length,
                   char *section, size_t max_line, unsigned long max_entries);
void ini_free(IniReader *reader);
int ini_next(IniReader *reader); /* 1 assignment, 0 EOF, negative error */
unsigned long ini_line(const IniReader *reader);
const char *ini_section(const IniReader *reader);
const char *ini_key(const IniReader *reader);
const char *ini_value(const IniReader *reader);
#endif
