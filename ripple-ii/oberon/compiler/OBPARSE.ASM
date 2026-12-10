; Recursive descent for the bootstrap language. Source names are interned, so
; checking two identifiers compares their cell addresses. Every generated call
; names its module, procedure, result class (F or P), and argument count.
.code
compile_module:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI A0, 258  ; MODULE
    CALL expect_token
    CALL take_name
    LI T7, module_name
    STORE RV0, GP, T7
    LI A0, 59  ; ;
    CALL expect_token
    LI A0, obparse_str_1
    CALL emit_text
    LI T0, 259                 ; IMPORT
    BNE S1, T0, definitions
    CALL next_token
import_one:
    CALL take_name
    LI A0, imports
    LI A1, 16
    MOVE A2, RV0
    CALL declare_name
    LI T0, 44
    BNE S1, T0, import_end
    CALL next_token
    BEQ R0, R0, import_one
import_end:
    LI A0, 59  ; ;
    CALL expect_token
definitions:
    LI T0, 260                 ; PROCEDURE
    BNE S1, T0, module_body
    CALL procedure_def
    BEQ R0, R0, definitions
module_body:
    LI T0, 262                 ; BEGIN in the main module
    BNE S1, T0, module_end
    LI T7, parameter_name
    STORE R0, GP, T7
    LI T7, local_count
    STORE R0, GP, T7
    LI T7, frame_words
    STORE R0, GP, T7
    LI A0, obparse_str_2
    CALL emit_text
    CALL emit_prologue
    CALL next_token
    CALL statements
    CALL emit_epilogue
module_end:
    LI A0, 264  ; END
    CALL expect_token
    LI T7, module_name
    LOAD A0, GP, T7
    CALL closing_name
    LI A0, 46  ; .
    CALL expect_token
    BNE S1, R0, trailing_text
    CALL emit_bounds_handler
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
trailing_text:
    LI A0, obparse_str_3
    BEQ R0, R0, compile_error

take_name:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T0, 256
    BNE S1, T0, need_name
    STORE S2, SB, SP
    ADDI SP, SP, 1
    CALL next_token
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
need_name:
    LI A0, obparse_str_4
    BEQ R0, R0, compile_error
closing_name:
    LI T0, 256
    BNE S1, T0, need_name
    BNE S2, A0, wrong_end
    BEQ R0, R0, next_token
wrong_end:
    LI A0, obparse_str_5
    BEQ R0, R0, compile_error

; Scan a zero-filled vector of interned names. T0 points at the match/slot.
; RV0: 1 found, 0 unused slot, -1 no space. A0=table, A1=capacity, A2=name.
lookup_name:
    MOVE T0, A0
    ADD T1, T0, A1
lookup_next:
    BEQ T0, T1, lookup_full
    LOAD T2, GP, T0
    BEQ T2, A2, lookup_found
    BEQ T2, R0, lookup_free
    ADDI T0, T0, 1
    BEQ R0, R0, lookup_next
lookup_found:
    LI RV0, 1
    RET
lookup_free:
    LI RV0, 0
    RET
lookup_full:
    LI RV0, -1
    RET

declare_name:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T7, module_name
    LOAD T0, GP, T7
    BEQ T0, A2, reserved_module
    CALL lookup_name
    BLT RV0, R0, no_slots
    BNE RV0, R0, repeated
    STORE A2, GP, T0
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
reserved_module:
    LI A0, module_conflict
    BEQ R0, R0, compile_error
repeated:
    LI A0, obparse_str_6
    BEQ R0, R0, compile_error
no_slots:
    LI A0, obparse_str_7
    BEQ R0, R0, compile_error

procedure_def:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL next_token
    CALL take_name
    LI T7, procedure_name
    STORE RV0, GP, T7
    MOVE A2, RV0
    LI A0, imports
    LI A1, 16
    CALL lookup_name
    LI T0, 1
    BEQ RV0, T0, repeated
    LI A0, procedures
    LI A1, 128
    CALL declare_name
    LI T7, is_public
    STORE R0, GP, T7
    LI T7, parameter_name
    STORE R0, GP, T7
    LI T7, returns_value
    STORE R0, GP, T7
    LI T0, 42
    BNE S1, T0, parameters
    LI T0, 1
    LI T7, is_public
    STORE T0, GP, T7
    CALL next_token
