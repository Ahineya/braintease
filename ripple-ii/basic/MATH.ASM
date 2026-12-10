; Elementary functions for signed Q16.16. Arguments and results use RV0:RV1.
; Each polynomial works on a reduced interval. Angles are in radians.
.code
math_sgn:
    BLT RV0, R0, sgn_negative
    OR T0, RV0, RV1
    SLTU RV0, R0, T0
    BEQ R0, R0, integral
sgn_negative:
    LI RV0, -1
    BEQ R0, R0, integral

; Newton iteration, starting from max(x/2, 1); return exactly zero for zero.
math_sqr:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    BLT RV0, R0, bounds
    OR T0, RV0, RV1
    BEQ T0, R0, sqrt_end
    LI T7, math_hi
    STORE RV0, GP, T7
    LI T7, math_lo
    STORE RV1, GP, T7
    BNE RV0, R0, sqrt_guess
    LI RV0, 1
    LI RV1, 0
sqrt_guess:
    LI X2, 22
sqrt_loop:
    STORE X2, SB, SP
    ADDI SP, SP, 1
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    LI T7, math_hi
    LOAD A0, GP, T7
    LI T7, math_lo
    LOAD A1, GP, T7
    CALL num_div
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    ADDI SP, SP, -1
    LOAD X2, SB, SP
    CALL num_add
    CALL half_positive
    ADDI X2, X2, -1
    BNE X2, R0, sqrt_loop
sqrt_end:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
half_positive:
    SLLI T0, RV0, 15
    SRLI RV0, RV0, 1
    SRLI RV1, RV1, 1
    OR RV1, RV1, T0
    RET

; Horner evaluation. A0 = coefficient table, A1 = number of coefficients.
polynomial:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    MOVE X0, RV0
    MOVE X1, RV1
    MOVE X2, A0
    MOVE X3, A1
    LI RV0, 0
    LI RV1, 0
poly_term:
    MOVE A0, X0
    MOVE A1, X1
    CALL num_mul
    LOAD A0, GP, X2
    SLLI A0, A0, 8
    ADDI X2, X2, 1
    LOAD T0, GP, X2
    OR A0, A0, T0
    ADDI X2, X2, 1
    LOAD A1, GP, X2
    SLLI A1, A1, 8
    ADDI X2, X2, 1
    LOAD T0, GP, X2
    OR A1, A1, T0
    ADDI X2, X2, 1
    CALL num_add
    ADDI X3, X3, -1
    BNE X3, R0, poly_term
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

math_sin:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL reduce_angle
    CALL sine_quadrant
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
math_cos:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL reduce_angle
    LI A0, 1
    LI A1, 37403
    CALL num_add
    CALL sine_quadrant
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
math_tan:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    CALL math_sin
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    MOVE RV0, A0
    MOVE RV1, A1
    CALL math_cos
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_div
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
; Reduce to one turn with the fixed-point remainder.
reduce_angle:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    MOVE A0, RV0
    MOVE A1, RV1
    LI RV0, 6
    LI RV1, 18559
    CALL num_mod
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
sine_quadrant:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
; Reduce [0, 5*pi/2) to [-pi/2, pi/2]. sin(pi-x) = sin(x).
    LI T0, 4
    BLT T0, RV0, sine_upper
    BNE T0, RV0, sine_mirror
    LI T0, 46689
    SLTU T0, T0, RV1
    BEQ T0, R0, sine_mirror
sine_upper:
    LI A0, -7
    LI A1, 46977
    CALL num_add
    BEQ R0, R0, sine_poly
sine_mirror:
    LI T0, 1
    BLT T0, RV0, sine_reflect
    BNE T0, RV0, sine_poly
    LI T0, 37403
    SLTU T0, T0, RV1
    BEQ T0, R0, sine_poly
sine_reflect:
    LI A0, 3
    LI A1, 9279
    CALL num_sub
sine_poly:
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    MOVE A0, RV0
    MOVE A1, RV1
    CALL num_mul
    LI A0, sin_coeff
    LI A1, 4
    CALL polynomial
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_mul
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

; Scale x to [1,2), then log(x)=2*(y+y^3/3+...), y=(x-1)/(x+1).
math_log:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    BLT RV0, R0, bounds
    OR T0, RV0, RV1
    BEQ T0, R0, bounds
    LI X2, 0
log_scale:
    BEQ RV0, R0, log_double
    LI T0, 1
    BEQ RV0, T0, log_scaled
    CALL half_positive
    ADDI X2, X2, 1
    BEQ R0, R0, log_scale
log_double:
    SRLI RV0, RV1, 15
    SLLI RV1, RV1, 1
    ADDI X2, X2, -1
    BEQ R0, R0, log_scale
