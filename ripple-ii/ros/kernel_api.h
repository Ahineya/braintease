#ifndef ROS_KERNEL_API_H
#define ROS_KERNEL_API_H

int k_tape_get(unsigned cwd, const char *name);
int k_exec(char *path);
int k_resume(unsigned bank, unsigned pc);
int k_exit(int status);

#endif
