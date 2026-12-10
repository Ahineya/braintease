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
boots `ripple-ii/media/work.img`. It needs Python 3, Make, Node.js and a host C compiler.
The drive is a 32 MiB FAT16 volume. The launcher grows earlier 10 and 16 MiB
work disks when installing the tools. Visitor files keep their cluster
numbers, and the installer keeps the previous disk as a backup.
`EXIT` shuts down the guest. Use `--disk PATH` to boot an existing alternate
image with its own files. Relative paths are resolved from the caller's directory.

The launcher sends Ctrl-C to the guest terminal. Ctrl-] exits the host VM.

The machine has eight instruction banks and 64 data banks of 64,000 addresses
each. The shell starts on the terminal.

## Boot on the Brainfuck CPU

Run `./ripple-ii/run-bf.command` for the serial DOS prompt. The launcher copies
the work disk into a disposable session. When the work disk is absent or in use, it builds
a fresh volume there. Use `--disk FILE` to select another FAT16 disk.
Changes made at the DOS prompt last until this session exits.

The default BIOS, IO.SYS and KERNEL.SYS use the guest's FAT16 cluster chain
and the bulk storage device to transfer SYS1 instructions and data. COMMAND.COM
and the application files come from the drive. RBF executes the guest on the
16-bit Brainfuck CPU with IRQ support, eight instruction banks and 64 RAM
banks of 64,000 addresses each. The first launch also builds the host tools.

Use `--stock` for the original BIOS and the system files already on the disk.
Its scalar loader reads eight individual octets for each guest instruction.
To exercise the bulk boot in batch mode from the repository root:

```sh
printf 'TYPE ROS.INI\rEXIT\r' | ./ripple-ii/run-bf.command
```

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

The disk includes all 44 historical C examples, the rOS greeting HELLO, Commander, and Rift.

### Manage the work disk

Type `nc` at the DOS prompt. The left panel opens at `C:\APPS` and the right
at your current directory. Each has its own selection and scroll position.
Use Tab to switch, Up/Down to select, Enter to open, and Backspace to go up.
Home, End, PgUp and PgDn work in the panels.

| Key | Action |
| --- | --- |
| F3 or V | View a file. Space advances a page, PgUp goes back, Q or Esc returns. |
| F4 or E | Open the selected file in Rift. Quitting restores both panel selections. |
| F5 or C | Copy a file. Enter accepts the proposed path in the opposite panel. |
| F6 or M | Move a file or directory. Type a bare new name to rename it in place. |
| F7 or N | Create a directory in the active panel. |
| F8 or D | Delete a file or empty directory after confirming. |
| F10 or Q | Return to DOS. |

For a round trip, open TEXT40 on the left, select CUBE.RXE, press F5 and
Enter, then Tab and Enter. Escape leaves the cube and restores both panels.
The copy remains on the disk. Files with .RXE and .COM extensions run in
the guest. Other files open in the viewer. Esc cancels a destination prompt.

At the prompt, Up and Down recall the last eight commands. Left and Right move within the command, Home and End jump to
its ends, and Delete or Backspace edits it. `DIR \BASIC\*.BAS` filters by
name (`*` and `?`). `HELLO > X.TXT` creates or replaces a file with the
command's console output. `TYPE X.TXT` reads it back.

The shell also understands `COPY`, `REN`, `MOVE`, `MD`, `RD` and `DEL`.
COPY and MOVE accept an existing destination directory. They ask before
replacing an existing file. RD accepts empty directories. Ordinary boots preserve guest renames and deletions. When distributed files
change, the launcher installs the new editions at their catalog paths.
To restore bundled files explicitly, exit rOS and run
`make -C ripple-ii disk DISK=media/work.img` from the repository root.

### Edit guest source

At the root prompt, start with `RIFT ADD42.ASM`. In Commander, select the
file and press F4 (or E). The sample adds 21 to 21 and writes the asterisk
to the Ripple console. The work-disk installer preserves your edits.

Rift opens in Normal mode. Arrows move the cursor, `i` starts inserting,
and Esc returns to Normal. F2 saves. F7 or `/` finds text, and `n` repeats
the search. In Normal mode `u` undoes an insert session and Ctrl-R redoes it.
Use `:q` or `q` to quit, `:wq` to save and quit, and `:q!` to
discard edits. F1 shows the keys. Starting `RIFT` without a filename opens
a blank document and F2 asks for its name. The editor uses the existing Rift
text engine for editing, rendering, search and undo. The rOS frontend works
on one document on the guest disk.

### Assemble and link inside DOS

At the root prompt, edit the second 21 in the ADDI instruction with Rift, save,
and return to DOS. Build and run the program on the same disk:

```text
REDAS ADD42.ASM
TYPE ADD42.LST
LINK ADD42.RPO
ADD42
```

The original prints `*` (ASCII 42). Changing the immediate to 22 prints `+`
(ASCII 43). In the listing the final word of ADDI changes from 0015 to 0016.
The listing shows hexadecimal offsets relative to the object's code or data,
the four instruction words, labels and source comments. R marks operands
that LINK resolves. The editable example is in the root. The SDK keeps a
distribution copy in `\SDK\ADD42.ASM`.

