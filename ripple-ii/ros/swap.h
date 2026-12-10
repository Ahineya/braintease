#ifndef ROS_SWAP_H
#define ROS_SWAP_H
#include <stdint.h>

#define SWAP_FIRST 8
#define SWAP_LIMIT 32
#define SWAP_BANK_WORDS 64000U
#define SWAP_PAGE (SWAP_BANK_WORDS / 4) /* Four words per instruction. */

void swap_image(unsigned shadow, uint32_t instructions, unsigned data_banks, int restore);
#endif
