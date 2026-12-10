; Statement dispatcher and the BASIC FOR and GOSUB stacks.
.code
statement:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T7, temp_count
    STORE R0, GP, T7
    LI A0, flow_text_1
    CALL keyword
    BNE RV0, R0, do_print
    LI A0, 63
    CALL take
    BNE RV0, R0, do_print
    LI A0, flow_text_2
    CALL keyword
    BNE RV0, R0, assign
    LI A0, flow_text_3
    CALL keyword
    BNE RV0, R0, do_if
    LI A0, flow_text_4
    CALL keyword
    BNE RV0, R0, on_branch
    LI A0, flow_text_5
    CALL keyword
    BNE RV0, R0, do_goto
    LI A0, flow_text_6
    CALL keyword
    BNE RV0, R0, do_gosub
    LI A0, flow_text_7
    CALL keyword
    BNE RV0, R0, do_return
    LI A0, flow_text_8
    CALL keyword
    BNE RV0, R0, do_for
    LI A0, flow_text_9
    CALL keyword
    BNE RV0, R0, do_next
    LI A0, flow_text_10
    CALL keyword
    BNE RV0, R0, do_dim
    LI A0, flow_text_11
    CALL keyword
    BNE RV0, R0, do_input
    LI A0, flow_text_12
    CALL keyword
    BNE RV0, R0, do_rem
    LI A0, flow_text_13
    CALL keyword
    BNE RV0, R0, do_read
    LI A0, flow_text_14
    CALL keyword
    BNE RV0, R0, do_restore
    LI A0, flow_text_15
    CALL keyword
    BNE RV0, R0, do_def
    LI A0, flow_text_16
    CALL keyword
    BNE RV0, R0, do_comment
    LI A0, flow_text_17
    CALL keyword
    BNE RV0, R0, do_seed
    LI A0, flow_text_18
    CALL keyword
    BNE RV0, R0, do_run
    LI A0, flow_text_19
    CALL keyword
    BNE RV0, R0, do_list
    LI A0, flow_text_20
    CALL keyword
    BNE RV0, R0, do_new
    LI A0, exec_keyword
    CALL keyword
    BNE RV0, R0, do_exec
    LI A0, flow_text_21
    CALL keyword
    BNE RV0, R0, do_files
    LI A0, flow_text_22
    CALL keyword
    BNE RV0, R0, do_copy
    LI A0, flow_text_23
    CALL keyword
    BNE RV0, R0, do_mkdir
    LI A0, flow_text_24
    CALL keyword
    BNE RV0, R0, do_load
    LI A0, flow_text_25
    CALL keyword
    BNE RV0, R0, do_save
    LI A0, flow_text_26
    CALL keyword
    BNE RV0, R0, do_end
    LI A0, flow_text_27
    CALL keyword
    BNE RV0, R0, do_end
    LI A0, flow_text_28
    CALL keyword
    BNE RV0, R0, quit
    LI A0, flow_text_29
    CALL keyword
    BNE RV0, R0, quit
assign:
    CALL is_string
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    CALL lvalue
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, 61
    CALL require
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    ADDI SP, SP, -1
    LOAD T1, SB, SP
    STORE T0, SB, SP
    ADDI SP, SP, 1
    BNE T1, R0, assign_text
    CALL expr
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    CALL store_number
    BEQ R0, R0, stmt_done
assign_text:
    CALL string_expr
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    CALL assign_string
    BEQ R0, R0, stmt_done
store_number:
    LI T1, 36    ; layout: variables_bank
    STORE RV0, T1, T0
    ADDI T0, T0, 1
    STORE RV1, T1, T0
    RET
do_seed:
; Seed from Ripple hardware random input (bank 0, cell 4).
    LI T1, 4
    LOAD T2, R0, T1
    LI T7, rand_seed
    LOAD T0, GP, T7
    ADD T0, T0, T2
    ADDI T0, T0, 1
    LI T7, rand_seed
    STORE T0, GP, T7
    BEQ R0, R0, stmt_done
do_comment:
    LOAD T0, S1, S0
    BEQ T0, R0, stmt_done
    ADDI S0, S0, 1
    BEQ R0, R0, do_comment