log_scaled:
    STORE X2, SB, SP
    ADDI SP, SP, 1
    ADDI A0, RV0, -1
    MOVE A1, RV1
    ADDI RV0, RV0, 1
    CALL num_div
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    MOVE A0, RV0
    MOVE A1, RV1
    CALL num_mul
    LI A0, log_coeff
    LI A1, 5
    CALL polynomial
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_mul
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    LI A1, 0
    LI RV0, 0
    LI RV1, 45426
    CALL num_mul
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_add
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

; exp(x) = 2^k * exp(r), 0 <= r < log(2).
math_exp:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T0, 10
    BLT T0, RV0, bounds
    BNE T0, RV0, exp_lower
    LI T0, 26032
    SLTU T0, T0, RV1
    BNE T0, R0, bounds
exp_lower:
    LI T0, -12
    BLT RV0, T0, exp_zero
    LI X2, 0
exp_reduce:
    BLT RV0, R0, exp_inc
    BNE RV0, R0, exp_dec
    LI T0, 45426
    SLTU T0, RV1, T0
    BNE T0, R0, exp_poly
exp_dec:
    LI A0, -1
    LI A1, 20110
    CALL num_add
    ADDI X2, X2, 1
    BEQ R0, R0, exp_reduce
exp_inc:
    LI A0, 0
    LI A1, 45426
    CALL num_add
    ADDI X2, X2, -1
    BEQ R0, R0, exp_reduce
exp_poly:
    STORE X2, SB, SP
    ADDI SP, SP, 1
    LI A0, exp_coeff
    LI A1, 8
    CALL polynomial
    ADDI SP, SP, -1
    LOAD X2, SB, SP
exp_scale:
    BEQ X2, R0, exp_done
    BLT X2, R0, exp_half
    MOVE A0, RV0
    MOVE A1, RV1
    CALL num_add
    BLT RV0, R0, bounds
    ADDI X2, X2, -1
    BEQ R0, R0, exp_scale
exp_half:
    CALL half_positive
    ADDI X2, X2, 1
    BEQ R0, R0, exp_scale
exp_zero:
    LI RV0, 0
    LI RV1, 0
exp_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

; arctan on |x| <= tan(pi/8), after reciprocal and pi/4 reductions.
math_atn:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI X2, 0
    BGE RV0, R0, atan_abs
    CALL negate
    LI X2, 1
atan_abs:
    STORE X2, SB, SP
    ADDI SP, SP, 1
    LI X2, 0
    BEQ RV0, R0, atan_unit
    LI A0, 1
    LI A1, 0
    CALL num_div
    LI X2, 1
atan_unit:
    STORE X2, SB, SP
    ADDI SP, SP, 1
    LI X2, 0
    BNE RV0, R0, atan_shift
    LI T0, 27146
    SLTU T0, T0, RV1
    BEQ T0, R0, atan_small
atan_shift:
    ADDI A0, RV0, -1
    MOVE A1, RV1
    ADDI RV0, RV0, 1
    CALL num_div
    LI X2, 1
atan_small:
    STORE X2, SB, SP
    ADDI SP, SP, 1
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    STORE RV1, SB, SP
    ADDI SP, SP, 1
    MOVE A0, RV0
    MOVE A1, RV1
    CALL num_mul
    LI A0, atan_coeff
    LI A1, 6
    CALL polynomial
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL num_mul
    ADDI SP, SP, -1
    LOAD X2, SB, SP
    BEQ X2, R0, atan_unshifted
    LI A0, 0
    LI A1, 51472
    CALL num_add
atan_unshifted:
    ADDI SP, SP, -1
    LOAD X2, SB, SP
    BEQ X2, R0, atan_signed
    LI A0, 1
    LI A1, 37403
    CALL num_sub
atan_signed:
    ADDI SP, SP, -1
    LOAD X2, SB, SP
    BEQ X2, R0, atan_done
    CALL negate
atan_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
.data
math_hi:
    .space 1
math_lo:
    .space 1
; Four big-endian octets per Q16.16 coefficient, highest power first.
sin_coeff:
.word 255,255,255,243
.word 0,0,2,34
.word 255,255,213,85
.word 0,1,0,0
; Four big-endian octets per Q16.16 coefficient, highest power first.
atan_coeff:
.word 255,255,232,186
.word 0,0,28,114
.word 255,255,219,110
.word 0,0,51,51
.word 255,255,170,171
.word 0,1,0,0
; Four big-endian octets per Q16.16 coefficient, highest power first.
exp_coeff:
.word 0,0,0,13
.word 0,0,0,91
.word 0,0,2,34
.word 0,0,10,171
.word 0,0,42,171
.word 0,0,128,0
.word 0,1,0,0
.word 0,1,0,0
; Four big-endian octets per Q16.16 coefficient, highest power first.
log_coeff:
.word 0,0,56,228
.word 0,0,73,37
.word 0,0,102,102
.word 0,0,170,171
.word 0,2,0,0
