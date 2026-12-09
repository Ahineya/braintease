; Riplix16 resident monitor. Entire UI is drawn by the guest into TEXT40 VRAM.
; Bank size 1000 hex. I0 = resident, I1 = workbench. D0 = devices/VRAM/text,
; D2 = visitor RAM, D3:0..3 = monitor state across GO. No runtime or stack.
; S0/S1/S2 = selected space ('I'/'D'), bank, offset. S3 = next history row.
; A1 is the screen write pointer. T6 = edit cursor, T7 = parse pointer.
.code
_start:
    LI T0, 6
    LI T1, 2
    STORE T1, R0, T0
    LI T0, 8
    LI T1, 3
    STORE T1, R0, T0
    LI S0, 73
    LI S1, 1
    LI S2, 0
    LI S3, 192

    ; Copy real instructions into the work bank. A RET at its last address
    ; lets a visitor run through unused NOPs and still get the prompt back.
    LI T0, demo_start
    LI T1, demo_end
    LI T2, 0
seed_demo:
    LOADC R0, R0, T0
    STORC R0, S1, T2
    ADDI T0, T0, 1
    ADDI T2, T2, 1
    BNE T0, T1, seed_demo
    LI T2, 0x0FFF
    STORC R0, S1, T2

    LI A1, 32
    LI A0, %data_offset(title)
    CALL puts
    ; Reverse-video title strip. TEXT40 attributes live in the high byte.
    LI T0, 32
    LI T2, 72
title_strip:
    LOAD T1, R0, T0
    ANDI T1, T1, 255
    ORI T1, T1, 0xB000
    STORE T1, R0, T0
    INC T0
    BNE T0, T2, title_strip
    LI A1, 112
    LI A0, %data_offset(output_label)
    CALL puts
    LI A1, 992
    LI A0, %data_offset(footer)
    CALL puts
    LI A0, %data_offset(welcome)
    CALL history_text
    LI A0, %data_offset(try_run)
    CALL history_text
    JAL R0, 0, show_cell

demo_start:
    LI T0, 21
    ADD T1, T0, T0
    LI T2, 2
    STORE T1, T2, R0
    ORI T1, T1, 0x0B00
    LI T2, 0x0080
    STORE T1, R0, T2
    RET
demo_end:

prompt:
    LI A1, 952
    CALL clear_row
    LI T0, 0x0B3E
    LI T6, 952
    STORE T0, R0, T6
    ADDI T6, T6, 2
cursor:
    LI T0, 0xB020
    STORE T0, R0, T6
    LI T0, 9
    LI T1, 1
    STORE T1, R0, T0
read_key:
    LI T0, 3
    LOAD T1, R0, T0
    BNE T1, R0, got_key
    ; Synchronous HOST_IDLE keeps the Air cool while the prompt waits.
    LI T0, 27
    STORE R0, R0, T0
    LI T1, %data_offset(idle_packet)
    ADDI T0, T0, 1
    STORE T1, R0, T0
    LI T1, 10
    ADDI T0, T0, 1
    STORE T1, R0, T0
    JAL R0, 0, read_key
got_key:
    LI T0, 2
    LOAD T1, R0, T0
    LI T0, 13
    BEQ T1, T0, submit
    LI T0, 10
    BEQ T1, T0, submit
    LI T0, 8
    BEQ T1, T0, backspace
    LI T0, 127
    BEQ T1, T0, backspace
    LI T0, 27
    BEQ T1, T0, prompt
    LI T0, 32
    BLT T1, T0, read_key
    LI T0, 127
    BGE T1, T0, read_key
    LI T0, 991
    BGE T6, T0, read_key
    LI T0, 97
    BLT T1, T0, echo
    LI T0, 123
    BGE T1, T0, echo
    ADDI T1, T1, -32
echo:
    ORI T1, T1, 0x0B00
    STORE T1, R0, T6
    ADDI T6, T6, 1
    JAL R0, 0, cursor
backspace:
    LI T0, 954
    BEQ T6, T0, read_key
    STORE R0, R0, T6
    ADDI T6, T6, -1
    JAL R0, 0, cursor
