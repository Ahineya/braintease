; A string value is up to 254 characters, with a zero terminator. Temporary
; results occupy bank 37 for one statement. Assigned strings own a slot in D38.
; Arbitrary numeric and string array cells use the same two-word descriptor.
.code
is_string:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL spaces
    LI T0, 34
    BEQ RV0, T0, string_yes
    MOVE T2, S0
which_char:
    LOAD T0, S1, T2
    ADDI T2, T2, 1
    LI T1, 36
    BEQ T0, T1, string_yes
    LI T1, 48
    BLT T0, T1, string_no
    LI T1, 57
    BGE T1, T0, which_char
    CALL upper
    LI T1, 95
    BEQ T1, T0, which_char
    LI T1, 65
    BLT T0, T1, string_no
    LI T1, 90
    BGE T1, T0, which_char
string_no:
    LI RV0, 0
    BEQ R0, R0, which_done
string_yes:
    LI RV0, 1
which_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
new_string:
    LI T7, temp_count
    LOAD T0, GP, T7
    LI T1, 240    ; layout: temps
    BGE T0, T1, overflow
    SLLI RV0, T0, 8
    ; layout-add: RV0 temp_base
    ADDI T0, T0, 1
    LI T7, temp_count
    STORE T0, GP, T7
    LI T1, 37    ; layout: strings_bank
    STORE R0, T1, RV0
    RET
; Concatenate into a fresh slot. Self assignment and overlapping MID$ are safe.
string_expr:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL new_string
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV0, SB, SP
    ADDI SP, SP, 1
str_piece:
    CALL string_atom
    MOVE T0, RV0
    ADDI SP, SP, -1
    LOAD T1, SB, SP
    LI T2, 37    ; layout: strings_bank
str_append:
    LOAD T3, T2, T0
    BEQ T3, R0, str_again
    ANDI T4, T1, 255
    LI T5, 254
    BGE T4, T5, overflow
    STORE T3, T2, T1
    ADDI T0, T0, 1
    ADDI T1, T1, 1
    BEQ R0, R0, str_append
str_again:
    STORE R0, T2, T1
    STORE T1, SB, SP
    ADDI SP, SP, 1
    LI A0, 43
    CALL take
    BNE RV0, R0, str_piece
    ADDI SP, SP, -1
    LOAD T1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
string_atom:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL is_string
    BEQ RV0, R0, syntax
    LI A0, 34
    CALL take
    BNE RV0, R0, str_literal
    LI A0, strings_text_1
    CALL keyword
    BNE RV0, R0, str_arg
    LI A0, strings_text_2
    CALL keyword
    BNE RV0, R0, str_char
    LI A0, strings_text_3
    CALL keyword
    BNE RV0, R0, str_mid
    LI A0, strings_text_4
    CALL keyword
    BNE RV0, R0, str_bin
    CALL lvalue
    LI T0, 36    ; layout: variables_bank
    LOAD T0, T0, RV0
    STORE T0, SB, SP
    ADDI SP, SP, 1
    CALL new_string
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    MOVE T1, RV0
    LI T2, 38    ; layout: saved_bank
    LI T3, 37    ; layout: strings_bank
str_saved:
    LOAD T4, T2, T0
    STORE T4, T3, T1
    ADDI T0, T0, 1
    ADDI T1, T1, 1
    BNE T4, R0, str_saved
    BEQ R0, R0, str_done
str_literal:
    CALL new_string
    MOVE T1, RV0
    LI T2, 37    ; layout: strings_bank
str_literal_ch:
    LOAD T3, S1, S0
    BEQ T3, R0, syntax
    ADDI S0, S0, 1
    LI T4, 34
    BEQ T3, T4, str_terminate
    STORE T3, T2, T1
    ADDI T1, T1, 1
    BEQ R0, R0, str_literal_ch
; ARG$(0) is the invoked script, followed by the DOS arguments.
str_arg:
    CALL paren_expr
    LI T7, script_args
    LOAD T0, GP, T7
    SLTU T1, T0, RV0
    BNE T1, R0, bounds
    LI T7, batch
    LOAD T0, GP, T7
    BEQ T0, R0, bounds
    LI X0, info
    ADDI X0, X0, 258
    MOVE X1, RV0
arg_seek:
    BEQ X1, R0, arg_found
arg_skip:
    LOAD T0, GP, X0
    ADDI X0, X0, 1
    BNE T0, R0, arg_skip
    ADDI X1, X1, -1
    BEQ R0, R0, arg_seek
arg_found:
    CALL new_string
    MOVE T1, RV0
    LI T2, 37    ; layout: strings_bank
arg_copy:
    LOAD T3, GP, X0
    STORE T3, T2, T1
    ADDI T1, T1, 1
    ADDI X0, X0, 1
    BNE T3, R0, arg_copy
    BEQ R0, R0, str_done
str_char:
    CALL paren_expr
    LI T0, 255
    SLTU T0, T0, RV0
    BNE T0, R0, bounds
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    CALL new_string
    ADDI SP, SP, -1
    LOAD T3, SB, SP
    LI T2, 37    ; layout: strings_bank
    STORE T3, T2, RV0
    ADDI T1, RV0, 1
    BEQ R0, R0, str_terminate