parameters:
    LI A0, 40  ; (
    CALL expect_token
    LI T0, 41
    BEQ S1, T0, parameter_end
    CALL take_name
    LI T7, parameter_name
    STORE RV0, GP, T7
    LI A0, 58  ; :
    CALL expect_token
    LI A0, 261  ; INTEGER
    CALL expect_token
parameter_end:
    LI A0, 41  ; )
    CALL expect_token
    LI T0, 58
    BNE S1, T0, header_end
    CALL next_token
    LI A0, 261  ; INTEGER
    CALL expect_token
    LI T0, 1
    LI T7, returns_value
    STORE T0, GP, T7
header_end:
    LI A0, 59  ; ;
    CALL expect_token
    CALL read_locals
    LI T7, is_public
    LOAD T0, GP, T7
    BEQ T0, R0, private_entry
    LI A0, obparse_str_8
    CALL definition_label
private_entry:
    LI A0, obparse_str_9
    CALL definition_label
    CALL emit_prologue
    CALL allocate_locals
    LI T0, 262                  ; the BEGIN is optional before a RETURN
    BNE S1, T0, procedure_return
    CALL next_token
    CALL statements
procedure_return:
    LI T7, returns_value
    LOAD T0, GP, T7
    BEQ T0, R0, procedure_end
    LI A0, 263  ; RETURN
    CALL expect_token
    CALL integer_expression
procedure_end:
    CALL emit_epilogue
    LI A0, 264  ; END
    CALL expect_token
    LI T7, procedure_name
    LOAD A0, GP, T7
    CALL closing_name
    LI A0, 59  ; ;
    CALL expect_token
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

definition_label:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE A0, SB, SP
    ADDI SP, SP, 1
    LI T7, returns_value
    LOAD A0, GP, T7
    LI T7, parameter_name
    LOAD A1, GP, T7
    CALL signature
    MOVE A3, RV0
    LI T7, module_name
    LOAD A1, GP, T7
    LI T7, procedure_name
    LOAD A2, GP, T7
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL emit_symbol
    LI A0, obparse_str_10
    CALL emit_text
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

; parse_call gets the first name in A0 and requested result class in A1.
; Save name components on the compiler stack while recursively parsing arguments.
parse_call:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    MOVE A2, A0
    CALL variable_slot
    BGE RV0, R0, not_callable
    MOVE A0, A2
    STORE A1, SB, SP
    ADDI SP, SP, 1
    LI T0, 46
    BNE S1, T0, local_call
    MOVE A2, A0
    LI A0, imports
    LI A1, 16
    CALL lookup_name
    LI T0, 1
    BNE RV0, T0, unknown_module
    LI A0, obparse_str_8
    STORE A0, SB, SP
    ADDI SP, SP, 1
    STORE A2, SB, SP
    ADDI SP, SP, 1
    CALL next_token
    CALL take_name
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    BEQ R0, R0, arguments
local_call:
    MOVE A2, A0
    LI A0, procedures
    LI A1, 128
    CALL lookup_name
    LI T0, 1
    BNE RV0, T0, unknown_proc
    LI A0, obparse_str_9
    STORE A0, SB, SP
    ADDI SP, SP, 1
    LI T7, module_name
    LOAD T0, GP, T7
    STORE T0, SB, SP
    ADDI SP, SP, 1
    STORE A2, SB, SP
    ADDI SP, SP, 1
arguments:
    LI A0, 40  ; (
    CALL expect_token
    LI S3, 0
    LI T0, 41
    BEQ S1, T0, arguments_end
    CALL integer_expression
    LI A0, obparse_str_11
    CALL emit_text
    LI S3, 1
arguments_end:
    LI A0, 41  ; )
    CALL expect_token
    LI A0, obparse_str_12
    CALL emit_text
    ADDI T0, SP, -4
    LOAD A0, SB, T0
    MOVE A1, S3
    CALL signature
    MOVE A3, RV0
    ADDI SP, SP, -1
    LOAD A2, SB, SP
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    ADDI SP, SP, -1
    CALL emit_symbol
    LI A0, obparse_str_13
    CALL emit_text
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
not_callable:
    LI A0, obparse_str_14
    BEQ R0, R0, compile_error
unknown_module:
    LI A0, obparse_str_15
    BEQ R0, R0, compile_error
unknown_proc:
    LI A0, obparse_str_16
    BEQ R0, R0, compile_error

; Each expression leaves its word in RV0 in the generated program.
expression:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T7, expr_depth
    LOAD T0, GP, T7
    ADDI T0, T0, 1
    LI T7, expr_depth
    STORE T0, GP, T7
    LI T1, 96
    BLT T1, T0, too_deep
    CALL simple_expr
    ; A relation is optional. Comparisons bind after all arithmetic.
    ; RV0 is the compile-time type (0 INTEGER, 1 truth value).
    MOVE A1, RV0
    CALL relation_code
    BNE RV0, R0, expr_compare
    MOVE RV0, A1
    BEQ R0, R0, expr_done
