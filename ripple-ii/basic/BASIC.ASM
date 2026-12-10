; AhiBasic for Ripple II. Start here to change the greeting.
; S0:S1 = source offset:bank. S2 = program bank. S3 = current line index (0 direct).
; A0..A3 = arguments, RV0:RV1 = result, T0..T7 = scratch. The stack grows upwards.
; Program banks 34/35 hold a count at 0 and 239 sorted 256-cell records.
; Each record has a line number and up to 254 characters followed by zero.
.code
start:
    LI T7, entry_sp
    STORE SP, GP, T7
    LI S2, 34    ; layout: program_bank
    STORE R0, S2, R0
    LI S3, 0
    CALL clear_vars
    CALL dos_start
    LI T7, batch
    LOAD T0, GP, T7
    BNE T0, R0, run_first
    LI A0, basic_text_1
    CALL say
ready:
    LI T7, entry_sp
    LOAD SP, GP, T7
    LI S3, 0
    LI A0, basic_text_2
    CALL say
prompt:
    LI A0, input_buf
    CALL read_line
    LI S0, input_buf
    MOVE S1, GP
    CALL spaces
    BEQ RV0, R0, prompt
    CALL is_digit
    BEQ RV0, R0, direct
    CALL edit_line
    BEQ R0, R0, prompt
direct:
    CALL statement
    BEQ R0, R0, after_statement
run_first:
    CALL clear_vars
    LI S3, 0
next_line:
    ADDI S3, S3, 1
    LOAD T0, S2, R0
    SLTU T1, T0, S3
    BNE T1, R0, finished
    SLLI S0, S3, 8
    ADDI S0, S0, 1
    MOVE S1, S2
execute:
    LI T7, entry_sp
    LOAD SP, GP, T7
    BEQ S3, R0, exec_statement
    LI A0, 11
    CALL ros_int21
    BNE RV0, R0, break_error
exec_statement:
    CALL spaces
    BEQ RV0, R0, line_end
    CALL statement
after_statement:
    CALL spaces
    BEQ RV0, R0, line_end
    LI T0, 58
    BNE RV0, T0, syntax
    ADDI S0, S0, 1
    BEQ R0, R0, execute
line_end:
    BEQ S3, R0, ready
    BEQ R0, R0, next_line
finished:
    LI T7, batch
    LOAD T0, GP, T7
    BEQ T0, R0, ready
quit:
    LI A1, 0
dos_exit:
    LI A0, 76
    CALL ros_int21
    HALT
syntax:
    LI A0, err_syntax
    BEQ R0, R0, fail
bounds:
    LI A0, err_bounds
    BEQ R0, R0, fail
overflow:
    LI A0, err_full
    BEQ R0, R0, fail
missing:
    LI A0, err_line
fail:
    LI T7, entry_sp
    LOAD SP, GP, T7
    STORE A0, SB, SP
    ADDI SP, SP, 1
    LI T7, old_bank
    LOAD T0, GP, T7
    BEQ T0, R0, fail_writer
    MOVE S2, T0
    LI T7, old_bank
    STORE R0, GP, T7
fail_writer:
    LI T7, writing
    LOAD T0, GP, T7
    BEQ T0, R0, fail_report
    LI A0, 13
    CALL file_service
    LI T7, writing
    STORE R0, GP, T7
fail_report:
    LI A0, basic_text_3
    CALL say
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL say
    BEQ S3, R0, fail_end
    LI A0, basic_text_4
    CALL say
    SLLI T0, S3, 8
    LOAD A0, S2, T0
    CALL unsigned_out
fail_end:
    CALL newline
    LI T7, batch
    LOAD T0, GP, T7
    BEQ T0, R0, ready
    LI A1, 1
    BEQ R0, R0, dos_exit

; Read a console line into the caller's 256-cell buffer.
read_line:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE S0, SB, SP
    ADDI SP, SP, 1
    STORE S1, SB, SP
    ADDI SP, SP, 1
    MOVE S0, A0
    MOVE S1, A0
read_key:
    LI A0, 1
    CALL ros_int21
    LI T0, 65535
    BEQ RV0, T0, quit
    LI T0, 3
    BEQ RV0, T0, break_error
    LI T0, 10
    BEQ RV0, T0, read_done
    LI T0, 13
    BEQ RV0, T0, read_done
    LI T0, 8
    BEQ RV0, T0, read_back
    LI T0, 127
    BEQ RV0, T0, read_back
    LI T0, 32
    BLT RV0, T0, read_key
    SUB T0, S0, S1
    LI T1, 254
    BGE T0, T1, overflow
    STORE RV0, GP, S0
    ADDI S0, S0, 1
    MOVE A1, RV0
    LI A0, 2
    CALL ros_int21
    BEQ R0, R0, read_key
read_back:
    BEQ S0, S1, read_key
    ADDI S0, S0, -1
    LI A0, erase_char
    CALL say
    BEQ R0, R0, read_key
read_done:
    STORE R0, GP, S0
    CALL newline
    ADDI SP, SP, -1
    LOAD S1, SB, SP
    ADDI SP, SP, -1
    LOAD S0, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
break_error:
    LI A0, err_break
    BEQ R0, R0, fail
; A0 addresses a NUL-terminated string in GP.
say:
    MOVE A1, A0
    MOVE A2, GP
    LI A0, 9
    BEQ R0, R0, ros_int21
newline:
    LI A1, 10
