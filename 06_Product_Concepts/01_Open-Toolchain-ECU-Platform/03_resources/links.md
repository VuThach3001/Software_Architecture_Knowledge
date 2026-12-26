# Sources for the tool statements

Every statement about a public tool in this topic comes from one of these pages, opened on
**2026-12-22**. Versions, licences and dates are a snapshot of that day: open the page again before you
decide. "Last commit" means the newest commit seen on the default branch.

No tool in these tables is called fit for safety use, unless the vendor's own page says so. The last
table lists those vendor statements.

## Compiler, linker, build

| Tool | What the page confirms | Licence | Page |
|---|---|---|---|
| GCC, Arm options | `-mcpu=cortex-r52`; code with hard-float and soft-float calling rules cannot be linked together | – | [ARM options](https://gcc.gnu.org/onlinedocs/gcc/ARM-Options.html) |
| GCC, code generation | `-fshort-enums` and `-fpack-struct` give code that is not binary compatible with code built without them; `-fno-common` is the default | – | [Code generation options](https://gcc.gnu.org/onlinedocs/gcc/Code-Gen-Options.html) |
| GCC, enumerations | Enum normally `unsigned int` or `int`; on some targets `-fshort-enums` is the default, set by the ABI. The Arm port sets it for bare metal (`arm.h`), not for Linux | – | [Implementation-defined behaviour](https://gcc.gnu.org/onlinedocs/gcc/Structures-unions-enumerations-and-bit-fields-implementation.html), [arm.h](https://github.com/gcc-mirror/gcc/blob/master/gcc/config/arm/arm.h) |
| GCC, sections | `section("…")` attribute per object; the pragma list has no section pragma | – | [Common attributes](https://gcc.gnu.org/onlinedocs/gcc/Common-Attributes.html), [Pragmas](https://gcc.gnu.org/onlinedocs/gcc/Pragmas.html) |
| Clang | `#pragma clang section` for bss, data, rodata and text | – | [Language extensions](https://clang.llvm.org/docs/LanguageExtensions.html) |
| Arm ABI, AAPCS32 | Two enum variants are permitted: a full word, or the smallest fitting type | – | [ARM-software/abi-aa](https://github.com/ARM-software/abi-aa) |
| Arm GNU Toolchain | 15.3.rel1; `arm-none-eabi-gcc` for Cortex-M and 32-bit Cortex-R and Cortex-A | – | [Arm install guide](https://learn.arm.com/install-guides/gcc/arm-gnu/) |
| Arm Toolchain for Embedded | Clang, lld and C libraries; Armv8-R in 32-bit state listed; release 23.1.0 | Apache-2.0 with LLVM exceptions | [arm/arm-toolchain](https://github.com/arm/arm-toolchain) |
| GNU ld | Scripts, load address `AT>`, `ASSERT`, `-r`; warns about mixed enum sizes on Arm | – | [Scripts](https://sourceware.org/binutils/docs/ld/Scripts.html), [Options](https://sourceware.org/binutils/docs/ld/Options.html), [Arm notes](https://sourceware.org/binutils/docs/ld/ARM.html) |
| GNU objcopy | `--redefine-sym old=new` renames a symbol in the whole file | – | [objcopy](https://sourceware.org/binutils/docs/binutils/objcopy.html) |
| lld | Reads a large part of the GNU ld script language; lists its deviations | – | [Linker script policy](https://lld.llvm.org/ELF/linker_script.html) |
| CMake | Toolchain files for bare-metal targets; custom commands for generators | – | [Toolchains](https://cmake.org/cmake/help/latest/manual/cmake-toolchains.7.html), [add_custom_command](https://cmake.org/cmake/help/latest/command/add_custom_command.html) |
| SCons | 4.11.1, 2026-08-27 | MIT | [scons.org](https://scons.org/), [PyPI](https://pypi.org/project/SCons/) |
| QEMU | Board model `mps3-an536` with one Cortex-R52 core by default, two with `-smp 2` | GPL-2.0 | [Arm MPS boards](https://www.qemu.org/docs/master/system/arm/mps2.html), [Licence](https://www.qemu.org/docs/master/about/license.html) |
| Renode | The list of supported platforms names generic Cortex-R52 entries | MIT | [renode/renode](https://github.com/renode/renode), [Supported boards](https://renode.readthedocs.io/en/latest/introduction/supported-boards.html) |

## Operating systems and basic software

| Tool | What the page confirms | Licence | Page |
|---|---|---|---|
| Trampoline RTOS | API aligned with OSEK/VDX OS and AUTOSAR OS 4.2; static; `goil` reads OIL and ARXML; port for one Cortex-R52 core; POSIX port tested on Linux and OS X; last commit 2026-10-19 | GPL-2.0 | [TrampolineRTOS/trampoline](https://github.com/TrampolineRTOS/trampoline) |
| FreeRTOS kernel | V11.3.3, 2026-11-19; tasks created by calls; 0 is the lowest priority; mutexes with priority inheritance | MIT | [FreeRTOS/FreeRTOS-Kernel](https://github.com/FreeRTOS/FreeRTOS-Kernel) |
| Zephyr | Threads at compile time or run time; a lower number is a higher priority; mutexes with priority inheritance; Kconfig writes `autoconf.h`; `zbus` channels | Apache-2.0 | [Repository](https://github.com/zephyrproject-rtos/zephyr), [Threads](https://docs.zephyrproject.org/latest/kernel/services/threads/index.html), [Scheduling](https://docs.zephyrproject.org/latest/kernel/services/scheduling/index.html), [Mutexes](https://docs.zephyrproject.org/latest/kernel/services/synchronization/mutexes.html), [Kconfig](https://docs.zephyrproject.org/latest/build/kconfig/index.html), [zbus](https://docs.zephyrproject.org/latest/services/zbus/index.html), [Safety overview](https://docs.zephyrproject.org/latest/safety/safety_overview.html) |
| Eclipse OpenBSW | C++ basic software stack for microcontrollers; own API, not AUTOSAR's; last commit 2026-12-18 | Apache-2.0 | [eclipse-openbsw/openbsw](https://github.com/eclipse-openbsw/openbsw) |
| AS (`autoas/as`) | BSW modules written after AUTOSAR 4.4, JSON configuration, SCons build files; XCP module for CAN only, no CAN FD; last commit 2026-12-05 | GPL-3.0 or commercial; commercial use needs the second | [autoas/as](https://github.com/autoas/as), [XCP module](https://github.com/autoas/as/blob/master/doc/EN/Xcp.md) |
| Arctic Core fork | Copy of an AUTOSAR 3.1 platform, with source files for XCP on CAN and Ethernet; last commit 2020-04-02, so for reading only | GPL-2.0 | [openAUTOSAR/classic-platform](https://github.com/openAUTOSAR/classic-platform) |

## Descriptions, configuration, calibration

| Tool | What the page confirms | Licence | Page |
|---|---|---|---|
| `autosar` | Creates ARXML from Python; 0.4.6 on PyPI, 2026-12-12, alpha. The development version in the repository writes an RTE type header; an RTE generator is only planned | MIT | [cogu/autosar](https://github.com/cogu/autosar), [PyPI](https://pypi.org/project/autosar/) |
| `autosar-data` | Reads, changes, validates and writes ARXML 4.0.1 and later; 0.18.1, 2026-12-06 | Apache-2.0 or MIT | [DanielT/autosar-data-py](https://github.com/DanielT/autosar-data-py), [PyPI](https://pypi.org/project/autosar-data/) |
| cantools | Reads DBC, KCD, SYM, ARXML, CDD; writes C pack and unpack functions; 46.0.0, 2026-12-14 | MIT | [cantools/cantools](https://github.com/cantools/cantools), [Documentation](https://cantools.readthedocs.io/en/latest/) |
| Jinja2 | Text templates; 3.1.6 | BSD | [jinja.palletsprojects.com](https://jinja.palletsprojects.com/) |
| ASAM MCD-2 MC | The A2L standard, 1.7.1, 2018-01-30; free for members, others buy it | ASAM | [Standard page](https://www.asam.net/standards/detail/mcd-2-mc/) |
| a2ltool | Merges A2L files, takes addresses from an ELF file; last commit 2026-09-29 | Apache-2.0 or MIT | [DanielT/a2ltool](https://github.com/DanielT/a2ltool) |
| pyA2L (`pya2ldb`) | Reads A2L 1.7.1 into SQLite; 1.0.360, 2026-12-01, beta | GPL-2.0 in the licence file and on PyPI; the README badge says LGPL-3.0 or later: ask first | [christoph2/pya2l](https://github.com/christoph2/pya2l), [Documentation](https://pya2l.readthedocs.io/en/latest/README.html), [PyPI](https://pypi.org/project/pya2ldb/) |
| pyXCP | XCP **master** in Python, for CAN, Ethernet, USB and serial; says it is for development and test; 0.31.0 | LGPL-3.0 or later | [christoph2/pyxcp](https://github.com/christoph2/pyxcp) |
| XCPlite | XCP **slave** for Ethernet (TCP or UDP), POSIX or RTOS. Its README names XCPbasic as the free variant for CAN and small controllers; last commit 2026-12-17 | MIT | [vectorgrp/XCPlite](https://github.com/vectorgrp/XCPlite) |
| asammdf | Reads, writes and shows MDF 2, 3 and 4; 8.8.35, 2026-12-02 | LGPL-3.0 or later | [danielhrisca/asammdf](https://github.com/danielhrisca/asammdf) |
| bincopy | Intel HEX and S-Record files in Python; 20.1.1 | MIT | [PyPI](https://pypi.org/project/bincopy/) |
| pyelftools | ELF and DWARF in Python; 0.33 | Public domain | [PyPI](https://pypi.org/project/pyelftools/) |
| OpenBLT | Bootloader for RS232, CAN, CAN FD, TCP/IP, USB, Modbus RTU | GPL-3.0 or commercial | [feaser.com](https://www.feaser.com/openblt/doku.php) |

## Commercial tools and vendor statements on safety

These are statements of the vendors. They hold for a named product version and its safety manual only.

| Product | The vendor's page says | Page |
|---|---|---|
| Arm Compiler for Embedded FuSa 6.22 LTS | TÜV SÜD certificate and qualification kit, up to ASIL D | [Arm blog](https://developer.arm.com/community/arm-community-blogs/b/automotive-blog/posts/arm-compiler-embedded-fusa-6-22lts) |
| HighTec development platform | Compilers based on GCC and LLVM, with ASIL D qualification for several targets; Cortex-R52 among the targets. Check which kit covers your core | [HighTec](https://hightec-rt.com/products/development-platform) |
| SAFERTOS | Separate product after the FreeRTOS model, certified for ASIL D by TÜV SÜD | [WITTENSTEIN](https://www.highintegritysystems.com/safertos/) |
| EB tresos Safety OS | Certified for ASIL D | [Elektrobit](https://www.elektrobit.com/products/ecu/eb-tresos/functional-safety/) |
| DaVinci Configurator Classic | Configures, validates and generates the vendor's BSW and RTE. No safety statement was looked up | [Vector](https://www.vector.com/en/product/microsar-classic/davinci-configurator-classic/) |