expr_compare:
    BNE A1, R0, need_integer
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    CALL next_token
    CALL save_operand
    CALL simple_expr
    CALL require_integer
    CALL load_operand
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL emit_text
    LI RV0, 1
expr_done:
    LI T7, expr_depth
    LOAD T0, GP, T7
    ADDI T0, T0, -1
    LI T7, expr_depth
    STORE T0, GP, T7
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
too_deep:
    LI T7, frame_words
    STORE R0, GP, T7
    LI A0, obparse_str_20
    BEQ R0, R0, compile_error

integer_expression:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL expression
    CALL require_integer
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
require_integer:
    BNE RV0, R0, need_integer
    RET
need_integer:
    LI A0, int_required
    BEQ R0, R0, compile_error

simple_expr:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T0, 45
    BEQ S1, T0, negative
    LI T0, 43
    BNE S1, T0, first_term
    CALL next_token
    CALL term
    CALL require_integer
    BEQ R0, R0, sum_loop
first_term:
    CALL term
    BEQ R0, R0, sum_loop
negative:
    CALL next_token
    CALL term
    CALL require_integer
    LI A0, obparse_str_17
    CALL emit_text
    LI RV0, 0
sum_loop:
    LI T0, 43
    BEQ S1, T0, sum_op
    LI T0, 45
    BNE S1, T0, sum_done
sum_op:
    CALL require_integer
    STORE S1, SB, SP
    ADDI SP, SP, 1
    CALL next_token
    CALL save_operand
    CALL term
    CALL require_integer
    CALL load_operand
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    LI T1, 43
    LI A0, obparse_str_18
    BEQ T0, T1, emit_sum
    LI A0, obparse_str_19
emit_sum:
    CALL emit_text
    LI RV0, 0
    BEQ R0, R0, sum_loop
sum_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
term:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL factor
product_loop:
    LI T0, 42
    BNE S1, T0, product_done
    CALL require_integer
    CALL next_token
    CALL save_operand
    CALL factor
    CALL require_integer
    CALL load_operand
    LI T7, frame_words
    STORE R0, GP, T7
    LI A0, obparse_str_21
    CALL emit_text
    LI RV0, 0
    BEQ R0, R0, product_loop
product_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

factor:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T0, 292                  ; TRUE
    LI A0, true_word
    BEQ S1, T0, truth_literal
    LI T0, 293                  ; FALSE
    LI A0, false_word
    BNE S1, T0, integer_literal
truth_literal:
    CALL emit_text
    CALL next_token
    LI RV0, 1
    BEQ R0, R0, factor_end
integer_literal:
    LI T0, 303                  ; quoted ASCII byte, carried directly in S2
    BNE S1, T0, decimal_literal
    MOVE RV0, S2
    LI T7, frame_words
    STORE R0, GP, T7
    LI A0, obparse_str_22
    CALL emit_immediate
    CALL next_token
    BEQ R0, R0, integer_factor
decimal_literal:
    LI T0, 257
    BNE S1, T0, factor_group
    LI T7, frame_words
    STORE R0, GP, T7
    LI A0, obparse_str_22
    CALL emit_text
    MOVE A0, S2
    CALL emit_text
    LI A0, obparse_str_13
    CALL emit_text
    CALL next_token
    LI RV0, 0
    BEQ R0, R0, factor_end
factor_group:
    LI T0, 40
    BNE S1, T0, factor_name
    CALL next_token
    CALL expression
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, 41  ; )
    CALL expect_token
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    BEQ R0, R0, factor_end
factor_name:
    CALL take_name
    MOVE A2, RV0
    CALL variable_slot
    BLT RV0, R0, factor_call
    LI T0, 40
    BEQ S1, T0, not_callable
    CALL designator
    LI A0, load_variable
    CALL emit_text
    BEQ R0, R0, integer_factor
factor_call:
    MOVE A0, A2
    LI A1, 1
    CALL parse_call
integer_factor:
    LI RV0, 0
factor_end:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

.data
module_name:
    .space 1
procedure_name:
    .space 1
parameter_name:
    .space 1
is_public:
    .space 1
returns_value:
    .space 1
expr_depth:
    .space 1
imports:
    .space 16
procedures:
    .space 128

