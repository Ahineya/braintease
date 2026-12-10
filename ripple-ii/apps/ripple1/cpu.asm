; Ripple II application overlay. I5 is the RXE; I6..7 and D40..43 are
; guest RAM. D44..52 is the cassette. D53 is the MMU tree and D54 the IRQ
; stack. D55..63 hold optional cassette recordings. All lie outside the shell and its suspended EXEC image (D8..31).
.code
ri_roots:
    CSRW A0,15
    CSRW A1,17
    CSRW A2,13
    LI T0,3
    CSRW T0,27
    RET
ri_extensions:
    CSRR RV0,28
    RET
ri_flush:
    CSRW A0,27
    RET
ri_read:
    LOAD RV0,A0,A1
    RET
ri_write:
    STORE A2,A0,A1
    RET

; Resolve the rcc far-pointer bank for the four instruction cells.
ri_fetch:
    LOADC R0,A0,A1
    LI T0,-2
    BNE A3,T0,fetch_global
    MOVE A3,SB
fetch_global:
    LI T0,-1
    BNE A3,T0,fetch_cells
    MOVE A3,GP
fetch_cells:
    STORE X0,A3,A2
    INC A2
    STORE X1,A3,A2
    INC A2
    STORE X2,A3,A2
    INC A2
    STORE X3,A3,A2
    RET

ri_deposit:
    LI T0,-2
    BNE A3,T0,deposit_global
    MOVE A3,SB
deposit_global:
    LI T0,-1
    BNE A3,T0,deposit_cells
    MOVE A3,GP
deposit_cells:
    LOAD X0,A3,A2
    INC A2
    LOAD X1,A3,A2
    INC A2
    LOAD X2,A3,A2
    INC A2
    LOAD X3,A3,A2
    STORC R0,A0,A1
    RET

ri_clear:
    LI T0,40
    LI T2,64000
    LI T3,44
clear_bank:
    LI T1,0
clear_word:
    STORE R0,T0,T1
    INC T1
    BNE T1,T2,clear_word
    INC T0
    BNE T0,T3,clear_bank
    LI T0,53
    LI T1,0
    LI T3,8192
clear_tables:
    STORE R0,T0,T1
    INC T1
    BNE T1,T3,clear_tables
    LI T0,6
    LI X0,0x42
    LI X1,0
    LI X2,0
    LI X3,0
    LI T3,8
clear_code_bank:
    LI T1,0
clear_instruction:
    STORC R0,T0,T1
    INC T1
    BNE T1,T2,clear_instruction
    INC T0
    BNE T0,T3,clear_code_bank
    RET

; The firmware is linked for guest bank zero. Reconstitute its four-cell
; instructions and byte-per-cell data from the original RLINK payload.
ri_install:
    LI T0,%data_offset(ri_code)
    LI T1,%data_offset(ri_data)
    LI T2,6
    LI T3,0
    LI T5,8
copy_instruction:
    LOAD X0,GP,T0
    ADDI T0,T0,2
    LOAD X1,GP,T0
    INC T0
    LOAD T4,GP,T0
    INC T0
    SLL T4,T4,T5
    OR X1,X1,T4
    LOAD X2,GP,T0
    INC T0
    LOAD T4,GP,T0
    INC T0
    SLL T4,T4,T5
    OR X2,X2,T4
    LOAD X3,GP,T0
    INC T0
    LOAD T4,GP,T0
    INC T0
    SLL T4,T4,T5
    OR X3,X3,T4
    STORC R0,T2,T3
    INC T3
    BNE T0,T1,copy_instruction
    LI T1,%data_offset(ri_data_end)
    LI T2,40
    LI T3,1032
copy_data:
    LOAD T4,GP,T0
    STORE T4,T2,T3
    INC T0
    INC T3
    BNE T0,T1,copy_data
    RET

