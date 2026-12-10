.code
dos_start:
    RET
ros_int21:
    LI T0, 1
    BEQ A0, T0, console_read
    LI T0, 2
    BEQ A0, T0, console_char
    LI T0, 9
    BEQ A0, T0, console_string
    LI T0, 11
    BEQ A0, T0, console_break
    JAL R0, 0, monitor_return
console_char:
    STORE A1, R0, R0
    RET
console_string:
    LOAD T0, A2, A1
    BEQ T0, R0, console_done
    STORE T0, R0, R0
    INC A1
    JAL R0, 0, console_string
console_done:
    RET
console_read:
    LI T0, key_head
    LOAD T1, GP, T0
    LI T2, key_tail
    LOAD T2, GP, T2
    BEQ T1, T2, console_wait
    LI T2, key_buffer
    ADD T2, T2, T1
    LOAD RV0, GP, T2
    INC T1
    ANDI T1, T1, 255
    STORE T1, GP, T0
    RET
console_wait:
    LI T0, 3
    LOAD T1, R0, T0
    ANDI T1, T1, 1
    BEQ T1, R0, console_wait
    LI T0, 2
    LOAD RV0, R0, T0
    RET
console_break:
    LI RV0, 0
    LI T1, 3
    LOAD T2, R0, T1
    ANDI T2, T2, 1
    BEQ T2, R0, console_done
    LI T2, 2
    LOAD T2, R0, T2
    BEQ T2, T1, console_interrupted
    ; Keep type-ahead for INPUT while still polling for Ctrl+C.
    LI T0, key_tail
    LOAD T1, GP, T0
    ADDI T3, T1, 1
    ANDI T3, T3, 255
    LI T4, key_head
    LOAD T4, GP, T4
    BEQ T3, T4, console_done
    STORE T3, GP, T0
    LI T0, key_buffer
    ADD T0, T0, T1
    STORE T2, GP, T0
    RET
console_interrupted:
    LI T0, key_head
    STORE R0, GP, T0
    LI T0, key_tail
    STORE R0, GP, T0
    LI RV0, 1
    RET

filename:
    ; The recorder selects the physical file. Reject trailing arguments.
    MOVE T6, RA
    CALL spaces
    BNE RV0, R0, syntax
    JALR R0, PCB, T6
do_files:
do_copy:
do_mkdir:
do_exec:
file_byte:
file_service:
    LI A0, dos_unavailable
    JAL R0, 0, fail

; Source cassette: two signature words, line count, then repeated
; (line number, length, packed ASCII little-endian). No interpreter pointers.
save_file:
    LI X0, 0x8000
    LI T0, 0x4241
    STORE T0, S2, X0
    INC X0
    LI T0, 0x0131
    STORE T0, S2, X0
    INC X0
    LOAD X1, S2, R0
    STORE X1, S2, X0
    INC X0
    LI X2, 0
save_line:
    BEQ X2, X1, save_record
    INC X2
    SLLI X3, X2, 8
    LOAD T0, S2, X3
    STORE T0, S2, X0
    INC X0
    MOVE A0, X0
    INC X0
    LI A1, 0
save_pair:
    INC X3
    LOAD T0, S2, X3
    BEQ T0, R0, save_length
    INC A1
    INC X3
    LOAD T1, S2, X3
    SLLI T2, T1, 8
    OR T0, T0, T2
    STORE T0, S2, X0
    INC X0
    BEQ T1, R0, save_length
    INC A1
    JAL R0, 0, save_pair
save_length:
    STORE A1, S2, A0
    JAL R0, 0, save_line
save_record:
    LI T0, 3
    LI T1, 0x80
    LI T2, 1
    STORE T2, T0, T1
    INC T1
    STORE S2, T0, T1
    INC T1
    LI T2, 0x8000
    STORE T2, T0, T1
    INC T1
    SUB T2, X0, T2
    STORE T2, T0, T1
    LI T0, 3
    JALR RA, R0, T0
    LI A3, 0
    JAL R0, 0, transfer_done
load_file:
    CALL tape_load
    LI A3, 1
transfer_done:
    ; The tape driver uses all four saved registers. Both direct commands
    ; finish at READY (which resets the statement stack).
    LI S2, 2
    LI S3, 0
    LI T0, 3
    LI T1, 0x84
    LOAD T2, T0, T1
    BNE T2, R0, transfer_error
    BNE A3, R0, unpack
    JAL R0, 0, ready
