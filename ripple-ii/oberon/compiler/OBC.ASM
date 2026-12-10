; Ripple II Oberon bootstrap. OBC file.MOD publishes a sibling file.ASM.
; GP is the application data bank. S0..S3 belong to the lexer.
; rOS file request offsets follow sdk/files.h. Each transfer holds 512 octets.
.code
start:
    LI A0, 14                  ; FS_CONTEXT_GET
    LI A1, os_context
    CALL os_request
    BLT RV0, R0, io_error
    LI A0, os_context
    ADDI A0, A0, 1
    LI A1, file_request
    ADDI A1, A1, 4
    CALL copy_text
    LI A0, 1                   ; stat cwd to get its FAT cluster
    CALL file_op
    BLT RV0, R0, io_error
    LI T0, file_request
    ADDI T1, T0, 534
    LOAD T1, GP, T1
    ADDI T0, T0, 1
    STORE T1, GP, T0
    LI A0, 32                  ; ROS_ARGS_GET
    LI A1, os_context
    CALL os_request
    BLT RV0, R0, io_error
    LI T0, os_context
    ADDI T0, T0, 1
    LOAD T0, GP, T0
    LI T1, 1
    BNE T0, T1, usage
    LI A0, os_context
    ADDI A0, A0, 258
    LI A1, file_request
    ADDI A1, A1, 4
    CALL copy_text
    ; Require .MOD, case-insensitive. Only the extension is ever replaced.
    LI T2, file_request
    ADDI T2, T2, 9
    SLTU T1, A1, T2
    BNE T1, R0, usage
    ADDI T0, A1, -4
    LOAD T1, GP, T0
    LI T2, 46
    BNE T1, T2, usage
    ADDI T0, T0, 1
    LI T7, extension
    STORE T0, GP, T7
    LOAD T1, GP, T0
    ORI T1, T1, 32
    LI T2, 109
    BNE T1, T2, usage
    ADDI T0, T0, 1
    LOAD T1, GP, T0
    ORI T1, T1, 32
    LI T2, 111
    BNE T1, T2, usage
    ADDI T0, T0, 1
    LOAD T1, GP, T0
    ORI T1, T1, 32
    LI T2, 100
    BNE T1, T2, usage
    CALL read_source
    LI T7, extension
    LOAD T0, GP, T7
    LI T1, 65
    STORE T1, GP, T0
    ADDI T0, T0, 1
    LI T1, 83
    STORE T1, GP, T0
    ADDI T0, T0, 1
    LI T1, 77
    STORE T1, GP, T0
    LI T0, file_request
    ADDI T0, T0, 2
    LI T1, 1
    STORE T1, GP, T0           ; replace on successful CLOSE
    LI A0, 10                  ; FS_CREATE
    CALL file_op
    BLT RV0, R0, io_error
    CALL lex_init
    CALL compile_module
    CALL flush_output
    LI A0, 12                  ; FS_CLOSE publishes output
    CALL file_op
    BLT RV0, R0, io_error
    LI A0, obc_str_1
    CALL console_text
    LI A0, file_request
    ADDI A0, A0, 4
    CALL console_text
    LI A0, obc_str_2
    CALL console_text
    LI A1, 0
    BEQ R0, R0, ob_exit
usage:
    LI A0, obc_str_3
    CALL console_text
    BEQ R0, R0, failed
io_error:
    LI A0, obc_str_4
    CALL console_text
    BEQ R0, R0, failed
compile_error:
    STORE A0, SB, SP
    ADDI SP, SP, 1
    LI A0, os_context
    ADDI A0, A0, 258
    CALL console_text
    LI A0, obc_str_5
    CALL console_text
    LI T7, source_line
    LOAD A0, GP, T7
    CALL console_uint
    LI A0, obc_str_6
    CALL console_text
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL console_text
    LI A0, obc_str_2
    CALL console_text
failed:
    LI A1, 1                   ; exiting discards the staged writer
ob_exit:
    LI A0, 76
    CALL ros_int21
    HALT

file_op:
    LI A1, file_request
os_request:
    STORE A0, GP, A1
    MOVE A2, GP
    LI A0, 96
    BEQ R0, R0, ros_int21

