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
The drive is a 16 MiB FAT16 volume. The launcher extends the original 10 MiB
work disk on its first collection update. Visitor files keep their cluster
addresses, and the installer keeps the previous disk as a backup.
`EXIT` shuts down the guest. Use `--disk PATH` to boot an existing alternate
image with its own files. Relative paths are resolved from the caller's directory.

The machine has eight instruction banks and 64 data banks of 64,000 addresses
each. The shell starts on the terminal.

## Explore the applications

At the DOS prompt, type `APPS` to browse the collection a page at a time.
Press Space to continue or Q at a page break to return. Type any listed name
at the prompt to launch it. `TYPE C:\APPS.TXT` prints the full catalog.

The five category directories are under `C:\APPS` on the work disk.
From any directory you can enter `CUBE`. To explore its neighbors, enter
`CD \APPS\TEXT40`, then `DIR`. Both slash styles work, as do `.` and `..`.

`PATH` prints the search list. DOS checks the current directory first, then
each configured directory from left to right. A name with a directory or
drive prefix picks that location directly. An omitted extension tries the
exact name, then `.RXE`, then `.COM`.

`PATH \APPS\CONSOLE;\APPS\LANG` changes the list for this session.
`PATH ;` clears it. For a persistent change, edit the `path` entry under
`[shell]` in `C:\ROS.INI`. `TYPE C:\ROS.INI` displays the startup settings.
The launcher installs this file once and preserves subsequent edits.
The INI accepts semicolon-separated directories and full-line comments
beginning with `;` or `#`. With an empty or missing path the shell can still
run an app by its explicit path. For example, `C:\APPS\CONSOLE\HELLO`.

To edit the configuration from the Mac, exit rOS, then run these commands
from the repository root. Edit the local `ROS.INI` between the two commands.

```sh
mcopy -i ripple-ii/media/work.img ::/ROS.INI ./ROS.INI
node ripple-ii/tools/mkfat16.mjs --update --backup -o ripple-ii/media/work.img ./ROS.INI
```

An upgrade relocates previously bundled root programs into their category
directories. Visitor files, including cassette records and Forth dictionaries,
keep their locations.

The disk has 45 executables: all 44 C examples from the original collection
(including the network subdirectory), plus the rOS greeting, HELLO.

| Try | What to do |
| --- | --- |
| `CALC` | Enter `21`, `21`, `+` and `.` on separate lines. Lowercase `q` exits. |
| `FORTHDSK` | Enter `: ANSWER 21 21 + ;`, then `STORE` and `BYE`. On another boot, enter `FORTHDSK`, `LOAD`, then `ANSWER .` for 42. |
| `CUBE` | Watch the fixed-point wireframe rotate on the 40-by-25 character screen. |
| `DVUS` | Use the arrows and Z/X in the 160-by-100 RGB565 falling-block puzzle. |
| `HTTPSERV` | With a working network and DHCP, visit the address the guest prints on port 8080. |

In a live terminal the launcher enables the RGB window when a program uses it.
TEXT40 uses the terminal itself. Escape returns from graphics and networking
to DOS. Closing the RGB window also returns control to DOS.

Disk Forth's `STORE` creates the next numbered file in the root, starting at
`FORTH000.DIC`. `LOAD` opens the highest-numbered snapshot. The plain `FORTH`
and the earlier `CALC` are separate historical programs.

The networking examples use RVM's Ethernet device. NETMON, PING, DNSPING
and TCPECHO retain the original static network, with the guest at
192.168.64.250 and gateway at 192.168.64.1. The DHCP variants, HTTPGET
and HTTPSERV acquire a lease. HTTPGET expects an HTTP server at
192.168.64.1:8080, and TCPECHO expects an echo service at 192.168.64.1:7777.
A local Ethernet test peer can exercise these programs without internet.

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
| `apps/` | Program catalog and Ripple II editions that need local source changes |
| `tools/` | Catalog generator, FAT16 image builder and tests |
| `build/` | Generated assembly, objects, BIOS and system images |
| `media/` | The local persistent work disk |

To add a program, give it a unique DOS name of up to eight characters and add
a row to [the catalog](apps/catalog.tsv). The source column names a C file
without its extension. The build first looks under `apps/`, then under
`../c-test/examples/`. New programs and ports can live entirely under
`apps/`. Each executable links the Ripple II startup, INT21 console and
the library routines its source calls. Returning from `main` returns to DOS.
The TEXT40 and RGB565 editions share Escape handling and present frames at
the machine's clock rate.

```sh
make -C ripple-ii tools
make -C ripple-ii disk
make -C ripple-ii test
```

`make disk` builds a standalone `build/system.img`. Tests boot disposable
disk images and inspect their FAT entries and file bytes on the host.
