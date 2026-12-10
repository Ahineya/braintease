; Recursive descent expression reader. RV0 is the signed integer part
; (rounded down); RV1 holds 16 binary fraction bits. Variables live in D36.
.code
spaces:
    LOAD RV0, S1, S0
    LI T0, 32
    BEQ RV0, T0, space_one
    LI T0, 9
    BNE RV0, T0, space_done
space_one:
    ADDI S0, S0, 1
    BEQ R0, R0, spaces
space_done:
    RET
is_digit:
    LI T0, 48
    SLTU T1, RV0, T0
    LI T0, 58
    SLTU RV0, RV0, T0
    XORI T1, T1, 1
    AND RV0, RV0, T1
    RET
; Uppercase an ASCII character in T0.
upper:
    LI T1, 97
    BLT T0, T1, upper_end
    LI T1, 123
    BGE T0, T1, upper_end
    ADDI T0, T0, -32
upper_end:
    RET
; Match a whole keyword, without consuming a failed match.
; A digit may immediately follow operators in a printed AIM listing (AND4).
keyword:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL spaces
    MOVE T3, S0
kw_again:
    LOAD T2, GP, A0
    LOAD T0, S1, T3
    CALL upper
    BEQ T2, R0, kw_boundary
    BNE T2, T0, kw_no
    ADDI T3, T3, 1
    ADDI A0, A0, 1
    BEQ R0, R0, kw_again
kw_boundary:
    LI T1, 65
    BLT T0, T1, kw_tail
    LI T1, 91
    BLT T0, T1, kw_no
kw_tail:
    LI T1, 95
    BEQ T0, T1, kw_no
    LI T1, 36
    BEQ T0, T1, kw_no
    MOVE S0, T3
    LI RV0, 1
    BEQ R0, R0, kw_end
kw_no:
    LI RV0, 0
kw_end:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
take:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL spaces
    BNE RV0, A0, take_no
    ADDI S0, S0, 1
    LI RV0, 1
    BEQ R0, R0, take_end
take_no:
    LI RV0, 0
take_end:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
require:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL take
    BEQ RV0, R0, syntax
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
; Unsigned decimal, with overflow detection before each multiply.
digits:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T3, 0
    LI T4, 0
digits_loop:
    LOAD RV0, S1, S0
    MOVE T2, RV0
    CALL is_digit
    BEQ RV0, R0, digits_end
    LI T0, 6553
    SLTU T1, T0, T3
    BNE T1, R0, bounds
    ADDI T2, T2, -48
    BNE T0, T3, digits_take
    LI T0, 5
    BLT T0, T2, bounds
digits_take:
    MULI T3, T3, 10
    ADD T3, T3, T2
    ADDI S0, S0, 1
    ADDI T4, T4, 1
    BEQ R0, R0, digits_loop
digits_end:
    BEQ T4, R0, syntax
    MOVE RV0, T3
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
line_number:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL spaces
    CALL digits
    LI T0, 63999
    SLTU T1, T0, RV0
    BNE T1, R0, bounds
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

clear_vars:
    LI T7, var_count
    STORE R0, GP, T7
    LI T7, string_slots
    STORE R0, GP, T7
    LI T0, 38    ; layout: saved_bank
    STORE R0, T0, R0
    LI T7, loops
    STORE R0, GP, T7
    LI T7, subs
    STORE R0, GP, T7
    LI T7, data_index
    STORE R0, GP, T7
    LI T7, data_pos
    STORE R0, GP, T7
    LI T0, 8192    ; layout: heap_start
    LI T7, heap_next
    STORE T0, GP, T7
    RET
; Intern a full identifier. Descriptor offsets in bank 36:
; 0..31 name, 32/33 number, 34 array base, 35 bound, 36..38 DEF FN.
symbol:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL spaces
    MOVE T0, RV0
    CALL upper
    LI T1, 65
    BLT T0, T1, syntax
    LI T1, 90
    BLT T1, T0, syntax
    LI T3, name_buf
    MOVE T4, T3
