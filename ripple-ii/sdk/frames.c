#include <mmio.h>
#include <ros.h>
#include <vm_devices.h>

/* The original examples ran as the entire computer. On a DOS disk each
 * presentation/tick is an opportunity to return control to the shell. */
unsigned short ros_app_tick(VmClock *clock) {
    unsigned short result = vm_next_tick(clock);
    VmInputEvent events[8];
    VmInputBatch batch;
    unsigned i;
    if ((mmio_read(MMIO_TTY_IN_STATUS) & TTY_STATUS_HAS_BYTE) &&
        mmio_read(MMIO_TTY_IN_POP) == 27) ros_int21(INT21_EXIT, 0, 0, 0);
    if (!vm_input_read(events, 8, &batch)) {
        for (i = 0; i < batch.count; ++i) {
            if (events[i].type == VM_INPUT_CLOSE ||
                (events[i].type == VM_INPUT_KEY && events[i].code == VM_KEY_ESCAPE &&
                 (events[i].flags & VM_INPUT_DOWN))) ros_int21(INT21_EXIT, 0, 0, 0);
        }
    }
    return result;
}
