; Ripple Freight display adapter. Oberon owns the level and every move.
; Dock draws 16x16 indexed tiles onto a 240x208 guest RGB565 framebuffer.
; The GP-relative frame is published atomically using the device mailbox.
.code
OB_Dock_Open_P0:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T0, 6                    ; DISP_MODE
    LI T1, 4                    ; RGB565_EXT
    STORE T1, R0, T0
    LI T0, dock_present_desc
    ADDI T0, T0, 5
    STORE GP, GP, T0
    LI T1, dock_pixels
    ADDI T0, T0, 1
    STORE T1, GP, T0
    LI T0, dock_input_desc
    ADDI T0, T0, 3
    STORE GP, GP, T0
    ADDI T0, T0, 1
    LI T1, dock_event
    STORE T1, GP, T0
    LI T0, dock_palette_bytes
    LI T1, dock_palette
    LI T2, 16
dock_color:
    LOAD T3, GP, T0
    ADDI T0, T0, 1
    LOAD T4, GP, T0
    ADDI T0, T0, 1
    SLLI T4, T4, 8
    OR T3, T3, T4
    STORE T3, GP, T1
    ADDI T1, T1, 1
    ADDI T2, T2, -1
    BNE T2, R0, dock_color
    CALL dock_sound_open
    LI A0, 0              ; (0,0)
    LI A1, 240
    LI A2, 208
    LI A3, 0
    CALL dock_rect
    LI A0, 0              ; (0,0)
    LI A1, 240
    LI A2, 16
    LI A3, 1
    CALL dock_rect
    LI A0, 3600              ; (0,15)
    LI A1, 240
    LI A2, 1
    LI A3, 10
    CALL dock_rect
    LI A0, 726              ; (6,3)
    LI A1, 2
    LI A2, 9
    LI A3, 8
    CALL dock_rect
    LI A0, 732              ; (12,3)
    LI A1, dock_title
    LI A2, 6
    LI A3, 2
    CALL dock_text
    LI A0, 1358              ; (158,5)
    LI A1, dock_bay
    LI A2, 9
    LI A3, 1
    CALL dock_text
    LI A0, 1378              ; (178,5)
    LI A1, dock_page_text
    LI A2, 6
    LI A3, 1
    CALL dock_text
    LI A0, 4806              ; (6,20)
    LI A1, dock_name
    LI A2, 9
    LI A3, 1
    CALL dock_text
    LI A0, 6725              ; (5,28)
    LI A1, 162
    LI A2, 162
    LI A3, 3
    CALL dock_rect
    LI A0, 6966              ; (6,29)
    LI A1, 160
    LI A2, 160
    LI A3, 0
    CALL dock_rect
    LI A0, 6893              ; (173,28)
    LI A1, 62
    LI A2, 162
    LI A3, 1
    CALL dock_rect
    LI A0, 6893              ; (173,28)
    LI A1, 62
    LI A2, 2
    LI A3, 7
    CALL dock_rect
    LI A0, 9298              ; (178,38)
    LI A1, dock_pads
    LI A2, 6
    LI A3, 1
    CALL dock_text
    LI A0, 37858              ; (178,157)
    LI A1, dock_next
    LI A2, 5
    LI T0, dock_page
    LOAD T1, GP, T0
    LI T0, dock_pages
    LOAD T0, GP, T0
    BLT T1, T0, dock_next_ink
    LI A2, 3
dock_next_ink:
    LI A3, 1
    CALL dock_text
    LI A0, 40738              ; (178,169)
    LI A1, dock_prev
    LI A2, 5
    LI T0, dock_page
    LOAD T1, GP, T0
    LI T0, 1
    BLT T0, T1, dock_prev_ink
    LI A2, 3
dock_prev_ink:
    LI A3, 1
    CALL dock_text
    LI A0, 46805              ; (5,195)
    LI A1, 230
    LI A2, 1
    LI A3, 3
    CALL dock_rect
    LI A0, 48006              ; (6,200)
    LI A1, dock_keys
    LI A2, 5
    LI A3, 1
    CALL dock_text
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