sym_char:
    LOAD T0, S1, S0
    CALL upper
    LI T1, 36
    BEQ T0, T1, sym_suffix
    LI T1, 95
    BEQ T0, T1, sym_keep
    LI T1, 48
    BLT T0, T1, sym_end
    LI T1, 57
    BGE T1, T0, sym_keep
    LI T1, 65
    BLT T0, T1, sym_end
    LI T1, 90
    BLT T1, T0, sym_end
sym_keep:
    SUB T1, T3, T4
    LI T2, 30
    BGE T1, T2, bounds
    STORE T0, GP, T3
    ADDI T3, T3, 1
    ADDI S0, S0, 1
    BEQ R0, R0, sym_char
sym_suffix:
    STORE T0, GP, T3
    ADDI T3, T3, 1
    ADDI S0, S0, 1
sym_end:
    STORE R0, GP, T3
    LI X0, 36    ; layout: variables_bank
    LI X1, 0    ; layout: variables_base
    LI T7, var_count
    LOAD X2, GP, T7
    LI X3, 0
sym_scan:
    BEQ X3, X2, sym_new
    MOVE T3, X1
    LI T4, name_buf
sym_compare:
    LOAD T0, X0, T3
    LOAD T1, GP, T4
    BNE T0, T1, sym_next
    BEQ T0, R0, sym_found
    ADDI T3, T3, 1
    ADDI T4, T4, 1
    BEQ R0, R0, sym_compare
sym_next:
    ADDI X1, X1, 40
    ADDI X3, X3, 1
    BEQ R0, R0, sym_scan
sym_new:
    LI T0, 192
    BGE X2, T0, overflow
    ADDI X2, X2, 1
    LI T7, var_count
    STORE X2, GP, T7
    LI T4, name_buf
    MOVE T3, X1
sym_copy:
    LOAD T0, GP, T4
    STORE T0, X0, T3
    ADDI T3, T3, 1
    ADDI T4, T4, 1
    BNE T0, R0, sym_copy
    ADDI T1, X1, 40
sym_zero:
    BEQ T3, T1, sym_found
    STORE R0, X0, T3
    ADDI T3, T3, 1
    BEQ R0, R0, sym_zero
sym_found:
    MOVE RV0, X1
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
lvalue:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL symbol
    CALL index_cell
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
index_cell:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, 40
    CALL take
    BNE RV0, R0, index_array
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    ADDI RV0, RV0, 32
    BEQ R0, R0, index_end
index_array:
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    LI T1, 36    ; layout: variables_bank
    ADDI T0, T0, 34
    LOAD T2, T1, T0
    BEQ T2, R0, bounds
    LOAD T3, T1, T2
    LI T4, 0
index_next:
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
    LI T1, 36    ; layout: variables_bank
    ADDI T2, T2, 1
    LOAD T0, T1, T2
    SLTU T1, RV0, T0
    BEQ T1, R0, bounds
    MUL T4, T4, T0
    ADD T4, T4, RV0
    ADDI T3, T3, -1
    BEQ T3, R0, index_last
    STORE T2, SB, SP
    ADDI SP, SP, 1
    STORE T3, SB, SP
    ADDI SP, SP, 1
    STORE T4, SB, SP
    ADDI SP, SP, 1
    LI A0, 44
    CALL require
    ADDI SP, SP, -1
    LOAD T4, SB, SP
    ADDI SP, SP, -1
    LOAD T3, SB, SP
    ADDI SP, SP, -1
    LOAD T2, SB, SP
    BEQ R0, R0, index_next
index_last:
    STORE T2, SB, SP
    ADDI SP, SP, 1
    STORE T4, SB, SP
    ADDI SP, SP, 1
    LI A0, 41
    CALL require
    ADDI SP, SP, -1
    LOAD T4, SB, SP
    ADDI SP, SP, -1
    LOAD T2, SB, SP
    SLLI RV0, T4, 1
    ADD RV0, RV0, T2
    ADDI RV0, RV0, 1
index_end:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
; Binary precedence groups. Comparisons produce -1 or 0.
expr:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL and_expr
expr_more:
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    LI A0, eval_text_1
    CALL keyword
    BNE RV0, R0, op_or
    LI A0, eval_text_2
    CALL keyword
    BNE RV0, R0, op_xor
    ADDI SP, SP, -1
    LOAD RV1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
