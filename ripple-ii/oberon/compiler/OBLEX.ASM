; S0 walks source. S1 is the token kind (ASCII for punctuation, 0 for EOF).
; S2 points to an interned identifier or to the current decimal spelling.
; Scanning is case sensitive. Keywords are consecutive tokens from 258.
.code
lex_init:
    LI S0, source
    LI T0, 1
    LI T7, source_line
    STORE T0, GP, T7
    LI T0, names
    LI T7, names_end
    STORE T0, GP, T7
    BEQ R0, R0, next_token

; Equality of two NUL-terminated strings. Uses A0,A1,T0,T1.
text_equal:
    LOAD T0, GP, A0
    LOAD T1, GP, A1
    BNE T0, T1, unequal
    BEQ T0, R0, equal
    ADDI A0, A0, 1
    ADDI A1, A1, 1
    BEQ R0, R0, text_equal
equal:
    LI RV0, 1
    RET
unequal:
    LI RV0, 0
    RET

next_token:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
lex_skip:
    LOAD S1, GP, S0
    BEQ S1, R0, lex_done
    LI T0, 33
    SLTU T0, S1, T0
    BEQ T0, R0, lex_comment
    CALL consume_char
    BEQ R0, R0, lex_skip
lex_comment:
    LI T0, 40
    BNE S1, T0, lex_start
    ADDI T0, S0, 1
    LOAD T1, GP, T0
    LI T0, 42
    BNE T1, T0, lex_start
    ADDI S0, S0, 2
    LI T4, 1
comment_loop:
    LOAD S1, GP, S0
    BEQ S1, R0, open_comment
    CALL consume_char
    LOAD T1, GP, S0
    LI T2, 40
    LI T3, 42
    BNE S1, T2, comment_close
    BNE T1, T3, comment_loop
    ADDI T4, T4, 1
    ADDI S0, S0, 1
    BEQ R0, R0, comment_loop
comment_close:
    BNE S1, T3, comment_loop
    LI T2, 41
    BNE T1, T2, comment_loop
    ADDI S0, S0, 1
    ADDI T4, T4, -1
    BNE T4, R0, comment_loop
    BEQ R0, R0, lex_skip
open_comment:
    LI A0, oblex_str_1
    BEQ R0, R0, compile_error
lex_start:
    LI T0, 34                   ; one printable ASCII character in quotes
    BNE S1, T0, lex_unquoted
    ADDI T1, S0, 1
    LOAD S2, GP, T1
    LI T2, 32
    BLT S2, T2, bad_character
    LI T2, 126
    BLT T2, S2, bad_character
    ADDI T1, T1, 1
    LOAD T2, GP, T1
    BNE T2, T0, bad_character
    ADDI S0, T1, 1
    LI S1, 303
    BEQ R0, R0, lex_done
bad_character:
    LI A0, character_message
    BEQ R0, R0, compile_error
lex_unquoted:
    CALL lex_class
    LI T0, 2
    BEQ RV0, T0, lex_name
    BNE RV0, R0, lex_number
    ADDI S0, S0, 1
    ; Two-character punctuation must be contiguous. Tokens 300..302
    ; are outside the keyword range.
    LOAD T0, GP, S0
    LI T1, 61                  ; =
    BNE T0, T1, lex_done
    LI T0, 58                  ; :=
    LI T1, 300
    BEQ S1, T0, lex_pair
    LI T0, 60                  ; <=
    LI T1, 301
    BEQ S1, T0, lex_pair
    LI T0, 62                  ; >=
    LI T1, 302
    BNE S1, T0, lex_done
lex_pair:
    MOVE S1, T1
    ADDI S0, S0, 1
    BEQ R0, R0, lex_done

lex_name:
    LI T4, spelling
    LI T5, 0
name_loop:
    LI T0, 31
    BGE T5, T0, name_long
    STORE S1, GP, T4
    ADDI T4, T4, 1
    ADDI T5, T5, 1
    ADDI S0, S0, 1
    LOAD S1, GP, S0
    CALL lex_class
    BNE RV0, R0, name_loop
    STORE R0, GP, T4
    LI T4, keywords
    LI S1, 258
