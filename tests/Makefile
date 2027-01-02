# Kernel API tests on QEMU (Armv7-M). Run from the repository root:
#     make -C tests test
# Needs arm-none-eabi-gcc and qemu-system-arm.

# Variants: VARIANT=base (default), fpu (hardware float), rdv (the options that
# are off by default: rendezvous, object names and power management)
VARIANT ?= base

ROOT    := ..
BUILD   := build/$(VARIANT)
CC      := arm-none-eabi-gcc
QEMU    := qemu-system-arm
TIMEOUT := 60

# For "make soak": the first seed, how many seeds, and how long each runs
SEED    ?= 1
SEEDS   ?= 40
ROUNDS  ?= 300

CARGO   := cargo

ifeq ($(VARIANT),fpu)
RUSTTARGET := thumbv7em-none-eabihf
ARCH    := -mcpu=cortex-m4 -mthumb -mfloat-abi=hard -mfpu=fpv4-sp-d16
else
RUSTTARGET := thumbv7em-none-eabi
ARCH    := -mcpu=cortex-m4 -mthumb -mfloat-abi=soft
endif
COMMON  := $(ARCH) -ffreestanding -g3 -O0 -MMD -MP -D_IOTE_STM32L4_ \
           -I$(ROOT)/include -I$(ROOT)/config -Iapi -Icommon -Iarch/armv7m
CFLAGS  := $(COMMON) -std=gnu11
# Some assembly saves FPU registers, so the assembler must accept FPU instructions
ASFLAGS := $(filter-out -mfloat-abi=% -mfpu=%,$(COMMON)) -mfpu=fpv4-sp-d16 \
           -mfloat-abi=$(if $(filter fpu,$(VARIANT)),hard,softfp) -x assembler-with-cpp

# The base run ends on a fatal error on purpose; the others shut down normally
ifeq ($(VARIANT),base)
CFLAGS  += -DFINISH_FATAL=1
endif

# The soak variant runs only the randomized tests, for much longer
ifeq ($(VARIANT),soak)
CFLAGS  += -DSOAK -DSTRESS_SEED=$(SEED) -DSTRESS_SEEDS=$(SEEDS) -DSTRESS_ROUNDS=$(ROUNDS)
endif

# The rdv variant builds with modified copies of config.rs (for Rust) and config.h (for C)
ifeq ($(VARIANT),rdv)
CFLAGS  := -I$(BUILD)/config $(CFLAGS)
ASFLAGS := -I$(BUILD)/config $(ASFLAGS)
CONFIG  := $(BUILD)/config/config.h $(BUILD)/config/config.rs
endif

# The kernel and its CPU layer are in the Rust library; the C is the tests
OBJS := $(patsubst %,$(BUILD)/tests/%.o,$(wildcard api/*.c common/*.c arch/armv7m/*.c)) \
        $(BUILD)/abi/abi_table.o

RUSTLIB := $(ROOT)/target/$(RUSTTARGET)/release/libtrs_bsp_stm32l4.a

ELF  := $(BUILD)/kernel_tests.elf

all: $(ELF)

$(OBJS): | $(CONFIG)

$(BUILD)/config/config.h: $(ROOT)/config/config.h
	@mkdir -p $(@D)
	sed -e 's/^\(#define[[:space:]]*USE_LEGACY_API[[:space:]]*\)(0)/\1(1)/' \
	    -e 's/^\(#define[[:space:]]*USE_OBJECT_NAME[[:space:]]*\)(0)/\1(1)/' \
	    -e 's/^\(#define[[:space:]]*USE_LOWPOWER[[:space:]]*\)(0)/\1(1)/' \
	    -e 's/^\(#define[[:space:]]*CNF_MAX_PORID[[:space:]]*\)(0)/\1(4)/' $< > $@

$(BUILD)/config/config.rs: $(ROOT)/config/config.rs
	@mkdir -p $(@D)
	sed -e 's/^\(pub const USE_LEGACY_API: i32 = \)0;/\11;/' \
	    -e 's/^\(pub const USE_OBJECT_NAME: i32 = \)0;/\11;/' \
	    -e 's/^\(pub const USE_LOWPOWER: i32 = \)0;/\11;/' \
	    -e 's/^\(pub const CNF_MAX_PORID: i32 = \)0;/\14;/' $< > $@

# Tables that compare C with rust/types; rewritten only when they change
$(BUILD)/abi/abi_table.c $(BUILD)/abi/abi_table.rs &: FORCE | $(CONFIG)
	python3 abi/abi.py $(BUILD)/abi

$(BUILD)/abi/abi_table.o: $(BUILD)/abi/abi_table.c
	$(CC) $(CFLAGS) -c $< -o $@

# The rendezvous variant's copy of config.rs must reach Rust too
export TRS_ABI_RS := $(abspath $(BUILD)/abi/abi_table.rs)
ifeq ($(VARIANT),rdv)
export TRS_CONFIG_RS_FILE := $(abspath $(BUILD)/config/config.rs)
endif

# Cargo tracks its own dependencies, so always ask it
$(RUSTLIB): $(BUILD)/abi/abi_table.rs FORCE
	$(CARGO) build --release -p trs-bsp-stm32l4 --no-default-features --features abi-check --target $(RUSTTARGET)

FORCE:

$(ELF): $(OBJS) $(RUSTLIB) arch/armv7m/mps2.ld
	$(CC) $(ARCH) -nostartfiles -T arch/armv7m/mps2.ld -o $@ $(OBJS) $(RUSTLIB)

$(BUILD)/tests/%.c.o: %.c
	@mkdir -p $(@D)
	$(CC) $(CFLAGS) -Wall -Wno-main -c $< -o $@

test:
	$(MAKE) run VARIANT=base
	$(MAKE) run VARIANT=fpu
	$(MAKE) run VARIANT=rdv

run: $(ELF)
	timeout $(TIMEOUT) $(QEMU) -M mps2-an386 -nographic -monitor none -serial stdio \
		-semihosting-config enable=on,target=native -icount shift=5,sleep=off \
		$(QEMUFLAGS) -kernel $(ELF) </dev/null

# Run every variant with execution logging, then report line and branch coverage
# of the Rust code. Fails if it got worse than coverage_baseline.txt.
VARIANTS := base fpu rdv
elfs:
	for v in $(VARIANTS); do $(MAKE) all VARIANT=$$v || exit 1; done

coverage: elfs
	python3 coverage.py $(VARIANTS)

coverage-baseline: elfs
	python3 coverage.py --update $(VARIANTS)

# Rebuilt each time, as the settings are compiled in
soak:
	rm -rf build/soak
	$(MAKE) run VARIANT=soak TIMEOUT=3000

clean:
	rm -rf build

-include $(OBJS:.o=.d)

.PHONY: all test run elfs coverage coverage-baseline soak clean