; Copy a terminated string. Return the address of the destination terminator.
copy_text:
    LOAD T0, GP, A0
    STORE T0, GP, A1
    BEQ T0, R0, copy_done
    ADDI A1, A1, 1
    ADDI A0, A0, 1
    BEQ R0, R0, copy_text
copy_done:
    RET
console_text:
    MOVE A1, A0
    MOVE A2, GP
    LI A0, 9
    BEQ R0, R0, ros_int21

console_uint:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T0, 10
    DIV T1, A0, T0
    MOD T2, A0, T0
    STORE T2, SB, SP
    ADDI SP, SP, 1
    BEQ T1, R0, decimal_last
    MOVE A0, T1
    CALL console_uint
decimal_last:
    ADDI SP, SP, -1
    LOAD A1, SB, SP
    ADDI A1, A1, 48
    LI A0, 2
    CALL ros_int21
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

read_source:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI S0, source
read_block:
    LI T0, file_request
    ADDI T0, T0, 3
    LI T1, 512
    STORE T1, GP, T0
    LI A0, 4                   ; FS_READ
    CALL file_op
    BLT RV0, R0, io_error
    BEQ RV0, R0, source_done
    LI T0, file_request
    ADDI T0, T0, 537
    LOAD T1, GP, T0
    ADD T1, T1, RV0
    LI T2, 8192
    SLTU T2, T2, T1
    BNE T2, R0, source_large
    STORE T1, GP, T0
    ADDI T0, T0, 2
    ADD T1, T0, RV0
read_byte:
    LOAD T2, GP, T0
    BEQ T2, R0, source_nul
    STORE T2, GP, S0
    ADDI S0, S0, 1
    ADDI T0, T0, 1
    BNE T0, T1, read_byte
    BEQ R0, R0, read_block
source_done:
    STORE R0, GP, S0
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
source_large:
    LI A0, obc_str_7
    CALL console_text
    BEQ R0, R0, failed
source_nul:
    LI A0, obc_str_8
    CALL console_text
    BEQ R0, R0, failed

; A0 points to an assembly fragment. Coalesce FS_WRITE calls.
emit_text:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE S0, SB, SP
    ADDI SP, SP, 1
    MOVE S0, A0
emit_char:
    LOAD T0, GP, S0
    BEQ T0, R0, emit_done
    LI T7, output_used
    LOAD T1, GP, T7
    LI T2, file_request
    ADDI T2, T2, 539
    ADD T2, T2, T1
    STORE T0, GP, T2
    ADDI T1, T1, 1
    LI T7, output_used
    STORE T1, GP, T7
    ADDI S0, S0, 1
    LI T2, 512
    BNE T1, T2, emit_char
    CALL flush_output
    BEQ R0, R0, emit_char
emit_done:
    ADDI SP, SP, -1
    LOAD S0, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
flush_output:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T7, output_used
    LOAD T0, GP, T7
    BEQ T0, R0, flush_done
    LI T1, file_request
    ADDI T1, T1, 3
    STORE T0, GP, T1
    LI A0, 11                  ; FS_WRITE
    CALL file_op
    BLT RV0, R0, io_error
    LI T7, output_used
    STORE R0, GP, T7
flush_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

.data
file_request:
    .space 1051
os_context:
    .space 1090
extension:
    .space 1
output_used:
    .space 1
source:
    .space 8193

.data
; NUL-terminated text in guest cells.
; "OBC wrote "
obc_str_1:
    .word 79,66,67,32,119,114,111,116,101,32,0
; "\n"
obc_str_2:
    .word 10,0
; "Usage: OBC file.MOD\n"
obc_str_3:
    .word 85,115,97,103,101,58,32,79,66,67,32,102,105,108,101,46,77,79,68,10,0
; "OBC: file error\n"
obc_str_4:
    .word 79,66,67,58,32,102,105,108,101,32,101,114,114,111,114,10,0
; ":"
obc_str_5:
    .word 58,0
; ": "
obc_str_6:
    .word 58,32,0
; "OBC: source exceeds 8192 bytes\n"
obc_str_7:
    .word 79,66,67,58,32,115,111,117,114,99,101,32,101,120,99,101,101,100,115,32,56,49,57,50,32,98,121,116,101,115,10,0
; "OBC: NUL in source\n"
obc_str_8:
    .word 79,66,67,58,32,78,85,76,32,105,110,32,115,111,117,114,99,101,10,0
