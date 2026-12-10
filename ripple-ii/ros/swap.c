#include "swap.h"
#include "sys.h"

void swap_data_bank(unsigned from, unsigned to);
void save_code_page(unsigned code, unsigned offset, unsigned shadow, unsigned count);
void restore_code_page(unsigned code, unsigned offset, unsigned shadow, unsigned count);

void swap_image(unsigned shadow, uint32_t instructions, unsigned data_banks, int restore) {
    unsigned code = ROS_IMEM_APP, offset = 0, data = ROS_GP_APP;
    while (instructions) {
        unsigned count = instructions > SWAP_PAGE ? SWAP_PAGE : (unsigned)instructions;
        if (restore) restore_code_page(code, offset, shadow, count);
        else save_code_page(code, offset, shadow, count);
        ++shadow;
        instructions -= count;
        offset += count;
        if (offset == SWAP_BANK_WORDS) { ++code; offset = 0; }
    }
    while (data_banks--) {
        if (restore) swap_data_bank(shadow, data);
        else swap_data_bank(data, shadow);
        ++shadow;
        ++data;
    }
}
