; DOS calls the application's start routine. RET returns to COMMAND.COM.
.code
_start:
    CALL start
    LI A1, 0
    LI A0, 0x4C
    CALL ros_int21
    HALT
