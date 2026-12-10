#include "files.h"
char *ros_file_error(int rc) {
    switch (rc) {
    case 0: return "Done";
    case FAT16_ERR_NOTFOUND: return "File or directory not found";
    case FAT16_ERR_NOTDIR: return "Expected a directory";
    case FAT16_ERR_ISDIR: return "Expected a regular file";
    case FS_EXISTS: return "Destination already exists";
    case FS_NAME: return "Invalid drive or 8.3 path";
    case FS_FULL: return "Disk or directory full";
    case FS_DENIED: return "Access denied";
    case FS_NOTEMPTY: return "Directory is not empty";
    case FS_SAME: return "Source and destination are the same";
    case FS_BUSY: return "A writer is already open";
    case FS_RANGE: return "Invalid request size";
    default: return "Disk or file error";
    }
}