submit:
    STORE R0, R0, T6
    LI T7, 954
    CALL skip_spaces
    BEQ RV0, R0, advance
    ; Keep entered commands visible together with their replies.
    CALL open_line
    LI T0, 952
copy_input:
    LOAD T1, R0, T0
    STORE T1, R0, A1
    ADDI A1, A1, 1
    ADDI T0, T0, 1
    BLT T0, T6, copy_input
    LOAD T0, R0, T7
    ANDI T0, T0, 255
    ADDI T7, T7, 1
    LI T1, 63
    BEQ T0, T1, help
    LI T1, 73
    BEQ T0, T1, select_i
    LI T1, 68
    BEQ T0, T1, select_d
    LI T1, 78
    BEQ T0, T1, next_command
    LI T1, 87
    BEQ T0, T1, deposit
    LI T1, 71
    BEQ T0, T1, go
    LI T1, 81
    BEQ T0, T1, quit
syntax:
    LI A0, %data_offset(bad_input)
    JAL R0, 0, message
bad_address:
    LI A0, %data_offset(range_error)
message:
    CALL history_text
    JAL R0, 0, prompt
help:
    CALL end_line
    LI A0, %data_offset(help_i)
    CALL history_text
    LI A0, %data_offset(help_d)
    CALL history_text
    LI A0, %data_offset(help_w)
    CALL history_text
    LI A0, %data_offset(help_g)
    CALL history_text
    LI A0, %data_offset(help_patch)
    CALL history_text
    LI A0, %data_offset(help_value)
    JAL R0, 0, message
next_command:
    CALL end_line
advance:
    LI T0, 0xFFF
    BEQ S2, T0, bad_address
    ADDI S2, S2, 1
    JAL R0, 0, show_cell
select_i:
    LI A2, 73
    JAL R0, 0, select_address
select_d:
    LI A2, 68
select_address:
    LI A3, 0
    JAL R0, 0, address
go:
    LI A2, 73
    LI A3, 1
address:
    ; Parse into candidates, so malformed input never changes the selection.
    MOVE T4, S1
    MOVE T5, S2
    BEQ A2, S0, address_args
    LI T4, 1
    LI T5, 0
    LI T0, 73
    BEQ A2, T0, address_args
    LI T4, 2
address_args:
    CALL skip_spaces
    BEQ RV0, R0, select_valid
    CALL hex_number
    MOVE T5, RV0
    LOAD T0, R0, T7
    ANDI T0, T0, 255
    LI T1, 58
    BNE T0, T1, address_end
    MOVE T4, T5
    ADDI T7, T7, 1
    CALL hex_number
    MOVE T5, RV0
address_end:
    CALL end_line
select_valid:
    LI T0, 0x1000
    SLTU T0, T5, T0
    BEQ T0, R0, bad_address
    LI T1, 73
    LI T0, 4
    BNE A2, T1, check_bank
    LI T0, 2
check_bank:
    SLTU T0, T4, T0
    BEQ T0, R0, bad_address
    MOVE S0, A2
    MOVE S1, T4
    MOVE S2, T5
    BEQ A3, R0, show_cell
    ; Preserve the monitor's selection even if guest code uses S0..S3.
    LI T0, 3
    LI T1, 0
    STORE S0, T0, T1
    INC T1
    STORE S1, T0, T1
    INC T1
    STORE S2, T0, T1
    INC T1
    STORE S3, T0, T1
    JALR RA, S1, S2
    LI T0, 3
    LI T1, 0
    LOAD S0, T0, T1
    INC T1
    LOAD S1, T0, T1
    INC T1
    LOAD S2, T0, T1
    INC T1
    LOAD S3, T0, T1
    LI T0, 6
    LI T1, 2
    STORE T1, R0, T0
    LI T0, 8
    LI T1, 1
    STORE T1, R0, T0
    LI A0, %data_offset(returned)
    JAL R0, 0, message

deposit:
    CALL hex_number
    MOVE X0, RV0
    LI T0, 73
    BEQ S0, T0, deposit_code
    CALL end_line
    STORE X0, S1, S2
    JAL R0, 0, show_cell
deposit_code:
    LI T0, 256
    SLTU T0, X0, T0
    BEQ T0, R0, syntax
    CALL hex_number
    MOVE X1, RV0
    CALL hex_number
    MOVE X2, RV0
    CALL hex_number
    MOVE X3, RV0
    CALL end_line
    STORC R0, S1, S2
