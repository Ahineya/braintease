#include <graphics.h>
#include <vm_devices.h>

unsigned short ros_app_tick(VmClock *clock);

void ros_rgb_frame(void) {
    VmClock clock;
    graphics_flush();
    ros_app_tick(&clock);
}