op_or:
    CALL and_expr
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_or
    BEQ R0, R0, expr_more
op_xor:
    CALL and_expr
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_xor
    BEQ R0, R0, expr_more
and_expr:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL compare
and_expr_more:
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    LI A0, eval_text_3
    CALL keyword
    BNE RV0, R0, op_and
    ADDI SP, SP, -1
    LOAD RV1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
op_and:
    CALL compare
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_and
    BEQ R0, R0, and_expr_more
compare:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL sum_expr
compare_more:
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    CALL spaces
    LI T0, 60
    BNE RV0, T0, try_after_ne
    ADDI T0, S0, 1
    LOAD T0, S1, T0
    LI T1, 62
    BNE T0, T1, try_after_ne
    ADDI S0, S0, 2
    BEQ R0, R0, op_ne
try_after_ne:
    CALL spaces
    LI T0, 60
    BNE RV0, T0, try_after_le
    ADDI T0, S0, 1
    LOAD T0, S1, T0
    LI T1, 61
    BNE T0, T1, try_after_le
    ADDI S0, S0, 2
    BEQ R0, R0, op_le
try_after_le:
    CALL spaces
    LI T0, 62
    BNE RV0, T0, try_after_ge
    ADDI T0, S0, 1
    LOAD T0, S1, T0
    LI T1, 61
    BNE T0, T1, try_after_ge
    ADDI S0, S0, 2
    BEQ R0, R0, op_ge
try_after_ge:
    LI A0, 61
    CALL take
    BNE RV0, R0, op_eq
    LI A0, 60
    CALL take
    BNE RV0, R0, op_lt
    LI A0, 62
    CALL take
    BNE RV0, R0, op_gt
    ADDI SP, SP, -1
    LOAD RV1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
op_ne:
    CALL sum_expr
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_ne
    BEQ R0, R0, compare_more
op_le:
    CALL sum_expr
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_le
    BEQ R0, R0, compare_more
op_ge:
    CALL sum_expr
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_ge
    BEQ R0, R0, compare_more
op_eq:
    CALL sum_expr
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_eq
    BEQ R0, R0, compare_more
op_lt:
    CALL sum_expr
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_lt
    BEQ R0, R0, compare_more
op_gt:
    CALL sum_expr
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_gt
    BEQ R0, R0, compare_more
sum_expr:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL product
sum_expr_more:
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    LI A0, 43
    CALL take
    BNE RV0, R0, op_add
    LI A0, 45
    CALL take
    BNE RV0, R0, op_sub
    ADDI SP, SP, -1
    LOAD RV1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
op_add:
    CALL product
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_add
    BEQ R0, R0, sum_expr_more
op_sub:
    CALL product
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_sub
    BEQ R0, R0, sum_expr_more
product:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL unary
product_more:
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    LI A0, 42
    CALL take
    BNE RV0, R0, op_mul
    LI A0, 47
    CALL take
    BNE RV0, R0, op_div
    LI A0, eval_text_4
    CALL keyword
    BNE RV0, R0, op_mod
    ADDI SP, SP, -1
    LOAD RV1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
op_mul:
    CALL unary
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_mul
    BEQ R0, R0, product_more
op_div:
    CALL unary
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_div
    BEQ R0, R0, product_more
op_mod:
    CALL unary
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_mod
    BEQ R0, R0, product_more
unary:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
; Guard recursive parentheses and user functions before the stack bank wraps.
    LI T0, 16000
    SLTU T0, T0, SP
    BNE T0, R0, overflow
    LI A0, 45
    CALL take
    BNE RV0, R0, unary_minus
    LI A0, 43
    CALL take
    BNE RV0, R0, unary_plus
    LI A0, eval_text_5
    CALL keyword
    BNE RV0, R0, unary_not
    CALL power
    BEQ R0, R0, unary_done
unary_minus:
    CALL spaces
    LI T0, 46
    BEQ RV0, T0, minus_literal
    CALL is_digit
    BEQ RV0, R0, minus_expression
