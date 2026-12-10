; rOS file and command-tail ABI, in 16-bit cells (sdk/files.h, arguments.h).
; request: op/cwd/replace/count at 0..3, src at 4, cluster at 534,
; 32-bit file offset at 537 and transfer buffer at 539. One staged writer.
.code
dos_start:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI A0, 14
    LI A1, info
    CALL service
    BLT RV0, R0, disk_error
    LI T0, info
    ADDI T0, T0, 1
    LI T1, request
    ADDI T1, T1, 4
    CALL copy_name
    LI A0, 1
    CALL file_service
    BLT RV0, R0, disk_error
    LI T0, request
    ADDI T0, T0, 534
    LOAD T1, GP, T0
    LI T0, request
    ADDI T0, T0, 1
    STORE T1, GP, T0
    LI A1, info
    LI A0, 32
    CALL service
    BLT RV0, R0, disk_error
    LI T0, info
    ADDI T0, T0, 1
    LOAD T1, GP, T0
    BEQ T1, R0, dos_noarg
    LI T2, 1
    LI T7, batch
    STORE T2, GP, T7
    ADDI T1, T1, -1
    LI T7, script_args
    STORE T1, GP, T7
    LI T0, info
    ADDI T0, T0, 258
    LI T1, request
    ADDI T1, T1, 4
    CALL copy_name
    CALL load_file
dos_noarg:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
copy_name:
    LOAD T2, GP, T0
    STORE T2, GP, T1
    ADDI T0, T0, 1
    ADDI T1, T1, 1
    BNE T2, R0, copy_name
    RET
file_service:
    LI A1, request
service:
    STORE A0, GP, A1
    MOVE A2, GP
    LI A0, 96
    BEQ R0, R0, ros_int21
; LOAD and SAVE accept plain paths or double-quoted paths.
filename:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL spaces
    LI T0, 34
    LI T3, 0
    BNE RV0, T0, filename_start
    LI T3, 1
    ADDI S0, S0, 1
filename_start:
    LI T2, request
    ADDI T2, T2, 4
    LI T4, 0
filename_loop:
    LOAD T0, S1, S0
    BEQ T0, R0, filename_eol
    LI T1, 34
    BEQ T0, T1, filename_quote
    BNE T3, R0, filename_char
    LI T1, 32
    BEQ T0, T1, filename_end
filename_char:
    STORE T0, GP, T2
    ADDI T2, T2, 1
    ADDI T4, T4, 1
    ADDI S0, S0, 1
    BEQ R0, R0, filename_loop
filename_quote:
    BEQ T3, R0, syntax
    ADDI S0, S0, 1
    BEQ R0, R0, filename_end
filename_eol:
    BNE T3, R0, syntax
filename_end:
    BEQ T4, R0, syntax
    STORE R0, GP, T2
    CALL spaces
    BNE RV0, R0, syntax
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
; Read the new program into the other bank. On error the old one survives.
load_file:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI A0, 1
    CALL file_service
    BLT RV0, R0, disk_error
    LI T0, request
    ADDI T0, T0, 533
    LOAD T1, GP, T0
    ANDI T1, T1, 16
    BNE T1, R0, disk_error
    LI T7, old_bank
    STORE S2, GP, T7
    XORI S2, S2, 1
    STORE R0, S2, R0
    LI T0, request
    ADDI T0, T0, 537
    STORE R0, GP, T0
    ADDI T0, T0, 1
    STORE R0, GP, T0
    LI T7, line_used
    STORE R0, GP, T7
load_chunk:
    LI T0, request
    ADDI T0, T0, 3
    LI T1, 512
    STORE T1, GP, T0
    LI A0, 4
    CALL file_service
    BLT RV0, R0, disk_error
    BEQ RV0, R0, load_eof
    LI T0, request
    ADDI T0, T0, 537
    LOAD T1, GP, T0
    ADD T2, T1, RV0
    STORE T2, GP, T0
    SLTU T1, T2, T1
    BNE T1, R0, overflow
    LI X0, request
    ADDI X0, X0, 539
    ADD X1, X0, RV0
load_byte:
    LOAD T0, GP, X0
    ADDI X0, X0, 1
    LI T1, 10
    BEQ T0, T1, load_line
    LI T1, 13
    BEQ T0, T1, load_line
    BEQ T0, R0, syntax
    LI T7, line_used
    LOAD T2, GP, T7
    LI T1, 254
    BGE T2, T1, overflow
    LI T1, file_line
    ADD T1, T1, T2
    STORE T0, GP, T1
    ADDI T2, T2, 1
    LI T7, line_used
    STORE T2, GP, T7
    BEQ R0, R0, load_more