put:
    LI T7, print_column
    LOAD T2, GP, T7
    ADDI T2, T2, 1
    LI T1, 10
    BNE A1, T1, put_column
    LI T2, 0
put_column:
    LI T7, print_column
    STORE T2, GP, T7
    LI A0, 2
    BEQ R0, R0, ros_int21

; The same decimal formatting routine feeds LIST, SAVE and PRINT.
unsigned_out:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T0, 10
    MOD T1, A0, T0
    DIV A0, A0, T0
    STORE T1, SB, SP
    ADDI SP, SP, 1
    BEQ A0, R0, digit_last
    CALL unsigned_out
digit_last:
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI A1, A1, 48
    CALL emit
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
emit:
    LI T7, writing
    LOAD T0, GP, T7
    BNE T0, R0, file_byte
    BEQ R0, R0, put

; Insert, replace or delete a numbered source line. S0:S1 is the input.
edit_line:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL line_number
    STORE RV0, SB, SP
    ADDI SP, SP, 1
    MOVE A0, RV0
    CALL find_line
    MOVE X0, RV0
    CALL spaces
    ADDI SP, SP, -1
    LOAD X1, SB, SP
    LOAD X2, S2, R0
    SLLI X3, X0, 8
    SLTU T0, X2, X0
    BNE T0, R0, edit_insert
    LOAD T0, S2, X3
    BNE T0, X1, edit_insert
    BEQ RV0, R0, edit_remove
    BEQ R0, R0, edit_copy
edit_insert:
    BEQ RV0, R0, edit_done
    LI T0, 239    ; layout: max_lines
    BGE X2, T0, overflow
    ADDI X2, X2, 1
    STORE X2, S2, R0
    SLLI T0, X2, 8
    ADDI T0, T0, 255
    ADDI T1, X3, 255
edit_shift_up:
    BEQ T0, T1, edit_copy
    ADDI T2, T0, -256
    LOAD T3, S2, T2
    STORE T3, S2, T0
    ADDI T0, T0, -1
    BEQ R0, R0, edit_shift_up
edit_copy:
    STORE X1, S2, X3
    ADDI X3, X3, 1
edit_chars:
    LOAD T0, S1, S0
    STORE T0, S2, X3
    ADDI S0, S0, 1
    ADDI X3, X3, 1
    BNE T0, R0, edit_chars
    BEQ R0, R0, edit_done
edit_remove:
    SLLI T0, X2, 8
    ADDI X2, X2, -1
    STORE X2, S2, R0
edit_shift_down:
    BEQ X3, T0, edit_done
    ADDI T1, X3, 256
    LOAD T2, S2, T1
    STORE T2, S2, X3
    ADDI X3, X3, 1
    BEQ R0, R0, edit_shift_down
edit_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
; Return index of the first line >= A0, or count+1.
find_line:
    LI RV0, 1
    LOAD T0, S2, R0
locate_loop:
    SLTU T1, T0, RV0
    BNE T1, R0, locate_done
    SLLI T1, RV0, 8
    LOAD T1, S2, T1
    SLTU T2, T1, A0
    BEQ T2, R0, locate_done
    ADDI RV0, RV0, 1
    BEQ R0, R0, locate_loop
locate_done:
    RET
list_all:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE S0, SB, SP
    ADDI SP, SP, 1
    STORE S1, SB, SP
    ADDI SP, SP, 1
    STORE S3, SB, SP
    ADDI SP, SP, 1
    LI S3, 1
list_line:
    LOAD T0, S2, R0
    SLTU T1, T0, S3
    BNE T1, R0, list_done
    SLLI S0, S3, 8
    LOAD A0, S2, S0
    CALL unsigned_out
    LI A1, 32
    CALL emit
list_chars:
    ADDI S0, S0, 1
    LOAD A1, S2, S0
    BEQ A1, R0, list_eol
    CALL emit
    BEQ R0, R0, list_chars
list_eol:
    LI A1, 10
    CALL emit
    ADDI S3, S3, 1
    BEQ R0, R0, list_line
list_done:
    ADDI SP, SP, -1
    LOAD S3, SB, SP
    ADDI SP, SP, -1
    LOAD S1, SB, SP
    ADDI SP, SP, -1
    LOAD S0, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
.data
print_column:
    .space 1
entry_sp:
    .space 1
batch:
    .space 1
input_buf:
    .space 256
err_syntax:
    .word 83,121,110,116,97,120,0
err_bounds:
    .word 83,117,98,115,99,114,105,112,116,32,111,114,32,118,97,108,117,101,32,111,117,116,32,111,102,32,114,97,110,103,101,0
err_full:
    .word 67,97,112,97,99,105,116,121,32,101,120,99,101,101,100,101,100,0
err_line:
    .word 85,110,107,110,111,119,110,32,108,105,110,101,0
err_break:
    .word 66,114,101,97,107,0
erase_char:
.word 8,32,8,0

.data
; NUL-terminated ASCII for the console and keyword table.
; 'AhiBasic / Ripple II\n'
basic_text_1:
    ; dos-begin
    .word 65,104,105,66,97,115,105,99,32,47,32,82,105,112,112,108,101,32,73,73,10,0
    ; dos-end
; 'READY\n'
basic_text_2:
    .word 82,69,65,68,89,10,0
; '?'
basic_text_3:
    .word 63,0
; ' in line '
basic_text_4:
    .word 32,105,110,32,108,105,110,101,32,0
