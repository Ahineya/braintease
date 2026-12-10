; Riplix16 resident monitor. Assemble with tty.asm or text40.asm.
; S0/S1/S2 = selected space, bank, offset. S3 = TEXT40 history position.
; A1 = reply write pointer, T6 = edit cursor, T7 = parse pointer.
.code
; Fixed vectors used by the RVM front panel. All targets are in bank zero.
_start:
    JAL R0, 0, cold_start
    JAL R0, 0, stopped
    JAL R0, 0, warm_start
    JAL R0, 0, tape_save
    JAL R0, 0, tape_load
cold_start:
    LI S0, 73
    LI S1, 1
    LI S2, 0
    LI S3, 192

    ; Fill the work bank with NOPs by placing its single return sentinel.
    LI T0, return_sentinel
    LOADC R0, R0, T0
    LI T2, 0xF9FF
    STORC R0, S1, T2

    LI T7, 0
    JAL R0, 0, start_console
warm_start:
    LI S0, 73
    LI S1, 1
    LI S2, 0
    LI S3, 192
    LI T7, 1
start_console:
    CALL init_irq
    JAL R0, 0, display_init
display_init_done:
    BNE T7, R0, warm_message
    JAL R0, 0, show_cell

warm_message:
    LI A0, %data_offset(reset_text)
    CALL history_text
    JAL R0, 0, show_cell

; Set the vector before enabling both native IRQ sources. Hardware switches to
; D3:0040 on entry, and IRET restores the visitor's interrupted stack and PC.
init_irq:
    LI T0, 24
    STORE R0, R0, T0
    INC T0
    LI T1, default_irq
    STORE T1, R0, T0
    LI T1, 3
    CSRW T1, 5
    LI T0, 11
    LOAD T2, R0, T0
    LI T0, 64
    BEQ T2, R0, irq_stack_ready
    ; A STOP may suspend the default handler with its T0 still on the stack.
    INC T0
irq_stack_ready:
    CSRW T0, 6
    LI T0, 22
    STORE T1, R0, T0
    RET
default_irq:
    STORE T0, SB, SP
    LI T0, 23
    STORE T0, R0, T0
    LOAD T0, SB, SP
    IRET

terminal_selected:
    CALL display_return
    LI A0, %data_offset(title)
    CALL history_text
prompt:
    LI T6, %data_offset(command_buffer)
    STORE R0, R0, T6
    JAL R0, 0, display_prompt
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
    BEQ T1, T0, display_submit
    LI T0, 10
    BEQ T1, T0, display_submit
    LI T0, 8
    BEQ T1, T0, backspace
    LI T0, 127
    BEQ T1, T0, backspace
    LI T0, 27
    BEQ T1, T0, display_cancel
    LI T0, 32
    BLT T1, T0, read_key
    LI T0, 127
    BGE T1, T0, read_key
    LI T0, %data_offset(command_buffer)
    ADDI T0, T0, 37
    BGE T6, T0, read_key
    LI T0, 97
    BLT T1, T0, echo
    LI T0, 123
    BGE T1, T0, echo
    ADDI T1, T1, -32
echo:
    STORE T1, R0, T6
    INC T6
    STORE R0, R0, T6
    JAL R0, 0, display_echo
backspace:
    LI T0, %data_offset(command_buffer)
    BEQ T6, T0, read_key
    ADDI T6, T6, -1
    STORE R0, R0, T6
    JAL R0, 0, display_erase
parse_input:
    LI T7, %data_offset(command_buffer)
    CALL skip_spaces
    BEQ RV0, R0, advance
    LOAD T0, R0, T7
    ANDI T0, T0, 255
    ADDI T7, T7, 1
    LI T1, 63
    BEQ T0, T1, help
    LI T1, 73
    BEQ T0, T1, select_i
    LI T1, 68
    BEQ T0, T1, select_d
    LI T1, 66
    BEQ T0, T1, select_bank
    LI T1, 78
    BEQ T0, T1, next_command
    LI T1, 87
    BEQ T0, T1, deposit
    LI T1, 71
    BEQ T0, T1, go
    LI T1, 80
    BEQ T0, T1, pc_command
    LI T1, 82
    BEQ T0, T1, register_or_reset
    LI T1, 67
    BEQ T0, T1, continue_command
    LI T1, 83
    BEQ T0, T1, step_command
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
    LI A0, %data_offset(help_bank)
    CALL history_text
    LI A0, %data_offset(help_w)
    CALL history_text
    LI A0, %data_offset(help_g)
    CALL history_text
    LI A0, %data_offset(help_addr)
    CALL history_text
    LI A0, %data_offset(help_debug)
    CALL history_text
    LI A0, %data_offset(help_panel)
    CALL history_text
    JAL R0, 0, prompt