transfer_error:
    LI A0, tape_empty
    LI T0, 11
    BEQ T2, T0, fail
    LI A0, tape_transport
    INC T0
    BEQ T2, T0, fail
    LI A0, tape_readonly
    INC T0
    BEQ T2, T0, fail
    LI A0, tape_eof
    INC T0
    BEQ T2, T0, fail
    LI A0, tape_wrong
    LI T0, 18
    BEQ T2, T0, fail
    LI A0, tape_damaged
    JAL R0, 0, fail

; Validate an entire listing before replacing the editable program.
unpack:
    LI A3, 0
unpack_pass:
    LI X0, 0x8000
    LI T0, 3
    LI T1, 0x83
    LOAD X1, T0, T1
    LI T1, 3
    SLTU T2, X1, T1
    BNE T2, R0, bad_listing
    ADD X1, X1, X0
    LOAD T0, S2, X0
    LI T1, 0x4241
    BNE T0, T1, bad_listing
    INC X0
    LOAD T0, S2, X0
    LI T1, 0x0131
    BNE T0, T1, bad_listing
    INC X0
    LOAD X2, S2, X0
    LI T1, 127
    SLTU T0, T1, X2
    BNE T0, R0, bad_listing
    INC X0
    LI X3, 0
    LI A2, 0
unpack_line:
    BEQ X2, X3, unpack_end
    ADDI T0, X0, 2
    SLTU T1, X1, T0
    BNE T1, R0, bad_listing
    LOAD T3, S2, X0
    INC X0
    LOAD T4, S2, X0
    INC X0
    LI T1, 63999
    SLTU T0, T1, T3
    BNE T0, R0, bad_listing
    BEQ X3, R0, unpack_number
    SLTU T0, A2, T3
    BEQ T0, R0, bad_listing
unpack_number:
    MOVE A2, T3
    INC X3
    SLLI A0, X3, 8
    BEQ A3, R0, unpack_size
    STORE T3, S2, A0
unpack_size:
    BEQ T4, R0, bad_listing
    LI T1, 254
    SLTU T0, T1, T4
    BNE T0, R0, bad_listing
    ADDI T0, T4, 1
    SRLI T0, T0, 1
    SUB T1, X1, X0
    SLTU T1, T1, T0
    BNE T1, R0, bad_listing
unpack_pair:
    LOAD T5, S2, X0
    INC X0
    ANDI T6, T5, 255
    JAL T7, 0, unpack_char
    SRLI T6, T5, 8
    BEQ T4, R0, unpack_odd
    JAL T7, 0, unpack_char
    BNE T4, R0, unpack_pair
    JAL R0, 0, unpack_zero
unpack_odd:
    BNE T6, R0, bad_listing
unpack_zero:
    INC A0
    BEQ A3, R0, unpack_line
    STORE R0, S2, A0
    JAL R0, 0, unpack_line
unpack_char:
    LI T1, 32
    SLTU T0, T6, T1
    BNE T0, R0, bad_listing
    LI T1, 127
    BEQ T6, T1, bad_listing
    INC A0
    BEQ A3, R0, unpack_next
    STORE T6, S2, A0
unpack_next:
    ADDI T4, T4, -1
    JALR R0, PCB, T7
unpack_end:
    BNE X0, X1, bad_listing
    BNE A3, R0, unpack_commit
    LI A3, 1
    JAL R0, 0, unpack_pass
unpack_commit:
    STORE X2, S2, R0
    CALL clear_vars
    JAL R0, 0, ready
bad_listing:
    LI A0, bad_source
    JAL R0, 0, fail

.data
key_head: .space 1
key_tail: .space 1
key_buffer: .space 256
info:
script_args: .space 1
old_bank: .space 1
writing: .space 1
exec_keyword: .asciiz "EXEC"
dos_unavailable: .asciiz "Requires Ripple II DOS"
tape_empty: .asciiz "Tape error: no cassette"
tape_transport: .asciiz "Tape error: arm Play for LOAD or Record for SAVE"
tape_readonly: .asciiz "Tape error: write-protected"
tape_eof: .asciiz "Tape error: end of recording"
tape_wrong: .asciiz "Tape error: expected a BASIC program cassette"
tape_damaged: .asciiz "Tape error: damaged recording"
bad_source: .asciiz "Invalid BASIC cassette"
