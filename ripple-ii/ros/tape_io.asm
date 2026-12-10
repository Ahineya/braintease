; int tape_op(unsigned op). Return the modem byte or a negated device error.
; The descriptor lives on the active guest stack across "would block" retries.
tape_op:
    ADD T0, SP, R0
    ADDI SP, SP, 4
    LI T1, 1
    STORE T1, SB, T0
    ADDI T2, T0, 1
    LI T1, 4
    STORE T1, SB, T2
    ADDI T2, T2, 1
    STORE A0, SB, T2
    ADDI T2, T2, 1
    STORE R0, SB, T2
    LI T3, 27
    STORE SB, R0, T3
    ADDI T3, T3, 1
    STORE T0, R0, T3
    ADDI T3, T3, 1
    LI T4, 0x0400
    LI T5, 30
    LI T6, 8
tape_retry:
    STORE T4, R0, T3
    LOAD RV0, R0, T5
    BEQ RV0, T6, tape_retry
    BNE RV0, R0, tape_error
    LOAD RV0, SB, T2
    ADD SP, T0, R0
    RET
tape_error:
    SUB RV0, R0, RV0
    ADD SP, T0, R0
    RET
