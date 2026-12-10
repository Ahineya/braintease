; Procedures own one frame per call. FP+0 holds the value parameter and
; FP+1 onward hold their declared local words. Name lookup never escapes
; this procedure. The module's executable body has an empty local scope.
.code
read_locals:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T7, local_count
    STORE R0, GP, T7
    LI T7, frame_words
    STORE R0, GP, T7
    LI T0, 289                 ; VAR
    BNE S1, T0, locals_done
    CALL next_token
local_group:
    LI T7, local_count
    LOAD T0, GP, T7
    STORE T0, SB, SP
    ADDI SP, SP, 1
local_name:
    CALL take_name
    MOVE A2, RV0
    CALL variable_slot
    BGE RV0, R0, repeated
    LI T7, local_count
    LOAD T1, GP, T7
    LI T0, 32
    BGE T1, T0, no_slots
    LI T0, local_names
    ADD T0, T0, T1
    STORE A2, GP, T0
    ADDI T1, T1, 1
    STORE T1, GP, T7
    LI T0, 44                  ; comma
    BNE S1, T0, local_type
    CALL next_token
    BEQ R0, R0, local_name
local_type:
    LI A0, 58
    CALL expect_token
    LI T0, 265                  ; ARRAY literal OF INTEGER
    LI T3, 0                    ; length zero denotes a scalar
    BNE S1, T0, layout_group
    CALL next_token
    LI T0, 257
    BNE S1, T0, invalid_length
    LI T7, literal_value
    LOAD T3, GP, T7
    BEQ T3, R0, invalid_length
    STORE T3, SB, SP
    ADDI SP, SP, 1
    CALL next_token
    LI A0, 280                  ; OF
    CALL expect_token
    ADDI SP, SP, -1
    LOAD T3, SB, SP
layout_group:
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    LI T7, local_count
    LOAD T1, GP, T7
    LI T7, frame_words
    LOAD T2, GP, T7
    LI T4, 1
    BEQ T3, R0, layout_local
    MOVE T4, T3
layout_local:
    LI T5, local_offsets
    ADD T5, T5, T0
    ADDI T6, T2, 1             ; FP+0 is the parameter
    STORE T6, GP, T5
    LI T5, local_lengths
    ADD T5, T5, T0
    STORE T3, GP, T5
    LI T5, 4096
    SUB T5, T5, T2
    SLTU T6, T5, T4
    BNE T6, R0, frame_too_large
    ADD T2, T2, T4
    ADDI T0, T0, 1
    BLT T0, T1, layout_local
    STORE T2, GP, T7
    LI A0, 261                 ; INTEGER
    CALL expect_token
    LI A0, 59
    CALL expect_token
    LI T0, 256
    BEQ S1, T0, local_group
locals_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

invalid_length:
    LI A0, length_message
    BEQ R0, R0, compile_error
frame_too_large:
    LI A0, frame_message
    BEQ R0, R0, compile_error

; A2=name. RV0=frame offset (-1 if missing), RV1=array length (0 for
; scalars, including the parameter). Preserve A0..A3.
variable_slot:
    LI T7, parameter_name
    LOAD T0, GP, T7
    LI RV0, 0
    LI RV1, 0
    BEQ T0, A2, slot_done
    LI T7, local_count
    LOAD T0, GP, T7
    LI T1, local_names
slot_loop:
    BEQ T0, R0, slot_missing
    LOAD T2, GP, T1
    BEQ T2, A2, slot_found
    ADDI RV0, RV0, 1
    ADDI T1, T1, 1
    ADDI T0, T0, -1
    BEQ R0, R0, slot_loop
slot_found:
    LI T7, local_lengths
    ADD T7, T7, RV0
    LOAD RV1, GP, T7
    LI T7, local_offsets
    ADD T7, T7, RV0
    LOAD RV0, GP, T7
    RET
slot_missing:
    LI RV0, -1
slot_done:
    RET

