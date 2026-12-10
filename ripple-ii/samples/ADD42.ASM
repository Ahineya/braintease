; Add two numbers and print their ASCII character.
.code
start:
    LI    T0, 21
    ADDI  T0, T0, 21
    STORE T0, R0, R0   ; Console output: 42 is an asterisk.
    HALT