keyword_loop:
    LOAD T0, GP, T4
    BEQ T0, R0, identifier
    LI A0, spelling
    MOVE A1, T4
    CALL text_equal
    BNE RV0, R0, lex_done
keyword_next:
    LOAD T0, GP, T4
    ADDI T4, T4, 1
    BNE T0, R0, keyword_next
    ADDI S1, S1, 1
    BEQ R0, R0, keyword_loop
identifier:
    LI S1, 256
    LI S2, names
    LI T7, names_end
    LOAD T4, GP, T7
intern_loop:
    BEQ S2, T4, intern_add
    MOVE A0, S2
    LI A1, spelling
    CALL text_equal
    BNE RV0, R0, lex_done
intern_next:
    LOAD T0, GP, S2
    ADDI S2, S2, 1
    BNE T0, R0, intern_next
    BEQ R0, R0, intern_loop
intern_add:
    ADD T0, S2, T5
    LI T1, names_limit
    SLTU T0, T0, T1
    BEQ T0, R0, name_full
    LI A0, spelling
    MOVE A1, S2
    CALL copy_text
    ADDI A1, A1, 1
    LI T7, names_end
    STORE A1, GP, T7
    BEQ R0, R0, lex_done
name_long:
    LI A0, oblex_str_2
    BEQ R0, R0, compile_error
name_full:
    LI A0, oblex_str_3
    BEQ R0, R0, compile_error

lex_number:
    LI S2, spelling
    MOVE T4, S2
    LI T5, 0
number_loop:
    ADDI T3, S1, -48
    LI T1, 3276
    BLT T1, T5, big_literal
    BNE T1, T5, number_append
    LI T1, 7
    BLT T1, T3, big_literal
number_append:
    ; Drop leading zeros so RedAs sees a decimal number, including 008.
    BNE T5, R0, number_store
    BEQ T3, R0, number_next
number_store:
    MULI T5, T5, 10
    ADD T5, T5, T3
    STORE S1, GP, T4
    ADDI T4, T4, 1
number_next:
    ADDI S0, S0, 1
    LOAD S1, GP, S0
    CALL lex_class
    LI T0, 1
    BEQ RV0, T0, number_loop
    BNE T4, S2, number_end
    LI T0, 48
    STORE T0, GP, T4
    ADDI T4, T4, 1
number_end:
    LI T7, literal_value
    STORE T5, GP, T7
    STORE R0, GP, T4
    LI S1, 257
lex_done:
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
big_literal:
    LI A0, oblex_str_4
    BEQ R0, R0, compile_error

; The Oberon procedure may use scratch registers. T4/T5 hold the
; current spelling cursor and length/value across this call.
lex_class:
    STORE RA, SB, SP
    ADDI SP, SP, 1
    STORE RAB, SB, SP
    ADDI SP, SP, 1
    STORE T4, SB, SP
    ADDI SP, SP, 1
    STORE T5, SB, SP
    ADDI SP, SP, 1
    MOVE A0, S1
    CALL OB_ObChar_Kind_F1
    ADDI SP, SP, -1
    LOAD T5, SB, SP
    ADDI SP, SP, -1
    LOAD T4, SB, SP
    ADDI SP, SP, -1
    LOAD RAB, SB, SP
    ADDI SP, SP, -1
    LOAD RA, SB, SP
    RET
consume_char:
    ADDI S0, S0, 1
    LI T0, 10
    BEQ S1, T0, newline_seen
    LI T0, 13
    BNE S1, T0, consume_done
    LOAD T0, GP, S0
    LI T1, 10
    BEQ T0, T1, consume_done
newline_seen:
    LI T7, source_line
    LOAD T0, GP, T7
    ADDI T0, T0, 1
    LI T7, source_line
    STORE T0, GP, T7
consume_done:
    RET

expect_token:
    BNE A0, S1, unexpected
    BEQ R0, R0, next_token