do_rem:
    CALL skip_tail
    BEQ R0, R0, stmt_done
; AIM BASIC numeric fields reserve a sign column and a trailing space.
; A semicolon suppresses the line break; it still keeps adjacent numbers legible.
print_number:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    BLT RV0, R0, print_magnitude
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    LI A1, 32
    CALL put
    ADDI SP, SP, -1
    LOAD RV1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
print_magnitude:
    CALL number_out
    LI A1, 32
    CALL put
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
do_print:
    CALL at_end
    BNE RV0, R0, print_newline
print_item:
    LI A0, flow_text_30
    CALL keyword
    BNE RV0, R0, print_tab
    CALL is_string
    BNE RV0, R0, print_string
    CALL expr
    CALL print_number
    BEQ R0, R0, print_sep
print_string:
    CALL string_expr
    MOVE X0, RV0
    CALL spaces
    LI T0, 60
    BEQ RV0, T0, print_relation
    LI T0, 61
    BEQ RV0, T0, print_relation
    LI T0, 62
    BEQ RV0, T0, print_relation
print_str_char:
    LI T0, 37    ; layout: strings_bank
    LOAD A1, T0, X0
    BEQ A1, R0, print_sep
    STORE X0, SB, SP
    ADDI SP, SP, 1
    CALL put
    ADDI SP, SP, -1
    LOAD X0, SB, SP
    ADDI X0, X0, 1
    BEQ R0, R0, print_str_char
print_relation:
    MOVE RV0, X0
    CALL str_relation
    CALL print_number
    BEQ R0, R0, print_sep
print_tab:
    CALL paren_expr
    BLT RV0, R0, bounds
    MOVE X0, RV0
    LI T7, print_column
    LOAD T0, GP, T7
    BGE X0, T0, tab_spaces
    STORE X0, SB, SP
    ADDI SP, SP, 1
    CALL newline
    ADDI SP, SP, -1
    LOAD X0, SB, SP
tab_spaces:
    LI T7, print_column
    LOAD T0, GP, T7
    BGE T0, X0, print_sep
    LI A1, 32
    STORE X0, SB, SP
    ADDI SP, SP, 1
    CALL put
    ADDI SP, SP, -1
    LOAD X0, SB, SP
    BEQ R0, R0, tab_spaces
print_sep:
    LI A0, 59
    CALL take
    BNE RV0, R0, print_more
    LI A0, 44
    CALL take
    BEQ RV0, R0, print_newline
; The AIM listing uses 10-column comma zones.
    LI T7, print_column
    LOAD T0, GP, T7
    LI T1, 10
    MOD T0, T0, T1
    SUB X0, T1, T0
print_zone:
    STORE X0, SB, SP
    ADDI SP, SP, 1
    LI A1, 32
    CALL put
    ADDI SP, SP, -1
    LOAD X0, SB, SP
    ADDI X0, X0, -1
    BNE X0, R0, print_zone
print_more:
    CALL at_end
    BEQ RV0, R0, print_item
    BEQ R0, R0, stmt_done
print_newline:
    CALL newline
    BEQ R0, R0, stmt_done
do_if:
    CALL expr
    OR T0, RV0, RV1
    STORE T0, SB, SP
    ADDI SP, SP, 1
    LI A0, flow_text_31
    CALL keyword
    BEQ RV0, R0, syntax
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    BEQ T0, R0, do_comment
    CALL spaces
    CALL is_digit
    BNE RV0, R0, do_goto
    BEQ R0, R0, execute
do_gosub:
    CALL line_number
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI T7, subs
    LOAD T1, GP, T7
    LI T0, 64
    BGE T1, T0, overflow
    SLLI T0, T1, 1
    LI T2, sub_frames
    ADD T0, T0, T2
    STORE S3, GP, T0
    ADDI T0, T0, 1
    STORE S0, GP, T0
    ADDI T1, T1, 1
    LI T7, subs
    STORE T1, GP, T7
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    BEQ R0, R0, branch
do_return:
    LI T7, subs
    LOAD T1, GP, T7
    BEQ T1, R0, no_sub
    ADDI T1, T1, -1
    LI T7, subs
    STORE T1, GP, T7
    SLLI T0, T1, 1
    LI T2, sub_frames
    ADD T0, T0, T2
    LOAD S3, GP, T0
    ADDI T0, T0, 1
    LOAD S0, GP, T0
    MOVE S1, S2
    BNE S3, R0, stmt_done
    MOVE S1, GP
    BEQ R0, R0, stmt_done
