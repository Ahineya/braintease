; Serial console. Every visible byte goes through the low byte of D 0:0000.
.code
display_init:
    LI T0, 6
    LI T1, 1
    STORE T1, R0, T0
    LI A0, %data_offset(title)
    CALL history_text
    LI A0, %data_offset(footer)
    CALL history_text
    JAL R0, 0, display_init_done

display_prompt:
    LI A1, %data_offset(reply_buffer)
    CALL write_prompt
    CALL serial_text
    JAL R0, 0, read_key
display_echo:
    STORE T1, R0, R0
    JAL R0, 0, read_key
display_erase:
    LI T1, 8
    STORE T1, R0, R0
    LI T1, 32
    STORE T1, R0, R0
    LI T1, 8
    JAL R0, 0, display_echo
display_cancel:
    CALL newline
    JAL R0, 0, prompt
display_submit:
    CALL newline
    JAL R0, 0, parse_input
display_return:
    LI T0, 6
    LI T1, 1
    STORE T1, R0, T0
newline:
    LI T0, 10
    STORE T0, R0, R0
    RET

; Format monitor replies in a scratch line so both consoles share the
; disassembler's field positions. A1 is one past the last character.
open_line:
    LI A1, %data_offset(reply_buffer)
    JAL R0, 0, clear_row
finish_line:
    MOVE T5, RA
    CALL serial_text
    LI T0, 10
    STORE T0, R0, R0
    JALR R0, R0, T5
serial_text:
    LI T0, %data_offset(reply_buffer)
serial_character:
    BEQ T0, A1, serial_done
    LOAD T1, R0, T0
    BNE T1, R0, serial_write
    LI T1, 32
serial_write:
    STORE T1, R0, R0
    INC T0
    JAL R0, 0, serial_character

serial_done:
    RET

demo_start:
    LI T0, 21
    ADD T1, T0, T0
    LI T2, 2
    STORE T1, T2, R0
    STORE T1, R0, R0
    RET
demo_end:

.data
reply_buffer: .space 40
