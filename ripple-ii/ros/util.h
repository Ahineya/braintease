#ifndef ROS_UTIL_H
#define ROS_UTIL_H

int str_eq_i(const char *a, const char *b);
int is_path_sep(int c);
#define ROS_LINE_SIZE 256
int read_line(char *buf, int max, int recall);

#endif
