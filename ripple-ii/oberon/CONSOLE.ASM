; Oberon Console library. One signed word per INTEGER.
; Keep digits in guest registers across DOS calls; handle -32768 as an
; unsigned magnitude so its decimal spelling does not require a wider type.
.code
OB_Console_Int_P1:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE S0, SB, SP
    ADDI SP, SP, 1
    STORE S1, SB, SP
    ADDI SP, SP, 1
    STORE S2, SB, SP
    ADDI SP, SP, 1
    MOVE S0, A0
    BGE S0, R0, console_digits
    SUB S0, R0, S0
    LI A0, 2
    LI A1, 45
    CALL ros_int21
console_digits:
    LI S1, 10000
    LI S2, 0
console_place:
    LI A1, 48
console_count:
    SLTU T0, S0, S1
    BNE T0, R0, console_digit
    ADDI A1, A1, 1
    SUB S0, S0, S1
    BEQ R0, R0, console_count
console_digit:
    LI T1, 1
    BEQ S1, T1, console_put
    BNE S2, R0, console_put
    LI T1, 48
    BEQ A1, T1, console_next
console_put:
    LI A0, 2
    CALL ros_int21
    LI S2, 1
console_next:
    DIVI S1, S1, 10
    BNE S1, R0, console_place
    ADDI SP, SP, -1
    LOAD S2, SB, SP
    ADDI SP, SP, -1
    LOAD S1, SB, SP
    ADDI SP, SP, -1
    LOAD S0, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
OB_Console_Ln_P0:
    LI A0, 2
    LI A1, 10
    BEQ R0, R0, ros_int21

; Character I/O uses the guest's current DOS console.
OB_Console_Char_P1:
    MOVE A1, A0
    LI A0, 2
    BEQ R0, R0, ros_int21
OB_Console_Key_F0:
    LI A0, 1
    BEQ R0, R0, ros_int21