.data
; NUL-terminated text in guest cells.
; "; Ripple II Oberon\n.code\n"
obparse_str_1:
    .word 59,32,82,105,112,112,108,101,32,73,73,32,79,98,101,114,111,110,10,46,99,111,100,101,10,0
; "start:\n"
obparse_str_2:
    .word 115,116,97,114,116,58,10,0
; "unexpected text after END name."
obparse_str_3:
    .word 117,110,101,120,112,101,99,116,101,100,32,116,101,120,116,32,97,102,116,101,114,32,69,78,68,32,110,97,109,101,46,0
; "expected an identifier"
obparse_str_4:
    .word 101,120,112,101,99,116,101,100,32,97,110,32,105,100,101,110,116,105,102,105,101,114,0
; "END name does not match declaration"
obparse_str_5:
    .word 69,78,68,32,110,97,109,101,32,100,111,101,115,32,110,111,116,32,109,97,116,99,104,32,100,101,99,108,97,114,97,116
    .word 105,111,110,0
; "duplicate declaration"
obparse_str_6:
    .word 100,117,112,108,105,99,97,116,101,32,100,101,99,108,97,114,97,116,105,111,110,0
; "too many declarations"
obparse_str_7:
    .word 116,111,111,32,109,97,110,121,32,100,101,99,108,97,114,97,116,105,111,110,115,0
; "OB_"
obparse_str_8:
    .word 79,66,95,0
; "OBi_"
obparse_str_9:
    .word 79,66,105,95,0
; ":\n"
obparse_str_10:
    .word 58,10,0
; "    MOVE A0, RV0\n"
obparse_str_11:
    .word 32,32,32,32,77,79,86,69,32,65,48,44,32,82,86,48,10,0
; "    CALL "
obparse_str_12:
    .word 32,32,32,32,67,65,76,76,32,0
; "\n"
obparse_str_13:
    .word 10,0
; "INTEGER variable is not callable"
obparse_str_14:
    .word 73,78,84,69,71,69,82,32,118,97,114,105,97,98,108,101,32,105,115,32,110,111,116,32,99,97,108,108,97,98,108,101
    .word 0
; "module has not been imported"
obparse_str_15:
    .word 109,111,100,117,108,101,32,104,97,115,32,110,111,116,32,98,101,101,110,32,105,109,112,111,114,116,101,100,0
; "unknown procedure or parameter"
obparse_str_16:
    .word 117,110,107,110,111,119,110,32,112,114,111,99,101,100,117,114,101,32,111,114,32,112,97,114,97,109,101,116,101,114,0
; "    SUB RV0, R0, RV0\n"
obparse_str_17:
    .word 32,32,32,32,83,85,66,32,82,86,48,44,32,82,48,44,32,82,86,48,10,0
; "    ADD RV0, T0, RV0\n"
obparse_str_18:
    .word 32,32,32,32,65,68,68,32,82,86,48,44,32,84,48,44,32,82,86,48,10,0
; "    SUB RV0, T0, RV0\n"
obparse_str_19:
    .word 32,32,32,32,83,85,66,32,82,86,48,44,32,84,48,44,32,82,86,48,10,0
; "expression nesting exceeds 96"
obparse_str_20:
    .word 101,120,112,114,101,115,115,105,111,110,32,110,101,115,116,105,110,103,32,101,120,99,101,101,100,115,32,57,54,0
; "    MUL RV0, T0, RV0\n"
obparse_str_21:
    .word 32,32,32,32,77,85,76,32,82,86,48,44,32,84,48,44,32,82,86,48,10,0
; "    LI RV0, "
obparse_str_22:
    .word 32,32,32,32,76,73,32,82,86,48,44,32,0
; "    LOAD RV0, SB, T1\n"
load_variable:
    .word 32,32,32,32,76,79,65,68,32,82,86,48,44,32,83,66,44,32,84,49,10,0
; "expected an INTEGER expression"
int_required:
    .word 101,120,112,101,99,116,101,100,32,97,110,32,73,78,84,69,71,69,82,32,101,120,112,114,101,115,115,105,111,110,0
; "    LI RV0, 1\n"
true_word:
    .word 32,32,32,32,76,73,32,82,86,48,44,32,49,10,0
; "    LI RV0, 0\n"
false_word:
    .word 32,32,32,32,76,73,32,82,86,48,44,32,48,10,0
; 'name is reserved for this module'
module_conflict:
    .word 110,97,109,101,32,105,115,32,114,101,115,101,114,118,101,100,32,102,111,114,32,116,104,105,115,32,109,111
    .word 100,117,108,101,0
