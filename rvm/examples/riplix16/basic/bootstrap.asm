; Ripple I platform services for the shared RedAs BASIC interpreter.
; The monitor loads this small bootstrap at I 1:0200. It checks and loads
; the interpreter code, then its initialized data, before entering BASIC.
; Preserve the monitor context outside that destination for BYE and boot errors.
.code
cassette_entry:
    LI T0, 1
    LI T1, 0x17F8
    STORE RA, T0, T1
    INC T1
    STORE RAB, T0, T1
    INC T1
    STORE GP, T0, T1
    INC T1
    STORE SB, T0, T1
    INC T1
    STORE SP, T0, T1
    LI GP, 1
    LI SB, 1
    LI SP, 0x1800
    LI T1, 0x17FD
    STORE R0, GP, T1
    CALL tape_load
    LI T0, 3
    LI T1, 0x84
    LOAD T0, T0, T1
    BNE T0, R0, boot_error
    LI T1, 0x17FD
    LI T0, 1
    STORE T0, GP, T1
    CALL tape_load
    LI T0, 3
    LI T1, 0x84
    LOAD T0, T0, T1
    BNE T0, R0, boot_error
    LI T1, 0x17FD
    LI T0, 2
    STORE T0, GP, T1
    JAL R0, 0, start
boot_error:
    LI T0, 63
    STORE T0, R0, R0
    LI T0, 84
    STORE T0, R0, R0
    LI T0, 65
    STORE T0, R0, R0
    LI T0, 80
    STORE T0, R0, R0
    LI T0, 69
    STORE T0, R0, R0
    LI T0, 10
    STORE T0, R0, R0
monitor_return:
    LI T0, 1
    LI T1, 0x17F8
    LOAD RA, T0, T1
    INC T1
    LOAD RAB, T0, T1
    INC T1
    LOAD GP, T0, T1
    INC T1
    LOAD SB, T0, T1
    INC T1
    LOAD SP, T0, T1
    RET

; The active stage restricts the destination BEFORE the driver deposits data.
; D1:17FD is 0 for interpreter code, 1 for static data, 2 for visitor source.
tape_guard:
    LI T0, 0xD0
    LOAD T4, S1, T0
    INC T0
    LOAD T1, S1, T0
    INC T0
    LOAD T2, S1, T0
    INC T0
    LOAD A0, S1, T0
    LI T3, 1
    LI T0, 0x17FD
    LOAD T0, GP, T0
    BEQ T0, R0, guard_code
    BNE T4, T3, tape_range_error
    BNE T0, T3, guard_listing
    BNE T1, T3, tape_range_error
    BNE T2, R0, tape_range_error
    LI T0, static_end
    BNE A0, T0, tape_range_error
    JAL R0, 0, tape_validate_range
guard_code:
    BNE T4, R0, tape_range_error
    BNE T1, T3, tape_range_error
    LI T0, runtime_begin
    BNE T2, T0, tape_range_error
    LI T2, runtime_end
    SUB T2, T2, T0
    BNE A0, T2, tape_range_error
    JAL R0, 0, tape_validate_range
guard_listing:
    LI T0, 2
    BNE T1, T0, tape_range_error
    LI T0, 0x8000
    BNE T2, T0, tape_range_error
    JAL R0, 0, tape_validate_range