no_sub:
    LI A0, err_sub
    BEQ R0, R0, fail
on_branch:
    CALL expr
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, flow_text_5
    CALL keyword
    BEQ RV0, R0, syntax
on_target:
    CALL line_number
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    ADDI T0, T0, -1
    BEQ T0, R0, branch
    STORE T0, SB, SP
    ADDI SP, SP, 1
    LI A0, 44
    CALL take
    BNE RV0, R0, on_target
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    BEQ R0, R0, stmt_done
do_goto:
    CALL line_number
branch:
    MOVE A0, RV0
    CALL find_line
    LOAD T1, S2, R0
    SLTU T0, T1, RV0
    BNE T0, R0, missing
    SLLI T1, RV0, 8
    LOAD T2, S2, T1
    BNE T2, A0, missing
    MOVE S3, RV0
    ADDI S0, T1, 1
    MOVE S1, S2
    BEQ R0, R0, execute
do_run:
    CALL end_required
    BEQ R0, R0, run_first
do_end:
    BEQ R0, R0, finished
do_list:
    CALL end_required
    CALL list_all
    BEQ R0, R0, stmt_done
do_new:
    CALL direct_only
    CALL end_required
    STORE R0, S2, R0
    CALL clear_vars
    BEQ R0, R0, ready
do_load:
    CALL direct_only
    CALL filename
    CALL load_file
    BEQ R0, R0, ready
do_save:
    CALL direct_only
    CALL filename
    CALL save_file
    BEQ R0, R0, ready
do_dim:
    CALL is_string
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    CALL symbol
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, 40
    CALL require
    LI T7, heap_next
    LOAD T2, GP, T7
    LI T1, 36    ; layout: variables_bank
    LI T3, 0
    LI T4, 1
; Reserve a shape header (rank then extents), followed by pairs of words.
dim_bound:
    STORE T2, SB, SP
    ADDI SP, SP, 1
    STORE T3, SB, SP
    ADDI SP, SP, 1
    STORE T4, SB, SP
    ADDI SP, SP, 1
    CALL expr
    ADDI SP, SP, -1
    LOAD T4, SB, SP
    ADDI SP, SP, -1
    LOAD T3, SB, SP
    ADDI SP, SP, -1
    LOAD T2, SB, SP
    BNE RV1, R0, bounds
    BLT RV0, R0, bounds
    LI T0, 20000
    BLT T0, RV0, bounds
    ADDI RV0, RV0, 1
    LI T0, 20000
    DIV T0, T0, RV0
    SLTU T0, T0, T4
    BNE T0, R0, overflow
    MUL T4, T4, RV0
    ADDI T3, T3, 1
    ADD T0, T2, T3
    SLTU T1, T0, T2
    BNE T1, R0, overflow
    LI T1, 64000    ; layout: array_end
    SLTU T1, T0, T1
    BEQ T1, R0, overflow
    LI T1, 36    ; layout: variables_bank
    STORE RV0, T1, T0
    STORE T2, SB, SP
    ADDI SP, SP, 1
    STORE T3, SB, SP
    ADDI SP, SP, 1
    STORE T4, SB, SP
    ADDI SP, SP, 1
    LI A0, 44
    CALL take
    ADDI SP, SP, -1
    LOAD T4, SB, SP
    ADDI SP, SP, -1
    LOAD T3, SB, SP
    ADDI SP, SP, -1
    LOAD T2, SB, SP
    BNE RV0, R0, dim_bound
    STORE T2, SB, SP
    ADDI SP, SP, 1
    STORE T3, SB, SP
    ADDI SP, SP, 1
    STORE T4, SB, SP
    ADDI SP, SP, 1
    LI A0, 41
    CALL require
    ADDI SP, SP, -1
    LOAD T4, SB, SP
    ADDI SP, SP, -1
    LOAD T3, SB, SP
    ADDI SP, SP, -1
    LOAD T2, SB, SP
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    LI T1, 36    ; layout: variables_bank
    ADDI T0, T0, 34
    LOAD T5, T1, T0
    BNE T5, R0, bounds
    STORE T3, T1, T2
    ADD T5, T2, T3
    ADDI T5, T5, 1
    SLLI T4, T4, 1
    ADD T3, T5, T4
    SLTU T4, T3, T5
    BNE T4, R0, overflow
    LI T4, 64000    ; layout: array_end
    SLTU T4, T4, T3
    BNE T4, R0, overflow
    STORE T2, T1, T0
    MOVE T2, T5
    LI T7, heap_next
    STORE T3, GP, T7
    MOVE T4, T2