show_cell:
    CALL open_line
    ORI T0, S0, 0x0B00
    STORE T0, R0, A1
    ADDI A1, A1, 2
    ADDI T0, S1, 48
    ORI T0, T0, 0x0B00
    STORE T0, R0, A1
    INC A1
    LI T0, 0x0B3A
    STORE T0, R0, A1
    INC A1
    MOVE A0, S2
    CALL print_hex
    ADDI A1, A1, 2
    LI T0, 73
    BEQ S0, T0, show_code
    LOAD A0, S1, S2
    MOVE T4, A0
    CALL print_hex
    LI T0, 32
    BLT T4, T0, prompt
    LI T0, 127
    BGE T4, T0, prompt
    ORI T4, T4, 0x0B00
    INC A1
    STORE T4, R0, A1
    JAL R0, 0, prompt
show_code:
    LOADC R0, S1, S2
    MOVE A0, X0
    CALL print_hex
    INC A1
    MOVE A0, X1
    CALL print_hex
    INC A1
    MOVE A0, X2
    CALL print_hex
    INC A1
    MOVE A0, X3
    CALL print_hex
    CALL open_line
    ADDI A1, A1, 10
    ; Eight-character mnemonic records: name, a space, padding as needed.
    LI T0, 0x42
    BEQ X0, T0, show_nop
    LI T0, 0x27
    BGE X0, T0, show_unknown
    LI A0, %data_offset(op_names)
    SLLI T0, X0, 3
    ADD A0, A0, T0
    CALL put_token
    ; Operand formats: 0=none, 1=R/R/R, 2=R/R/imm, 3=R/imm, 4=R/imm/imm.
    LI T0, %data_offset(op_formats)
    ADD T0, T0, X0
    LOAD T4, R0, T0
    LI T0, 48
    BEQ T4, T0, prompt
    INC A1
    MOVE A0, X1
    CALL reg_name
    INC A1
    LI T0, 51
    BEQ T4, T0, second_immediate
    LI T0, 52
    BEQ T4, T0, far_jump
    MOVE A0, X2
    CALL reg_name
    INC A1
    LI T0, 50
    BEQ T4, T0, last_immediate
    MOVE A0, X3
    CALL reg_name
    JAL R0, 0, prompt
second_immediate:
    MOVE A0, X2
    CALL print_hex
    JAL R0, 0, prompt
far_jump:
    MOVE A0, X2
    CALL print_hex
    INC A1
last_immediate:
    MOVE A0, X3
    CALL print_hex
    JAL R0, 0, prompt
show_nop:
    LI A0, %data_offset(nop_name)
    CALL puts
    JAL R0, 0, prompt
show_unknown:
    LI A0, %data_offset(unknown_name)
    CALL puts
    JAL R0, 0, prompt
quit:
    CALL end_line
    LI T0, 6
    STORE R0, R0, T0
    HALT

; Parsing routines. Return an unsigned 16-bit value in RV0. Each routine
; either succeeds or abandons the whole line before a deposit can execute.
skip_spaces:
    LOAD RV0, R0, T7
    ANDI RV0, RV0, 255
    LI T0, 32
    BNE RV0, T0, spaces_done
    INC T7
    JAL R0, 0, skip_spaces
spaces_done:
    RET
end_line:
    MOVE T3, RA
    CALL skip_spaces
    BNE RV0, R0, syntax
    JALR R0, R0, T3
hex_number:
    MOVE T3, RA
    CALL skip_spaces
    LI RV0, 0
    LI T2, 0
hex_digit:
    LOAD T0, R0, T7
    ANDI T0, T0, 255
    LI T1, 48
    BLT T0, T1, hex_end
    LI T1, 58
    BLT T0, T1, digit_09
    LI T1, 65
    BLT T0, T1, hex_end
    LI T1, 71
    BGE T0, T1, hex_end
    ADDI T0, T0, -55
    JAL R0, 0, append_digit
digit_09:
    ADDI T0, T0, -48
append_digit:
    LI T1, 4
    BEQ T2, T1, syntax
    SLLI RV0, RV0, 4
    OR RV0, RV0, T0
    INC T2
    INC T7
    JAL R0, 0, hex_digit