next_command:
    CALL end_line
advance:
    LI T0, 0xF9FF
    BEQ S2, T0, bad_address
    ADDI S2, S2, 1
    JAL R0, 0, preview_next
select_bank:
    CALL hex_number
    MOVE T4, RV0
    CALL end_line
    MOVE A2, S0
    CALL validate_bank
    MOVE S1, T4
    JAL R0, 0, prompt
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
    LI T0, 0xFA00
    SLTU T0, T5, T0
    BEQ T0, R0, bad_address
    CALL validate_bank
    MOVE S0, A2
    MOVE S1, T4
    MOVE S2, T5
    BEQ A3, R0, show_cell
call_selected:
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
    LI T0, 11
    LI T1, 1
    STORE T1, R0, T0
enter_visitor:
    JALR RA, S1, S2
visitor_return:
    LI T0, 11
    LI T1, 2
    STORE T1, R0, T0
return_disarmed:
    LI T0, 3
    LI T1, 0
    LOAD S0, T0, T1
    INC T1
    LOAD S1, T0, T1
    INC T1
    LOAD S2, T0, T1
    INC T1
    LOAD S3, T0, T1
    CALL display_return
    LI A0, %data_offset(returned)
    CALL history_text
    ; Only a direct G to a cassette vector reports the resident routine's status.
    BNE S1, R0, prompt
    LI T0, 3
    BEQ S2, T0, tape_report
    INC T0
    BNE S2, T0, prompt
tape_report:
    LI T0, 3
    LI T1, 0x84
    LOAD T4, T0, T1
    LI A0, %data_offset(tape_success_text)
    BEQ T4, R0, message
    CALL open_line
    LI A0, %data_offset(tape_error_text)
    CALL puts
    MOVE A0, T4
    CALL print_hex
    LI T0, 0x0B2E
    STORE T0, R0, A1
    INC A1
    CALL finish_line
    JAL R0, 0, prompt

stopped:
    LI T0, 3
    LI T1, 3
    LOAD S3, T0, T1
    CALL init_irq
    CALL display_return
    LI T0, 11
    LOAD T1, R0, T0
    LI T0, 3
    LI A0, %data_offset(step_text)
    BEQ T0, T1, stop_message
    LI T0, 2
    LI A0, %data_offset(stop_text)
    BNE T0, T1, stop_message
    LI A0, %data_offset(break_text)
stop_message:
    CALL history_text
    JAL R0, 0, recall_pc
pc_command:
    LI A0, %data_offset(pc_suffix)
    CALL match_suffix
    BEQ RV0, R0, syntax
    CALL end_line
    CALL require_snapshot
recall_pc:
    LI S0, 73
    LI T0, 3
    LI T1, 0x120
    LOAD S2, T0, T1
    INC T1
    LOAD S1, T0, T1
    JAL R0, 0, show_cell

step_command:
    ; S and STEP share one command. end_line rejects any other suffix.
    LI A0, %data_offset(step_suffix)
    CALL match_suffix
    LI A3, 6
    JAL R0, 0, resume_command
continue_command:
    LI A3, 3
resume_command:
    CALL end_line
    CALL require_snapshot
resume_selected:
    LI T0, 3
    BEQ A3, T0, resume_visitor
    LI T1, 0x100
    LI T2, %data_offset(before_step)
    LI T4, 0x120
copy_register:
    LOAD T3, T0, T1
    STORE T3, R0, T2
    INC T1
    INC T2
    BNE T1, T4, copy_register
resume_visitor:
    LI T1, 3
    STORE S3, T0, T1
    LI T0, 11
    STORE A3, R0, T0
    JAL R0, 0, prompt

register_or_reset:
    LI A0, %data_offset(regs_suffix)
    CALL match_suffix
    BNE RV0, R0, list_regs
    LI A0, %data_offset(reset_suffix)
    CALL match_suffix
    BEQ RV0, R0, syntax
    CALL end_line
    LI T0, 11
    LI T1, 4
    STORE T1, R0, T0
    JAL R0, 0, prompt
