"""Exercise the visitor's complete edit/build/run loop on a disposable work disk."""
import shutil
import subprocess
from pathlib import Path
from test_boot import HERE, file_bytes


def check(vm, build, temp, master):
    disk = temp / "developer.img"
    shutil.copyfile(master, disk)

    def boot(keys):
        args = [vm, build / "bios.bin", "--disk", disk, "--jit", "--headless",
                "--audio", "off", "--net", "off", "--bank-size", "64000",
                "--code-memory", "512000", "--memory", "4096000",
                "--timeout", "60", "--input", keys + "EXIT\n"]
        guest = subprocess.run(args, capture_output=True, text=True, check=True, timeout=75)
        assert "Goodbye." in guest.stdout, guest.stdout[-700:]
        return guest.stdout

    def contents(ext):
        return file_bytes(disk.read_bytes(), b"ADD42   " + ext.encode())

    def expect_run(commands, result):
        output = boot(commands)
        assert "\n" + result + "\nC:\\>" in output, output[-1200:]
        return output

    build_commands = "REDAS ADD42.ASM\nLINK ADD42.RPO\nADD42\n"
    expect_run(build_commands, "*")
    original = (HERE / "samples/ADD42.ASM").read_bytes()
    expected = original.replace(b"ADDI  T0, T0, 21", b"ADDI  T0, T0, 22")
    expect_run("RIFT ADD42.ASM\n/21\rnlxi2\x1b:wq\r" + build_commands, "+")
    assert contents("ASM") == expected
    assert b"000A 000F 000F 0016" in contents("LST")
    assert b"RedAs / Red Assembly" in contents("LST") and b"; Add two numbers" in contents("LST")
    expect_run("ADD42\n", "+")  # cold boot, using only the saved RXE

    # Compare the actual guest object against the portable host assembler.
    source, host_object = temp / "EDIT.ASM", temp / "expected.rpo"
    source.write_bytes(expected)
    subprocess.run([build / "bootstrap-as", source, "-o", host_object], check=True)
    assert contents("RPO") == host_object.read_bytes()

    old_obj, old_lst, old_exe = (contents(ext) for ext in ("RPO", "LST", "RXE"))
    out = boot("RIFT ADD42.ASM\niBOGUS\r\x1b:wq\rASM ADD42.ASM\n")
    assert "ADD42.ASM:1: unknown instruction 'BOGUS'" in out, out[-500:]
    assert contents("RPO") == old_obj and contents("LST") == old_lst

    # Use a tail jump to an external routine so the DOS startup's return survives.
    main, helper = temp / "MAIN.ASM", temp / "HELPER.ASM"
    main.write_text(".code\nstart:\n    BEQ R0, R0, write_char\n")
    helper.write_text(".data\ncharacter:\n.word 64\n.code\nwrite_char:\n"
                      "    LI T0, %data_bank(character)\n    LI T1, %data_offset(character)\n"
                      "    LOAD T2, T0, T1\n    STORE T2, R0, R0\n"
                      "    LI T0, 10\n    STORE T0, R0, R0\n    RET\n")
    subprocess.run(["node", HERE / "tools/mkfat16.mjs", "--update", "-o", disk,
                    f"{main}:SRC/MAIN.ASM", f"{helper}:SRC/HELPER.ASM"], check=True)
    out = boot("CD SRC\nASM MAIN.ASM\nASM HELPER.ASM\nLINK MAIN.RPO HELPER.RPO\n"
               "TYPE MAIN.LST\nTYPE HELPER.LST\nMAIN\nLINK MAIN.RPO\nMAIN\n")
    assert out.count("\n@\nC:\\SRC>") == 2 and "undefined symbol 'write_char'" in out, out[-1500:]
    assert " R      BEQ R0, R0, write_char" in out and "D 000000" in out
    # An invalid rebuild cannot destroy the existing runnable root executable either.
    expect_run("ADD42\n", "+")
    assert contents("RXE") == old_exe
    print("Guest Rift, RedAs/ASM listing, host object parity, LINK, multiple modules, failure and cold boot verified.")
