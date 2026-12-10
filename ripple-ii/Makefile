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
DOS_IO := $(addprefix $(BUILD)/sdk/,int21.pobj files.pobj file_error.pobj putchar.pobj getchar.pobj tty_write.pobj) $(BUILD)/common/puts.pobj
FORMAT := $(addprefix $(BUILD)/common/,__char_patch.pobj string.pobj malloc.pobj printf.pobj ctype.pobj stdlib.pobj softfloat.pobj)
LOADER := $(addprefix $(BUILD)/ros/,fat16.pobj loader.pobj imem.pobj)
ifeq ($(ROS_BULK_BOOT),1)
$(BUILD)/ros/loader.asm: APP_FLAGS += -D ROS_BULK_BOOT=1
LOADER += $(BUILD)/common/vm_bulk.pobj
endif
SYSTEM := IO.SYS KERNEL.SYS COMMAND.COM
EXAMPLES := $(ROOT)/c-test/examples
CATALOG := apps/catalog.tsv tools/catalog.py
.DEFAULT_GOAL := disk
$(BUILD)/catalog.mk: $(CATALOG) apps apps/network Makefile
	@mkdir -p "$(@D)"
	@python3 tools/catalog.py make > "$@.tmp" && mv "$@.tmp" "$@"
include $(BUILD)/catalog.mk

$(BUILD)/APPS.TXT: $(CATALOG)
	@mkdir -p "$(@D)"
	@python3 tools/catalog.py text > "$@"
$(BUILD)/ROS.INI: $(CATALOG)
	@mkdir -p "$(@D)"
	@python3 tools/catalog.py ini > "$@"

PORTABLE := $(ROOT)/rcc-portable/asm
$(BUILD)/portable/%.asm: $(PORTABLE)/%.c $(PORTABLE)/tools.h $(HEADERS) $(RCC) Makefile
	@mkdir -p "$(@D)"
	$(RCC) compile "$<" -o "$@" --bank-size 64000 -D RIPPLE_II=1 $(INCLUDES)