; Compile a scalar or indexed lvalue to guest T1. Keep the base and length
; on the compiler stack while parsing a subscript, which may itself index.
designator:
    LI T0, 91
    BEQ S1, T0, indexed
    BNE RV1, R0, need_subscript
    BEQ R0, R0, emit_slot_address
indexed:
    BEQ RV1, R0, not_array
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    CALL next_token
    CALL integer_expression
    LI A0, 93
    CALL expect_token
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    LI A0, index_limit
    CALL emit_immediate
    LI A0, check_index
    CALL emit_text
    LI T7, bounds_label
    LOAD A0, GP, T7
    BNE A0, R0, bounds_ready
    CALL new_label
    LI T7, bounds_label
    STORE A0, GP, T7
bounds_ready:
    CALL emit_false_jump
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    CALL emit_slot_address
    LI A0, add_index
    CALL emit_text
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
need_subscript:
    LI A0, missing_index
    BEQ R0, R0, compile_error
not_array:
    LI A0, scalar_index
    BEQ R0, R0, compile_error

; Every module using [] gets one failure path, emitted after its routines.
; Print via the DOS console and return a failing child status to the shell.
emit_bounds_handler:
    LI T7, bounds_label
    LOAD A0, GP, T7
    BEQ A0, R0, slot_done
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL emit_label
    LI A0, trap_code
    CALL emit_text
    LI T7, module_name
    LOAD A0, GP, T7
    CALL emit_text
    LI A0, trap_data
    CALL emit_text
    LI T7, module_name
    LOAD A0, GP, T7
    CALL emit_text
    LI A0, trap_message
    CALL emit_text
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

allocate_locals:
    LI T7, frame_words
    LOAD RV0, GP, T7
    BEQ RV0, R0, slot_done
    LI A0, frame_reserve
    BEQ R0, R0, emit_immediate
emit_slot_address:
    LI A0, frame_address
emit_immediate:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    CALL emit_text
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL emit_decimal
    LI A0, obparse_str_13       ; newline
    CALL emit_text
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

; A simple statement is either an assignment or a procedure call. A
; compound statement consumes its own END before returning to this list.
statements:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T7, statement_depth
    LOAD T0, GP, T7
    ADDI T0, T0, 1
    STORE T0, GP, T7
    LI T1, 64
    BLT T1, T0, flow_too_deep
