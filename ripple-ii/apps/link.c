#include <stdio.h>
#include "tools.h"
#include "files.h"
#include "arguments.h"

int main(int argc, char **argv) {
    char exe[ROS_PATH];
    char *args[ROS_MAX_ARGS + 5];
    int i;
    if (argc < 2 || !tool_extension(argv[1], "RPO")) {
        puts("Usage: LINK main.RPO [module.RPO | library.RPA ...]");
        return 1;
    }
    tool_path(exe, argv[1], "RXE");
    args[0] = "LINK"; args[1] = "-o"; args[2] = exe; args[3] = "\\SDK\\ENTRY.RPO";
    for (i = 1; i < argc; i++) {
        if (!tool_extension(argv[i], "RPO") && !tool_extension(argv[i], "RPA"))
            fatal("expected .RPO or .RPA: %s", argv[i]);
        args[i + 3] = argv[i];
    }
    linker(argc + 3, args);
    printf("Wrote %s.\n", exe);
    return 0;
}