; Center the room inside the 10x10 tile area. A0 packs width*16 + height.
OB_Dock_Room_P1:
    SRLI T0, A0, 4
    ANDI T1, A0, 15
    LI T2, 10
    SUB T0, T2, T0
    SUB T1, T2, T1
    SLLI T0, T0, 3
    MULI T1, T1, 1920           ; half a tile height * stride
    ADD T0, T0, T1
    ADDI T0, T0, 6966
    LI T1, dock_origin
    STORE T0, GP, T1
    RET

OB_Dock_Page_P1:
    LI T0, dock_page
    STORE A0, GP, T0
    RET
OB_Dock_Pages_P1:
    LI T0, dock_pages
    STORE A0, GP, T0
    MOVE A1, A0
    LI T0, dock_page
    LOAD A0, GP, T0
    LI A2, dock_page_text
    BEQ R0, R0, dock_fraction
OB_Dock_Goals_P1:
    LI T0, dock_goals
    STORE A0, GP, T0
    RET

; Build an uppercase caption in the panel font. Zero starts a new caption.
OB_Dock_Letter_P1:
    LI T0, dock_name_len
    LOAD T1, GP, T0
    BNE A0, R0, dock_append
    LI T1, dock_name
    STORE R0, GP, T1
    STORE R0, GP, T0
    RET
dock_append:
    LI T2, 44
    BGE T1, T2, dock_return
    LI T2, 97
    BLT A0, T2, dock_glyph
    LI T2, 122
    BLT T2, A0, dock_replace
    ADDI A0, A0, -32
dock_glyph:
    LI T2, 32
    BLT A0, T2, dock_replace
    LI T2, 90
    BGE T2, A0, dock_letter_ok
dock_replace:
    LI A0, 32
dock_letter_ok:
    LI T2, dock_name
    ADD T2, T2, T1
    STORE A0, GP, T2
    ADDI T2, T2, 1
    STORE R0, GP, T2
    ADDI T1, T1, 1
    STORE T1, GP, T0
    RET

OB_Dock_Begin_P0:
    LI T0, dock_cell
    STORE R0, GP, T0
    RET
OB_Dock_Tile_P1:
    LI T0, dock_cell
    LOAD T1, GP, T0
    ADDI T2, T1, 1
    STORE T2, GP, T0
    LI T2, 7                    ; missing tile in a ragged row
    BGE A0, T2, dock_return
    LI T2, 100
    BGE T1, T2, dock_return
    LI T2, 10
    MOD T3, T1, T2
    DIV T1, T1, T2
    MULI T1, T1, 3840
    SLLI T3, T3, 4
    ADD T1, T1, T3
    LI T2, dock_origin
    LOAD T2, GP, T2
    MOVE A1, A0
    ADD A0, T1, T2
    BEQ R0, R0, dock_blit
dock_return:
    RET

; A0 = pixel offset, A1 = sprite number. Decode two palette pixels per byte.
dock_blit:
    LI T0, 7
    SLTU T0, A1, T0
    BEQ T0, R0, dock_return
    LI T0, dock_sprites
    SLLI T1, A1, 7
    ADD T0, T0, T1
    LI T1, dock_pixels
    ADD T1, T1, A0
    LI T2, 16
    LI T6, dock_palette
dock_blit_row:
    LI T3, 8
dock_pixel_pair:
    LOAD T4, GP, T0
    ADDI T0, T0, 1
    SRLI T5, T4, 4
    ADD T5, T5, T6
    LOAD T5, GP, T5
    STORE T5, GP, T1
    ADDI T1, T1, 1
    ANDI T4, T4, 15
    ADD T4, T4, T6
    LOAD T4, GP, T4
    STORE T4, GP, T1
    ADDI T1, T1, 1
    ADDI T3, T3, -1
    BNE T3, R0, dock_pixel_pair
    ADDI T1, T1, 224
    ADDI T2, T2, -1
    BNE T2, R0, dock_blit_row
    RET