unexpected:
    ; Build the expected token message using the same keyword table as the lexer.
    LI T0, expected_spelling
    LI T1, 258
    BGE A0, T1, expected_keyword
    STORE A0, GP, T0
    ADDI T0, T0, 1
    STORE R0, GP, T0
    BEQ R0, R0, report_expected
expected_keyword:
    SUB T2, A0, T1
    LI A0, keywords
skip_expected_name:
    BEQ T2, R0, found_expected
skip_expected_char:
    LOAD T1, GP, A0
    ADDI A0, A0, 1
    BNE T1, R0, skip_expected_char
    ADDI T2, T2, -1
    BEQ R0, R0, skip_expected_name
found_expected:
    MOVE A1, T0
    CALL copy_text
report_expected:
    LI A0, expected_message
    BEQ R0, R0, compile_error
.data
; "expected one printable ASCII character between quotes"
character_message:
    .word 101,120,112,101,99,116,101,100,32,111,110,101,32,112,114,105,110,116,97,98,108,101,32,65,83,67,73,73,32,99,104,97,114,97,99,116,101,114,32,98,101,116,119,101,101,110,32,113,117,111,116,101,115,0
literal_value:
    .space 1
names_end:
    .space 1
names:
    .space 2048
names_limit:
spelling:
    .space 32
source_line:
    .space 1
keywords:
    .word 77,79,68,85,76,69,0  ; MODULE
    .word 73,77,80,79,82,84,0  ; IMPORT
    .word 80,82,79,67,69,68,85,82,69,0  ; PROCEDURE
    .word 73,78,84,69,71,69,82,0  ; INTEGER
    .word 66,69,71,73,78,0  ; BEGIN
    .word 82,69,84,85,82,78,0  ; RETURN
    .word 69,78,68,0  ; END
    .word 65,82,82,65,89,0  ; ARRAY
    .word 66,89,0  ; BY
    .word 67,65,83,69,0  ; CASE
    .word 67,79,78,83,84,0  ; CONST
    .word 68,73,86,0  ; DIV
    .word 68,79,0  ; DO
    .word 69,76,83,69,0  ; ELSE
    .word 69,76,83,73,70,0  ; ELSIF
    .word 69,88,73,84,0  ; EXIT
    .word 70,79,82,0  ; FOR
    .word 73,70,0  ; IF
    .word 73,78,0  ; IN
    .word 73,83,0  ; IS
    .word 77,79,68,0  ; MOD
    .word 78,73,76,0  ; NIL
    .word 79,70,0  ; OF
    .word 79,82,0  ; OR
    .word 80,79,73,78,84,69,82,0  ; POINTER
    .word 82,69,67,79,82,68,0  ; RECORD
    .word 82,69,80,69,65,84,0  ; REPEAT
    .word 84,72,69,78,0  ; THEN
    .word 84,79,0  ; TO
    .word 84,89,80,69,0  ; TYPE
    .word 85,78,84,73,76,0  ; UNTIL
    .word 86,65,82,0  ; VAR
    .word 87,72,73,76,69,0  ; WHILE
    .word 87,73,84,72,0  ; WITH
    .word 84,82,85,69,0  ; TRUE
    .word 70,65,76,83,69,0  ; FALSE
    .word 0
expected_message:
    .word 101,120,112,101,99,116,101,100,32  ; expected (followed by spelling)
expected_spelling:
    .space 12

.data
; NUL-terminated text in guest cells.
; "unterminated comment"
oblex_str_1:
    .word 117,110,116,101,114,109,105,110,97,116,101,100,32,99,111,109,109,101,110,116,0
; "identifier exceeds 31 characters"
oblex_str_2:
    .word 105,100,101,110,116,105,102,105,101,114,32,101,120,99,101,101,100,115,32,51,49,32,99,104,97,114,97,99,116,101,114,115
    .word 0
; "identifier table full"
oblex_str_3:
    .word 105,100,101,110,116,105,102,105,101,114,32,116,97,98,108,101,32,102,117,108,108,0
; "integer literal exceeds 32767"
oblex_str_4:
    .word 105,110,116,101,103,101,114,32,108,105,116,101,114,97,108,32,101,120,99,101,101,100,115,32,51,50,55,54,55,0
