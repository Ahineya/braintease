10 REM Lights Out, old-school-ish, bit operations

11 RANDOMIZE

14 board = 0

15 DIM nums(8) = [416, 464, 200, 308, 186, 89, 38, 23, 11]

16 GOSUB 700 : REM Generate the board

21 GOSUB 500 : REM Print the board

24 REM Main loop =================================================

25 IF board = 0 THEN 1000

30 INPUT turn

31 IF turn > 9 OR turn < 1 THEN PRINT "Enter 1-9:" : GOTO 30

35 board = board XOR nums(turn - 1)

40 GOSUB 500 : REM Print the board

50 GOTO 25

51 REM Main loop end =============================================

499 REM Printing the board

500 PRINT

510 PRINT BIN$(SHR(board, 6) AND 7, 3)

520 PRINT BIN$(SHR(board, 3) AND 7, 3)

530 PRINT BIN$(board AND 7, 3)

540 PRINT

600 RETURN

699 REM Simple Generator

700 FOR i = 0 TO 20

710 r = INT(RND * 9)

720 board = board XOR nums(r)

730 NEXT i

740 RETURN

1000 PRINT "Congratulations, you won!"

1010 END