dim_zero:
    STORE R0, T1, T4
    ADDI T4, T4, 1
    BNE T4, T3, dim_zero
; AhiBasic permits a literal array initializer after DIM.
    STORE T2, SB, SP
    ADDI SP, SP, 1
    STORE T3, SB, SP
    ADDI SP, SP, 1
    LI A0, 61
    CALL take
    BEQ RV0, R0, dim_plain
    LI A0, 91
    CALL require
dim_item:
    ADDI T0, SP, -3
    LOAD T0, SB, T0
    BNE T0, R0, dim_string
    CALL expr
    BEQ R0, R0, dim_store
dim_string:
    CALL string_expr
dim_store:
    ADDI SP, SP, -1
    LOAD T3, SB, SP
    ADDI SP, SP, -1
    LOAD T2, SB, SP
    SLTU T0, T2, T3
    BEQ T0, R0, bounds
    MOVE T0, T2
    ADDI T1, SP, -1
    LOAD T1, SB, T1
    BEQ T1, R0, dim_number
    STORE T2, SB, SP
    ADDI SP, SP, 1
    STORE T3, SB, SP
    ADDI SP, SP, 1
    CALL assign_string
    ADDI SP, SP, -1
    LOAD T3, SB, SP
    ADDI SP, SP, -1
    LOAD T2, SB, SP
    BEQ R0, R0, dim_advance
dim_number:
    CALL store_number
dim_advance:
    ADDI T2, T2, 2
    STORE T2, SB, SP
    ADDI SP, SP, 1
    STORE T3, SB, SP
    ADDI SP, SP, 1
    LI A0, 44
    CALL take
    BNE RV0, R0, dim_item
    LI A0, 93
    CALL require
dim_plain:
    ADDI SP, SP, -1
    LOAD T3, SB, SP
    ADDI SP, SP, -1
    LOAD T2, SB, SP
    ADDI SP, SP, -1
    LOAD T1, SB, SP
    BEQ R0, R0, stmt_done
do_def:
    BEQ S3, R0, syntax
    CALL symbol
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, 40
    CALL require
    CALL symbol
    ADDI RV0, RV0, 32
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, 41
    CALL require
    LI A0, 61
    CALL require
    ADDI SP, SP, -1
    LOAD T1, SB, SP
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    ADDI T0, T0, 36
    LI T2, 36    ; layout: variables_bank
    STORE T1, T2, T0
    ADDI T0, T0, 1
    STORE S0, T2, T0
    ADDI T0, T0, 1
    STORE S1, T2, T0
    BEQ R0, R0, do_rem
do_input:
    CALL spaces
    LI T0, 34
    BNE RV0, T0, input_target
    CALL string_expr
    MOVE X0, RV0
input_label:
    LI T0, 37    ; layout: strings_bank
    LOAD A1, T0, X0
    BEQ A1, R0, input_label_end
    STORE X0, SB, SP
    ADDI SP, SP, 1
    CALL put
    ADDI SP, SP, -1
    LOAD X0, SB, SP
    ADDI X0, X0, 1
    BEQ R0, R0, input_label
input_label_end:
    LI A0, 59
    CALL require