RedAs (Red Assembly) writes an RPO1 object and listing beside the source.
Both `REDAS` and its short name `ASM` run the same guest assembler. LINK accepts a main
object followed by additional .RPO objects and optional .RPA libraries, and
writes a same-stem .RXE beside the main object. Define the label `start` and
end your routine with RET. LINK includes `\SDK\ENTRY.RPO`, which calls
`start` and returns to DOS through INT21. Save RA and RAB around nested CALLs.
Both tools run as guest RXEs using the portable toolchain and the rOS file API.

### AhiBasic in the guest

Run `BASIC` for immediate commands and numbered program entry. `LIST`,
`RUN`, `NEW`, `LOAD`, and `SAVE` operate on ordinary text listings.
A saved program also runs from DOS by name or through PATH. DOS looks
for an extensionless executable, RXE, COM, then BAS within each directory.
A script can read arguments with `ARGC` and `ARG$(n)`, enumerate a folder
with `FILES`, and call the rOS file services with `MKDIR` and `COPY`.
`EXEC command$` runs a guest executable or BASIC script and stops on failure.
`EXEC command$,RC` puts the signed exit status in RC and continues.

The installed BASIC.RXE is itself assembled and linked by **guest RedAs and
LINK** on a disposable boot volume. The editable modules ship in `\BASIC`.
From that directory, run `BUILD` to rebuild all seven modules and link
`BASIC.RXE`. Then run `BASIC.RXE SORT.BAS` to try the result.
[The guest guide](basic/GUIDE.TXT) includes the complete rebuild, the
fixed-point numeric limits, and an exercise changing the READY prompt.
The sample listings in [basic/examples](basic/examples) include the
AIM-65 export of bubble sort, the restored Rockwell Lights Out program,
its numbered AhiBasic counterpart, and a DOS directory-listing script.

### Oberon bootstrap

In DOS, `CD \OBERON`, run `BUILD`, then `ANSWER`. Edit `ANSWER.MOD` in Rift
and repeat. `OBC file.MOD` writes a sibling RedAs listing (`.ASM`); RedAs
produces the per-instruction `.LST` and relocatable `.RPO`. The build links
two separately compiled modules with the small Console library. In `C:\OBERON\COMPILER`, `BUILDOB`
rebuilds the compiler in the guest, including the scanner's character
classifier written in Oberon. The [guest guide](oberon/GUIDE.TXT)
describes the grammar, calling convention, and link-time export checks.

For the Sokoban walking room, run `BLDWALK` and then `WALK` in the same
directory. Use W/A/S/D to move and Q to return to DOS. Edit `ROOM.MOD`
to change the collision rule used by both the player and the drawing.

For **Ripple Freight**, run `BLDSOKO` and `SOKO` from `C:\GAMES\FREIGHT`.
The default disk file is Lee J Haywood’s 107-puzzle SokEvo collection,
installed byte for byte from the Unix port. Use arrows or WASD to push crates,
N/P to browse, R to restart and Q to return to DOS. `SOKO LJH.SOK 42` starts
at puzzle 42. `SOKO BAY01.SOK` opens the original Ripple Freight room.
To design a level, copy `BAY01.SOK`, edit the copy in Rift and pass it to
`SOKO`. The guest reads the text on each launch.

The [Oberon level reader](games/freight/LEVELS.MOD) uses a [text stream](games/freight/TEXTIN.MOD)
with normalized newlines over buffered DOS file reads. The [game](games/freight/SOKO.MOD)
checks the rows, player and crate counts before opening its 240×208 RGB565 display.

### Guest command-line arguments

RXEs may define `int main(int argc, char **argv)`. The resolved executable
path is in `argv[0]`, with a null pointer at `argv[argc]`. The shell preserves
case and backslashes. Double quotes group words and `""` passes an empty
argument. The limit is 15 arguments after the executable and 256 cells for
their NUL-terminated strings, within the shell's 255-character input line.
Existing applications with `main(void)` continue to run. Before requesting
a child through RosContext, a guest may set its arguments using
`ROS_ARGS_CHILD` from `sdk/arguments.h`. On return its own arguments are restored.

### Guest file services

[`sdk/files.h`](sdk/files.h) is the shared ABI for applications and COMMAND.COM.
Pass a caller-owned request to `ros_file`. Paths are FAT short names. Starting
a path with a slash selects the root, and a relative path uses the request's
`cwd` directory cluster (zero selects the root).

- STAT returns the name, attributes, size and first cluster. FIRST and NEXT
  return one for an entry, zero at end, or a negative error. Keep the cursor
  between calls. READ takes a path, byte offset and count (up to ROS_CHUNK),
  and returns the number of octets in the request buffer.
- CREATE, WRITE, CLOSE stage and publish a new file. Set `replace` on CREATE
  to replace an existing file on CLOSE. ABORT or exiting before CLOSE discards
  the staged contents. Each program may open one file writer. Redirected console
  output has its own chain and is published when the command finishes.
