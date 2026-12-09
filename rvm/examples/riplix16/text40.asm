; Fixed-position display, 40 columns x 25 rows. Input is edited in ordinary RAM.
.code
display_init:
    LI T0, 6
    LI T1, 2
    STORE T1, R0, T0
    LI T0, 8
    LI T1, 3
    STORE T1, R0, T0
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
    JAL R0, 0, display_init_done

; Rows 22 and 23 accommodate the address, all 37 input characters and cursor.
; T6 points to the end of the zero-terminated input buffer.
display_prompt:
display_echo:
display_erase:
    LI A1, 952
    CALL clear_row
    LI A1, 912
    CALL clear_row
    CALL write_prompt
    LI A0, %data_offset(command_buffer)
    CALL puts
    LI T0, 0xB020
    STORE T0, R0, A1
    LI T0, 9
    LI T1, 1
    STORE T1, R0, T0
    JAL R0, 0, read_key
display_cancel:
    JAL R0, 0, prompt
display_submit:
    LI T0, %data_offset(command_buffer)
    BEQ T6, T0, parse_input
    CALL open_line
    CALL write_prompt
    ; If the command would exceed one history row, put it on its own row.
    LI T0, %data_offset(command_buffer)
    ADDI T0, T0, 29
    BGE T0, T6, history_command
    CALL open_line
history_command:
    LI A0, %data_offset(command_buffer)
    CALL puts
    JAL R0, 0, parse_input
display_return:
    LI T0, 6
    LI T1, 2
    STORE T1, R0, T0
    LI T0, 8
    LI T1, 1
    STORE T1, R0, T0
    RET
finish_line:
    RET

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

.data
output_label:   .asciiz "Program output:"
