#ifndef ROS_ARGUMENTS_H
#define ROS_ARGUMENTS_H

/* Kept separate from RosContext so already-installed RXEs keep their ABI.
 * Count is the number of NUL-terminated strings after the executable name. */
#define ROS_MAX_ARGS 16
#define ROS_ARG_BYTES 256
enum { ROS_ARGS_GET = 32, ROS_ARGS_START, ROS_ARGS_CHILD, ROS_ARGS_GET_CHILD, ROS_ARGS_VECTOR };
typedef struct {
    unsigned op, count;
    char program[256];
    char strings[ROS_ARG_BYTES];
} RosArguments;
int ros_arguments(RosArguments *args);
/* The kernel builds the C vector in caller-owned memory. This keeps the
 * argument decoder out of each application on the distribution disk. */
typedef struct {
    unsigned op, argc;
    char *argv[ROS_MAX_ARGS + 1];
    char program[256], strings[ROS_ARG_BYTES];
} RosStartup;
int ros_startup(RosStartup *startup);
#endif