input_target:
    CALL is_string
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    CALL lvalue
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE S0, SB, SP
    ADDI SP, SP, 1
    STORE S1, SB, SP
    ADDI SP, SP, 1
    LI A1, 63
    CALL put
    LI A1, 32
    CALL put
    LI A0, answer_buf
    CALL read_line
    LI S0, answer_buf
    MOVE S1, GP
    ADDI T0, SP, -4
    LOAD T0, SB, T0
    BNE T0, R0, input_str
    CALL expr
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    CALL end_required
    ADDI SP, SP, -1
    LOAD RV1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    ADDI SP, SP, -1
    LOAD S1, SB, SP
    ADDI SP, SP, -1
    LOAD S0, SB, SP
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    ADDI SP, SP, -1
    LOAD T1, SB, SP
    CALL store_number
    BEQ R0, R0, input_next
input_str:
    CALL new_string
    LI T2, 37    ; layout: strings_bank
    MOVE T3, RV0
input_copy:
    LOAD T0, GP, S0
    STORE T0, T2, T3
    ADDI S0, S0, 1
    ADDI T3, T3, 1
    BNE T0, R0, input_copy
    ADDI SP, SP, -1
    LOAD S1, SB, SP
    ADDI SP, SP, -1
    LOAD S0, SB, SP
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    ADDI SP, SP, -1
    LOAD T1, SB, SP
    CALL assign_string
input_next:
    LI A0, 44
    CALL take
    BNE RV0, R0, input_target
    BEQ R0, R0, stmt_done
do_read:
    CALL is_string
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    CALL lvalue
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE S0, SB, SP
    ADDI SP, SP, 1
    STORE S1, SB, SP
    ADDI SP, SP, 1
    CALL next_datum
    ADDI T0, SP, -4
    LOAD T0, SB, T0
    BNE T0, R0, read_string
    CALL expr
    LI T7, data_pos
    STORE S0, GP, T7
    ADDI SP, SP, -1
    LOAD S1, SB, SP
    ADDI SP, SP, -1
    LOAD S0, SB, SP
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    ADDI SP, SP, -1
    LOAD T1, SB, SP
    CALL store_number
    BEQ R0, R0, read_more
read_string:
    CALL string_expr
    LI T7, data_pos
    STORE S0, GP, T7
    ADDI SP, SP, -1
    LOAD S1, SB, SP
    ADDI SP, SP, -1
    LOAD S0, SB, SP
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    ADDI SP, SP, -1
    LOAD T1, SB, SP
    CALL assign_string
read_more:
    LI A0, 44
    CALL take
    BNE RV0, R0, do_read
    BEQ R0, R0, stmt_done
do_restore:
    LI T7, data_index
    STORE R0, GP, T7
    LI T7, data_pos
    STORE R0, GP, T7
    BEQ R0, R0, stmt_done
; A FOR frame holds variable, limit pair, step pair, line and resume offset.
do_for:
    BEQ S3, R0, syntax
    CALL is_string
    BNE RV0, R0, syntax
    CALL lvalue
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, 61
    CALL require
    CALL expr
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    STORE T0, SB, SP
    ADDI SP, SP, 1
    CALL store_number
    LI A0, flow_text_32
    CALL keyword
    BEQ RV0, R0, syntax
    CALL expr
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    LI A0, flow_text_33
    CALL keyword
    BNE RV0, R0, for_step
    LI RV0, 1
    LI RV1, 0
    BEQ R0, R0, for_frame
for_step:
    CALL expr
for_frame:
    LI T7, loops
    LOAD T0, GP, T7
    LI T1, 48
    BGE T0, T1, overflow
    ADDI T0, T0, 1
    LI T7, loops
    STORE T0, GP, T7
    CALL top_loop
    ADDI SP, SP, -1
    LOAD T3, SB, SP
    ADDI SP, SP, -1
    LOAD T2, SB, SP
    ADDI SP, SP, -1
    LOAD T1, SB, SP
    STORE T1, GP, T0
    ADDI T0, T0, 1
    STORE T2, GP, T0
    ADDI T0, T0, 1
    STORE T3, GP, T0
    ADDI T0, T0, 1
    STORE RV0, GP, T0
    ADDI T0, T0, 1
    STORE RV1, GP, T0
    ADDI T0, T0, 1
    STORE S3, GP, T0
    ADDI T0, T0, 1
    STORE S0, GP, T0
    CALL loop_inside
    BNE RV0, R0, stmt_done
    LI T7, loops
    LOAD T0, GP, T7
    ADDI T0, T0, -1
    LI T7, loops
    STORE T0, GP, T7
    LI X3, 1
