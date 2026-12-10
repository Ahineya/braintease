; Generated calling convention: A0 is the optional argument, RV0 the result.
; Each frame saves its caller's address and FP. FP points at the saved argument,
; so an inner call may freely use A0 and the expression stack above this frame.
.code
emit_prologue:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T7, frame_words
    LOAD T0, GP, T7
    LI RV0, 60000             ; leave 4000 words for expressions and rOS
    SUB RV0, RV0, T0
    LI A0, guard_limit
    CALL emit_immediate
    LI A0, guard_test
    CALL emit_text
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    LI A0, obemit_str_1
    BEQ R0, R0, emit_text
emit_epilogue:
    LI A0, obemit_str_2
    BEQ R0, R0, emit_text
save_operand:
    LI A0, obemit_str_3
    BEQ R0, R0, emit_text
load_operand:
    LI A0, obemit_str_4
    BEQ R0, R0, emit_text

; The result and arity are part of the link symbol. A missing/private export
; or incompatible call therefore cannot accidentally bind to a different ABI.
signature:
    BEQ A0, R0, void_signature
    BEQ A1, R0, func_0
    LI A0, obemit_str_5
    BEQ R0, R0, signature_done
func_0:
    LI A0, obemit_str_6
    BEQ R0, R0, signature_done
void_signature:
    BEQ A1, R0, proc_0
    LI A0, obemit_str_7
    BEQ R0, R0, signature_done
proc_0:
    LI A0, obemit_str_8
signature_done:
    MOVE RV0, A0
    RET

; A0 prefix, A1 module, A2 procedure, A3 signature suffix.
emit_symbol:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE A3, SB, SP
    ADDI SP, SP, 1
    STORE A2, SB, SP
    ADDI SP, SP, 1
    STORE A1, SB, SP
    ADDI SP, SP, 1
    CALL emit_text
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL emit_text
    LI A0, obemit_str_9
    CALL emit_text
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL emit_text
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL emit_text
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

.data
; NUL-terminated text in guest cells.
; '    STORE RA, SB, SP\n    ADDI SP, SP, 1\n    STORE RAB, SB, SP\n    ADDI SP, SP, 1\n    STORE FP, SB, SP\n    ADDI SP, SP, 1\n    MOVE FP, SP\n    STORE A0, SB, SP\n    ADDI SP, SP, 1\n    CALL ob_break_poll\n'
obemit_str_1:
    .word 32,32,32,32,83,84,79,82,69,32,82,65,44,32,83,66,44,32,83,80,10,32,32,32,32,65,68,68
    .word 73,32,83,80,44,32,83,80,44,32,49,10,32,32,32,32,83,84,79,82,69,32,82,65,66,44,32,83
    .word 66,44,32,83,80,10,32,32,32,32,65,68,68,73,32,83,80,44,32,83,80,44,32,49,10,32,32,32
    .word 32,83,84,79,82,69,32,70,80,44,32,83,66,44,32,83,80,10,32,32,32,32,65,68,68,73,32,83
    .word 80,44,32,83,80,44,32,49,10,32,32,32,32,77,79,86,69,32,70,80,44,32,83,80,10,32,32,32
    .word 32,83,84,79,82,69,32,65,48,44,32,83,66,44,32,83,80,10,32,32,32,32,65,68,68,73,32,83
    .word 80,44,32,83,80,44,32,49,10,32,32,32,32,67,65,76,76,32,111,98,95,98,114,101,97,107,95,112
    .word 111,108,108,10,0
; "    MOVE SP, FP\n    ADDI SP, SP, -1\n    LOAD FP, SB, SP\n    ADDI SP, SP, -1\n    LOAD RAB, SB, SP\n    ADDI SP, SP, -1\n    LOAD RA, SB, SP\n    RET\n\n"
obemit_str_2:
    .word 32,32,32,32,77,79,86,69,32,83,80,44,32,70,80,10,32,32,32,32,65,68,68,73,32,83,80,44,32,83,80,44
    .word 32,45,49,10,32,32,32,32,76,79,65,68,32,70,80,44,32,83,66,44,32,83,80,10,32,32,32,32,65,68,68,73
    .word 32,83,80,44,32,83,80,44,32,45,49,10,32,32,32,32,76,79,65,68,32,82,65,66,44,32,83,66,44,32,83,80
    .word 10,32,32,32,32,65,68,68,73,32,83,80,44,32,83,80,44,32,45,49,10,32,32,32,32,76,79,65,68,32,82,65
    .word 44,32,83,66,44,32,83,80,10,32,32,32,32,82,69,84,10,10,0
; "    STORE RV0, SB, SP\n    ADDI SP, SP, 1\n"
obemit_str_3:
    .word 32,32,32,32,83,84,79,82,69,32,82,86,48,44,32,83,66,44,32,83,80,10,32,32,32,32,65,68,68,73,32,83
    .word 80,44,32,83,80,44,32,49,10,0
; "    ADDI SP, SP, -1\n    LOAD T0, SB, SP\n"
obemit_str_4:
    .word 32,32,32,32,65,68,68,73,32,83,80,44,32,83,80,44,32,45,49,10,32,32,32,32,76,79,65,68,32,84,48,44
    .word 32,83,66,44,32,83,80,10,0
; "_F1"
obemit_str_5:
    .word 95,70,49,0
; "_F0"
obemit_str_6:
    .word 95,70,48,0
; "_P1"
obemit_str_7:
    .word 95,80,49,0
; "_P0"
obemit_str_8:
    .word 95,80,48,0
; "_"
obemit_str_9:
    .word 95,0
; '    LI T0, '
guard_limit:
    .word 32,32,32,32,76,73,32,84,48,44,32,0
; '    SLTU T0, T0, SP\n    BNE T0, R0, ob_stack_full\n'
guard_test:
    .word 32,32,32,32,83,76,84,85,32,84,48,44,32,84,48,44,32,83,80,10,32,32,32,32,66,78,69,32
    .word 84,48,44,32,82,48,44,32,111,98,95,115,116,97,99,107,95,102,117,108,108,10,0
