; DOS calls the application's start routine. RET returns to COMMAND.COM.
.code
_start:
    CALL start
    LI A1, 0
    LI A0, 0x4C
    CALL ros_int21
    HALT

; Safe points in guest-compiled Oberon. Poll once per 64 calls/loop tests.
ob_break_poll:
    LI T0, ob_poll_count
    LOAD T1, GP, T0
    ADDI T1, T1, 1
    ANDI T1, T1, 63
    STORE T1, GP, T0
    BEQ T1, R0, ob_poll_now
    RET
ob_poll_now:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI A0, 11
    CALL ros_int21
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    BEQ RV0, R0, ob_poll_done
    LI A1, ob_break_msg
    BEQ R0, R0, ob_runtime_exit
ob_poll_done:
    RET
ob_stack_full:
    LI A1, ob_stack_msg
ob_runtime_exit:
    LI SP, 1                  ; discard guest frames before entering DOS
    MOVE A2, GP
    LI A0, 9
    CALL ros_int21
    LI A1, 1
    LI A0, 76
    CALL ros_int21
    HALT
.data
ob_poll_count:
    .word 0
; 'Oberon: interrupted\n'
ob_break_msg:
    .word 79,98,101,114,111,110,58,32,105,110,116,101,114,114,117,112,116,101,100,10,0
; 'Oberon: stack overflow\n'
ob_stack_msg:
    .word 79,98,101,114,111,110,58,32,115,116,97,99,107,32,111,118,101,114,102,108,111,119,10,0
.code