list_regs:
    CALL end_line
    CALL require_snapshot
    LI T0, 11
    LOAD T4, R0, T0
    LI T6, 0
register_row:
    CALL open_line
register_cell:
    MOVE A0, T6
    CALL reg_name
    LI T0, 0x0b3d
    STORE T0, R0, A1
    INC A1
    LI T0, 3
    ADDI T1, T6, 0x100
    LOAD A0, T0, T1
    CALL print_hex
    LI T0, 3
    BNE T4, T0, register_done
    LI T1, %data_offset(before_step)
    ADD T1, T1, T6
    LOAD T2, R0, T1
    BEQ A0, T2, register_done
    LI T0, 0x0b2a
    STORE T0, R0, A1
    INC A1
register_done:
    INC T6
    ANDI T0, T6, 3
    BEQ T0, R0, register_row_done
    INC A1
    JAL R0, 0, register_cell
register_row_done:
    CALL finish_line
    LI T0, 32
    BLT T6, T0, register_row
    JAL R0, 0, prompt
require_snapshot:
    LI T0, 11
    LOAD T0, R0, T0
    BNE T0, R0, snapshot_ready
    LI A0, %data_offset(no_snapshot)
    JAL R0, 0, message
snapshot_ready:
    RET

; Match a multi-letter command without consuming input on a mismatch.
match_suffix:
    MOVE T0, T7
match_char:
    LOAD T1, R0, A0
    BEQ T1, R0, match_done
    LOAD T2, R0, T0
    BNE T1, T2, no_match
    INC T0
    INC A0
    JAL R0, 0, match_char
match_done:
    MOVE T7, T0
    LI RV0, 1
    RET
no_match:
    LI RV0, 0
    RET

; Check candidate bank T4 against the destination space A2 before committing.
validate_bank:
    LI T1, 73
    LI T0, 4
    BNE A2, T1, check_bank
    LI T0, 2
check_bank:
    SLTU T0, T4, T0
    BEQ T0, R0, bad_address
    RET

deposit:
    CALL hex_number
    MOVE X0, RV0
    LI T0, 73
    BEQ S0, T0, deposit_code
    CALL end_line
    STORE X0, S1, S2
    JAL R0, 0, deposited
deposit_code:
    LI T0, 256
    SLTU T0, X0, T0
    BEQ T0, R0, syntax
    ; The opcode format determines which trailing words can be omitted.
    ; Keep all four raw fields available, including for unknown opcodes.
    LI RV1, 49
    LI T0, 0x42
    BEQ X0, T0, deposit_nop
    LI T0, 0x27
    BGE X0, T0, deposit_operands
    LI T0, %data_offset(op_formats)
    ADD T0, T0, X0
    LOAD RV1, R0, T0
    JAL R0, 0, deposit_operands
deposit_nop:
    LI RV1, 48
deposit_operands:
    LI X1, 0
    LI X2, 0
    LI X3, 0
    CALL skip_spaces
    BEQ RV0, R0, need_no_operands
    CALL hex_number
    MOVE X1, RV0
    CALL skip_spaces
    BEQ RV0, R0, need_no_operands
    CALL hex_number
    MOVE X2, RV0
    CALL skip_spaces
    BNE RV0, R0, deposit_last_word
    LI T0, 51
    BEQ RV1, T0, store_instruction
need_no_operands:
    LI T0, 48
    BNE RV1, T0, syntax
    JAL R0, 0, store_instruction
deposit_last_word:
    CALL hex_number
    MOVE X3, RV0
    CALL end_line
store_instruction:
    STORC R0, S1, S2
deposited:
    LI T0, 0xF9FF
    BEQ S2, T0, end_of_bank
    INC S2
preview_next:
    ; Preview ordinary memory. Only an explicit examine should read a
    ; device register such as D 0:0002, which consumes a keyboard byte.
    LI T0, 68
    BNE S0, T0, show_cell
    BNE S1, R0, show_cell
    SRLI T0, S2, 5
    BEQ T0, R0, prompt
    JAL R0, 0, show_cell
end_of_bank:
    LI A0, %data_offset(last_cell)
    JAL R0, 0, message
