"""Exercise the guest assembler-built interpreter with authentic listings and DOS scripts."""
import math
import re
import shutil
import subprocess

from fat_image import file_bytes


def check(vm, build, temp, master):
    disk = temp / "basic.img"
    shutil.copyfile(master, disk)

    def boot(commands):
        keys = "\n".join(commands) + "\nEXIT\n"
        guest = subprocess.run([vm, build / "bios.bin", "--disk", disk, "--jit", "--headless",
                                "--net", "off", "--audio", "off", "--bank-size", "64000",
                                "--code-memory", "512000", "--memory", "4096000",
                                "--seed", "42", "--input", keys, "--timeout", "45"],
                               capture_output=True, text=True, timeout=55, check=True)
        assert "Goodbye." in guest.stdout, guest.stdout[-1000:]
        return guest.stdout

    # Save, reboot, load from ordinary text, patch one line in Rift, and run it by name.
    src = ['10 PRINT "ANSWER ";21+21', '20 END']
    out = boot(["BASIC", src[1], '5 REM DELETE ME', src[0], "5", 'SAVE "VISITOR.BAS"',
                "NEW", "LOAD VISITOR.BAS", "LOAD MISSING.BAS", "LIST", "RUN", "BYE"])
    assert "?File error" in out and "\nANSWER  42 \n" in out, out
    assert file_bytes(disk.read_bytes(), b"VISITOR BAS").decode() == "\n".join(src) + "\n"
    out = boot(["RIFT VISITOR.BAS", '/21\rnlxi2\x1b:wq\rVISITOR.BAS'])
    assert "\nANSWER  43 \n" in out, out[-800:]

    out = boot(["BASIC", '10 GOTO 10', "RUN", "\x03NEW", "0 PRINT 2^3;TAB(4);2^-1",
                "20 ON INT(1.5+.5) GOTO 40,50", "40 PRINT 999", "50 END", "RUN",
                'DIM S$(2,3):S$(2,1)="Ri":S$(0,2)=S$(2,1)+"pple"',
                'PRINT MID$(S$(0,2),2,3);LEN(S$(2,1));CHR$(33);ASC("A")',
                'DIM T$(1)=["a","b"]:PRINT T$(1)', 'S$(3,0)="x"',
                'PRINT ABS(-2);",";INT(-1.5);",";VAL("-42xyz");",";1.25E+2',
                'PRINT SGN(0);",";SQR(42);",";ATN(-1);",";COS(0);",";TAN(.5);",";EXP(LOG(2))',
                'PRINT 1/0', 'PRINT 6*7', 'BYE'])
    for needle in ["?Break in line 10", "\n 8   0.5 \n", "\nipp 2 ! 65 \n", "\nb\n", "?Subscript",
                   "\n 2 ,-2 ,-42 , 125 \n", "?Division by zero", "\n 42 \n"]:
        assert needle in out, (needle, out)
    errors = ["100*400", "256*256", "32767.5+.5", "-32768-.5", "ABS(-32768)",
              "-(-32768)", "32768", "-32769", "1/.00002", "-32768/-1", "2^16"]
    arithmetic = boot(["BASIC", *["PRINT "+s for s in errors],
                       "PRINT -32768;32767.5;-.5^2", "PRINT -128*256", "PRINT 6*7", "BYE"])
    assert arithmetic.count("?Numeric overflow") == len(errors), arithmetic
    assert "-32768  32767.5 -0.25" in arithmetic and "\n 42 \n" in arithmetic, arithmetic
    assert "\n-32768 \n" in arithmetic
    numbers = re.search(r"(?m)^ 0 ,([ 0-9.,-]+)$", out)
    assert numbers, out
    for actual, expected in zip(map(float, numbers[1].split(",")),
                                (math.sqrt(42), -math.pi / 4, 1, math.tan(.5), 2), strict=True):
        assert abs(actual - expected) < .002, (actual, expected)

    out = boot([r"\BASIC\SORT", r"\BASIC\LOUT", "3", "5", "6", "7",
                r"BASIC \BASIC\LOUTNUM.BAS", "1", "2", "\x03"])
    assert "\n 1 \n 3 \n 4 \n 5 \n 6 \n 7 \n" in out and "\nLIGHTS OUT!!!\nYOU WON\n" in out, out
    boards = re.findall(r"(?m)^([01]{3})\n([01]{3})\n([01]{3})$", out.split("LOUTNUM.BAS")[-1])
    assert len(boards) >= 2, out
    assert int("".join(boards[0]), 2) ^ int("".join(boards[1]), 2) == 416, boards

    # Dispatch from another directory, explicit .BAS and extensionless PATH lookup.
    path_command = r"PATH \BASIC;\APPS\LANG"
    out = boot(["BASIC", '10 PRINT ARGC;":";ARG$(1)', '20 MKDIR "DEST"',
                '30 COPY ARG$(2),"DEST/OUT.TXT"', 'SAVE SCRIPT.BAS', "BYE",
                'SCRIPT "two words" VISITOR.BAS', path_command, "SHELF DEST",
                r"BASIC \SCRIPT.BAS again VISITOR.BAS"])
    assert '\n 2 :two words\n' in out and "\nOUT.TXT\n" in out and "?File error in line 20" in out, out
    out = boot(["TYPE DEST/OUT.TXT"])
    assert '10 PRINT "ANSWER ";21+22' in out, out
    # Rebuild a visitor's *edited* interpreter, using Rift and the shipped sources.
    modules = ("BASIC", "FLOW", "EVAL", "NUMBERS", "DISK", "STRINGS", "MATH")
    out = boot([r"CD \BASIC", "RIFT BASIC.ASM", "/82,69,65,68,89,10,0\ri63,\x1b:wq\rBUILD",
                "BASIC", "PRINT 21+21", "BYE", "BASIC SORT.BAS", r"COPY BASIC.RXE \FIRST.RXE"])
    assert all(f"RedAs wrote {m}.RPO and {m}.LST." in out for m in modules), out[-1200:]
    assert "Built BASIC.RXE" in out and "\n 42 \n?READY" in out and "\n 7 \n" in out, out[-1200:]
    # Rebuild the running image itself. Its code must still return to the next BASIC line.
    out = boot([r"CD \BASIC", "BASIC BUILD.BAS", r"COPY BASIC.RXE \KEEP.RXE"])
    assert "Built BASIC.RXE" in out, out[-1200:]
    keep = file_bytes(disk.read_bytes(), b"KEEP    RXE")
    assert keep and keep == file_bytes(disk.read_bytes(), b"FIRST   RXE")
    # Bad source with an old .RPO present must never reach LINK or touch the executable.
    out = boot([r"CD \BASIC", "RIFT FLOW.ASM", "iBOGUS\r\x1b:wq\rBUILD",
                r"COPY BASIC.RXE \AFTER.RXE"])
    assert "unknown instruction 'BOGUS'" in out and "?EXEC failed in line 70" in out, out[-1000:]
    assert "Linking BASIC.RXE" not in out and file_bytes(disk.read_bytes(), b"AFTER   RXE") == keep
    # Preserve FOR, GOSUB, DATA, aggregate values and argument state across nested EXECs.
    out = boot(["BASIC", '10 PRINT ARG$(1)', '20 EXEC "HELLO"', 'SAVE CHILD.BAS', "NEW",
                '10 DIM S$(1):S$(1)="saved":DATA 7,8', '20 FOR I=1 TO 2:GOSUB 100:NEXT I',
                '30 PRINT S$(1);ARG$(1):END', '100 EXEC "CHILD "+CHR$(34)+"two words"+CHR$(34)',
                '110 READ V:PRINT V:RETURN', 'SAVE PARENT.BAS', 'BYE', 'PARENT works',
                'BASIC', 'EXEC "MISSING",RC:PRINT RC', 'PRINT 1+1', 'BYE'])
    assert out.count("Hello from RXE") == 2 and out.count("\ntwo words\n") == 2, out[-1500:]
    assert "savedworks" in out and "\n 7 \n" in out and "\n 8 \n" in out, out[-1500:]
    assert "Bad command or file name" in out and "\n-3 \n" in out and "\n 2 \n" in out, out[-1000:]
    print("Guest BASIC, translated sort, both Lights Out listings, Rift editing, persistence and DOS scripts verified.")
