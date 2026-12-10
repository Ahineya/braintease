; Signed Q16.16. Pair ordering is (whole word, fraction word).
; Binary operators take their left operand in A0:A1, right in RV0:RV1.
.code
num_add:
    XOR T2, A0, RV0
    ADD T0, A1, RV1
    SLTU T1, T0, A1
    ADD RV0, A0, RV0
    ADD RV0, RV0, T1
    MOVE RV1, T0
    BLT T2, R0, sum_done        ; opposite input signs cannot overflow
    XOR T0, A0, RV0
    BLT T0, R0, numeric_overflow
sum_done:
    RET
num_sub:
    XOR T2, A0, RV0
    SLTU T0, A1, RV1
    SUB RV1, A1, RV1
    SUB RV0, A0, RV0
    SUB RV0, RV0, T0
    BGE T2, R0, sum_done
    XOR T0, A0, RV0
    BLT T0, R0, numeric_overflow
    RET
negate:
    LI T0, 32768
    BNE RV0, T0, negate_bits
    BEQ RV1, R0, numeric_overflow
negate_bits:
    SLTU T0, R0, RV1
    SUB RV1, R0, RV1
    SUB RV0, R0, RV0
    SUB RV0, RV0, T0
    RET
num_and:
    AND RV0, A0, RV0
    BEQ R0, R0, integral
num_or:
    OR RV0, A0, RV0
    BEQ R0, R0, integral
num_xor:
    XOR RV0, A0, RV0
integral:
    LI RV1, 0
    RET
num_eq:
    BNE A0, RV0, cmp_false
    BNE A1, RV1, cmp_false
    BEQ R0, R0, cmp_true
num_ne:
    BNE A0, RV0, cmp_true
    BNE A1, RV1, cmp_true
    BEQ R0, R0, cmp_false
num_lt:
    BLT A0, RV0, cmp_true
    BNE A0, RV0, cmp_false
    SLTU T0, A1, RV1
    BNE T0, R0, cmp_true
    BEQ R0, R0, cmp_false
num_gt:
    BLT RV0, A0, cmp_true
    BNE A0, RV0, cmp_false
    SLTU T0, RV1, A1
    BNE T0, R0, cmp_true
    BEQ R0, R0, cmp_false
num_le:
    BLT A0, RV0, cmp_true
    BNE A0, RV0, cmp_false
    SLTU T0, RV1, A1
    BEQ T0, R0, cmp_true
    BEQ R0, R0, cmp_false
num_ge:
    BLT RV0, A0, cmp_true
    BNE A0, RV0, cmp_false
    SLTU T0, A1, RV1
    BEQ T0, R0, cmp_true
cmp_false:
    LI RV0, 0
    BEQ R0, R0, integral
cmp_true:
    LI RV0, -1
    BEQ R0, R0, integral
; Work with unsigned magnitudes, applying the sign at the end.
magnitudes:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    XOR T0, A0, RV0
    SRLI A3, T0, 15
    BGE RV0, R0, mag_left
    CALL negate_bits
mag_left:
    BGE A0, R0, mag_done
    SLTU T0, R0, A1
    SUB A1, R0, A1
    SUB A0, R0, A0
    SUB A0, A0, T0
mag_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
num_mul:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL magnitudes
    LI T2, 0
    LI T3, 0
    LI T4, 0
    LI T5, 0
    LI T6, 32
mul_loop:
    ANDI T0, RV1, 1
    BEQ T0, R0, mul_shift
    ADD T2, T2, A1
    SLTU T0, T2, A1
    ADD T4, T4, T5
    SLTU T7, T4, T5
    BNE T7, R0, numeric_overflow
    ADD T3, T3, A0
    SLTU T1, T3, A0
    ADD T4, T4, T1
    SLTU T7, T4, T1
    BNE T7, R0, numeric_overflow
    ADD T3, T3, T0
    SLTU T1, T3, T0
    ADD T4, T4, T1
    SLTU T7, T4, T1
    BNE T7, R0, numeric_overflow