show_cell:
    CALL open_line
    CALL write_address
    ADDI A1, A1, 2
    LI T0, 73
    BEQ S0, T0, show_code
    LOAD A0, S1, S2
    MOVE T4, A0
    CALL print_hex
    LI T0, 32
    BLT T4, T0, cell_ready
    LI T0, 127
    BGE T4, T0, cell_ready
    ORI T4, T4, 0x0B00
    INC A1
    STORE T4, R0, A1
    INC A1
    JAL R0, 0, cell_ready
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
    CALL finish_line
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
    BEQ T4, T0, cell_ready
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
    JAL R0, 0, cell_ready
second_immediate:
    MOVE A0, X2
    CALL print_hex
    JAL R0, 0, cell_ready
far_jump:
    MOVE A0, X2
    CALL print_hex
    INC A1
last_immediate:
    MOVE A0, X3
    CALL print_hex
    JAL R0, 0, cell_ready
show_nop:
    LI A0, %data_offset(nop_name)
    CALL puts
    JAL R0, 0, cell_ready
show_unknown:
    LI A0, %data_offset(unknown_name)
    CALL puts
    JAL R0, 0, cell_ready
cell_ready:
    CALL finish_line
    JAL R0, 0, prompt
quit:
    CALL end_line
    LI T0, 11
    LI T1, 5
    STORE T1, R0, T0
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

; Reply formatting. A0 = number or data address, A1 = destination cell.
; Lightweight helpers clobber T0..T2. All resident code fits in code bank 0.
write_prompt:
    MOVE T4, RA
    LI T0, 0x0B5B
    STORE T0, R0, A1
    INC A1
    CALL write_address
    LI T0, 0x0B5D
    STORE T0, R0, A1
    INC A1
    LI T0, 0x0B20
    STORE T0, R0, A1
    INC A1
    JALR R0, R0, T4
write_address:
    ORI T0, S0, 0x0B00
    STORE T0, R0, A1
    INC A1
    LI T0, 0x0B20
    STORE T0, R0, A1
    INC A1
    ADDI T0, S1, 48
    ORI T0, T0, 0x0B00
    STORE T0, R0, A1
    INC A1
    LI T0, 0x0B3A
    STORE T0, R0, A1
    INC A1
    MOVE A0, S2
    ; Fall through to the four-digit offset.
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
    CALL finish_line
    JALR R0, R0, T3
return_sentinel:
    RET
.data
panel_abi:      .byte 82, 49, 54, 1
title:          .asciiz "RIPPLE I  /  RESIDENT MONITOR"
command_buffer: .space 38
footer:         .asciiz "? Help   Ctrl+] Stop   F6 Reset   Q Quit"
bad_input:      .asciiz "Syntax? Type ? for commands."
range_error:    .asciiz "I banks 0-1, D 0-3. Offset 0000-F9FF."
last_cell:      .asciiz "Written. Last cell in this bank."
returned:       .asciiz "Returned to monitor."
tape_success_text: .asciiz "Tape OK."
tape_error_text:   .asciiz "Tape error "
help_i:         .asciiz "I [addr]        Inspect instruction"
help_d:         .asciiz "D [addr]        Inspect data"
help_bank:      .asciiz "B bank          Set bank, keep offset"
help_w:         .asciiz "W word / W op [fields]   Write + next"
help_g:         .asciiz "G [addr]        Call code (RET returns)"
help_addr:      .asciiz "addr = offset or bank:offset, in hex."
stop_text:      .asciiz "STOP. S steps, REGS inspects, C resumes."
break_text:     .asciiz "BRK. S or C resumes after this opcode."
reset_text:     .asciiz "Warm RESET. Workbench memory retained."
no_snapshot:    .asciiz "No stopped program."
help_debug:     .asciiz "S/STEP one / REGS / PC stop / C resume"
step_text:      .asciiz "STEP. Next instruction. REGS: * changed."
step_suffix:    .asciiz "TEP"
before_step:    .space 32
help_panel:     .asciiz "Ctrl+] or F5 STOP / F6 or RESET restart"
pc_suffix:      .asciiz "C"
regs_suffix:    .asciiz "EGS"
reset_suffix:   .asciiz "ESET"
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

; Cassette vectors I 0:0003/0004. D3:0080..85: space, bank, base, count,
; result, elements completed. The modem deals only in octets. The firmware
; checks a complete header/block in scratch before depositing visitor memory.
.code
tape_save:
    LI S0, 1
    JAL R0, 0, tape_init