hex_end:
    BEQ T2, R0, syntax
    JALR R0, R0, T3

; Screen routines. A0 = number or data address, A1 = VRAM destination.
; Lightweight helpers clobber T0..T2. All resident code fits in code bank 0.
print_hex:
    LI T1, 12
hex_out:
    SRL T0, A0, T1
    ANDI T0, T0, 15
    LI T2, 10
    BLT T0, T2, hex_ascii
    ADDI T0, T0, 7
hex_ascii:
    ADDI T0, T0, 48
    ORI T0, T0, 0x0B00
    STORE T0, R0, A1
    INC A1
    ADDI T1, T1, -4
    BGE T1, R0, hex_out
    RET
reg_name:
    LI T0, 32
    SLTU T0, A0, T0
    BEQ T0, R0, print_hex
    SLLI T0, A0, 2
    LI A0, %data_offset(reg_names)
    ADD A0, A0, T0
put_token:
    LI T2, 32
    JAL R0, 0, string_start
puts:
    LI T2, 0
string_start:
    MOVE T0, A0
string_loop:
    LOAD T1, R0, T0
    BEQ T1, T2, string_done
    ORI T1, T1, 0x0B00
    STORE T1, R0, A1
    INC A1
    INC T0
    JAL R0, 0, string_loop
string_done:
    RET
clear_row:
    MOVE T0, A1
    ADDI T1, T0, 40
clear_loop:
    STORE R0, R0, T0
    INC T0
    BNE T0, T1, clear_loop
    RET
history_text:
    MOVE T3, RA
    CALL open_line
    CALL puts
    JALR R0, R0, T3
open_line:
    LI T0, 912
    BLT S3, T0, row_free
    LI T0, 192
    LI T1, 232
scroll:
    LOAD T2, R0, T1
    STORE T2, R0, T0
    INC T0
    INC T1
    BLT T1, S3, scroll
    ADDI S3, S3, -40
row_free:
    MOVE A1, S3
    ADDI S3, S3, 40
    JAL R0, 0, clear_row

.data
title:          .asciiz "RIPLIX16  /  RESIDENT MONITOR"
output_label:   .asciiz "Program output:"
footer:         .asciiz "? Help     Enter Next     Q Quit"
welcome:        .asciiz "21 + 21 is loaded at I 1:0000."
try_run:        .asciiz "G 1:0 runs it. D 2:0 shows the sum."
bad_input:      .asciiz "Syntax? Type ? for commands."
range_error:    .asciiz "I banks 0-1, D 0-3. Offset 0000-0FFF."
returned:       .asciiz "Returned to monitor."
help_i:         .asciiz "I [bank:addr]   Inspect instruction"
help_d:         .asciiz "D [bank:addr]   Inspect data"
help_w:         .asciiz "W word (data) / W op a b c (code)"
help_g:         .asciiz "G [bank:addr]   Call code (RET returns)"
help_patch:     .asciiz "Try I 1:0 then W 000E 000F 0021 0000"
help_value:     .asciiz "G 1:0 prints B. All numbers are hex."
nop_name:       .asciiz "NOP"
unknown_name:   .asciiz "Unknown opcode"
idle_packet:    .byte 1, 4, 8, 0
reg_names:
    .string "R0  PC  PCB RA  RAB RV0 RV1 A0  A1  A2  A3  X0  X1  X2  X3  "
    .string "T0  T1  T2  T3  T4  T5  T6  T7  S0  S1  S2  S3  SC  SB  SP  FP  GP  "
op_names:
    .string "HALT    ADD     SUB     AND     OR      XOR     SLL     SRL     "
    .string "SLT     SLTU    ADDI    ANDI    ORI     XORI    LI      SLLI    "
    .string "SRLI    LOAD    STORE   JAL     JALR    BEQ     BNE     BLT     "
    .string "BGE     BRK     MUL     DIV     MOD     MULI    DIVI    MODI    "
    .string "LOADC   STORC   IRET    CSRR    CSRW    SYSCALL ENTERU  "
op_formats:
    .string "01111111"
    .string "11222232"
    .string "21141222"
    .string "20111222"
    .string "1103301"
