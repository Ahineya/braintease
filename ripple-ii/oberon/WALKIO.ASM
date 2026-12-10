; Text legends for the Oberon room, on the rOS console.
.code
OB_WalkIO_Help_P0:
    LI A1, walk_help
    BEQ R0, R0, walk_message
OB_WalkIO_Redraw_P0:
    ; Clear the status line and move to the top of the five-row room.
    LI A1, walk_redraw
    BEQ R0, R0, walk_message
OB_WalkIO_Bump_P0:
    LI A1, walk_bump
walk_message:
    MOVE A2, GP
    LI A0, 9
    BEQ R0, R0, ros_int21
.data
; "W A S D: move    Q: quit    @: you    #: wall\n"
walk_help:
    .word 87,32,65,32,83,32,68,58,32,109,111,118,101,32,32,32,32,81,58,32,113,117,105,116,32,32,32,32,64,58,32,121
    .word 111,117,32,32,32,32,35,58,32,119,97,108,108,10,0
walk_redraw:
    .word 13,27,91,50,75,27,91,53,65,0
; Leave the cursor on the status line for the next redraw.
walk_bump:
    .word 87,97,108,108,33,0