tape_load:
    LI S0, 0
tape_init:
    LI S1, 3
    LI T0, 0x8C
    STORE RA, S1, T0
    INC T0
    STORE RAB, S1, T0
    LI T0, 0x84
    LI T1, 0xFFFF
    STORE T1, S1, T0
    INC T0
    STORE R0, S1, T0
    LI T0, 0x88
    LI T1, 1
    STORE T1, S1, T0
    INC T0
    LI T1, 4
    STORE T1, S1, T0
    LI T0, 27
    STORE S1, R0, T0
    INC T0
    LI T1, 0x88
    STORE T1, R0, T0

    ; Copy parameters into scratch. Loading replaces these only after header CRC.
    LI A2, 0x80
    LI A3, 0xD0
tape_copy_parameters:
    LOAD T0, S1, A2
    STORE T0, S1, A3
    INC A2
    INC A3
    LI T0, 0x84
    BNE A2, T0, tape_copy_parameters
    BEQ S0, R0, tape_start
    JAL T7, 0, tape_validate
tape_start:
    ADDI A1, S0, 1
    JAL T7, 0, tape_operation
    LI T4, 0xFFFF
    LI A0, 0x4952
    JAL T5, 0, tape_word
    LI T0, 0x4952
    BNE A0, T0, tape_format_error
    LI A0, 0x3154
    JAL T5, 0, tape_word
    LI T0, 0x3154
    BNE A0, T0, tape_format_error
    LI A2, 0xD0
    LI A3, 0xD4
tape_header:
    LOAD A0, S1, A2
    JAL T5, 0, tape_word
    STORE A0, S1, A2
    INC A2
    BNE A2, A3, tape_header
    MOVE RV1, T4
    MOVE A0, T4
    JAL T5, 0, tape_word
    BNE A0, RV1, tape_crc_error
    JAL T7, 0, tape_validate
    LI A2, 0x80
    LI A3, 0xD0
tape_publish_header:
    LOAD T0, S1, A3
    STORE T0, S1, A2
    INC A2
    INC A3
    LI T0, 0x84
    BNE A2, T0, tape_publish_header
    LI S2, 0
tape_block:
    LI T0, 0x85
    LOAD T1, S1, T0
    LI T0, 0x83
    LOAD T2, S1, T0
    SUB S3, T2, T1
    BEQ S3, R0, tape_ok
    LI T0, 0x80
    LOAD T2, S1, T0
    LI T3, 16
    BEQ T2, R0, tape_bound
    LI T3, 64
tape_bound:
    SLTU T1, T3, S3
    BEQ T1, R0, tape_sized
    MOVE S3, T3
tape_sized:
    BEQ S0, R0, tape_block_wire
    JAL T7, 0, tape_transfer
tape_block_wire:
    LI T4, 0xFFFF
    MOVE A0, S2
    JAL T5, 0, tape_word
    BNE A0, S2, tape_format_error
    LI A2, 0x90
    MOVE A3, S3
    LI T0, 0x80
    LOAD T1, S1, T0
    BNE T1, R0, tape_words_ready
    SLLI A3, A3, 2
tape_words_ready:
    ADD A3, A3, A2
tape_block_words:
    LOAD A0, S1, A2
    JAL T5, 0, tape_word
    STORE A0, S1, A2
    INC A2
    BNE A2, A3, tape_block_words
    MOVE RV1, T4
    MOVE A0, T4
    JAL T5, 0, tape_word
    BNE A0, RV1, tape_crc_error
    BNE S0, R0, tape_block_done
    JAL T7, 0, tape_transfer
tape_block_done:
    LI T0, 0x85
    LOAD T1, S1, T0
    ADD T1, T1, S3
    STORE T1, S1, T0
    INC S2
    JAL R0, 0, tape_block

; Caller T7. Stage/commit S3 elements at base + done. X0..3 are the
; hardware instruction transfer latches. T5 = visitor bank, T6 = space.
tape_transfer:
    LI T0, 0x80
    LOAD T6, S1, T0
    INC T0
    LOAD T5, S1, T0
    INC T0
    LOAD A2, S1, T0
    LI T0, 0x85
    LOAD T1, S1, T0
    ADD A2, A2, T1
    ADD A3, A2, S3
    LI T0, 0x90