; Save DOS state in the RXE data bank. The IRQ enable word is restored last.
ri_enter:
    LI T0,%data_offset(ri_dos)
    LI T1,22
    LOAD T2,R0,T1
    STORE R0,R0,T1
    STORE T2,GP,T0
    INC T0
    CSRR T2,5
    STORE T2,GP,T0
    INC T0
    CSRR T2,6
    STORE T2,GP,T0
    INC T0
    CSRR T2,3
    STORE T2,GP,T0
    INC T0
    CSRR T2,4
    STORE T2,GP,T0
    INC T0
    CSRR T2,13
    STORE T2,GP,T0
    INC T0
    CSRR T2,14
    STORE T2,GP,T0
    INC T0
    CSRR T2,15
    STORE T2,GP,T0
    INC T0
    CSRR T2,16
    STORE T2,GP,T0
    INC T0
    CSRR T2,17
    STORE T2,GP,T0
    INC T0
    CSRR T2,20
    STORE T2,GP,T0
    INC T0
    CSRR T2,21
    STORE T2,GP,T0
    INC T0
    LI T1,24
    LOAD T2,R0,T1
    STORE T2,GP,T0
    INC T0
    LI T1,25
    LOAD T2,R0,T1
    STORE T2,GP,T0
    INC T0
    LI T1,27
    LOAD T2,R0,T1
    STORE T2,GP,T0
    INC T0
    LI T1,28
    LOAD T2,R0,T1
    STORE T2,GP,T0
    CSRW R0,4
    CSRW R0,3
    LI T0,53
    CSRW T0,14
    CSRW R0,15
    CSRW T0,16
    LI T0,512
    CSRW T0,17
    CSRW PCB,20
    LI T0,%offset(ri_trap)
    CSRW T0,21
    LI T1,24
    STORE PCB,R0,T1
    INC T1
    STORE T0,R0,T1
    LI T0,54
    CSRW T0,5
    LI T0,1
    CSRW T0,6
    LI T0,13
    CSRW T0,13
    LI RA,0
    LI RAB,0
    LI RV0,0
    LI RV1,0
    LI A0,0
    LI A1,0
    LI A2,0
    LI A3,0
    LI X0,0
    LI X1,0
    LI X2,0
    LI X3,0
    LI T0,0
    LI T1,0
    LI T2,0
    LI T3,0
    LI T4,0
    LI T5,0
    LI T6,0
    LI T7,0
    LI S0,0
    LI S1,0
    LI S2,0
    LI S3,0
    LI SC,0
    LI SB,0
    LI SP,0
    LI FP,0
    LI GP,0
    ENTERU R0,R0,R0

; IRQ and exception enter on D54:0001. Preserve the guest before using
; any register. IRET itself restores PC, PCB, SB, SP, FP from the CSRs.
ri_trap:
    INC SP
    INC SP
    INC SP
    STORE RA,SB,SP
    INC SP
    STORE RAB,SB,SP
    INC SP
    STORE RV0,SB,SP
    INC SP
    STORE RV1,SB,SP
    INC SP
    STORE A0,SB,SP
    INC SP
    STORE A1,SB,SP
    INC SP
    STORE A2,SB,SP
    INC SP
    STORE A3,SB,SP
    INC SP
    STORE X0,SB,SP
    INC SP
    STORE X1,SB,SP
    INC SP
    STORE X2,SB,SP
    INC SP
    STORE X3,SB,SP
    INC SP
    STORE T0,SB,SP
    INC SP
    STORE T1,SB,SP
    INC SP
    STORE T2,SB,SP
    INC SP
    STORE T3,SB,SP
    INC SP
    STORE T4,SB,SP
    INC SP
    STORE T5,SB,SP
    INC SP
    STORE T6,SB,SP
    INC SP
    STORE T7,SB,SP
    INC SP
    STORE S0,SB,SP
    INC SP
    STORE S1,SB,SP
    INC SP
    STORE S2,SB,SP
    INC SP
    STORE S3,SB,SP
    INC SP
    STORE SC,SB,SP
    INC SP
    INC SP
    INC SP
    INC SP
    STORE GP,SB,SP
    INC SP
    LI T0,2
    CSRR T1,0
    STORE T1,SB,T0
    LI T0,3
    CSRR T1,1
    STORE T1,SB,T0
    LI T0,29
    CSRR T1,7
    STORE T1,SB,T0
    LI T0,30
    CSRR T1,8
    STORE T1,SB,T0
    LI T0,31
    CSRR T1,9
    STORE T1,SB,T0
    LI T0,33
    CSRR T1,22
    STORE T1,SB,T0
    LI T0,34
    CSRR T1,23
    STORE T1,SB,T0
    LI T0,35
    CSRR T1,24
    STORE T1,SB,T0
    LI T0,1
    STORE R0,SB,T0
    CSRW R0,3
    LI T0,2
    CSRW T0,10
    LI T1,23
    STORE T0,R0,T1
    LI SP,64
    MOVE FP,SP
    LI GP,32
    LI A0,1
    MOVE A1,SB
    CALL ri_handle
    LI T0,3
    BEQ RV0,T0,ri_leave
    ; Keep the requested interval in the saved R0 slot, which is always zero
    ; in a guest snapshot. Set the timer only at the very end of restoration.
    LI T0,1
    LI T1,0
    BEQ RV0,R0,set_period
    LI T1,8192
    BEQ RV0,T0,set_period
    LI T1,3
