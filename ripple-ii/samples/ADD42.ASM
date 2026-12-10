; Add two numbers and print their ASCII character.
.code
start:
    LI    T0, 21
    ADDI  T0, T0, 21
    STORE T0, R0, R0   ; 42 prints an asterisk.
    LI    T0, 10       ; Newline before the DOS prompt.
    STORE T0, R0, R0
    RET
