; Guest ABI for a single buffered DOS input stream. Path and argv characters
; are unsigned bytes. Read and Peek return -1 at EOF and -2 on a disk error.
; RosFile, RosContext and RosArguments layouts are in sdk/files.h, arguments.h.
.code
OB_Files_Args_F0:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI A0, 32                   ; ROS_ARGS_GET
    LI A1, files_args
    CALL files_request
    BLT RV0, R0, files_done
    LI T0, files_args
    ADDI T0, T0, 1
    LOAD RV0, GP, T0
files_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

; Select a one-based DOS argument. Return its length, or -1 if absent.
OB_Files_Arg_F1:
    LI T0, files_arg_size
    STORE R0, GP, T0
    LI T0, files_args
    ADDI T0, T0, 1
    LOAD T2, GP, T0
    LI RV0, -1
    BGE R0, A0, files_ret
    BLT T2, A0, files_ret
    ADDI T0, T0, 257
files_scan_arg:
    ADDI A0, A0, -1
    BEQ A0, R0, files_arg_start
files_skip_char:
    LOAD T1, GP, T0
    ADDI T0, T0, 1
    BNE T1, R0, files_skip_char
    BEQ R0, R0, files_scan_arg
files_arg_start:
    LI T1, files_arg_start_ptr
    STORE T0, GP, T1
    LI RV0, 0
files_arg_length:
    LOAD T1, GP, T0
    BEQ T1, R0, files_arg_done
    ADDI T0, T0, 1
    ADDI RV0, RV0, 1
    BEQ R0, R0, files_arg_length
files_arg_done:
    LI T0, files_arg_size
    STORE RV0, GP, T0
    RET
OB_Files_ArgByte_F1:
    LI T0, files_arg_size
    LOAD T0, GP, T0
    SLTU T0, A0, T0
    LI RV0, 0
    BEQ T0, R0, files_ret
    LI T0, files_arg_start_ptr
    LOAD T0, GP, T0
    ADD T0, T0, A0
    LOAD RV0, GP, T0
files_ret:
    RET

; Append a path character, or pass zero to start a new path.
OB_Files_Name_P1:
    LI T0, files_name_len
    LOAD T1, GP, T0
    BNE A0, R0, files_append
    STORE R0, GP, T0
    LI T0, files_name
    STORE R0, GP, T0
    RET
files_append:
    LI T2, 255
    BGE T1, T2, files_long_name
    LI T2, files_name
    ADD T2, T2, T1
    STORE A0, GP, T2
    ADDI T2, T2, 1
    STORE R0, GP, T2
    ADDI T1, T1, 1
    STORE T1, GP, T0
    RET
files_long_name:
    LI T1, 256
    STORE T1, GP, T0
    RET
OB_Files_Open_F0:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T0, files_name_len
    LOAD T0, GP, T0
    LI RV0, -2
    BEQ T0, R0, files_done
    LI T1, 256
    BGE T0, T1, files_done
    LI A0, 14                  ; FS_CONTEXT_GET
    LI A1, files_context
    CALL files_request
    BLT RV0, R0, files_done
    LI A0, files_context
    ADDI A0, A0, 1
    CALL files_path
    LI T0, files_req
    ADDI T0, T0, 1
    STORE R0, GP, T0
    LI A0, 1                   ; FS_STAT cwd
    LI A1, files_req
    CALL files_request
    BLT RV0, R0, files_done
    LI T0, files_req
    ADDI T1, T0, 534
    LOAD T1, GP, T1
    ADDI T0, T0, 1
    STORE T1, GP, T0
    LI A0, files_name
    CALL files_path
    LI A0, 1
    LI A1, files_req
    CALL files_request
    BLT RV0, R0, files_done
    CALL OB_Files_Rewind_P0
    LI RV0, 0
    BEQ R0, R0, files_done
files_path:
    LI T0, files_req
    ADDI T0, T0, 4
files_copy:
    LOAD T1, GP, A0
    STORE T1, GP, T0
    ADDI A0, A0, 1
    ADDI T0, T0, 1
    BNE T1, R0, files_copy
    RET
files_request:
    STORE A0, GP, A1
    MOVE A2, GP
    LI A0, 96
    BEQ R0, R0, ros_int21

OB_Files_Rewind_P0:
    LI T0, files_req
    ADDI T0, T0, 537            ; 32-bit byte offset of next block
    STORE R0, GP, T0
    ADDI T0, T0, 1
    STORE R0, GP, T0
    LI T0, files_pos
    STORE R0, GP, T0
    LI T0, files_count
    STORE R0, GP, T0
    RET
OB_Files_Peek_F0:
    LI T0, files_pos
    LOAD T1, GP, T0
    LI T0, files_count
    LOAD T2, GP, T0
    BLT T2, R0, files_at_end
    BLT T1, T2, files_cached
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI A1, files_req
    ADDI T0, A1, 3
    LI T1, 512
    STORE T1, GP, T0
    LI A0, 4                   ; FS_READ
    CALL files_request
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    LI T0, files_count
    BLT RV0, R0, files_io_error
    BEQ RV0, R0, files_eof
    STORE RV0, GP, T0
    LI T0, files_req
    ADDI T0, T0, 537
    LOAD T1, GP, T0
    ADD T2, T1, RV0
    STORE T2, GP, T0
    SLTU T2, T2, T1
    ADDI T0, T0, 1
    LOAD T1, GP, T0
    ADD T1, T1, T2
    STORE T1, GP, T0
    LI T1, 0
    LI T0, files_pos
    STORE T1, GP, T0
files_cached:
    LI T0, files_req
    ADDI T0, T0, 539
    ADD T0, T0, T1
    LOAD RV0, GP, T0
    RET
files_eof:
    LI T2, -1
    BEQ R0, R0, files_latch
files_io_error:
    LI T2, -2
files_latch:
    STORE T2, GP, T0
files_at_end:
    MOVE RV0, T2
    RET
OB_Files_Read_F0:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    CALL OB_Files_Peek_F0
    BLT RV0, R0, files_done
    LI T0, files_pos
    LOAD T1, GP, T0
    ADDI T1, T1, 1
    STORE T1, GP, T0
    BEQ R0, R0, files_done

.data
files_req:
    .space 1051
files_context:
    .space 1090
files_args:
    .space 514
files_name:
    .space 256
files_name_len:
    .space 1
files_arg_start_ptr:
    .space 1
files_arg_size:
    .space 1
files_count:
    .space 1
files_pos:
    .space 1
