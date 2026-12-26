---
id: ecu-multicore-and-variants-n-06-device-variants
title: Device variants
kind: concept
packages: [Mcal, NeoBswLib, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.9.30" }
  code:
    - { package: Mcal, path: "Mcal/Mcu/mcu/McuPackageInfo.java" }
    - { package: Mcal, path: "Mcal/Mcu/mcu/McuForwarder.java" }
    - { package: configuration_output, path: "_neoout/Mcu_Cfg_Machine.h" }
    - { package: Mcal, path: "Mcal/neo_Reg" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswSrv/neo_BswSrv_Arch.h" }
status: reviewed
---

# Cornell Notes

## Topic: Device variants

### Cue Column
- How does one parameter select the whole microcontroller?
- Why do C files test the family and not the exact type?
- Why are the drivers of all devices compiled?
- What does an undefined macro in `#if` mean?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    F["Family<br/>same register style"] --> D["Device<br/>same memory map and cores"]
    D --> T["Type<br/>silicon step"]
    T --> S["Sub type<br/>package with its pins"]
    classDef mcal fill:#ffd6d6,color:#512321
    class F,D,T,S mcal
```
*Four levels from general to exact. Code should test the highest level that answers its question.*

The same ECU software often has to run on more than one microcontroller. The upper layers do not notice it, because the
MCAL hides the registers. But inside the MCAL, the OS and some libraries, somebody has to choose the right code. This choice is
made at **build time**: one binary fits one device.

The general layers are in [AUTOSAR](../../../../02_Software/19_AUTOSAR/README.md). In this note `<Device>` stands for the name of any
microcontroller.

#### 2. In the Reference Package

##### One parameter, four levels
A project sets one parameter in the configuration of the module `Mcu`: the exact sub type. A table in the generator knows for each sub type its
type, its device and its family. It also knows properties such as the byte order and the number of cores.

```mermaid
flowchart LR
    P["Parameter<br/>exact sub type"] --> G["Generator table<br/>of Mcu"]
    G --> H["Header with the<br/>selected machine"]
    G --> V["Values for other<br/>generators"]
    H --> C["#if in C files"]
    V --> J["Device class in each<br/>generator: pins, channels"]
    J --> K["Generated configuration"]
    classDef mcal fill:#ffd6d6,color:#512321
    classDef os fill:#e0e0e0,color:#222222
    class P,G,H,V,J,K mcal
    class C os
```
*The project states one fact for the generators. Each generator derives its own part from it.*

The parameter does not reach every tool. The target option of the compiler, the memory areas of the linker file and a system constant
for the device are separate inputs. They must describe the same device, so change them together.

##### Who tests which level?
A text search looked for `#if` lines with the selected machine in the C and header files of the packages, without generated and
project folders. It found about 360 files:

| Level | Files that test it |
|---|---:|
| Family | about 330 |
| Device | about 75 |
| Type | fewer than 20 |
| Sub type | 0 |

A file can test several levels. More than half of the files belong to `Mcal`. The others belong to libraries, the OS, calibration support and drivers.

C code asks mostly for the family, because the registers are similar inside a family. No C file tests the
sub type, so none depends directly on the package with its pins. Pins are a matter of the generators. The ADC generator, for example, has
classes for the combinations of device and package, and it reports an error if it does not know the selected sub type.

##### The header with the machine
The generated `Mcu_Cfg_Machine.h` contains two lists: a number for every known machine, and four macros with the selected one. C code compares both:

```c
#if (DEMO_MACHINE_FAM == DEMO_FAM_A)      /* invented names */
    Demo_StartFilterUnit();
#else
    Demo_FiltSoftware();
#endif
```

Two details are worth copying:

- **Every level has its own number range.** If somebody compares the family with the number of a device, the result is never true. The mistake
  shows at once and not only on one device.
- **Old machines stay in the list.** An old `#if` that mentions them still compiles.

The second point has a reason in the C language: an unknown name in `#if` counts as 0. If both names are unknown, `#if (A == B)` is
`0 == 0`, which is **true**. A forgotten include would activate device code by accident.

##### All files are compiled
A typical driver has one common file and one file per family, plus one for the simulation on a PC. The build
compiles all of them. A guard at the top empties the files of the families that are not selected. For one driver, the object file of
an unselected family had about 4 % of the size of the selected one. The rest is mostly administration of the file format.

| | Guard in the file | Selection of files by the build |
|---|---|---|
| File list | Equal for all projects | Different per device |
| Wrong file | Is empty, the header decides | Can enter the list, leads to linker errors |
| Compile time | Longer | Shorter |

Register headers are different. `Mcal/neo_Reg` has one header per hardware block and version, and a generated header selects the right one for each block.

##### The simulation is a device too
For tests on a PC there is a virtual ECU. The library header `neo_BswSrv_Arch.h` asks for it first, then for the
processor architecture. For the virtual one, the configuration also sets the number of used cores to 1. With this, the locks change their form, see
[note 03](03_cross_core_data_and_spinlocks.md).

#### 3. Worked Example
Invented: `Demo_Filt` can use a filter unit in the hardware of family A. Family B has none.

The generator table (invented numbers):

| Sub type | Type | Device | Family | Cores |
|---|---|---|---|---:|
| `A1_S2_PKG1` = 71 | `A1_S2` = 51 | `A1` = 31 | `A` = 1 | 2 |
| `A1_S2_PKG2` = 72 | `A1_S2` = 51 | `A1` = 31 | `A` = 1 | 2 |
| `B4_S1_PKG2` = 73 | `B4_S1` = 52 | `B4` = 32 | `B` = 2 | 4 |

The project selects `B4_S1_PKG2`:

1. The generator writes family 2, device 32, type 52, sub type 73.
2. `#if (FAM == A)` becomes `2 == 1`, false. The software filter is compiled.
3. A developer wrote `#if (FAM == A1)` by mistake: `2 == 31`, false. On family A it would be `1 == 31`, false too. The hardware filter never works,
   on any device. The first test on family A shows it.

Now remember the move to core 5. Device `B4` has the cores 0 to 3. The core allocation of [note 01](01_core_allocation.md)
is not possible here: `EcucCoreId` 5 does not exist. AUTOSAR demands that the OS generator rejects such an assignment
(SWS_OS 7.9.30). So a device variant can force another core allocation, and with it other rules for shared data.

**Effort.** A driver has 1,200 lines in the common file and 800 lines per family. For 3 families it has 1,200 + 3 × 800 = **3,600** lines. Three
separate drivers would have 3 × 2,000 = 6,000. The common file saves 2,400 lines and, more important, two copies of each bug fix.

#### 4. Elsewhere

| Technique | Moment | Example |
|---|---|---|
| Macros from a machine header | Compile time | This package, many MCU vendor libraries |
| Hardware description file | Before the compiler or at start | Devicetree in Zephyr (build) and Linux (start) |
| Reading a chip id | Run time | Drivers for PC hardware |
| Separate repository per device | Never together | Small projects |

Linux can support many boards with one binary, because it reads the description at start. The price is code for all of them in memory.

**Related**
- [MCAL](../../11_Basic-Software/10_MCAL/README.md)
- [Target port layer](../../09_OS-and-Scheduling/01_learning/06_target_port_layer.md)
- [Simulation and CI](../../17_Simulation-and-CI/README.md)
- [04 · System constants](04_system_constants.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
