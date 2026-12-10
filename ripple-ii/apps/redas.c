#include <stdio.h>
#include "tools.h"
#include "files.h"

int main(int argc, char **argv) {
    char obj[ROS_PATH], lst[ROS_PATH];
    char *args[6];
    if (argc != 2 || !tool_extension(argv[1], "ASM")) {
        puts("RedAs / Red Assembly");
        puts("Usage: REDAS source.ASM");
        return 1;
    }
    tool_path(obj, argv[1], "RPO");
    tool_path(lst, argv[1], "LST");
    args[0] = "REDAS"; args[1] = argv[1]; args[2] = "-o"; args[3] = obj;
    args[4] = "-l"; args[5] = lst;
    assembler(6, args);
    printf("RedAs wrote %s and %s.\n", obj, lst);
    return 0;
}
