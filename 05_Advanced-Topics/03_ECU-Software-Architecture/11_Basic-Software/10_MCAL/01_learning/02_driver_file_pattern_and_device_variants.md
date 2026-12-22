---
id: ecu-bsw-mcal-n-02-driver-file-pattern-and-device-variants
title: Driver file pattern and device variants
kind: concept
packages: [Mcal, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.1, 5.1.2, 5.1.6, 5.1.7" }
  code:
    - { package: Mcal, path: "Mcal/neo_Msc" }
    - { package: Mcal, path: "Mcal/Port" }
    - { package: Mcal, path: "Mcal/Mcu/mcu" }
    - { package: Mcal, path: "Mcal/neo_Reg" }
    - { package: NeoConf, path: "NeoConf/Mcal/Mcu/mcu_ecucvalues.arxml" }
    - { package: configuration_output, path: "_neoout/Mcu_Cfg_Machine.h" }
    - { package: configuration_output, path: "_neoout/neo_Reg_Cfg.h" }
    - { package: configuration_output, path: "_neoout/neo_Msc_Cfg.h" }
status: draft
---

# Cornell Notes

## Topic: Driver file pattern and device variants

### Cue Column
- How do you see from a file name whether the file is active?
- Which single parameter selects the microcontroller?
- What protects old `#if` lines that name a device nobody supports any more?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  P["One parameter<br/>CPU type"] --> F["Mcu forward step"]
  F --> J["Generators of<br/>all other drivers"]
  F --> H["Mcu_Cfg_Machine.h"]
  H --> C["#if in C files"]
  H --> R["Register header<br/>of this device"]
  J --> T["Generated tables"]
  classDef mcal fill:#ffd6d6,color:#512321
  class F,H,J mcal
```
*One value decides twice: once inside the generators and once inside the compiler.*

The standard gives a driver a small set of files: the implementation, one implementation header, and
separate files for configuration data that is fixed at link time or after the build
(SWS_BSWGeneral 5.1.6 and 5.1.7). It also sets the file name prefix (5.1.1). It does not say how one driver should support
several chips. Each supplier solves that alone.

The reference package splits by file name and switches by macro. The rest of this note follows
that switch from the configuration value to the machine code.

#### 2. In the Reference Package

**The name tells the role.** Take a driver `X`:

| File | Role |
|---|---|
| `X.c`, `X.h`, `X_Types.h` | Public functions and types, the same for all devices |
| `X_Prv*.h` | Private data and inline functions, not for other modules |
| `X_<Device>.c`, `X_Prv_<Device>.h` | Code for one microcontroller family. There is one set for each of the two families. |
| `X_Vecu.c` | Stand-in for the hardware when the ECU is simulated on a PC |
| `X_EcucParamDef_confrules.arxml` | Which parameters exist |
| `X_BSWMD.arxml` | Module description for other tools |
| `X_NEOBAM.arxml` | Build action manifest: which generator step runs when |
| `x/*.java`, `x/templates/*.ftl` | Generator classes and templates |
| `_neoout/X_Cfg.h`, `X_PBcfg.c`, `X_Report.txt` | Results for this project |
| `NeoConf/Mcal/X/X_Cfg_SchM.h` | Lock functions, written by hand in the project |

Not every driver has every file. Dio has no lock header in `NeoConf`, because it needs no lock
([note 03](03_mcu_port_dio.md)).

**The whole file is wrapped in conditions.** A typical family file starts like this
(own words, simplified):

```c
#include "X.h"
#ifdef X_IS_CONFIGURED                    /* set by X_Cfg.h */
#if (MACHINE_FAMILY == FAMILY_THIS_FILE)  /* set by Mcu_Cfg_Machine.h */
/* functions */
#endif
#endif
```

If one condition is false, the compiler sees an empty file. Some headers go further and stop the
build with `#error` when the family is unknown.

**One parameter selects the device.** The Mcu configuration names the exact chip variant with its
housing. The generator class of Mcu looks it up in a chain of four levels:

| Level | Entries in the generated list | Example use |
|---|---|---|
| Family | 2 | Choose the family file |
| Device | 9 | Skip a feature that one device lacks |
| Type | 9 | Choose tables with channel counts |
| Sub-type | 13 | Choose the pin list of the housing |

Mcu does this in the **forward** step. In that step a module writes values into the
configuration of other modules, see
[Action phases](../../../03_Configuration-Process/01_learning/04_action_phases_register_to_generate.md).
Later, in the **generate** step, every driver already knows the device. Its generator can check a
wish against the real chip, for example whether a pin exists in this housing.

**The generated machine header does the same job for C.** It gives each known entry a number and then
defines the selected family, device, type and sub-type, plus the number of cores and
the byte order. Each level has its own number range. A family can therefore never compare equal to
a device by accident.

A few names in the list are out of date. They all get the value 9999, which no real entry has. Old
code that compares with such a name still compiles without a warning, and its branch is never
taken. This matters for reading: the project's lock header for SPI has a long branch of this kind
([note 06](06_spi.md)).

**Register headers are chosen by macro as well.** `neo_Reg` has 195 header files: 99 for one
family, 91 for the other and five shared ones. The generated `neo_Reg_Cfg.h` has 61 macros. Each
stands for one peripheral and holds the name of the right header. A driver includes the macro, not
the file. When a device brings a new version of a peripheral, only the generated
macro changes.

#### 3. Worked Example

Why are 4 of the 20 C files of `neo_Msc`, the driver for the serial power-stage link, empty in this
build? Check each file against its conditions:

1. One file carries the name of the other family. The family condition is false. $20 - 1 = 19$ left.
2. One file simulates the hardware on a PC. This is a build for the real ECU. $19 - 1 = 18$ left.
3. Two files handle command sequences. The generated header sets the number of sequences to 0, so they
   stay empty. $18 - 2 = 16$ left.

Sixteen objects have content, together 6,552 bytes of code. In the image the driver has only 6,272 bytes.
The missing 280 bytes are functions without a caller, which the linker removed. So there are two
filters: the preprocessor works on conditions, and the linker works on use.

This gives a safe order for reading any driver here. First open `_neoout/X_Cfg.h` and note the
switches. Then check the family. Only then read the C file. The other order costs hours, because
the longest files are often the ones for the other family.

#### 4. Elsewhere

The common alternative is to select **files in the build**: the build script puts the folder of one
device on the include path and compiles only that folder. The C code then stays free of `#if`, and
a search finds one version of each function. The disadvantage is duplicate code: a fix in shared
logic must be made in each device folder.

A third way is a table of function pointers per device, chosen at run time. PC drivers do this. In
an ECU the chip is known at build time, so the extra call and the unused code bring nothing.

**Related**
- [01 · MCAL package tour](01_mcal_package_tour.md)
- [Generators and templates](../../../03_Configuration-Process/01_learning/06_generators_and_templates.md)
- [Forwarding values between modules](../../../03_Configuration-Process/01_learning/05_forwarding_values_between_modules.md)
- [Multicore and variants](../../../14_Multicore-and-Variants/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