load_line:
    STORE X0, SB, SP
    ADDI SP, SP, 1
    STORE X1, SB, SP
    ADDI SP, SP, 1
    CALL insert_file_line
    ADDI SP, SP, -1
    LOAD X1, SB, SP
    ADDI SP, SP, -1
    LOAD X0, SB, SP
load_more:
    BNE X0, X1, load_byte
    BEQ R0, R0, load_chunk
load_eof:
    CALL insert_file_line
    LI T7, old_bank
    STORE R0, GP, T7
    CALL clear_vars
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
insert_file_line:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T7, line_used
    LOAD T2, GP, T7
    LI S0, file_line
    MOVE S1, GP
    ADD T1, S0, T2
    STORE R0, GP, T1
    LI T7, line_used
    STORE R0, GP, T7
    CALL spaces
    BEQ RV0, R0, file_blank
    CALL edit_line
file_blank:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
save_file:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T0, request
    ADDI T0, T0, 2
    LI T1, 1
    STORE T1, GP, T0
    LI A0, 10
    CALL file_service
    BLT RV0, R0, disk_error
    LI T0, 1
    LI T7, writing
    STORE T0, GP, T7
    LI T7, write_count
    STORE R0, GP, T7
    CALL list_all
    CALL flush_file
    LI A0, 12
    CALL file_service
    LI T7, writing
    STORE R0, GP, T7
    BLT RV0, R0, disk_error
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
file_byte:
    LI T7, write_count
    LOAD T0, GP, T7
    LI T1, request
    ADDI T1, T1, 539
    ADD T1, T1, T0
    STORE A1, GP, T1
    ADDI T0, T0, 1
    LI T7, write_count
    STORE T0, GP, T7
    LI T1, 512
    BEQ T0, T1, flush_file
    RET
flush_file:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T7, write_count
    LOAD T1, GP, T7
    BEQ T1, R0, flush_done
    LI T0, request
    ADDI T0, T0, 3
    STORE T1, GP, T0
    LI A0, 11
    CALL file_service
    BLT RV0, R0, disk_error
    LI T7, write_count
    STORE R0, GP, T7
flush_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
; FILES [path$], MKDIR path$, COPY source$, target$. Relative paths use cwd.
; These enter through statement's stack frame and finish at stmt_done.
do_files:
    CALL at_end
    BEQ RV0, R0, files_path
    LI T0, request
    ADDI T0, T0, 4
    STORE R0, GP, T0
    BEQ R0, R0, files_first
files_path:
    CALL source_path
files_first:
    LI A0, 2
files_next:
    CALL file_service
    BLT RV0, R0, disk_error
    BEQ RV0, R0, stmt_done
    LI A0, request
    ADDI A0, A0, 520
    CALL say
    LI T0, request
    ADDI T0, T0, 533
    LOAD T0, GP, T0
    ANDI T0, T0, 16
    BEQ T0, R0, files_eol
    LI A0, disk_text_1
    CALL say
files_eol:
    CALL newline
    LI A0, 3
    BEQ R0, R0, files_next
do_mkdir:
    CALL source_path
    LI A0, 7
    BEQ R0, R0, disk_mutate
do_copy:
    CALL source_path
    LI A0, 44
    CALL require
    CALL string_expr
    LI T1, request
    ADDI T1, T1, 260
    CALL path_copy
    LI T1, request
    ADDI T1, T1, 2
    STORE R0, GP, T1
    LI A0, 5
disk_mutate:
    STORE A0, SB, SP
    ADDI SP, SP, 1
    CALL at_end
    BEQ RV0, R0, syntax
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL file_service
    BLT RV0, R0, disk_error
    BEQ R0, R0, stmt_done
source_path:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL string_expr
    LI T1, request
    ADDI T1, T1, 4
    CALL path_copy
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
path_copy:
    LI T2, 37
    LOAD T3, T2, RV0
    BEQ T3, R0, syntax
path_char:
    LOAD T3, T2, RV0
    STORE T3, GP, T1
    ADDI T1, T1, 1
    ADDI RV0, RV0, 1
    BNE T3, R0, path_char
    RET
disk_error:
    LI A0, err_disk
    BEQ R0, R0, fail
.data
request:
    .space 1051
info:
    .space 1100
old_bank:
    .space 1
writing:
    .space 1
write_count:
    .space 1
file_line:
    .space 256
line_used:
    .space 1
err_disk:
    .word 70,105,108,101,32,101,114,114,111,114,0
script_args:
    .space 1

.data
; NUL-terminated ASCII for the console and keyword table.
; '/'
disk_text_1:
    .word 47,0