tape_transfer_loop:
    BEQ S0, R0, tape_deposit
    BNE T6, R0, tape_fetch_data
    LOADC R0, T5, A2
    STORE X0, S1, T0
    INC T0
    STORE X1, S1, T0
    INC T0
    STORE X2, S1, T0
    INC T0
    STORE X3, S1, T0
    JAL R0, 0, tape_next_element
tape_fetch_data:
    LOAD T1, T5, A2
    STORE T1, S1, T0
    JAL R0, 0, tape_next_element
tape_deposit:
    BNE T6, R0, tape_deposit_data
    LOAD X0, S1, T0
    INC T0
    LOAD X1, S1, T0
    INC T0
    LOAD X2, S1, T0
    INC T0
    LOAD X3, S1, T0
    STORC R0, T5, A2
    JAL R0, 0, tape_next_element
tape_deposit_data:
    LOAD T1, S1, T0
    STORE T1, T5, A2
tape_next_element:
    INC T0
    INC A2
    BNE A2, A3, tape_transfer_loop
    JALR R0, R0, T7

; Validate using limit - base, avoiding wrapped 16-bit end addresses.
tape_validate:
    LI T0, 0xD0
    LOAD T1, S1, T0
    INC T0
    LOAD T2, S1, T0
    LI T3, 1
    BEQ T2, R0, tape_range_error
    BEQ T1, R0, tape_code_range
    BNE T1, T3, tape_range_error
    LI T3, 3
    SLTU T1, T2, T3
    BEQ T1, R0, tape_range_error
    LI T3, 64000
    JAL R0, 0, tape_range
tape_code_range:
    BNE T2, T3, tape_range_error
    LI T3, 63999
tape_range:
    INC T0
    LOAD T1, S1, T0
    SLTU T2, T1, T3
    BEQ T2, R0, tape_range_error
    SUB T3, T3, T1
    INC T0
    LOAD T1, S1, T0
    BEQ T1, R0, tape_range_error
    SLTU T2, T3, T1
    BNE T2, R0, tape_range_error
    JALR R0, R0, T7

; Exchange little-endian word A0. T5/T6/T7 are word/byte/modem links.
tape_word:
    MOVE RV0, A0
    ANDI A1, A0, 255
    JAL T6, 0, tape_byte
    MOVE A0, A1
    SRLI A1, RV0, 8
    JAL T6, 0, tape_byte
    SLLI A1, A1, 8
    OR A0, A0, A1
    JALR R0, R0, T5
tape_byte:
    LI T0, 0x8B
    STORE A1, S1, T0
    ADDI A1, S0, 4
    JAL T7, 0, tape_operation
    LI T0, 0x8B
    LOAD A1, S1, T0
    SLLI T0, A1, 8
    XOR T4, T4, T0
    LI T1, 8
tape_crc_bit:
    SRLI T0, T4, 15
    SLLI T4, T4, 1
    BEQ T0, R0, tape_crc_next
    XORI T4, T4, 0x1021
tape_crc_next:
    ADDI T1, T1, -1
    BNE T1, R0, tape_crc_bit
    JALR R0, R0, T6
tape_operation:
    LI T0, 0x8A
    STORE A1, S1, T0
tape_retry:
    ; Re-select the descriptor for every operation (another device may have run).
    LI T0, 27
    STORE S1, R0, T0
    INC T0
    LI T1, 0x88
    STORE T1, R0, T0
    INC T0
    LI T1, 0x400
    STORE T1, R0, T0
    INC T0
    LOAD T2, R0, T0
    LI T1, 8
    BEQ T2, T1, tape_retry
    BNE T2, R0, tape_finish
    JALR R0, R0, T7
tape_format_error:
    LI T2, 16
    JAL R0, 0, tape_finish
tape_crc_error:
    LI T2, 17
    JAL R0, 0, tape_finish
tape_range_error:
    LI T2, 18
    JAL R0, 0, tape_finish
tape_ok:
    LI T2, 0
tape_finish:
    LI T0, 0x84
    STORE T2, S1, T0
    LI T0, 0x8A
    LI T1, 3
    STORE T1, S1, T0
    LI T0, 29
    LI T1, 0x400
    STORE T1, R0, T0
    LI T0, 0x8C
    LOAD RA, S1, T0
    INC T0
    LOAD RAB, S1, T0
    RET
; End of the RIT1 cassette driver.
