; crt0 for RXE apps. main return / _exit is INT21 AH=0x4C (does not HALT).

_start:
    CALL _init_globals
    CALL ros_start
    ADD A1, RV0, R0
    LI A0, 0x4C
    CALL ros_int21
    HALT

_exit:
    ADD A1, A0, R0
    LI A0, 0x4C
    CALL ros_int21
    HALT

; The RXE globals and stack occupy banks 32 and 33.
__rcc_heap_start:
    LI RV0, 0
    LI RV1, 34
    RET