minus_literal:
    LI A0, 1
    CALL signed_literal
    MOVE T2, RV0
    CALL spaces
    LI T0, 94
    MOVE T1, RV0
    MOVE RV0, T2
    BNE T1, T0, unary_done
    CALL negate                ; exponentiation binds before unary minus
    CALL power_tail
    BEQ R0, R0, minus_result
minus_expression:
    CALL unary
minus_result:
    CALL negate
    BEQ R0, R0, unary_done
unary_plus:
    CALL unary
    BEQ R0, R0, unary_done
unary_not:
    CALL compare
    XORI RV0, RV0, 65535
    LI RV1, 0
unary_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
power:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL atom
    BEQ R0, R0, power_value
power_tail:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
power_value:
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    LI A0, 94
    CALL take
    BEQ RV0, R0, power_plain
    CALL unary
    BNE RV1, R0, real_power
    BLT RV0, R0, inverse_power
    LI T0, 31
    SLTU T0, T0, RV0
    BNE T0, R0, bounds
    MOVE X0, RV0
    ADDI SP, SP, -1
    LOAD X2, SB, SP
    ADDI SP, SP, -1
    LOAD X1, SB, SP
    LI RV0, 1
    LI RV1, 0
power_loop:
    BEQ X0, R0, power_done
    STORE X0, SB, SP
    ADDI SP, SP, 1
    STORE X1, SB, SP
    ADDI SP, SP, 1
    STORE X2, SB, SP
    ADDI SP, SP, 1
    MOVE A0, X1
    MOVE A1, X2
    CALL num_mul
    ADDI SP, SP, -1
    LOAD X2, SB, SP
    ADDI SP, SP, -1
    LOAD X1, SB, SP
    ADDI SP, SP, -1
    LOAD X0, SB, SP
    ADDI X0, X0, -1
    BEQ R0, R0, power_loop
inverse_power:
    SUB RV0, R0, RV0
    LI T0, 31
    SLTU T0, T0, RV0
    BNE T0, R0, bounds
    MOVE X0, RV0
    ADDI SP, SP, -1
    LOAD RV1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    LI A0, 1
    LI A1, 0
    STORE X0, SB, SP
    ADDI SP, SP, 1
    CALL num_div
    ADDI SP, SP, -1
    LOAD X0, SB, SP
    MOVE X1, RV0
    MOVE X2, RV1
    LI RV0, 1
    LI RV1, 0
    BEQ R0, R0, power_loop
real_power:
    MOVE X0, RV0
    MOVE X1, RV1
    ADDI SP, SP, -1
    LOAD RV1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    STORE X0, SB, SP
    ADDI SP, SP, 1
    STORE X1, SB, SP
    ADDI SP, SP, 1
    CALL math_log
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_mul
    CALL math_exp
    BEQ R0, R0, power_done
power_plain:
    ADDI SP, SP, -1
    LOAD RV1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
power_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
paren_expr:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI A0, 40
    CALL require
    CALL expr
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    LI A0, 41
    CALL require
    ADDI SP, SP, -1
    LOAD RV1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