skip_loop:
    CALL next_statement
    BEQ RV0, R0, no_loop
    LI A0, flow_text_8
    CALL keyword
    BEQ RV0, R0, skip_check
    ADDI X3, X3, 1
skip_check:
    LI A0, flow_text_9
    CALL keyword
    BEQ RV0, R0, skip_loop
    ADDI X3, X3, -1
    BNE X3, R0, skip_loop
    CALL skip_tail
    BEQ R0, R0, stmt_done
do_next:
    CALL top_loop
    LOAD T2, GP, T0
    STORE T2, SB, SP
    ADDI SP, SP, 1
    CALL at_end
    BNE RV0, R0, next_implicit
    CALL lvalue
    ADDI SP, SP, -1
    LOAD T2, SB, SP
    BNE RV0, T2, no_loop
    BEQ R0, R0, increment
next_implicit:
    ADDI SP, SP, -1
    LOAD T2, SB, SP
increment:
    CALL top_loop
    LOAD T2, GP, T0
    ADDI T0, T0, 3
    LOAD A0, GP, T0
    ADDI T0, T0, 1
    LOAD A1, GP, T0
    LI T1, 36    ; layout: variables_bank
    LOAD RV0, T1, T2
    ADDI T3, T2, 1
    LOAD RV1, T1, T3
    STORE T2, SB, SP
    ADDI SP, SP, 1
    CALL num_add
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    CALL store_number
    CALL loop_inside
    BEQ RV0, R0, loop_done
    CALL top_loop
    ADDI T0, T0, 5
    LOAD S3, GP, T0
    ADDI T0, T0, 1
    LOAD S0, GP, T0
    BEQ R0, R0, stmt_done
loop_done:
    LI T7, loops
    LOAD T0, GP, T7
    ADDI T0, T0, -1
    LI T7, loops
    STORE T0, GP, T7
stmt_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
top_loop:
    LI T7, loops
    LOAD T0, GP, T7
    BEQ T0, R0, no_loop
    ADDI T0, T0, -1
    MULI T0, T0, 7
    LI T1, loop_frames
    ADD T0, T0, T1
    RET
no_loop:
    LI A0, err_loop
    BEQ R0, R0, fail
loop_inside:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL top_loop
    LOAD T2, GP, T0
    LI T1, 36    ; layout: variables_bank
    LOAD A0, T1, T2
    ADDI T2, T2, 1
    LOAD A1, T1, T2
    ADDI T0, T0, 1
    LOAD RV0, GP, T0
    ADDI T0, T0, 1
    LOAD RV1, GP, T0
    ADDI T0, T0, 1
    LOAD T0, GP, T0
    BLT T0, R0, loop_negative
    CALL num_le
    BEQ R0, R0, loop_result
loop_negative:
    CALL num_ge
loop_result:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
at_end:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL spaces
    BEQ RV0, R0, at_yes
    LI T0, 58
    BNE RV0, T0, at_no
at_yes:
    LI RV0, 1
    BEQ R0, R0, at_done
at_no:
    LI RV0, 0
at_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
end_required:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL at_end
    BEQ RV0, R0, syntax
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
direct_only:
    BNE S3, R0, syntax
    RET
; Skip quoted colons inside a statement.
skip_tail:
    LI T2, 0
skip_char:
    LOAD T0, S1, S0
    BEQ T0, R0, skip_end
    LI T1, 34
    BNE T0, T1, skip_colon
    XORI T2, T2, 1
skip_colon:
    BNE T2, R0, skip_advance
    LI T1, 58
    BEQ T0, T1, skip_end
skip_advance:
    ADDI S0, S0, 1
    BEQ R0, R0, skip_char
skip_end:
    RET
next_statement:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL skip_tail
    LOAD T0, S1, S0
    BEQ T0, R0, scan_next_line
    ADDI S0, S0, 1
    LI RV0, 1
    BEQ R0, R0, next_stmt_end