- COPY, MOVE, MKDIR, DELETE and RMDIR return zero or a negative error. COPY
  and MOVE take the exact destination filename. Replacement is opt-in.
  Read-only entries and entries with associated long names are protected
  against removal and replacement. Directory moves update the on-disk parent.
- A program can read its launch context, set an absolute child executable
  path and a private resume cookie, then return. COMMAND.COM loads the child,
  then reloads its caller with the saved cookie and child's exit status. The
  guest runs one application at a time. NC uses this for launching files.
- A caller can instead set `FS_CONTEXT_EXEC` with a command line and a
  `RosExecCookie`, then exit. The shell saves the loaded instructions and
  the indicated consecutive data banks starting at D32, runs the child,
  and restores the caller at its continuation. D8 through D31 hold suspended
  images, including nested calls, until the children return. The continuation
  restores its own stack and registers and reads the child status from the
  context. BASIC uses this even when LINK replaces its running RXE on disk.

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

## Run a Ripple I inside DOS

At `C:\>`, type `RIPPLE1` for a cold machine with an empty recorder, or
`RIPPLE1 FIRST42.RIT` to mount a saved record read-only. Relative paths use
the DOS working directory. The stock serial monitor opens at `[I 1:0000]`.
For the reference cassette, enter one command per line.

```text
G 0:4
G 1:0200
REGS
Q
```

The loader reports `Tape OK.`. The program adds 21 + 21 and stops at
`BRK`; `REGS` shows `RV0=002A`. Each `G 0:4` reads the next record at the
current position. Relaunching with the same file rewinds it. The virtual
reader holds up to 576,000 bytes, enough for any single Ripple I record.

**Hosted controls in iTerm.** Use **Ctrl-C** or **F5** to stop running visitor code. **F6** resets it.
The original firmware prints its standalone key legend at startup; Ctrl-] is reserved by the DOS launcher. In rOS,
use the monitor commands `S` (single step), `C` (continue), `PC`, `REGS`,
`RESET` (warm reset, retaining work RAM), and `Q` (back to DOS).
While stopped, the register snapshot at `D 3:0100–011F` is editable with
`W`. Step and continue pick up those edits.

### Boot the original Ripple I AhiBasic cassette

From the DOS prompt, enter these commands one at a time.

```text
CD \TAPES
RIPPLE1 AHIBASIC.RIT LOUT.RIT /REC MYWORK.RIT
G 0:4
G 1:0200
```

The resident loader reads the bootstrap. The bootstrap reads the interpreter
and its initialized data, then prints `AhiBasic / Ripple I` and `READY`.
Try `PRINT 20.5+21.5`. At `READY`, `LOAD` reads your Lights Out listing from
the next input record. `LIST` shows the program and `RUN` starts it.

The DOS files in `\TAPES` contain the same RIT1 records used to generate the
Ripple I audio cassettes. The guest still checks their block numbers and CRCs.
Multiple input files form one sequential stream, in command-line order. There
is room for 576,000 input bytes and another 576,000 recorded bytes per session.

`/REC` is optional and takes a **new** DOS filename. BASIC's `SAVE` records
the current listing. You can save more than one listing. Use `BYE` to return
to the monitor and `Q` to publish the completed recordings on the DOS disk.
Switching off the outer machine before returning to DOS loses buffered output.
To reopen your work, start `RIPPLE1 AHIBASIC.RIT MYWORK.RIT`, use the two
`G` commands above, and type `LOAD` in BASIC. Each `LOAD` reads one record.

### Inside the host

An ordinary DOS process runs the guest instructions on the Ripple II CPU.
Two mapped code banks and four data banks each hold 64,000 addresses. The RXE
handles the serial console, cassette, debug buttons and two independent kinds
of timing. The device clock waits for physical ticks and reports time since the
guest started. The interrupt timer counts retired visitor instructions,
including work inside the visitor's own IRQ handler. An enabled timer currently
uses the hardware single-step path to count exactly, which costs throughput.

The virtual interrupt controller owns its pending mask, vector, stack and saved
frame. A guest can acknowledge a software or timer interrupt, change the saved
PC and stack, and return with `IRET`. STOP and BRK preserve that controller
alongside the visitor's registers. DOS keeps its own vector and interrupt stack.

The hosted machine also drives TEXT40, the double-buffered RGB565 screen and
the extended framebuffer. Its event and keyboard-state commands share the
display input. The virtual disk is a 512 KiB file at `C:\RIPPLE1.DSK` on the
outer DOS volume. New work disks receive a blank one. Updating a work disk
preserves the existing image. Block ports and storage DMA see the same bytes,
and a guest COMMIT flushes writes while the guest is still running.

A Ripple I supervisor can install its own maps, enter user mode and handle
system calls and protection faults. Arithmetic, control flow and mapped
memory operations at both guest levels execute on the Ripple II CPU.
[Hosted book checks and hardware coverage](HOSTED-BOOK.md)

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
