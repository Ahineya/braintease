#ifndef ROS_FILES_H
#define ROS_FILES_H
#include "fat16.h"

#define ROS_PATH 256
#define ROS_CHUNK 512
enum { FS_STAT = 1, FS_FIRST, FS_NEXT, FS_READ, FS_COPY, FS_MOVE,
       FS_MKDIR, FS_DELETE, FS_RMDIR, FS_CREATE, FS_WRITE, FS_CLOSE, FS_ABORT,
       FS_CONTEXT_GET, FS_CONTEXT_SET, FS_CONTEXT_EXEC, FS_REDIRECT, FS_END_REDIRECT };
enum { FS_EXISTS=-32, FS_NAME=-33, FS_FULL=-34, FS_DISK=-35, FS_DENIED=-36,
       FS_NOTEMPTY=-37, FS_SAME=-38, FS_BUSY=-39, FS_RANGE=-40 };
typedef struct {
    unsigned op, cwd, replace, count;
    char src[ROS_PATH], dst[ROS_PATH];
    Fat16Dir cursor;
    Fat16DirEnt entry;
    uint32_t offset;
    unsigned char data[ROS_CHUNK];
} RosFile;
typedef struct {
    unsigned op;
    char cwd[ROS_PATH], child[ROS_PATH];
    int status;
    unsigned cookie[576]; /* Private to a program requesting a shell overlay. */
} RosContext;

/* For FS_CONTEXT_EXEC, child is a DOS command line. The first three
 * cookie words describe the caller's RAM footprint starting at D32
 * and the absolute instruction address of its re-entry routine. */
typedef struct {
    unsigned data_banks, resume_bank, resume_pc;
} RosExecCookie;

int ros_file(RosFile *request);
int ros_context(RosContext *context);
char *ros_file_error(int code);
#endif
