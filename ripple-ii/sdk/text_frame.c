#include <mmio.h>
#include <vm_devices.h>

unsigned short ros_app_tick(VmClock *clock);

void ros_text_frame(void) {
    VmClock clock;
    display_flush();
    ros_app_tick(&clock);
}