OB_Dock_Status_P1:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI T0, dock_goals
    LOAD A1, GP, T0
    SUB T0, A1, A0
    STORE T0, SB, SP
    ADDI SP, SP, 1
    LI A2, dock_pad_text
    CALL dock_fraction
    LI A0, 11935              ; (175,49)
    LI A1, 58
    LI A2, 80
    LI A3, 1
    CALL dock_rect
    LI A0, 12658              ; (178,52)
    LI A1, dock_pad_text
    LI A2, 9
    LI A3, 2
    CALL dock_text
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    BEQ T0, R0, dock_solved
    LI A0, 20098              ; (178,83)
    LI A1, dock_hint
    LI A2, 6
    LI A3, 1
    CALL dock_text
    LI A0, 24178
    LI A1, 2
    CALL dock_blit
    BEQ R0, R0, dock_status_end
dock_solved:
    LI A0, 20098              ; (178,83)
    LI A1, dock_clear
    LI A2, 11
    LI A3, 1
    CALL dock_text
dock_status_end:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

; Format A0/A1 as decimal in the NUL-terminated buffer at A2.
dock_fraction:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE A1, SB, SP
    ADDI SP, SP, 1
    CALL dock_decimal
    LI T0, 47
    STORE T0, GP, A2
    ADDI A2, A2, 1
    ADDI SP, SP, -1
    LOAD A0, SB, SP
    CALL dock_decimal
    STORE R0, GP, A2
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
dock_decimal:
    MOVE T3, SP
    LI T1, 10
dock_divide:
    MOD T0, A0, T1
    ADDI T0, T0, 48
    STORE T0, SB, SP
    ADDI SP, SP, 1
    DIV A0, A0, T1
    BNE A0, R0, dock_divide
dock_digit:
    ADDI SP, SP, -1
    LOAD T0, SB, SP
    STORE T0, GP, A2
    ADDI A2, A2, 1
    BNE SP, T3, dock_digit
    RET

OB_Dock_Error_P1:
    LI A1, freight_usage        ; messages are contiguous NUL-terminated strings
dock_find_message:
    ADDI A0, A0, -1
    BEQ A0, R0, dock_print_error
dock_skip_message:
    LOAD T0, GP, A1
    ADDI A1, A1, 1
    BNE T0, R0, dock_skip_message
    BEQ R0, R0, dock_find_message
dock_print_error:
    MOVE A2, GP
    LI A0, 9
    CALL ros_int21
    LI A1, 1
    LI A0, 76
    CALL ros_int21
    HALT

; Rectangle in the framebuffer: A0 offset, A1 width, A2 height, A3 ink.
dock_rect:
    LI T0, dock_pixels
    ADD T0, T0, A0
    LI T3, dock_palette
    ADD T3, T3, A3
    LOAD T3, GP, T3
dock_rect_row:
    MOVE T1, A1
    MOVE T2, T0
dock_rect_pixel:
    STORE T3, GP, T2
    ADDI T2, T2, 1
    ADDI T1, T1, -1
    BNE T1, R0, dock_rect_pixel
    ADDI T0, T0, 240
    ADDI A2, A2, -1
    BNE A2, R0, dock_rect_row
    RET

; Draw the 4x5 bitmap typeface, optionally at double size. A0 offset,
; A1 NUL-terminated ASCII, A2 ink, A3 scale (1 or 2).
dock_text:
    LI T7, dock_pixels
    ADD A0, A0, T7
    LI T7, dock_palette
    ADD T7, T7, A2
    LOAD A2, GP, T7
dock_letter:
    LOAD T0, GP, A1
    BEQ T0, R0, dock_return
    ADDI A1, A1, 1
    ADDI T0, T0, -32
    MULI T0, T0, 5
    LI T1, dock_font
    ADD T0, T0, T1
    MOVE T1, A0
    LI T2, 5