str_argument:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI A0, 40
    CALL require
    CALL string_expr
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    LI A0, 41
    CALL require
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
atom:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL spaces
    LI T0, 46
    BEQ RV0, T0, atom_number
    CALL is_digit
    BNE RV0, R0, atom_number
    LI A0, 40
    CALL take
    BNE RV0, R0, atom_group
    LI A0, eval_text_6
    CALL keyword
    BNE RV0, R0, atom_argc
    LI A0, eval_text_7
    CALL keyword
    BNE RV0, R0, atom_len
    LI A0, eval_text_8
    CALL keyword
    BNE RV0, R0, atom_asc
    LI A0, eval_text_9
    CALL keyword
    BNE RV0, R0, atom_val
    CALL is_string
    BNE RV0, R0, atom_strrel
    LI A0, eval_text_10
    CALL keyword
    BNE RV0, R0, atom_sgn
    LI A0, eval_text_11
    CALL keyword
    BNE RV0, R0, atom_sqr
    LI A0, eval_text_12
    CALL keyword
    BNE RV0, R0, atom_atn
    LI A0, eval_text_13
    CALL keyword
    BNE RV0, R0, atom_sin
    LI A0, eval_text_14
    CALL keyword
    BNE RV0, R0, atom_cos
    LI A0, eval_text_15
    CALL keyword
    BNE RV0, R0, atom_tan
    LI A0, eval_text_16
    CALL keyword
    BNE RV0, R0, atom_log
    LI A0, eval_text_17
    CALL keyword
    BNE RV0, R0, atom_exp
    LI A0, eval_text_18
    CALL keyword
    BNE RV0, R0, atom_int
    LI A0, eval_text_19
    CALL keyword
    BNE RV0, R0, atom_abs
    LI A0, eval_text_20
    CALL keyword
    BNE RV0, R0, atom_random
    LI A0, eval_text_21
    CALL keyword
    BNE RV0, R0, atom_shr
    CALL symbol
    MOVE T2, RV0
    ADDI T0, RV0, 37
    LI T1, 36    ; layout: variables_bank
    LOAD T3, T1, T0
    BNE T3, R0, atom_fn
    CALL index_cell
    LI T0, 36    ; layout: variables_bank
    LOAD RV1, T0, RV0
    ADDI T1, RV0, 1
    MOVE RV0, RV1
    LOAD RV1, T0, T1
    BEQ R0, R0, atom_end
atom_fn:
    STORE T2, SB, SP
    ADDI SP, SP, 1
    CALL paren_expr
    ADDI SP, SP, -1
    LOAD T2, SB, SP
    LI T1, 36    ; layout: variables_bank
    ADDI T3, T2, 36
    LOAD T4, T1, T3
    LOAD T5, T1, T4
    ADDI T6, T4, 1
    LOAD T0, T1, T6
    STORE S0, SB, SP
    ADDI SP, SP, 1
    STORE S1, SB, SP
    ADDI SP, SP, 1
    STORE T4, SB, SP
    ADDI SP, SP, 1
    STORE T5, SB, SP
    ADDI SP, SP, 1
    STORE T0, SB, SP
    ADDI SP, SP, 1
    STORE RV0, T1, T4
    STORE RV1, T1, T6
    ADDI T3, T3, 1
    LOAD S0, T1, T3
    ADDI T3, T3, 1
    LOAD S1, T1, T3
    CALL expr
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    ADDI SP, SP, -1
    LOAD T5, SB, SP
    ADDI SP, SP, -1
    LOAD T4, SB, SP
    ADDI SP, SP, -1
    LOAD S1, SB, SP
    ADDI SP, SP, -1
    LOAD S0, SB, SP
    LI T1, 36    ; layout: variables_bank
    STORE T5, T1, T4
    ADDI T4, T4, 1
    STORE T0, T1, T4
    BEQ R0, R0, atom_end
atom_strrel:
    CALL string_expr
    CALL str_relation
    BEQ R0, R0, atom_end
atom_argc:
    LI T7, script_args
    LOAD RV0, GP, T7
    BEQ R0, R0, atom_whole
atom_len:
    CALL str_argument
    MOVE T0, RV0
    LI T1, 37    ; layout: strings_bank
    LI RV0, 0
len_loop:
    LOAD T2, T1, T0
    BEQ T2, R0, atom_whole
    ADDI RV0, RV0, 1
    ADDI T0, T0, 1
    BEQ R0, R0, len_loop
atom_asc:
    CALL str_argument
    LI T0, 37    ; layout: strings_bank
    LOAD RV0, T0, RV0
atom_whole:
    LI RV1, 0
    BEQ R0, R0, atom_end
atom_val:
    CALL str_argument
    STORE S0, SB, SP
    ADDI SP, SP, 1
    STORE S1, SB, SP
    ADDI SP, SP, 1
    MOVE S0, RV0
    LI S1, 37    ; layout: strings_bank
    LI A0, 45
    CALL take
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    BNE RV0, R0, val_start
    LI A0, 43
    CALL take