scan_next_line:
    ADDI S3, S3, 1
    LOAD T0, S2, R0
    SLTU T1, T0, S3
    BNE T1, R0, scan_eof
    SLLI S0, S3, 8
    ADDI S0, S0, 1
    LI RV0, 1
    BEQ R0, R0, next_stmt_end
scan_eof:
    LI RV0, 0
next_stmt_end:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
next_datum:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE S3, SB, SP
    ADDI SP, SP, 1
    MOVE S1, S2
    LI T7, data_index
    LOAD S3, GP, T7
    BEQ S3, R0, first_data
    LI T7, data_pos
    LOAD S0, GP, T7
    LI A0, 44
    CALL take
    BNE RV0, R0, datum_ready
    BEQ R0, R0, seek_data
first_data:
    LI S0, 0
; Start directly at the first program line.
    LOAD T0, S2, R0
    BEQ T0, R0, no_data
    LI S3, 1
    LI S0, 257
data_check:
    LI A0, flow_text_12
    CALL keyword
    BNE RV0, R0, datum_ready
    LI A0, flow_text_16
    CALL keyword
    BEQ RV0, R0, seek_data
data_comment:
    LOAD T0, S1, S0
    BEQ T0, R0, seek_data
    ADDI S0, S0, 1
    BEQ R0, R0, data_comment
seek_data:
    CALL next_statement
    BEQ RV0, R0, no_data
    BEQ R0, R0, data_check
datum_ready:
    LI T7, data_index
    STORE S3, GP, T7
    ADDI SP, SP, -1
    LOAD S3, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
no_data:
    ADDI SP, SP, -1
    LOAD S3, SB, SP
    LI A0, err_data
    BEQ R0, R0, fail
.data
subs:
    .space 1
sub_frames:
    .space 128
loops:
    .space 1
loop_frames:
    .space 336
answer_buf:
    .space 256
data_index:
    .space 1
data_pos:
    .space 1
err_data:
    .word 79,117,116,32,111,102,32,68,65,84,65,0
err_sub:
    .word 82,69,84,85,82,78,32,119,105,116,104,111,117,116,32,71,79,83,85,66,0
err_loop:
    .word 70,79,82,47,78,69,88,84,32,109,105,115,109,97,116,99,104,0

.data
; NUL-terminated ASCII for the console and keyword table.
; 'PRINT'
flow_text_1:
    .word 80,82,73,78,84,0
; 'LET'
flow_text_2:
    .word 76,69,84,0
; 'IF'
flow_text_3:
    .word 73,70,0
; 'ON'
flow_text_4:
    .word 79,78,0
; 'GOTO'
flow_text_5:
    .word 71,79,84,79,0
; 'GOSUB'
flow_text_6:
    .word 71,79,83,85,66,0
; 'RETURN'
flow_text_7:
    .word 82,69,84,85,82,78,0
; 'FOR'
flow_text_8:
    .word 70,79,82,0
; 'NEXT'
flow_text_9:
    .word 78,69,88,84,0
; 'DIM'
flow_text_10:
    .word 68,73,77,0
; 'INPUT'
flow_text_11:
    .word 73,78,80,85,84,0
; 'DATA'
flow_text_12:
    .word 68,65,84,65,0
; 'READ'
flow_text_13:
    .word 82,69,65,68,0
; 'RESTORE'
flow_text_14:
    .word 82,69,83,84,79,82,69,0
; 'DEF'
flow_text_15:
    .word 68,69,70,0
; 'REM'
flow_text_16:
    .word 82,69,77,0
; 'RANDOMIZE'
flow_text_17:
    .word 82,65,78,68,79,77,73,90,69,0
; 'RUN'
flow_text_18:
    .word 82,85,78,0
; 'LIST'
flow_text_19:
    .word 76,73,83,84,0
; 'NEW'
flow_text_20:
    .word 78,69,87,0
; 'FILES'
flow_text_21:
    .word 70,73,76,69,83,0
; 'COPY'
flow_text_22:
    .word 67,79,80,89,0
; 'MKDIR'
flow_text_23:
    .word 77,75,68,73,82,0
