#include "arguments.h"

extern int main(int argc, char **argv);

int ros_start(void) {
    RosStartup entry;
    entry.op = ROS_ARGS_VECTOR;
    if (ros_startup(&entry)) return 1;
    return main(entry.argc, entry.argv);
}