str_bin:
    LI A0, 40
    CALL require
    CALL expr
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, 44
    CALL require
    CALL expr
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, 41
    CALL require
    CALL new_string
    ADDI SP, SP, -1
    LOAD X0, SB, SP
    ADDI SP, SP, -1
    LOAD X1, SB, SP
    LI T0, 16
    SLTU T1, T0, X0
    BNE T1, R0, bounds
    MOVE T1, RV0
    LI T2, 37    ; layout: strings_bank
str_bin_bit:
    BEQ X0, R0, str_terminate
    ADDI X0, X0, -1
    SRL T3, X1, X0
    ANDI T3, T3, 1
    ADDI T3, T3, 48
    STORE T3, T2, T1
    ADDI T1, T1, 1
    BEQ R0, R0, str_bin_bit
str_mid:
    LI A0, 40
    CALL require
    CALL string_expr
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, 44
    CALL require
    CALL expr
    ADDI RV0, RV0, -1
    BLT RV0, R0, bounds
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, 44
    CALL take
    BNE RV0, R0, mid_count
    LI RV0, 255
    BEQ R0, R0, mid_ready
mid_count:
    CALL expr
    BLT RV0, R0, bounds
mid_ready:
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, 41
    CALL require
    CALL new_string
    ADDI SP, SP, -1
    LOAD X2, SB, SP
    ADDI SP, SP, -1
    LOAD X1, SB, SP
    ADDI SP, SP, -1
    LOAD X0, SB, SP
    LI T2, 37    ; layout: strings_bank
    MOVE T1, RV0
mid_skip:
    BEQ X1, R0, mid_copy
    LOAD T3, T2, X0
    BEQ T3, R0, str_terminate
    ADDI X0, X0, 1
    ADDI X1, X1, -1
    BEQ R0, R0, mid_skip
mid_copy:
    BEQ X2, R0, str_terminate
    LOAD T3, T2, X0
    BEQ T3, R0, str_terminate
    STORE T3, T2, T1
    ADDI T1, T1, 1
    ADDI X0, X0, 1
    ADDI X2, X2, -1
    BEQ R0, R0, mid_copy
str_terminate:
    STORE R0, T2, T1
str_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
; Copy a temporary (RV0) to the variable/array cell at T0.
assign_string:
    LI T1, 36    ; layout: variables_bank
    LOAD T2, T1, T0
    BNE T2, R0, str_assign_copy
    LI T7, string_slots
    LOAD T2, GP, T7
    LI T3, 239    ; layout: saved_slots
    BGE T2, T3, overflow
    ADDI T2, T2, 1
    LI T7, string_slots
    STORE T2, GP, T7
    SLLI T2, T2, 8
    ; layout-add: T2 saved_base
    STORE T2, T1, T0
str_assign_copy:
    LI T1, 37    ; layout: strings_bank
    LI T3, 38    ; layout: saved_bank
str_assign_ch:
    LOAD T4, T1, RV0
    STORE T4, T3, T2
    ADDI RV0, RV0, 1
    ADDI T2, T2, 1
    BNE T4, R0, str_assign_ch
    RET
; Read a string relation starting after its left operand. RV0 = signed result.
str_relation:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    CALL spaces
    LI T0, 60
    BEQ RV0, T0, rel_less
    LI T0, 62
    BEQ RV0, T0, rel_more
    LI A0, 61
    CALL require
    LI T3, 2
    BEQ R0, R0, rel_right
rel_less:
    ADDI S0, S0, 1
    LI A0, 62
    CALL take
    BNE RV0, R0, rel_ne
    LI A0, 61
    CALL take
    SLLI T3, RV0, 1
    ORI T3, T3, 1
    BEQ R0, R0, rel_right
rel_more:
    ADDI S0, S0, 1
    LI A0, 61
    CALL take
    SLLI T3, RV0, 1
    ORI T3, T3, 4
    BEQ R0, R0, rel_right
rel_ne:
    LI T3, 5
rel_right:
    STORE T3, SB, SP
    ADDI SP, SP, 1
    CALL string_expr
    ADDI SP, SP, -1
    LOAD T3, SB, SP
    ADDI SP, SP, -1
    LOAD T1, SB, SP
    LI T2, 37    ; layout: strings_bank
rel_chars:
    LOAD T4, T2, T1
    LOAD T5, T2, RV0
    BLT T4, T5, rel_lt
    BLT T5, T4, rel_gt
    BEQ T4, R0, rel_eq
    ADDI T1, T1, 1
    ADDI RV0, RV0, 1
    BEQ R0, R0, rel_chars
rel_lt:
    ANDI T3, T3, 1
    BEQ R0, R0, rel_result
rel_gt:
    ANDI T3, T3, 4
    BEQ R0, R0, rel_result
rel_eq:
    ANDI T3, T3, 2
rel_result:
    SLTU RV0, R0, T3
    SUB RV0, R0, RV0
    LI RV1, 0
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
.data
temp_count:
    .space 1
string_slots:
    .space 1

.data
; NUL-terminated ASCII for the console and keyword table.
; 'ARG$'
strings_text_1:
    .word 65,82,71,36,0
; 'CHR$'
strings_text_2:
    .word 67,72,82,36,0
; 'MID$'
strings_text_3:
    .word 77,73,68,36,0
; 'BIN$'
strings_text_4:
    .word 66,73,78,36,0
