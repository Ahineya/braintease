; Ripple Freight display adapter. Oberon owns the level and every move.
; Dock draws 16x16 indexed tiles onto a 192x128 guest RGB565 framebuffer.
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
; The title, board surround and keyboard legend stay on screen during play.
    LI A0, 0  ; (0,0)
    LI A1, 192
    LI A2, 128
    LI A3, 0
    CALL dock_rect
    LI A0, 0  ; (0,0)
    LI A1, 192
    LI A2, 16
    LI A3, 1
    CALL dock_rect
    LI A0, 2880  ; (0,15)
    LI A1, 192
    LI A2, 1
    LI A3, 10
    CALL dock_rect
    LI A0, 582  ; (6,3)
    LI A1, 2
    LI A2, 9
    LI A3, 8
    CALL dock_rect
    LI A0, 588  ; (12,3) RIPPLE FREIGHT
    LI A1, dock_txt_0
    LI A2, 6
    LI A3, 2
    CALL dock_text
    LI A0, 1115  ; (155,5) BAY 01
    LI A1, dock_txt_1
    LI A2, 9
    LI A3, 1
    CALL dock_text
    LI A0, 3461  ; (5,18)
    LI A1, 130
    LI A2, 98
    LI A3, 3
    CALL dock_rect
    LI A0, 3787  ; (139,19)
    LI A1, 48
    LI A2, 96
    LI A3, 1
    CALL dock_rect
    LI A0, 3787  ; (139,19)
    LI A1, 48
    LI A2, 2
    LI A3, 7
    CALL dock_rect
    LI A0, 22661  ; (5,118)
    LI A1, 182
    LI A2, 1
    LI A3, 3
    CALL dock_rect
    LI A0, 23238  ; (6,121) ARROWS/WASD MOVE  R RESET  Q EXIT
    LI A1, dock_txt_2
    LI A2, 5
    LI A3, 1
    CALL dock_text
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

OB_Dock_Begin_P0:
    LI T0, dock_cell
    STORE R0, GP, T0
    RET
OB_Dock_Tile_P1:
    LI T0, dock_cell
    LOAD T1, GP, T0
    LI T2, 48
    BGE T1, T2, dock_return
    ADDI T2, T1, 1
    STORE T2, GP, T0
    ANDI T2, T1, 7
    SRLI T1, T1, 3
    MULI T1, T1, 3072          ; 16 scanlines * 192
    SLLI T2, T2, 4
    ADD T1, T1, T2
    ADDI T1, T1, 3654          ; board begins at (6,19)
    MOVE A1, A0
    MOVE A0, T1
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
    ADDI T1, T1, 176
    ADDI T2, T2, -1
    BNE T2, R0, dock_blit_row
    RET

OB_Dock_Status_P1:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE A0, SB, SP
    ADDI SP, SP, 1
    LI A0, 4556  ; (140,23)
    LI A1, 46
    LI A2, 90
    LI A3, 1
    CALL dock_rect
    LI A0, 5328  ; (144,27) PADS
    LI A1, dock_txt_3
    LI A2, 5
    LI A3, 1
    CALL dock_text
    LI A0, 7632  ; (144,39)
    LI A1, 16
    LI A2, 6
    LI A3, 3
    CALL dock_rect
    LI A0, 7652  ; (164,39)
    LI A1, 16
    LI A2, 6
    LI A3, 3
    CALL dock_rect
    ADDI T0, SP, -1
    LOAD T1, SB, T0
    BEQ T1, R0, dock_zero
    LI A0, 7825  ; (145,40)
    LI A1, 14
    LI A2, 4
    LI A3, 11
    CALL dock_rect
    ADDI T0, SP, -1
    LOAD T1, SB, T0
    LI T0, 1
    BEQ T1, T0, dock_one
    LI A0, 7845  ; (165,40)
    LI A1, 14
    LI A2, 4
    LI A3, 11
    CALL dock_rect
    LI A0, 9937  ; (145,51) 2/2
    LI A1, dock_txt_4
    LI A2, 11
    LI A3, 2
    CALL dock_text
    LI A0, 14928  ; (144,77) BAY
    LI A1, dock_txt_5
    LI A2, 6
    LI A3, 1
    CALL dock_text
    LI A0, 16464  ; (144,85) CLEAR
    LI A1, dock_txt_6
    LI A2, 11
    LI A3, 1
    CALL dock_text
    LI A0, 19728  ; (144,102) R REPLAY
    LI A1, dock_txt_7
    LI A2, 5
    LI A3, 1
    CALL dock_text
    BEQ R0, R0, dock_status_end
dock_one:
    LI A0, 9937  ; (145,51) 1/2
    LI A1, dock_txt_8
    LI A2, 9
    LI A3, 2
    CALL dock_text
    BEQ R0, R0, dock_task
dock_zero:
    LI A0, 9937  ; (145,51) 0/2
    LI A1, dock_txt_9
    LI A2, 9
    LI A3, 2
    CALL dock_text
dock_task:
    LI A0, 14736  ; (144,76) PUSH TO
    LI A1, dock_txt_10
    LI A2, 6
    LI A3, 1
    CALL dock_text
    LI A0, 16272  ; (144,84) A PAD
    LI A1, dock_txt_11
    LI A2, 6
    LI A3, 1
    CALL dock_text
    LI A0, 18397
    LI A1, 2
    CALL dock_blit
dock_status_end:
    ADDI SP, SP, -1
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET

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
    ADDI T0, T0, 192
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
    ADDI T6, T5, 192
    STORE A2, GP, T6
    ADDI T6, T6, 1
    STORE A2, GP, T6
dock_font_skip:
    ADD T5, T5, A3
    SRLI T4, T4, 1
    BNE T4, R0, dock_font_bit
    MULI T6, A3, 192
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
    .word 1,8,192,128,192,0,0,0
dock_input_desc:
    .word 1,10,1,0,0,0,0,0,0,0
dock_clock_desc:
    .word 1,8,0,0,0,0,0,0
dock_event:
    .space 20
dock_palette:
    .space 16
dock_pixels:
    .space 24576
; RIPPLE FREIGHT
dock_txt_0:
    .word 82,73,80,80,76,69,32,70,82,69,73,71,72,84,0
; BAY 01
dock_txt_1:
    .word 66,65,89,32,48,49,0
; ARROWS/WASD MOVE  R RESET  Q EXIT
dock_txt_2:
    .word 65,82,82,79,87,83,47,87,65,83,68,32,77,79,86,69,32,32,82,32,82,69,83,69,84,32,32,81,32,69,88,73,84,0
; PADS
dock_txt_3:
    .word 80,65,68,83,0
; 2/2
dock_txt_4:
    .word 50,47,50,0
; BAY
dock_txt_5:
    .word 66,65,89,0
; CLEAR
dock_txt_6:
    .word 67,76,69,65,82,0
; R REPLAY
dock_txt_7:
    .word 82,32,82,69,80,76,65,89,0
; 1/2
dock_txt_8:
    .word 49,47,50,0
; 0/2
dock_txt_9:
    .word 48,47,50,0
; PUSH TO
dock_txt_10:
    .word 80,85,83,72,32,84,79,0
; A PAD
dock_txt_11:
    .word 65,32,80,65,68,0
