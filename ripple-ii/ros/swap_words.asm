; Resident shell routines. Ordinary programs use D32 upwards. Each nested
; EXEC owns a disjoint slice of D8..31 until its child returns.
.code
swap_data_bank:
    LI T0, 0
    LI T2, 64000
swap_word:
    LOAD T1, A0, T0
    STORE T1, A1, T0
    ADDI T0, T0, 1
    BNE T0, T2, swap_word
    RET

save_code_page:
    LI T0, 0
save_instruction:
    LOADC R0, A0, A1
    STORE X0, A2, T0
    ADDI T0, T0, 1
    STORE X1, A2, T0
    ADDI T0, T0, 1
    STORE X2, A2, T0
    ADDI T0, T0, 1
    STORE X3, A2, T0
    ADDI T0, T0, 1
    ADDI A1, A1, 1
    ADDI A3, A3, -1
    BNE A3, R0, save_instruction
    RET

restore_code_page:
    LI T0, 0
restore_instruction:
    LOAD X0, A2, T0
    ADDI T0, T0, 1
    LOAD X1, A2, T0
    ADDI T0, T0, 1
    LOAD X2, A2, T0
    ADDI T0, T0, 1
    LOAD X3, A2, T0
    ADDI T0, T0, 1
    STORC R0, A0, A1
    ADDI A1, A1, 1
    ADDI A3, A3, -1
    BNE A3, R0, restore_instruction
    RET