val_start:
    CALL spaces
    LI T0, 46
    BEQ RV0, T0, val_digits
    CALL is_digit
    BNE RV0, R0, val_digits
    LI RV0, 0
    LI RV1, 0
    ADDI SP, SP, -1
    BEQ R0, R0, val_done
val_digits:
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL signed_literal
val_done:
    ADDI SP, SP, -1
    LOAD S1, SB, SP
    ADDI SP, SP, -1
    LOAD S0, SB, SP
    BEQ R0, R0, atom_end
atom_number:
    CALL literal_number
    BEQ R0, R0, atom_end
atom_group:
    CALL expr
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    LI A0, 41
    CALL require
    ADDI SP, SP, -1
    LOAD RV1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    BEQ R0, R0, atom_end
atom_sgn:
    CALL paren_expr
    CALL math_sgn
    BEQ R0, R0, atom_end
atom_sqr:
    CALL paren_expr
    CALL math_sqr
    BEQ R0, R0, atom_end
atom_atn:
    CALL paren_expr
    CALL math_atn
    BEQ R0, R0, atom_end
atom_sin:
    CALL paren_expr
    CALL math_sin
    BEQ R0, R0, atom_end
atom_cos:
    CALL paren_expr
    CALL math_cos
    BEQ R0, R0, atom_end
atom_tan:
    CALL paren_expr
    CALL math_tan
    BEQ R0, R0, atom_end
atom_log:
    CALL paren_expr
    CALL math_log
    BEQ R0, R0, atom_end
atom_exp:
    CALL paren_expr
    CALL math_exp
    BEQ R0, R0, atom_end
atom_int:
    CALL paren_expr
    LI RV1, 0
    BEQ R0, R0, atom_end
atom_abs:
    CALL paren_expr
    BGE RV0, R0, atom_end
    CALL negate
    BEQ R0, R0, atom_end
atom_random:
    CALL spaces
    LI T0, 40
    BNE RV0, T0, random_next
    CALL paren_expr
random_next:
    LI T7, rand_seed
    LOAD T0, GP, T7
    MULI T0, T0, 25173
    ADDI RV1, T0, 13849
    LI T7, rand_seed
    STORE RV1, GP, T7
    LI RV0, 0
    BEQ R0, R0, atom_end
atom_shr:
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
    ADDI SP, SP, -1
    LOAD T1, SB, SP
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    SRL RV0, T0, T1
    LI RV1, 0
atom_end:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
.data
name_buf:
    .space 32
var_count:
    .space 1
heap_next:
    .space 1
rand_seed:
    .space 1

.data
; NUL-terminated ASCII for the console and keyword table.
; 'OR'
eval_text_1:
    .word 79,82,0
; 'XOR'
eval_text_2:
    .word 88,79,82,0
; 'AND'
eval_text_3:
    .word 65,78,68,0
; 'MOD'
eval_text_4:
    .word 77,79,68,0
; 'NOT'
eval_text_5:
    .word 78,79,84,0
; 'ARGC'
eval_text_6:
    .word 65,82,71,67,0
; 'LEN'
eval_text_7:
    .word 76,69,78,0
; 'ASC'
eval_text_8:
    .word 65,83,67,0
; 'VAL'
eval_text_9:
    .word 86,65,76,0
; 'SGN'
eval_text_10:
    .word 83,71,78,0
; 'SQR'
eval_text_11:
    .word 83,81,82,0
; 'ATN'
eval_text_12:
    .word 65,84,78,0
; 'SIN'
eval_text_13:
    .word 83,73,78,0
; 'COS'
eval_text_14:
    .word 67,79,83,0
; 'TAN'
eval_text_15:
    .word 84,65,78,0
; 'LOG'
eval_text_16:
    .word 76,79,71,0
; 'EXP'
eval_text_17:
    .word 69,88,80,0
; 'INT'
eval_text_18:
    .word 73,78,84,0
; 'ABS'
eval_text_19:
    .word 65,66,83,0
; 'RND'
eval_text_20:
    .word 82,78,68,0
; 'SHR'
eval_text_21:
    .word 83,72,82,0
