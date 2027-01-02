# Kernel API tests

Behavior tests for the kernel. The tests are in C and call the Rust kernel
through its C interface. Most were written against the C kernel, before it was
ported.

    make -C tests test                 # all three variants
    make -C tests run VARIANT=base     # or one of: base, fpu, rdv
    make -C tests coverage             # all variants, plus a coverage report

| Variant | Build | Adds |
|---|---|---|
| `base` | soft float, `config/config.rs` as is | |
| `fpu` | hardware float | FPU context switching tests |
| `rdv` | the options that are off by default, turned on in a generated copy of `config.h`: rendezvous, object names and power management | rendezvous, object name and power tests |

Needs `arm-none-eabi-gcc` and `qemu-system-arm`
(Debian/Ubuntu: `apt install gcc-arm-none-eabi qemu-system-arm`), and Rust with
the targets in `rust-toolchain.toml` (see `rust/README.md`).
Output is TAP-like. The exit status is non-zero if a test fails or the CPU faults.

## How it runs

The kernel is built as the STM32L4 target and run on QEMU's `mps2-an386`
(Cortex-M4). The portable kernel and the Armv7-M code are unchanged. Only the
STM32L4 board code is replaced, by `arch/armv7m/board.c` and
`arch/armv7m/mps2.ld`: the tests build `rust/bsp-stm32l4` without its `board`
feature, so nothing here runs that code.

## Coverage

`make -C tests coverage` runs the three variants and reports, for each Rust
file in the Arm test image, the lines that ran and the branch outcomes that
were taken. What was missed is listed in `tests/build/coverage_missed.txt`.

It **fails** if any file misses more lines or outcomes than
`tests/coverage_baseline.txt` allows, and so does CI. When that is intended, or
when coverage has improved, run `make -C tests coverage-baseline` and commit
the file. Changing code can move what the optimiser inlines, and with it the
counts, so look at the listed lines before adding a test.

The code is optimised, so a line counts only if the compiler left code for it,
and running is not the same as being checked. A branch is a conditional branch
instruction, not an `if` in the source. Not measured: the RISC-V code, the
STM32L4 board files, and the STM32L4 drivers, which the tests leave out.

Some lines need more than system calls to reach:

- `rust/selftest`, and parts of `api/devio.c` through it, call internal
  functions or set kernel variables directly, to reach guard code and internal
  services. Its tests run with the others, and are left out of the coverage
  figures.
- The `base` run ends by calling `tk_ext_tsk()` from a handler, which is fatal
  by design. The other two runs end through the kernel's shutdown path.

## Randomized tests

`api/stress.c` makes random calls and checks them against a model, and has
tasks of random priorities contend for objects while a handler interferes.
Each run follows from its seed. The normal variants do two short seeds;

    make -C tests soak                      # 40 seeds, longer each
    make -C tests soak SEED=123 SEEDS=1     # repeat one

runs far more. `.github/workflows/soak.yml` runs 600 new seeds every night.

## Layout

| Directory | Contents |
|---|---|
| `api/` | The tests. They use `arch.h` for anything that depends on the processor |
| `abi/` | Generator of the tables that compare C and Rust layouts (needs `python3`) |
| `common/` | What the kernel needs from any board |
| `coverage.py`, `edges.c` | The coverage report |
| `arch/armv7m/` | Cortex-M4 board, linker script and FPU tests |
| `arch/esp32c6/` | ESP32-C6 board, startup, linker script and a smoke test |

## ESP32-C6

The same tests run on the RISC-V port: the Rust kernel with the CPU layer in
`rust/arch-riscv` and the board code in `rust/bsp-esp32c6`.

    make -C tests/arch/esp32c6 test    # variants base and rdv, in the emulator
    make -C tests/arch/esp32c6 smoke   # board support alone
    make -C tests/arch/esp32c6 flash-tests   # base tests on a board

Needs `riscv64-unknown-elf-gcc`, Rust with the
`riscv32imac-unknown-none-elf` target, `espflash` and Espressif's `esp-emu`.
There is no `fpu` variant, as the chip has no floating-point unit, and no
coverage report. The port has been run in the emulator only, not on a board.

Limits of the port so far:

- Interrupt handlers run on the current task's stack, so the minimum stack is
  512 bytes.
- At most 26 device interrupts can be enabled at once.
- An interrupt enabled at level 0 runs at level 1.
- The idle loop does not sleep the core.

## What this does not cover

- Real hardware: STM32L4 clocks, pins, UART, I2C, A/D and physical timers
- The STM32L4 sample drivers, which are built only when turned on in `config/`
- Subsystems (`tk_def_ssy` is declared but not implemented)
- Timing accuracy and performance

## Things to know

- On Armv7-M a task that uses the FPU must be created with `TA_FPU`, or its
  s16-s31 are not saved across task switches. `ALWAYS_FPU_ATR` in
  `config/config.rs` has no effect.
- The device manager uses one of the `CNF_MAX_FLGID` event flags.
