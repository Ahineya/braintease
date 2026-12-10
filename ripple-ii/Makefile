# Build guest code from source, including its share of the common C runtime.
ROOT := $(abspath ..)
TOOLS_ROOT ?= $(ROOT)
RVM := $(TOOLS_ROOT)/target/release/rvm
RCC := $(TOOLS_ROOT)/target/release/rcc
RASM := $(TOOLS_ROOT)/src/ripple-asm/target/release/rasm
RLINK := $(TOOLS_ROOT)/src/ripple-asm/target/release/rlink
BUILD ?= build
DISK ?= $(BUILD)/system.img
COMMON := $(ROOT)/runtime
INCLUDES := -I sdk -I ros -I $(COMMON)/include
HEADERS := $(wildcard ros/*.h sdk/*.h $(COMMON)/include/*.h)
ASFLAGS := --bank-size 64000 --max-immediate 65535
LDFLAGS := --bank-size 64000

# Keep startup and vector tables first in each ordered list of linker inputs.
DRIVERS := $(addprefix $(BUILD)/common/,putchar.pobj getchar.pobj puts.pobj string.pobj ctype.pobj stdlib.pobj mmio.pobj) $(BUILD)/sdk/tty_write.pobj
DOS_IO := $(addprefix $(BUILD)/sdk/,int21.pobj putchar.pobj getchar.pobj tty_write.pobj) $(BUILD)/common/puts.pobj
FORMAT := $(addprefix $(BUILD)/common/,__char_patch.pobj string.pobj malloc.pobj printf.pobj ctype.pobj stdlib.pobj softfloat.pobj)
LOADER := $(addprefix $(BUILD)/ros/,fat16.pobj loader.pobj imem.pobj)
SYSTEM := IO.SYS KERNEL.SYS COMMAND.COM
PROGRAMS := HELLO.RXE BF.RXE SIERP.RXE FORTH.RXE
FILES := $(SYSTEM) $(PROGRAMS)
.PHONY: disk images tools test
.PRECIOUS: $(BUILD)/%.asm
.DELETE_ON_ERROR:

disk: images
	node tools/mkfat16.mjs --update --backup -o "$(DISK)" $(addprefix $(BUILD)/,$(FILES)) README.TXT

test: images
	node --test tools/mkfat16.test.mjs
	python3 tools/test_boot.py "$(RVM)" "$(BUILD)"

images: $(BUILD)/bios.bin $(addprefix $(BUILD)/,$(FILES))

tools:
	cargo build --locked --release --manifest-path "$(TOOLS_ROOT)/Cargo.toml" -p rcc-driver -p rvm --bin rcc --bin rvm
	cargo build --locked --release --manifest-path "$(TOOLS_ROOT)/src/ripple-asm/Cargo.toml" --bin rasm --bin rlink

$(BUILD)/common/%.asm: $(COMMON)/%.c $(HEADERS) $(RCC) Makefile
	@mkdir -p "$(@D)"
	$(RCC) compile "$<" -o "$@" --bank-size 64000 -D BANK_SIZE=64000 $(INCLUDES)

$(BUILD)/%.asm: %.c $(HEADERS) $(RCC) Makefile
	@mkdir -p "$(@D)"
	$(RCC) compile "$<" -o "$@" --bank-size 64000 $(INCLUDES)

$(BUILD)/common/crt0.pobj: $(COMMON)/crt0.asm $(RASM) Makefile
	@mkdir -p "$(@D)"
	$(RASM) assemble "$<" -o "$@" $(ASFLAGS)

$(BUILD)/%.pobj: %.asm $(RASM) Makefile
	@mkdir -p "$(@D)"
	$(RASM) assemble "$<" -o "$@" $(ASFLAGS)

$(BUILD)/%.pobj: $(BUILD)/%.asm $(RASM) Makefile
	$(RASM) assemble "$<" -o "$@" $(ASFLAGS)

$(BUILD)/bios.bin: $(BUILD)/common/crt0.pobj $(DRIVERS) $(addprefix $(BUILD)/ros/,bootmsg.pobj bios.pobj disk.pobj) $(LOADER) $(RLINK)
	$(RLINK) $(filter %.pobj,$^) -f binary $(LDFLAGS) -o "$@"

$(BUILD)/IO.SYS: $(BUILD)/ros/io_vectors.pobj $(BUILD)/sdk/crt0_sys.pobj $(DRIVERS) $(addprefix $(BUILD)/ros/,bootmsg.pobj io.pobj disk.pobj) $(LOADER) $(RLINK)
	$(RLINK) $(filter %.pobj,$^) -f sys $(LDFLAGS) --code-bank-base 1 --gp-bank 3 --sb-bank 2 -o "$@"

$(BUILD)/KERNEL.SYS: $(BUILD)/ros/kernel_vectors.pobj $(BUILD)/sdk/crt0_sys.pobj $(DRIVERS) $(addprefix $(BUILD)/ros/,io_disk.pobj bootmsg.pobj kernel.pobj newfile.pobj tape.pobj tape_io.pobj) $(LOADER) $(RLINK)
	$(RLINK) $(filter %.pobj,$^) -f sys $(LDFLAGS) --code-bank-base 2 --gp-bank 4 --sb-bank 2 -o "$@"

$(BUILD)/COMMAND.COM: $(BUILD)/sdk/crt0_sys.pobj $(DOS_IO) $(addprefix $(BUILD)/ros/,bootmsg.pobj kernel_api.pobj util.pobj shell.pobj) $(FORMAT) $(RLINK)
	$(RLINK) $(filter %.pobj,$^) -f sys $(LDFLAGS) --code-bank-base 3 --gp-bank 6 --sb-bank 7 -o "$@"

# Add an RXE to PROGRAMS and give it an apps object and any extra library objects.
$(BUILD)/HELLO.RXE: $(BUILD)/apps/hello.pobj
$(BUILD)/BF.RXE: $(BUILD)/apps/brainfuck.pobj $(FORMAT)
$(BUILD)/SIERP.RXE: $(BUILD)/apps/sierpinski.pobj
$(BUILD)/FORTH.RXE: $(BUILD)/apps/forth.pobj $(BUILD)/common/string.pobj

$(addprefix $(BUILD)/,$(PROGRAMS)): $(BUILD)/sdk/crt0_ros.pobj $(DOS_IO) $(RLINK)
	$(RLINK) $(BUILD)/sdk/crt0_ros.pobj $(filter-out $(BUILD)/sdk/crt0_ros.pobj,$(filter %.pobj,$^)) -f rxe $(LDFLAGS) -o "$@"