statement_loop:
    LI T0, 275                 ; IF
    BEQ S1, T0, do_if
    LI T0, 290                 ; WHILE
    BEQ S1, T0, do_while
    LI T0, 256
    BNE S1, T0, statements_done
    CALL take_name
    MOVE A2, RV0
    LI T0, 91                  ; [
    BEQ S1, T0, do_assign
    LI T0, 300                 ; :=
    BEQ S1, T0, do_assign
    MOVE A0, A2
    LI A1, 0
    CALL parse_call
    BEQ R0, R0, after_statement
do_assign:
    CALL variable_slot
    BLT RV0, R0, bad_target
    CALL designator
    LI T0, 300
    BNE S1, T0, need_assign
    LI A0, save_address
    CALL emit_text
    CALL save_operand
    CALL next_token
    CALL integer_expression
    CALL load_operand
    LI A0, store_variable
    CALL emit_text
    BEQ R0, R0, after_statement
do_if:
    CALL if_statement
    BEQ R0, R0, after_statement
do_while:
    CALL while_statement
after_statement:
    LI T0, 59                  ; semicolon
    BNE S1, T0, statements_done
    CALL next_token
    BEQ R0, R0, statement_loop
statements_done:
    LI T7, statement_depth
    LOAD T0, GP, T7
    ADDI T0, T0, -1
    STORE T0, GP, T7
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
need_assign:
    LI A0, assign_message
    BEQ R0, R0, compile_error
bad_target:
    LI A0, unknown_target
    BEQ R0, R0, compile_error
flow_too_deep:
    LI A0, nesting_limit
    BEQ R0, R0, compile_error

condition:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL expression
    BEQ RV0, R0, need_condition
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
need_condition:
    LI A0, boolean_required
    BEQ R0, R0, compile_error

; Keep the common exit below the current alternative on the compiler
; stack. Nested statements and expression calls use independent labels.
if_statement:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL new_label
    STORE A0, SB, SP
    ADDI SP, SP, 1
if_arm:
    CALL next_token             ; IF or ELSIF
    CALL condition
    LI A0, 285                  ; THEN
    CALL expect_token
    CALL new_label
    STORE A0, SB, SP
    ADDI SP, SP, 1
    CALL emit_false_jump
    CALL statements
    LI T0, 272                  ; ELSIF
    BEQ S1, T0, next_arm
    LI T0, 271                  ; ELSE
    BEQ S1, T0, next_arm
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL emit_label
    BEQ R0, R0, end_if
next_arm:
    ADDI T0, SP, -2
    LOAD A0, SB, T0
    CALL emit_jump
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL emit_label
    LI T0, 272
    BEQ S1, T0, if_arm
    CALL next_token             ; ELSE
    CALL statements
end_if:
    LI A0, 264                  ; END
    CALL expect_token
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL emit_label
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

while_statement:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL new_label
    STORE A0, SB, SP
    ADDI SP, SP, 1
    CALL emit_label
    LI A0, loop_poll
    CALL emit_text
    CALL next_token
    CALL condition
    LI A0, 270                  ; DO
    CALL expect_token
    CALL new_label
    STORE A0, SB, SP
    ADDI SP, SP, 1
    CALL emit_false_jump
    CALL statements
    LI A0, 264
    CALL expect_token
    ADDI T0, SP, -2
    LOAD A0, SB, T0
    CALL emit_jump
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL emit_label
    ADDI SP, SP, -1
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

; Return the comparison instruction fragment or zero. Both runtime
; operands are INTEGER. Equality compares all bits; ordering is signed.
relation_code:
    LI T0, 61                   ; =
    LI RV0, compare_eq
    BEQ S1, T0, relation_done
    LI T0, 35                   ; #
    LI RV0, compare_ne
    BEQ S1, T0, relation_done
    LI T0, 60                   ; <
    LI RV0, compare_lt
    BEQ S1, T0, relation_done
    LI T0, 62                   ; >
    LI RV0, compare_gt
    BEQ S1, T0, relation_done
    LI T0, 301                  ; <=
    LI RV0, compare_le
    BEQ S1, T0, relation_done
    LI T0, 302                  ; >=
    LI RV0, compare_ge
    BEQ S1, T0, relation_done
    LI RV0, 0
relation_done:
    RET

new_label:
    LI T7, label_count
    LOAD A0, GP, T7
    ADDI A0, A0, 1
    STORE A0, GP, T7
    RET
emit_false_jump:
    LI A1, branch_false
    LI A2, obparse_str_13
    BEQ R0, R0, emit_target
emit_jump:
    LI A1, branch_unconditional
    LI A2, obparse_str_13
    BEQ R0, R0, emit_target
emit_label:
    LI A1, label_prefix
    LI A2, obparse_str_10       ; colon and newline
emit_target:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE A2, SB, SP
    ADDI SP, SP, 1
    STORE A0, SB, SP
    ADDI SP, SP, 1
    MOVE A0, A1
    CALL emit_text
    LI T7, module_name
    LOAD A0, GP, T7
    CALL emit_text
    LI A0, obemit_str_9         ; underscore
    CALL emit_text
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL emit_decimal
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL emit_text
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

; Emit a nonnegative number without allocating memory or using console I/O.
emit_decimal:
    LI T0, digits_end
    STORE R0, GP, T0
    LI T1, 10
decimal_digit:
    MOD T2, A0, T1
    DIV A0, A0, T1
    ADDI T0, T0, -1
    ADDI T2, T2, 48
    STORE T2, GP, T0
    BNE A0, R0, decimal_digit
    MOVE A0, T0
    BEQ R0, R0, emit_text

.data
local_count:
    .space 1
local_names:
    .space 32
local_offsets:
    .space 32
local_lengths:
    .space 32
frame_words:
    .space 1
bounds_label:
    .space 1
statement_depth:
    .space 1
label_count:
    .space 1
decimal_digits:
    .space 5
digits_end:
    .space 1
; "    ADDI SP, SP, "
frame_reserve:
    .word 32,32,32,32,65,68,68,73,32,83,80,44,32,83,80,44,32,0
; "    ADDI T1, FP, "
frame_address:
    .word 32,32,32,32,65,68,68,73,32,84,49,44,32,70,80,44,32,0
; "    STORE RV0, SB, T0\n"
store_variable:
    .word 32,32,32,32,83,84,79,82,69,32,82,86,48,44,32,83,66,44,32,84,48,10,0
; "assignment needs a declared local or parameter"
unknown_target:
    .word 97,115,115,105,103,110,109,101,110,116,32,110,101,101,100,115,32,97,32,100,101,99,108,97,114,101,100,32,108,111,99,97
    .word 108,32,111,114,32,112,97,114,97,109,101,116,101,114,0
; "statement nesting exceeds 64"
nesting_limit:
    .word 115,116,97,116,101,109,101,110,116,32,110,101,115,116,105,110,103,32,101,120,99,101,101,100,115,32,54,52,0
; "expected a comparison or truth value"
boolean_required:
    .word 101,120,112,101,99,116,101,100,32,97,32,99,111,109,112,97,114,105,115,111,110,32,111,114,32,116,114,117,116,104,32,118
    .word 97,108,117,101,0
; "    XOR RV0, T0, RV0\n    SLTU RV0, R0, RV0\n    XORI RV0, RV0, 1\n"
compare_eq:
    .word 32,32,32,32,88,79,82,32,82,86,48,44,32,84,48,44,32,82,86,48,10,32,32,32,32,83,76,84,85,32,82,86
    .word 48,44,32,82,48,44,32,82,86,48,10,32,32,32,32,88,79,82,73,32,82,86,48,44,32,82,86,48,44,32,49,10
    .word 0
; "    XOR RV0, T0, RV0\n    SLTU RV0, R0, RV0\n"
compare_ne:
    .word 32,32,32,32,88,79,82,32,82,86,48,44,32,84,48,44,32,82,86,48,10,32,32,32,32,83,76,84,85,32,82,86
    .word 48,44,32,82,48,44,32,82,86,48,10,0
; "    SLT RV0, T0, RV0\n"
compare_lt:
    .word 32,32,32,32,83,76,84,32,82,86,48,44,32,84,48,44,32,82,86,48,10,0
; "    SLT RV0, RV0, T0\n"
compare_gt:
    .word 32,32,32,32,83,76,84,32,82,86,48,44,32,82,86,48,44,32,84,48,10,0
; "    SLT RV0, RV0, T0\n    XORI RV0, RV0, 1\n"
compare_le:
    .word 32,32,32,32,83,76,84,32,82,86,48,44,32,82,86,48,44,32,84,48,10,32,32,32,32,88,79,82,73,32,82,86
    .word 48,44,32,82,86,48,44,32,49,10,0
; "    SLT RV0, T0, RV0\n    XORI RV0, RV0, 1\n"
compare_ge:
    .word 32,32,32,32,83,76,84,32,82,86,48,44,32,84,48,44,32,82,86,48,10,32,32,32,32,88,79,82,73,32,82,86
    .word 48,44,32,82,86,48,44,32,49,10,0
; "    BEQ RV0, R0, OBL_"
branch_false:
    .word 32,32,32,32,66,69,81,32,82,86,48,44,32,82,48,44,32,79,66,76,95,0
; "    JAL R0, 0, OBL_"
branch_unconditional:
    .word 32,32,32,32,74,65,76,32,82,48,44,32,48,44,32,79,66,76,95,0
; "OBL_"
label_prefix:
    .word 79,66,76,95,0
; "ARRAY needs a positive integer literal length"
length_message:
    .word 65,82,82,65,89,32,110,101,101,100,115,32,97,32,112,111,115,105,116,105,118,101,32,105,110,116,101,103,101,114,32,108
    .word 105,116,101,114,97,108,32,108,101,110,103,116,104,0
; "locals exceed 4096 words"
frame_message:
    .word 108,111,99,97,108,115,32,101,120,99,101,101,100,32,52,48,57,54,32,119,111,114,100,115,0
; "expected :="
assign_message:
    .word 101,120,112,101,99,116,101,100,32,58,61,0
; "    MOVE RV0, T1\n"
save_address:
    .word 32,32,32,32,77,79,86,69,32,82,86,48,44,32,84,49,10,0
; "    LI T2, "
index_limit:
    .word 32,32,32,32,76,73,32,84,50,44,32,0
; "    MOVE T0, RV0\n    SLTU RV0, T0, T2\n"
check_index:
    .word 32,32,32,32,77,79,86,69,32,84,48,44,32,82,86,48,10,32,32,32,32,83,76,84,85,32,82,86,48,44,32,84
    .word 48,44,32,84,50,10,0
; "    ADD T1, T1, T0\n"
add_index:
    .word 32,32,32,32,65,68,68,32,84,49,44,32,84,49,44,32,84,48,10,0
; "array needs an index"
missing_index:
    .word 97,114,114,97,121,32,110,101,101,100,115,32,97,110,32,105,110,100,101,120,0
; "cannot index an INTEGER"
scalar_index:
    .word 99,97,110,110,111,116,32,105,110,100,101,120,32,97,110,32,73,78,84,69,71,69,82,0
; "    LI A1, OBbounds_"
trap_code:
    .word 32,32,32,32,76,73,32,65,49,44,32,79,66,98,111,117,110,100,115,95,0
; "\n    MOVE A2, GP\n    LI A0, 9\n    CALL ros_int21\n    LI A1, 1\n    LI A0, 76\n    CALL ros_int21\n    HALT\n.data\nOBbounds_"
trap_data:
    .word 10,32,32,32,32,77,79,86,69,32,65,50,44,32,71,80,10,32,32,32,32,76,73,32,65,48,44,32,57,10,32,32
    .word 32,32,67,65,76,76,32,114,111,115,95,105,110,116,50,49,10,32,32,32,32,76,73,32,65,49,44,32,49,10,32,32
    .word 32,32,76,73,32,65,48,44,32,55,54,10,32,32,32,32,67,65,76,76,32,114,111,115,95,105,110,116,50,49,10,32
    .word 32,32,32,72,65,76,84,10,46,100,97,116,97,10,79,66,98,111,117,110,100,115,95,0
; ":\n    .word 79,98,101,114,111,110,58,32,97,114,114,97,121,32,105,110,100,101,120,32,111,117,116,32,111,102,32,98,111,117,110,100,115,10,0\n"
trap_message:
    .word 58,10,32,32,32,32,46,119,111,114,100,32,55,57,44,57,56,44,49,48,49,44,49,49,52,44,49,49,49,44,49,49
    .word 48,44,53,56,44,51,50,44,57,55,44,49,49,52,44,49,49,52,44,57,55,44,49,50,49,44,51,50,44,49,48,53
    .word 44,49,49,48,44,49,48,48,44,49,48,49,44,49,50,48,44,51,50,44,49,49,49,44,49,49,55,44,49,49,54,44
    .word 51,50,44,49,49,49,44,49,48,50,44,51,50,44,57,56,44,49,49,49,44,49,49,55,44,49,49,48,44,49,48,48
    .word 44,49,49,53,44,49,48,44,48,10,0
; '    CALL ob_break_poll\n'
loop_poll:
    .word 32,32,32,32,67,65,76,76,32,111,98,95,98,114,101,97,107,95,112,111,108,108,10,0
