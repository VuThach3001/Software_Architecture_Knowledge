# Minimal skeleton

Self-written example for [note 07](../../01_learning/07_minimal_skeleton.md). All names, addresses and
values are invented. `checks/` belongs to [note 02](../../01_learning/02_compiler_and_linker_port.md).

Build and run on a PC, from this folder, with any GCC and Python 3.11 or later:

```sh
python cfg/gen_signals.py cfg/signals.toml gen/Signals_Cfg.h
gcc -std=c11 -Wall -Wextra -Werror -O2 -Irte -Ios -Imcal -Igen \
    app/*.c rte/*.c os/*.c host/*.c -o /tmp/skeleton && /tmp/skeleton
```

Compiled on 2026-12-22 with GCC 15.2.0 (MSYS2, x86-64) without a warning. It was **not** compiled for an
Arm target, and the skeleton was never linked with `ld/skeleton.ld`. The script alone was tried with lld 23.1.5 and a
small Armv8-R assembly object.

| File | Job |
|---|---|
| `app/SpdMon.c` | The component: filter and comparison with the limit |
| `rte/Rte_SpdMon.h` | Application header: the only header the component includes |
| `rte/Rte.c` | Buffers, the calibration value and the task bodies |
| `os/Os_Cfg.c` | Task table: period and offset, order = priority |
| `os/Os_Mini.c`, `os/Os_Mini.h` | Dispatcher that calls each task that is due, and its types |
| `os/Std_Mini.h` | Basic types, in place of the AUTOSAR type headers |
| `mcal/Io_Mini.h` | Hardware boundary: receive a frame, set the lamp, alive signal |
| `host/main_host.c` | PC version of the hardware, runs 100 ms and prints the events |
| `cfg/signals.toml`, `cfg/gen_signals.py` | Signal description, and the script that checks it and writes the header |
| `gen/Signals_Cfg.h` | Output of the script. Do not edit it |
| `ld/skeleton.ld` | Linker script for a later target build, with invented addresses |
| `checks/abi_*` | Enum experiment of note 02: one shared header, a writer and a reader |

The enum experiment, here with a library built with small enums:

```sh
gcc -fshort-enums -c checks/abi_writer.c -o /tmp/w.o
gcc -c checks/abi_reader.c -o /tmp/r.o
gcc /tmp/w.o /tmp/r.o -o /tmp/abi && /tmp/abi
```

The limit in `rte/Rte.c` is a plain `const`. That is on purpose: [note 06](../../01_learning/06_calibration_toolchain_alternatives.md)
shows how `-flto` then removes it. Use `const volatile` in real calibration data.
