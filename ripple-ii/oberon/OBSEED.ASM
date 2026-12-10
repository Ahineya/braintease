; Cold-build seed for ObChar.Kind. Stage zero translates OBCHAR.MOD.
; The distributed OBC links the generated OBCHAR.RPO in this slot.
.code
OB_ObChar_Kind_F1:
    ADDI T0, A0, -48
    LI T1, 10
    SLTU RV0, T0, T1
    BNE RV0, R0, seed_done
    ORI T0, A0, 32
    ADDI T0, T0, -97
    LI T1, 26
    SLTU RV0, T0, T1
    SLLI RV0, RV0, 1
seed_done:
    RET