$(BUILD)/apps/redas.asm $(BUILD)/apps/link.asm $(BUILD)/sdk/tool_io.asm: APP_FLAGS := -D RIPPLE_II=1 -I $(PORTABLE)
$(BUILD)/apps/redas.asm $(BUILD)/apps/link.asm $(BUILD)/sdk/tool_io.asm: $(PORTABLE)/tools.h
TOOL_IO := $(BUILD)/sdk/tool_io.pobj $(BUILD)/portable/common.pobj
$(BUILD)/REDAS.RXE: $(BUILD)/portable/assemble.pobj $(TOOL_IO)
$(BUILD)/LINK.RXE: $(BUILD)/portable/link.pobj $(TOOL_IO)
HOSTCC ?= cc
ifeq ($(shell uname -s),Darwin)
HOSTCC := xcrun --sdk macosx clang
HOSTFLAGS := -isysroot $(shell xcrun --sdk macosx --show-sdk-path)
endif
$(BUILD)/bootstrap-as: $(wildcard $(PORTABLE)/*.c) $(PORTABLE)/tools.h
	@mkdir -p "$(@D)"
	$(HOSTCC) $(HOSTFLAGS) -std=c99 -O2 $(filter %.c,$^) -o "$@"
$(BUILD)/ENTRY.ASM: sdk/entry.asm sdk/int21.asm
	@mkdir -p "$(@D)"
	cat $^ > "$@"
$(BUILD)/ENTRY.RPO: $(BUILD)/ENTRY.ASM $(BUILD)/bootstrap-as
	$(BUILD)/bootstrap-as assemble "$<" -o "$@"

INI := $(ROOT)/libraries/ini
$(BUILD)/ini.asm: $(INI)/ini.c $(INI)/ini.h $(RCC) Makefile
	@mkdir -p "$(@D)"
	$(RCC) compile "$<" -o "$@" --bank-size 64000 -I $(INI) $(INCLUDES)

TEXT := $(ROOT)/libraries/text
UNICODE := $(ROOT)/libraries/unicode
$(BUILD)/text.asm: $(TEXT)/text.c $(TEXT)/text.h $(wildcard $(TEXT)/*.inc) $(HEADERS) $(RCC) Makefile
	@mkdir -p "$(@D)"
	$(RCC) compile "$<" -o "$@" --bank-size 64000 $(INCLUDES)

$(BUILD)/unicode.asm: $(UNICODE)/unicode.c $(UNICODE)/tables.inc $(HEADERS) $(RCC) Makefile
	@mkdir -p "$(@D)"
	$(RCC) compile "$<" -o "$@" --bank-size 64000 $(INCLUDES)

$(BUILD)/apps/rift.asm: APP_FLAGS := -I $(TEXT)
$(BUILD)/apps/rift.asm: $(TEXT)/text.h
# DOS loads RXE data at GP:0, including the embedded firmware bytes.
$(BUILD)/apps/ripple1/cpu.pobj $(BUILD)/apps/ripple1/rom.pobj: ASFLAGS += --memory-offset 0
$(BUILD)/apps/ripple1/host.asm: $(wildcard apps/ripple1/*.inc)
RI_MON := $(ROOT)/rvm/examples/riplix16
$(BUILD)/RIPPLE1.RXE: $(BUILD)/apps/ripple1/media.pobj $(BUILD)/ros/fat16.pobj $(BUILD)/ros/disk.pobj $(BUILD)/common/mmio.pobj $(BUILD)/apps/ripple1/cpu.pobj $(BUILD)/apps/ripple1/rom.pobj
$(BUILD)/apps/ripple1/rom.asm: $(RI_MON)/monitor.asm $(RI_MON)/tty.asm tools/embed_ripple1.py $(RASM) $(RLINK)
	@mkdir -p "$(@D)"
	python3 tools/embed_ripple1.py "$(RI_MON)" "$(RASM)" "$(RLINK)" "$@"

$(BUILD)/BF.RXE: $(BUILD)/ros/util.pobj
$(BUILD)/RIFT.RXE: $(BUILD)/text.pobj $(BUILD)/unicode.pobj
$(BUILD)/common/malloc.asm: COMMON_FLAGS := -D HEAP_START_BANK=34 -D HEAP_END_BANK=63

$(BUILD)/ros/shell.asm: APP_FLAGS := -I $(INI)
$(BUILD)/ros/shell.asm: $(INI)/ini.h
FILES := $(SYSTEM) $(PROGRAMS)
BASIC_MODULES := BASIC FLOW EVAL NUMBERS DISK STRINGS MATH
BASIC_SOURCES := $(addprefix basic/,$(addsuffix .ASM,$(BASIC_MODULES)))
BASIC_FILES := basic/GUIDE.TXT $(BASIC_SOURCES) $(wildcard basic/examples/*.BAS)
RI_TAPES := $(BUILD)/AHIBASIC.RIT $(BUILD)/LOUT.RIT
$(RI_TAPES): $(RI_MON)/basic/build.py basic/examples/LOUT.BAS
	@mkdir -p "$(@D)"
	python3 $(RI_MON)/basic/build.py "$(@D)" --tools "$(dir $(RASM))" --rit "$(@F:.RIT=)"

$(BUILD)/AHIBASIC.RIT: $(RI_MON)/basic/bootstrap.asm $(RI_MON)/basic/cassette.asm $(RI_MON)/monitor.asm $(BASIC_SOURCES) $(RASM) $(RLINK)
OBC_SOURCES := $(addprefix oberon/compiler/,OBC.ASM OBLEX.ASM OBPARSE.ASM OBEMIT.ASM OBFLOW.ASM)
OBC_SEED := oberon/compiler/OBSEED.ASM oberon/lib/OBCHAR.MOD
OBERON_FILES := $(wildcard oberon/*.ASM oberon/*.MOD oberon/*.BAS oberon/*.TXT)
OBC_FILES := $(OBC_SOURCES) oberon/compiler/OBSEED.ASM oberon/compiler/BUILDOB.BAS
FREIGHT_FILES := $(wildcard games/freight/*.ASM games/freight/*.MOD games/freight/*.BAS games/freight/*.SOK)
SOK_COLLECTION := $(ROOT)/ports/fuzix/upstream/Applications/games/ljh.sok
GUEST_TOOLS := tools/build_assembly.py tools/fat_image.py tools/mkfat16.mjs $(RVM) $(addprefix $(BUILD)/,bios.bin $(SYSTEM) REDAS.RXE LINK.RXE ENTRY.RPO)

$(BUILD)/BASIC.RXE: $(BASIC_SOURCES) $(GUEST_TOOLS)
	python3 tools/build_assembly.py "$(RVM)" "$(BUILD)" $(BASIC_SOURCES)

$(BUILD)/OBC.RXE: $(OBC_SOURCES) $(OBC_SEED) $(GUEST_TOOLS)
	python3 tools/build_assembly.py "$(RVM)" "$(BUILD)" $(OBC_SOURCES) $(OBC_SEED)

.PHONY: disk images tools test
.PRECIOUS: $(BUILD)/%.asm
.DELETE_ON_ERROR:

$(BUILD)/RIPPLE1.DSK:
	@mkdir -p "$(@D)"
	python3 -c 'import sys; open(sys.argv[1],"wb").truncate(524288)' "$@"

disk: $(BUILD)/RIPPLE1.DSK $(RI_TAPES) $(BUILD)/ENTRY.RPO images $(BUILD)/APPS.TXT $(BUILD)/ROS.INI
	node tools/mkfat16.mjs --update --backup --work-disk $(BOOT_INSTALL) -o "$(DISK)" $(addprefix $(BUILD)/,$(SYSTEM)) $(BUILD)/RIPPLE1.DSK README.TXT $(BUILD)/APPS.TXT $(BUILD)/ROS.INI $(APP_FILES) $(foreach tape,$(RI_TAPES),$(tape):TAPES/$(notdir $(tape))) $(BUILD)/REDAS.RXE:APPS/LANG/ASM.RXE $(BUILD)/ENTRY.RPO:SDK/ENTRY.RPO samples/ADD42.ASM:SDK/ADD42.ASM samples/ADD42.ASM $(foreach file,$(BASIC_FILES),$(file):BASIC/$(notdir $(file))) $(foreach file,$(OBERON_FILES),$(file):OBERON/$(notdir $(file))) $(foreach file,$(OBC_FILES),$(file):OBERON/COMPILER/$(notdir $(file))) oberon/lib/OBCHAR.MOD:OBERON/LIB/OBCHAR.MOD $(foreach file,$(FREIGHT_FILES),$(file):GAMES/FREIGHT/$(notdir $(file))) $(SOK_COLLECTION):GAMES/FREIGHT/LJH.SOK

.PHONY: test-ripple1
test-ripple1: $(RI_TAPES) $(BUILD)/RIPPLE1.RXE $(BUILD)/bios.bin $(addprefix $(BUILD)/,$(SYSTEM))
	python3 tools/test_ripple1.py "$(RVM)" "$(BUILD)" "$(BUILD)/RIPPLE1.RXE" --assembler "$(dir $(RASM))"
	python3 tools/test_ripple1.py "$(RVM)" "$(BUILD)" "$(BUILD)/RIPPLE1.RXE" --assembler "$(dir $(RASM))" --jit

test: test-ripple1 images $(BUILD)/FSCHECK.RXE $(BUILD)/APPS.TXT
	node --test tools/mkfat16.test.mjs
	python3 tools/test_boot.py "$(RVM)" "$(BUILD)"

images: $(BUILD)/bios.bin $(addprefix $(BUILD)/,$(FILES))

tools:
	cargo build --locked --release --manifest-path "$(TOOLS_ROOT)/Cargo.toml" -p rcc-driver -p rvm --bin rcc --bin rvm
	cargo build --locked --release --manifest-path "$(TOOLS_ROOT)/src/ripple-asm/Cargo.toml" --bin rasm --bin rlink

$(BUILD)/common/%.asm: $(COMMON)/%.c $(HEADERS) $(RCC) Makefile
	@mkdir -p "$(@D)"
	$(RCC) compile "$<" -o "$@" --bank-size 64000 -D BANK_SIZE=64000 $(INCLUDES) $(COMMON_FLAGS)

$(BUILD)/%.asm: %.c $(HEADERS) $(RCC) Makefile
	@mkdir -p "$(@D)"
	$(RCC) compile "$<" -o "$@" --bank-size 64000 $(INCLUDES) -I $(EXAMPLES)/network $(APP_FLAGS)

# Route DOS console output through INT21 even when linking the device library.
$(BUILD)/common/vm_devices.asm: COMMON_FLAGS := -D tty_write_bytes=vm_direct_tty_write_bytes

$(BUILD)/examples/%.asm: $(EXAMPLES)/%.c $(HEADERS) $(RCC) Makefile $(BUILD)/catalog.mk
	@mkdir -p "$(@D)"
	$(RCC) compile "$<" -o "$@" --bank-size 64000 $(INCLUDES) -I $(EXAMPLES)/network $(APP_FLAGS)

# Named targets add header and included-C dependencies to the compile rules.
$(addprefix $(BUILD)/examples/network/,$(notdir $(patsubst %.c,%.asm,$(wildcard $(EXAMPLES)/network/*.c)))): $(wildcard $(EXAMPLES)/network/*.h)
$(BUILD)/examples/network/dhcp-ping.asm: $(EXAMPLES)/network/dns-ping.c
$(BUILD)/apps/network/ping.asm $(BUILD)/apps/network/monitor.asm: $(EXAMPLES)/network/demo.h
$(BUILD)/apps/network/monitor.asm: apps/network/ping.c
$(patsubst $(COMMON)/%.c,$(BUILD)/common/%.asm,$(wildcard $(COMMON)/net/*.c)): $(wildcard $(COMMON)/net/*.h)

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

$(BUILD)/KERNEL.SYS: $(BUILD)/ros/kernel_vectors.pobj $(BUILD)/sdk/crt0_sys.pobj $(DRIVERS) $(addprefix $(BUILD)/ros/,io_disk.pobj bootmsg.pobj kernel.pobj files.pobj newfile.pobj tape.pobj tape_io.pobj) $(LOADER) $(RLINK)
	$(RLINK) $(filter %.pobj,$^) -f sys $(LDFLAGS) --code-bank-base 2 --gp-bank 4 --sb-bank 2 -o "$@"

$(BUILD)/COMMAND.COM: $(BUILD)/sdk/crt0_sys.pobj $(BUILD)/ini.pobj $(DOS_IO) $(addprefix $(BUILD)/ros/,bootmsg.pobj kernel_api.pobj swap.pobj swap_words.pobj util.pobj shell.pobj) $(FORMAT) $(RLINK)
	$(RLINK) $(filter %.pobj,$^) -f sys $(LDFLAGS) --code-bank-base 3 --gp-bank 6 --sb-bank 7 -o "$@"

# Archive members are extracted only for symbols an application uses.
LIB_C := mmio graphics keyboard vm_devices vm_network scanf src/qfixed
LIB_C += $(patsubst $(COMMON)/%.c,%,$(wildcard $(COMMON)/net/*.c))
$(BUILD)/apps.par: $(FORMAT) $(addprefix $(BUILD)/common/,$(addsuffix .pobj,$(LIB_C))) $(addprefix $(BUILD)/sdk/,frames.pobj rgb_frame.pobj text_frame.pobj) $(RLINK)
	$(RLINK) $(filter %.pobj,$^) -f archive -o "$@"

$(BUILD)/FSCHECK.RXE: $(BUILD)/tools/filecheck.pobj

$(BUILD)/FSCHECK.RXE $(addprefix $(BUILD)/,$(filter-out BASIC.RXE OBC.RXE,$(PROGRAMS))): $(BUILD)/sdk/crt0_ros.pobj $(BUILD)/sdk/start.pobj $(DOS_IO) $(BUILD)/apps.par $(RLINK)
	$(RLINK) $(BUILD)/sdk/crt0_ros.pobj $(filter-out $(BUILD)/sdk/crt0_ros.pobj,$(filter %.pobj,$^)) $(BUILD)/apps.par -f rxe $(LDFLAGS) -o "$@"

$(BUILD)/bios.bf: $(BUILD)/bios.bin ../rvm/examples/riplix16/export_bf.py $(RLINK)
	python3 ../rvm/examples/riplix16/export_bf.py --ripple-ii "$<" "$(RLINK)" "$@"