set_period:
    STORE T1,SB,T0
    LI T1,2
    CSRW T1,2
    LI SP,2
    LOAD T1,SB,SP
    CSRW T1,0
    LI SP,3
    LOAD T1,SB,SP
    CSRW T1,1
    LI SP,29
    LOAD T1,SB,SP
    CSRW T1,7
    LI SP,30
    LOAD T1,SB,SP
    CSRW T1,8
    LI SP,31
    LOAD T1,SB,SP
    CSRW T1,9
    LI SP,4
    LOAD RA,SB,SP
    LI SP,5
    LOAD RAB,SB,SP
    LI SP,6
    LOAD RV0,SB,SP
    LI SP,7
    LOAD RV1,SB,SP
    LI SP,8
    LOAD A0,SB,SP
    LI SP,9
    LOAD A1,SB,SP
    LI SP,10
    LOAD A2,SB,SP
    LI SP,11
    LOAD A3,SB,SP
    LI SP,12
    LOAD X0,SB,SP
    LI SP,13
    LOAD X1,SB,SP
    LI SP,14
    LOAD X2,SB,SP
    LI SP,15
    LOAD X3,SB,SP
    LI SP,16
    LOAD T0,SB,SP
    LI SP,17
    LOAD T1,SB,SP
    LI SP,18
    LOAD T2,SB,SP
    LI SP,19
    LOAD T3,SB,SP
    LI SP,20
    LOAD T4,SB,SP
    LI SP,21
    LOAD T5,SB,SP
    LI SP,22
    LOAD T6,SB,SP
    LI SP,23
    LOAD T7,SB,SP
    LI SP,24
    LOAD S0,SB,SP
    LI SP,25
    LOAD S1,SB,SP
    LI SP,26
    LOAD S2,SB,SP
    LI SP,27
    LOAD S3,SB,SP
    LI SP,32
    LOAD GP,SB,SP
    LI SP,1
    LOAD SC,SB,SP
    LI SP,28
    CSRW SC,3
    LOAD SC,SB,SP
    IRET

ri_leave:
    LI T0,%offset(ri_return)
    CSRW T0,0
    CSRW PCB,1
    CSRW R0,25
    CSRW R0,2
    IRET
ri_return:
    CSRW R0,13
    LI SB,33
    LI SP,1
    LI FP,1
    LI GP,32
    LI T0,%data_offset(ri_dos)
    INC T0
    LOAD T2,GP,T0
    BEQ T2,R0,disabled_stack
    CSRW T2,5
disabled_stack:
    INC T0
    LOAD T2,GP,T0
    CSRW T2,6
    INC T0
    LOAD T2,GP,T0
    CSRW T2,3
    INC T0
    LOAD T2,GP,T0
    CSRW T2,4
    INC T0
    LOAD T2,GP,T0
    CSRW T2,13
    INC T0
    LOAD T2,GP,T0
    CSRW T2,14
    INC T0
    LOAD T2,GP,T0
    CSRW T2,15
    INC T0
    LOAD T2,GP,T0
    CSRW T2,16
    INC T0
    LOAD T2,GP,T0
    CSRW T2,17
    INC T0
    LOAD T2,GP,T0
    CSRW T2,20
    INC T0
    LOAD T2,GP,T0
    CSRW T2,21
    INC T0
    LOAD T2,GP,T0
    LI T1,24
    STORE T2,R0,T1
    INC T0
    LOAD T2,GP,T0
    LI T1,25
    STORE T2,R0,T1
    INC T0
    LOAD T2,GP,T0
    LI T1,27
    STORE T2,R0,T1
    INC T0
    LOAD T2,GP,T0
    LI T1,28
    STORE T2,R0,T1
    LI T0,%data_offset(ri_dos)
    LOAD T2,GP,T0
    LI T1,22
    STORE T2,R0,T1
    CALL ri_result
    MOVE A1,RV0
    LI A0,76
    CALL ros_int21
    HALT
.data
ri_dos: .space 16