mul_shift:
    MOVE T7, T5                ; track bits shifted above the 48-bit product
    SRLI T0, A0, 15
    SLLI T5, T5, 1
    OR T5, T5, T0
    SRLI T0, A1, 15
    SLLI A0, A0, 1
    OR A0, A0, T0
    SLLI A1, A1, 1
    SLLI T0, RV0, 15
    SRLI RV1, RV1, 1
    OR RV1, RV1, T0
    SRLI RV0, RV0, 1
    BGE T7, R0, mul_next
    OR T0, RV0, RV1
    BNE T0, R0, numeric_overflow
mul_next:
    ADDI T6, T6, -1
    BNE T6, R0, mul_loop
    MOVE RV0, T4
    MOVE RV1, T3
    BEQ R0, R0, signed_result
arithmetic_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
; Restoring division of the 48-bit numerator (A0:A1:0) by RV0:RV1.
num_div:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    OR T0, RV0, RV1
    BEQ T0, R0, zero_divisor
    CALL magnitudes
    LI X0, 0
    LI X1, 0
    LI X2, 0
    LI X3, 0
    LI T6, 48
divide_bit:
    SRLI T0, A0, 15
    SRLI T1, A1, 15
    SLLI A0, A0, 1
    OR A0, A0, T1
    SLLI A1, A1, 1
    SRLI T1, X1, 15
    SLLI X0, X0, 1
    OR X0, X0, T1
    SLLI X1, X1, 1
    OR X1, X1, T0
    BLT X2, R0, numeric_overflow
    SRLI T1, X3, 15
    SLLI X2, X2, 1
    OR X2, X2, T1
    SLLI X3, X3, 1
    SLTU T0, X0, RV0
    BNE T0, R0, divide_next
    BNE X0, RV0, divide_sub
    SLTU T0, X1, RV1
    BNE T0, R0, divide_next
divide_sub:
    SLTU T0, X1, RV1
    SUB X1, X1, RV1
    SUB X0, X0, RV0
    SUB X0, X0, T0
    ORI X3, X3, 1
divide_next:
    ADDI T6, T6, -1
    BNE T6, R0, divide_bit
    MOVE RV0, X2
    MOVE RV1, X3
signed_result:
    BGE RV0, R0, apply_sign
    BEQ A3, R0, numeric_overflow
    LI T0, 32768
    BNE RV0, T0, numeric_overflow
    BNE RV1, R0, numeric_overflow
apply_sign:
    BEQ A3, R0, arithmetic_done
    CALL negate_bits
    BEQ R0, R0, arithmetic_done
numeric_overflow:
    LI A0, err_numeric_overflow
    BEQ R0, R0, fail
zero_divisor:
    LI A0, err_div
    BEQ R0, R0, fail
num_mod:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE A0, SB, SP
    ADDI SP, SP, 1
    STORE A1, SB, SP
    ADDI SP, SP, 1
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    CALL num_div
    LI RV1, 0
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_mul
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_sub
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
; Show at most five fractional decimal digits; trim trailing zeroes.
number_out:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    BGE RV0, R0, number_abs
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    LI A1, 45
    CALL put
    ADDI SP, SP, -1
    LOAD RV1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    CALL negate_bits
number_abs:
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    MOVE A0, RV0
    CALL unsigned_out
    ADDI SP, SP, -1
    LOAD X0, SB, SP
    BEQ X0, R0, number_end
    STORE X0, SB, SP
    ADDI SP, SP, 1
    LI A1, 46
    CALL put
    ADDI SP, SP, -1
    LOAD X0, SB, SP
    LI X1, 5
frac_digit:
    LI A0, 10
    LI A1, 0
    LI RV0, 0
    MOVE RV1, X0
    STORE X1, SB, SP
    ADDI SP, SP, 1
    CALL num_mul
    ADDI SP, SP, -1
    LOAD X1, SB, SP
    MOVE X0, RV1
    STORE X0, SB, SP
    ADDI SP, SP, 1
    STORE X1, SB, SP
    ADDI SP, SP, 1
    ADDI A1, RV0, 48
    CALL put
    ADDI SP, SP, -1
    LOAD X1, SB, SP
    ADDI SP, SP, -1
    LOAD X0, SB, SP
    BEQ X0, R0, number_end
    ADDI X1, X1, -1
    BNE X1, R0, frac_digit
