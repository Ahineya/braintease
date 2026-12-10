/* Guest ABI regression fixture. Installed only on a disposable test disk. */
#include <stdio.h>
#include <string.h>
#include "files.h"

static RosFile q;

static int call(unsigned op) {
    q.op = op;
    return ros_file(&q);
}

int main(int argc, char **argv) {
    unsigned i;
    if (argc > 1) {
        if (argc != 4 || argv[argc] || strcmp(argv[0], "\\FSCHECK.RXE") ||
            strcmp(argv[1], "Mixed Case") || *argv[2] || strcmp(argv[3], "C:\\")) return 6;
        puts("Arguments passed");
        return 0;
    }
    if (argc != 1 || argv[argc]) return 7;
    strcpy(q.src,"PROBE.BIN");
    q.replace = 1;
    if (call(FS_CREATE)) return 1;
    for (i = 0; i < ROS_CHUNK; ++i) q.data[i] = (i & 255);
    q.count = ROS_CHUNK;
    if (call(FS_WRITE) || call(FS_WRITE) || call(FS_CLOSE)) return 2;
    q.offset = 510;
    q.count = 4;
    if (call(FS_READ) != 4 || q.data[0] != 254 || q.data[1] != 255 ||
        q.data[2] != 0 || q.data[3] != 1) return 3;
    if (call(FS_CREATE) || call(FS_CREATE) != FS_BUSY || call(FS_ABORT)) return 4;
    if (call(FS_CREATE) || call(FS_WRITE)) return 5;
    puts("File API passed");
    /* The pending replacement must be aborted on program exit. */
    return 0;
}