; 'LOAD'
flow_text_24:
    .word 76,79,65,68,0
; 'SAVE'
flow_text_25:
    .word 83,65,86,69,0
; 'END'
flow_text_26:
    .word 69,78,68,0
; 'STOP'
flow_text_27:
    .word 83,84,79,80,0
; 'BYE'
flow_text_28:
    .word 66,89,69,0
; 'SYSTEM'
flow_text_29:
    .word 83,89,83,84,69,77,0
; 'TAB'
flow_text_30:
    .word 84,65,66,0
; 'THEN'
flow_text_31:
    .word 84,72,69,78,0
; 'TO'
flow_text_32:
    .word 84,79,0
; 'STEP'
flow_text_33:
    .word 83,84,69,80,0

; dos-begin
; EXEC command$ [, result]. Stage the shell request, then yield the RXE slot.
; The resident shell preserves the live code and D32..38, including the
; program, stack, variables, arrays, strings and the DOS argument block.
.code
do_exec:
    CALL string_expr
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, 14
    LI A1, exec_context
    CALL service
    BLT RV0, R0, disk_error
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    LI T1, exec_context
    ADDI T1, T1, 257
    LI T2, 37
    LOAD T3, T2, T0
    BEQ T3, R0, syntax
exec_copy:
    LOAD T3, T2, T0
    STORE T3, GP, T1
    ADDI T0, T0, 1
    ADDI T1, T1, 1
    BNE T3, R0, exec_copy

    LI T1, exec_result
    STORE R0, GP, T1
    LI A0, 44
    CALL take
    BEQ RV0, R0, exec_end_args
    CALL is_string
    BNE RV0, R0, syntax
    CALL lvalue
    LI T1, exec_result
    STORE RV0, GP, T1
exec_end_args:
    CALL end_required
    LI T1, exec_context
    ADDI T1, T1, 514
    LI T0, 7
    STORE T0, GP, T1
    ADDI T1, T1, 1
    LI T0, %bank(exec_resume)
    STORE T0, GP, T1
    ADDI T1, T1, 1
    LI T0, %offset(exec_resume)
    STORE T0, GP, T1
    LI A0, 16
    LI A1, exec_context
    CALL service
    BLT RV0, R0, disk_error
    LI T0, exec_registers
    STORE SP, GP, T0
    ADDI T0, T0, 1
    STORE FP, GP, T0
    ADDI T0, T0, 1
    STORE S0, GP, T0
    ADDI T0, T0, 1
    STORE S1, GP, T0
    ADDI T0, T0, 1
    STORE S2, GP, T0
    ADDI T0, T0, 1
    STORE S3, GP, T0
    LI A1, 0
    BEQ R0, R0, dos_exit
exec_resume:
    LI T0, exec_registers
    LOAD SP, GP, T0
    ADDI T0, T0, 1
    LOAD FP, GP, T0
    ADDI T0, T0, 1
    LOAD S0, GP, T0
    ADDI T0, T0, 1
    LOAD S1, GP, T0
    ADDI T0, T0, 1
    LOAD S2, GP, T0
    ADDI T0, T0, 1
    LOAD S3, GP, T0
    LI A0, 14
    LI A1, exec_context
    CALL service
    BLT RV0, R0, disk_error
    LI T0, exec_context
    ADDI T0, T0, 513
    LOAD RV0, GP, T0
    LI RV1, 0
    LI T1, exec_result
    LOAD T0, GP, T1
    BEQ T0, R0, exec_check
    CALL store_number
    BEQ R0, R0, stmt_done
exec_check:
    BEQ RV0, R0, stmt_done
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, exec_exit_text
    CALL say
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    LI RV1, 0
    CALL number_out
    CALL newline
    LI A0, exec_failed
    BEQ R0, R0, fail

.data
exec_registers:
    .space 6
exec_result:
    .space 1
exec_context:
    .space 1090
exec_keyword:
    .word 69,88,69,67,0
; Child exit status
exec_exit_text:
    .word 67,104,105,108,100,32,101,120,105,116,32,115,116,97,116,117,115,32,0
exec_failed:
    .word 69,88,69,67,32,102,97,105,108,101,100,0
; dos-end
