# Rust crates

The kernel, CPU layers, board code, libraries and drivers are Rust. The
workspace is at the repository root.

| Crate | Holds | State |
|---|---|---|
| `types` | Types, error codes, constants, structures and configuration | The source of the C headers |
| `kernel` | The portable kernel (was `kernel/`) | Everything the portable C kernel did |
| `arch-armv7m` | CPU layer for Armv7-M | Reset, context switch, interrupts, exceptions, task registers |
| `arch-riscv` | CPU layer for RISC-V | Context switch and traps |
| `bsp-stm32l4` | STM32L4 board | Vector table, clocks, pins, board hooks, system timer |
| `bsp-esp32c6` | ESP32-C6 board | Interrupt controller and timer |
| `drivers` | Device drivers (`device/`) | `msdrvif` and the STM32L4 serial, I2C and A/D sample drivers |
| `syslib` | System library (was `lib/libtk/`) | Locks and memory allocation |
| `monitor` | Debug monitor (was `lib/libtm/`) | Console input and output, `tm_printf`, `tm_sprintf` |

## Types and configuration

`types` holds the types and constants of the API, under their C names, and the
structures only the kernel uses (`kernel.rs`). The public C headers, which
applications and the tests compile against, are generated from it (see below).

Options are set in `config/*.rs`. The build script of `types` also makes each
`USE_*` and `CHK_*` switch that is on a `cfg` flag (`use_mutex`). Those flags
exist only inside `types`; a crate that needs them must read them the same way.
After a change, regenerate the C headers (below): C code reads `config/*.h`.

What the C headers say about each processor and board is in
`types/src/target`, one module for each header.

The test builds check the two sides against each other. `tests/abi/abi.py`
generates a table of every size, alignment, offset and value in C and in Rust,
and the test "C and Rust agree" compares them in the running kernel. It also
fails the build if a public header gains a type or constant that Rust lacks.
The kernel's own structures have no C side, so nothing compares them.

## Keeping `unsafe` contained

`kernel/src/safe.rs` holds the raw pointer work that system calls share:
critical sections, finding a control block by ID, and waiting. A module built
on it is safe Rust apart from its C interface, and denies
`unsafe_op_in_unsafe_fn` so that each unsafe operation is marked. Semaphores
are the first; the other modules still follow the C.

## C headers

Rust is the source, and the C headers of the API are generated from it:

    cargo install cbindgen --version 0.29.4 --locked
    python3 tools/gen_headers.py

That covers every header with values, types or prototypes: the ones listed in
`tools/gen_headers.py`. Commit what it writes; CI fails if one differs from the
Rust code.

- Options come from `config/*.rs`.
- Constants, types and packet layouts come from `rust/types`, and for the
  drivers from `rust/drivers/src`.
- Prototypes come from the functions the Rust crates export.
- What only C has (include guards, macros with arguments, inline functions and
  the declarations of calls that are not implemented) is in `tools/headers/`.

A header that only includes other headers is written by hand, as are the
headers of the C tests and their boards.

## How it links

A C build links exactly one Rust static library: the `bsp-*` crate of its
board, which depends on the rest. Two Rust static libraries in one image would
each bring a copy of `core`.

The test makefiles run Cargo themselves. To check one board by hand:

    cargo clippy --release -p trs-bsp-esp32c6 --target riscv32imac-unknown-none-elf

A crate that nothing refers to is left out of the library, so a new one needs a
`use trs_name as _;` line in each board crate.

`rust-toolchain.toml` pins the compiler; rustup installs it and the targets.
