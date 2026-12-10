# Ripple II rOS

Ripple II boots a FAT16 work disk to a DOS-style command prompt. Its BIOS,
IO.SYS, KERNEL.SYS, COMMAND.COM, application startup code and programs live
here. The guest started as a source fork of `c-test/examples/rOS` and
`runtime/ros` at `c162b694`. The historical rOS still has its own source
tree and launcher. The two systems share Rust RVM, RCC, the assembler and
linker, and common C library sources.

## Start the machine

From the repository root on macOS or Linux, run

```sh
./ripple-ii/run.command
```

The launcher builds any missing tools with Cargo, assembles the system, and
boots `ripple-ii/media/work.img`. It needs Python 3, Make and Node.js.
The drive is a 10 MiB FAT16 volume. Updates replace bundled system files and
programs while preserving visitor files, with one previous disk by default.
`EXIT` shuts down the guest. Use `--disk PATH` to boot an existing alternate
image with its own files. Relative paths are resolved from the caller's directory.

The machine has eight instruction banks and 64 data banks of 64,000 addresses
each. The shell starts on the terminal. HELLO, SIERP, BF and FORTH are ordinary
executables loaded from disk. To try the interpreter, enter

```text
FORTH
21 21 + .
BYE
```

## Bring a cassette to DOS

Start Ripple II with the original Ripple I demonstration tape.

```sh
./ripple-ii/run.command --tape rvm/examples/riplix16/first-42.wav
```

At the DOS prompt, enter

```text
TAPE GET FIRST42.RIT
DIR
EXIT
```

The recorder plays one record at its normal 300 baud. DOS verifies the header,
block numbers and CRCs and saves the exact RIT1 record, including its address
and checksums, under a new 8.3 name in the current directory. The reference
record is 42 bytes on disk. Boot again and `DIR` shows the same file. On a
multi-record cassette the next `TAPE GET` reads the next record. An existing
filename is reported before the motor starts. There must be an available
directory slot and enough free clusters for the file.
See the [cassette format](../docs/arch/ripple-i-cassette.md#wav-and-record-format-version-1).

## Work on the system

| Directory | Contents |
| --- | --- |
| `ros/` | BIOS, drivers, FAT16, kernel, executable loader and command shell |
| `sdk/` | Ripple II startup assembly, INT21 gateway, public rOS header and console I/O |
| `apps/` | Ripple II editions of HELLO, the Sierpiński triangle, the Brainfuck interpreter and Forth |
| `tools/` | FAT16 image builder and tests |
| `build/` | Generated assembly, objects, BIOS and system images |
| `media/` | The local persistent work disk |

To add a program, put its source in `apps/`, add its DOS filename to
`PROGRAMS` in the Makefile and declare the application object and any C
library objects it uses. The shared RXE rule links the Ripple II startup
code and INT21 console. Returning from `main` returns to the shell.

```sh
make -C ripple-ii tools
make -C ripple-ii disk
make -C ripple-ii test
```

`make disk` builds a standalone `build/system.img`. Tests boot disposable
disk images and inspect their FAT entries and file bytes on the host.
