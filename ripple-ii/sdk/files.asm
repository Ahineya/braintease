; Convert the caller's pointer to an absolute bank before entering INT21.
ros_startup:
ros_arguments:
ros_context:
ros_file:
    ADD A2, A1, R0
    LI T0, -1
    BNE A2, T0, file_stack
    ADD A2, GP, R0
file_stack:
    LI T0, -2
    BNE A2, T0, file_trap
    ADD A2, SB, R0
file_trap:
    ADD A1, A0, R0
    LI A0, 0x60
    JAL R0, R0, ros_int21