dock_font_row:
    LOAD T3, GP, T0
    ADDI T0, T0, 1
    LI T4, 8
    MOVE T5, T1
dock_font_bit:
    AND T6, T3, T4
    BEQ T6, R0, dock_font_skip
    STORE A2, GP, T5
    LI T6, 1
    BEQ A3, T6, dock_font_skip
    ADDI T6, T5, 1
    STORE A2, GP, T6
    ADDI T6, T5, 240
    STORE A2, GP, T6
    ADDI T6, T6, 1
    STORE A2, GP, T6
dock_font_skip:
    ADD T5, T5, A3
    SRLI T4, T4, 1
    BNE T4, R0, dock_font_bit
    MULI T6, A3, 240
    ADD T1, T1, T6
    ADDI T2, T2, -1
    BNE T2, R0, dock_font_row
    MULI T6, A3, 5
    ADD A0, A0, T6
    BEQ R0, R0, dock_letter

OB_Dock_Present_P0:
    LI A0, 1
    LI A1, dock_present_desc
    BEQ R0, R0, dock_submit

; Process one press at a time, dropping releases and unrelated events.
; The graphics window supplies HID keys. The terminal accepts the same
; WASD controls and conventional ESC [ A..D arrow sequences.
OB_Dock_Key_F0:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
dock_wait:
    LI A0, 3
    LI A1, dock_clock_desc
    CALL dock_submit
dock_poll:
    LI A0, 5
    LI A1, dock_input_desc
    CALL dock_submit
    BNE RV0, R0, dock_tty
    LI T0, dock_input_desc
    ADDI T0, T0, 5
    LOAD T1, GP, T0
    BEQ T1, R0, dock_tty
    LI T0, dock_event
    LOAD T1, GP, T0
    LI T2, 8                   ; window closed
    BEQ T1, T2, dock_quit
    LI T2, 1                   ; physical key down
    BNE T1, T2, dock_poll
    ADDI T0, T0, 1
    LOAD T1, GP, T0
    ANDI T1, T1, 1
    BEQ T1, R0, dock_poll
    ADDI T0, T0, 1
    LOAD T1, GP, T0
    LI T2, 41
    BEQ T1, T2, dock_quit
    LI T2, 82
    BEQ T1, T2, dock_up
    LI T2, 81
    BEQ T1, T2, dock_down
    LI T2, 80
    BEQ T1, T2, dock_left
    LI T2, 79
    BEQ T1, T2, dock_right
    ADDI RV0, T1, 61           ; HID A = 4, ASCII A = 65
    BEQ R0, R0, dock_filter
dock_tty:
    LI T0, 3
    LOAD T1, R0, T0
    ANDI T1, T1, 1
    BEQ T1, R0, dock_wait
    LI T0, 2
    LOAD RV0, R0, T0
    ; Keep a partial escape sequence between ticks; the terminal may
    ; deliver ESC, its prefix, and the direction in separate reads.
    LI T7, dock_tty_sequence
    LOAD T1, GP, T7
    STORE R0, GP, T7
    LI T2, 2
    BEQ T1, T2, dock_tty_arrow
    LI T2, 27
    BEQ RV0, T2, dock_tty_escape
    BEQ T1, R0, dock_case
    LI T2, 91
    BEQ RV0, T2, dock_tty_prefix
    LI T2, 79
    BNE RV0, T2, dock_case
dock_tty_prefix:
    LI T1, 2
    BEQ R0, R0, dock_tty_save
dock_tty_escape:
    LI T1, 1
dock_tty_save:
    STORE T1, GP, T7
    BEQ R0, R0, dock_wait
dock_tty_arrow:
    MOVE T1, RV0
    LI T2, 65
    BEQ T1, T2, dock_up
    LI T2, 66
    BEQ T1, T2, dock_down
    LI T2, 67
    BEQ T1, T2, dock_right
    LI T2, 68
    BEQ T1, T2, dock_left
    BEQ R0, R0, dock_wait
dock_case:
    LI T1, 97
    BLT RV0, T1, dock_filter
    LI T1, 122
    BLT T1, RV0, dock_wait
    ADDI RV0, RV0, -32
dock_filter:
    LI T1, 78
    BEQ RV0, T1, dock_key_end
    LI T1, 80
    BEQ RV0, T1, dock_key_end
    LI T1, 81
    BEQ RV0, T1, dock_quit
    LI T1, 82
    BEQ RV0, T1, dock_key_end
    LI T1, 87
    BEQ RV0, T1, dock_key_end
    LI T1, 83
    BEQ RV0, T1, dock_key_end
    LI T1, 65
    BEQ RV0, T1, dock_key_end
    LI T1, 68
    BEQ RV0, T1, dock_key_end
    BEQ R0, R0, dock_wait
dock_quit:
    LI RV0, 81
    BEQ R0, R0, dock_key_end
dock_left:
    LI RV0, 65
    BEQ R0, R0, dock_key_end
dock_right:
    LI RV0, 68
    BEQ R0, R0, dock_key_end
dock_up:
    LI RV0, 87
    BEQ R0, R0, dock_key_end
dock_down:
    LI RV0, 83
dock_key_end:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

; Device mailbox: command in A0, GP-relative descriptor in A1.
dock_submit:
    LI T0, 27
    STORE GP, R0, T0
    ADDI T0, T0, 1
    STORE A1, R0, T0
    ADDI T0, T0, 1
    STORE A0, R0, T0
    ADDI T0, T0, 1
    LOAD RV0, R0, T0
    RET
; Guest-synthesized 8 kHz mono cues. A bump is a low knock; a push is
; a higher knock; the final delivery plays three ascending notes.
dock_sound_open:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    LI A1, dock_audio_config
    LI T0, 8000
    ADDI T1, A1, 2
    STORE T0, GP, T1
    LI T0, 4096
    ADDI T1, A1, 5
    STORE T0, GP, T1
    LI A0, 512
    CALL dock_submit
    BNE RV0, R0, dock_audio_done
    LI A0, 515
    LI A1, dock_audio_start
    CALL dock_submit
dock_audio_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
OB_Dock_Tone_P1:
    LI T0, dock_samples
    LI T1, 1
    LI T2, 30                   ; half period in samples
    BEQ A0, T1, dock_short
    LI T1, 2
    LI T2, 13
    BEQ A0, T1, dock_short
    LI T2, 10
    LI T7, 3                    ; three notes
    BEQ R0, R0, dock_note
dock_short:
    LI T7, 1
dock_note:
    LI T3, 400                  ; 50 ms decaying amplitude per note
    LI T4, 0
    LI T5, 1
dock_wave:
    MULI T6, T3, 9
    BNE T5, R0, dock_positive
    SUB T6, R0, T6
dock_positive:
    STORE T6, GP, T0
    ADDI T0, T0, 1
    ADDI T4, T4, 1
    BLT T4, T2, dock_keep_phase
    LI T4, 0
    XORI T5, T5, 1
dock_keep_phase:
    ADDI T3, T3, -1
    BNE T3, R0, dock_wave
    ADDI T2, T2, -2
    ADDI T7, T7, -1
    BNE T7, R0, dock_note
    LI A1, dock_audio_samples
    ADDI T1, A1, 2
    STORE GP, GP, T1
    ADDI T1, T1, 1
    LI T2, dock_samples
    STORE T2, GP, T1
    SUB T0, T0, T2
    ADDI T1, T1, 1
    STORE T0, GP, T1
    LI A0, 513
    BEQ R0, R0, dock_submit

OB_Dock_Close_P0:
    LI A0, 515
    LI A1, dock_audio_stop
    BEQ R0, R0, dock_submit

.data
dock_audio_config:
    .word 1,8,0,0,1,0,0,0
dock_audio_start:
    .word 1,4,1,0
dock_audio_stop:
    .word 1,4,3,0
dock_audio_samples:
    .word 1,10,0,0,0,0,0,0,0,0
dock_samples:
    .space 1200
.data
dock_tty_sequence:
    .space 1
dock_cell:
    .space 1
dock_present_desc:
    .word 1,8,240,208,240,0,0,0
dock_input_desc:
    .word 1,10,1,0,0,0,0,0,0,0
dock_clock_desc:
    .word 1,8,0,0,0,0,0,0
dock_event:
    .space 20
dock_palette:
    .space 16
dock_pixels:
    .space 49920
dock_origin:
    .space 1
dock_goals:
    .space 1
dock_page:
    .space 1
dock_pages:
    .space 1
dock_page_text:
    .space 12
dock_pad_text:
    .space 12
dock_name_len:
    .space 1
dock_name:
    .space 45
; "RIPPLE FREIGHT"
dock_title:
    .word 82,73,80,80,76,69,32,70,82,69,73,71,72,84,0
; "ARROWS/WASD MOVE   R RESET   Q EXIT"
dock_keys:
    .word 65,82,82,79,87,83,47,87,65,83,68,32,77,79,86,69,32,32,32,82,32,82,69
    .word 83,69,84,32,32,32,81,32,69,88,73,84,0
; "DELIVERED"
dock_pads:
    .word 68,69,76,73,86,69,82,69,68,0
; "BAY CLEAR"
dock_clear:
    .word 66,65,89,32,67,76,69,65,82,0
; "PUSH TO PAD"
dock_hint:
    .word 80,85,83,72,32,84,79,32,80,65,68,0
; "N NEXT"
dock_next:
    .word 78,32,78,69,88,84,0
; "P PREV"
dock_prev:
    .word 80,32,80,82,69,86,0
; "BAY"
dock_bay:
    .word 66,65,89,0
; "Usage: SOKO [file.SOK [level]]\n"
freight_usage:
    .word 85,115,97,103,101,58,32,83,79,75,79,32,91,102,105,108,101,46,83,79,75,32,91
    .word 108,101,118,101,108,93,93,10,0
; "SOKO: cannot open or read level file\n"
freight_io:
    .word 83,79,75,79,58,32,99,97,110,110,111,116,32,111,112,101,110,32,111,114,32,114,101
    .word 97,100,32,108,101,118,101,108,32,102,105,108,101,10,0
; "SOKO: unknown map character\n"
freight_tile:
    .word 83,79,75,79,58,32,117,110,107,110,111,119,110,32,109,97,112,32,99,104,97,114,97
    .word 99,116,101,114,10,0
; "SOKO: maximum room size is 10 by 10\n"
freight_size:
    .word 83,79,75,79,58,32,109,97,120,105,109,117,109,32,114,111,111,109,32,115,105,122,101
    .word 32,105,115,32,49,48,32,98,121,32,49,48,10,0
; "SOKO: need one player and matching crates and goals\n"
freight_counts:
    .word 83,79,75,79,58,32,110,101,101,100,32,111,110,101,32,112,108,97,121,101,114,32,97
    .word 110,100,32,109,97,116,99,104,105,110,103,32,99,114,97,116,101,115,32,97,110,100,32
    .word 103,111,97,108,115,10,0
; "SOKO: no named levels in file\n"
freight_empty:
    .word 83,79,75,79,58,32,110,111,32,110,97,109,101,100,32,108,101,118,101,108,115,32,105
    .word 110,32,102,105,108,101,10,0
; "SOKO: level number outside collection\n"
freight_range:
    .word 83,79,75,79,58,32,108,101,118,101,108,32,110,117,109,98,101,114,32,111,117,116,115
    .word 105,100,101,32,99,111,108,108,101,99,116,105,111,110,10,0