number_end:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
.data
; 'Numeric overflow'
err_numeric_overflow:
    .word 78,117,109,101,114,105,99,32,111,118,101,114,102,108,111,119,0
err_div:
    .word 68,105,118,105,115,105,111,110,32,98,121,32,122,101,114,111,0
.code
; Convert decimal fractional digits from right to left. Each step divides
; (digit + accumulated fraction) by ten, keeping the leading 16 fraction bits.
literal_number:
    LI A0, 0
signed_literal:                 ; A0 nonzero permits a negative mantissa
    STORE A0, SB, SP
    ADDI SP, SP, 1
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LOAD T0, S1, S0
    LI T1, 46
    LI RV0, 0
    BNE T0, T1, decimal_whole
    ADDI T0, S0, 1
    LOAD RV0, S1, T0
    CALL is_digit
    BEQ RV0, R0, syntax
    LI RV0, 0
    BEQ R0, R0, decimal_start
decimal_whole:
    CALL digits
    LOAD T0, S1, S0
    LI T1, 46
    BNE T0, T1, decimal_integer
decimal_start:
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    ADDI S0, S0, 1
    MOVE X1, S0
decimal_scan:
    LOAD RV0, S1, S0
    CALL is_digit
    BEQ RV0, R0, decimal_eval
    ADDI S0, S0, 1
    BEQ R0, R0, decimal_scan
decimal_eval:
    MOVE X2, S0
    LI RV1, 0
decimal_back:
    BEQ X2, X1, decimal_done
    ADDI X2, X2, -1
    LOAD A0, S1, X2
    ADDI A0, A0, -48
    MOVE A1, RV1
    LI RV0, 10
    LI RV1, 0
    STORE X1, SB, SP
    ADDI SP, SP, 1
    STORE X2, SB, SP
    ADDI SP, SP, 1
    CALL num_div
    ADDI SP, SP, -1
    LOAD X2, SB, SP
    ADDI SP, SP, -1
    LOAD X1, SB, SP
    BEQ R0, R0, decimal_back
decimal_done:
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
    BEQ R0, R0, decimal_end
decimal_integer:
    LI RV1, 0
decimal_end:
    ADDI T1, SP, -3
    LOAD A3, SB, T1
    BGE RV0, R0, literal_sign
    LI T0, 32768
    BNE RV0, T0, numeric_overflow
    OR T0, RV1, R0
    BNE T0, R0, numeric_overflow
    BEQ A3, R0, numeric_overflow
literal_sign:
    BEQ A3, R0, literal_exponent
    CALL negate_bits
literal_exponent:
    LOAD T0, S1, S0
    ORI T0, T0, 32
    LI T1, 101
    BNE T0, T1, literal_done
    ADDI S0, S0, 1
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    LI A0, 45
    CALL take
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    BNE RV0, R0, exponent_digits
    LI A0, 43
    CALL take
exponent_digits:
    CALL digits
    ADDI SP, SP, -1
    LOAD X2, SB, SP
    MOVE X3, RV0
    ADDI SP, SP, -1
    LOAD RV1, SB, SP
    ADDI SP, SP, -1
    LOAD RV0, SB, SP
exponent_loop:
    BEQ X3, R0, literal_done
    OR T0, RV0, RV1
    BEQ T0, R0, literal_done
    MOVE A0, RV0
    MOVE A1, RV1
    LI RV0, 10
    LI RV1, 0
    STORE X2, SB, SP
    ADDI SP, SP, 1
    STORE X3, SB, SP
    ADDI SP, SP, 1
    BNE X2, R0, exponent_divide
    CALL num_mul
    BEQ R0, R0, exponent_next
exponent_divide:
    CALL num_div
exponent_next:
    ADDI SP, SP, -1
    LOAD X3, SB, SP
    ADDI SP, SP, -1
    LOAD X2, SB, SP
    ADDI X3, X3, -1
    BEQ R0, R0, exponent_loop
literal_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    ADDI SP, SP, -1
    RET
