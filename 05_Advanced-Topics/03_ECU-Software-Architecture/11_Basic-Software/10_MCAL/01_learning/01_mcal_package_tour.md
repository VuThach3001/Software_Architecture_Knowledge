---
id: ecu-bsw-mcal-n-01-mcal-package-tour
title: MCAL package tour
kind: concept
packages: [Mcal, NeoConf, configuration_output, generated_intermediates, binaries]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.2, 5.1.6" }
  code:
    - { package: Mcal, path: "Mcal" }
    - { package: NeoConf, path: "NeoConf/Mcal" }
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay/neo_MemLay_Cfg_Relocation_LoCoMo.h" }
    - { package: configuration_output, path: "_neoout" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/objects" }
    - { package: binaries, path: "_bin/neobuild/filegroup/interfaces/relocatable.map" }
status: reviewed
---

# Cornell Notes

## Topic: MCAL package tour

### Cue Column
- What is in the `Mcal` folder besides the nine standard drivers?
- How much of the MCAL in the image was written by hand?
- Why does the code of one driver lie in the flash of several cores?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  SRC["Mcal<br/>driver sources, generators"] --> OBJ["Objects"]
  CFG["NeoConf<br/>values, lock functions"] --> GEN["_neoout<br/>generated tables, reports"]
  SRC --> GEN
  GEN --> OBJ
  OBJ --> IMG["Image<br/>only what is used"]
  classDef mcal fill:#ffd6d6,color:#512321
  class SRC,GEN mcal
```
*Three places feed the MCAL in the image: the package, the project values and the generated files.*

What an MCAL driver does is explained in the general topic, see
[MCAL](../../../../../02_Software/19_AUTOSAR/11_MCAL/README.md). This topic asks other questions:
which file has which role, what the generator adds, what reaches the image, and how the drivers
share locks, timer channels, DMA channels and cores.

Keep three places apart:

| Place | Holds | Who writes it |
|---|---|---|
| `Mcal/<driver>` | C sources, parameter definitions, generator classes and templates | The driver supplier |
| `NeoConf/Mcal/<driver>` | Parameter values and the lock functions | The project |
| `_neoout` | Configuration headers, tables and a text report per driver | The generator |

#### 2. In the Reference Package

**The folder holds more than the nine standard drivers.** The others are extensions of the supplier:

| Group | Folders |
|---|---|
| Standard drivers | Adc, Dio, Gpt, Icu, Mcu, Port, Pwm, Spi, Wdg |
| Shared hardware | `neo_Gtm` (timer module), `neo_Dma`, `neo_Mpu`, `neo_Emm` (error module) |
| Extra peripherals | `neo_Msc`, `neo_AdcDs`, `neo_C2c`, `neo_I2C`, `neo_Amu`, `neo_Dfa`, `neo_Acp` |
| Adapters to the I/O services | `neo_IoMcuAdc`, `neo_IoMcuDio`, `neo_IoMcuIcu`, `neo_IoMcuPwm`, `neo_IoMcuSpi` |
| Helpers | `neo_Reg` (register headers), `neo_McalSrv`, `neo_McalAdapt` |

**All of it is compiled, but not all of it produces code.** The build does not choose files. Each C file
has an object file, and the preprocessor empties what the project does not need. There are four reasons
for an empty object. The numbers belong to an **invented** project with 200 C files:

| Why the object is empty | Files (invented) |
|---|---|
| The project does not configure the driver | 30 |
| The file is for the other microcontroller family | 20 |
| The file is for a simulated ECU on a PC | 10 |
| An option of a configured driver is off | 15 |
| **Sum** | **75 of 200** |

The advantage is a fixed file list for every project. The price is compile time, and a trap for
the reader: a function that you find in the sources may not exist in the ECU.

**Generated files can be larger than hand-written ones.** The map of the relocatable link lists what
survives from each object. Add up code and constants for each driver, and you see who fills the
flash. Here is the same invented project:

| Driver | Hand-written files (bytes, invented) | Generated files (bytes, invented) |
|---|---|---|
| `neo_Gtm` | 9,000 | 70,000 |
| Pwm | 10,000 | 2,000 |
| Adc | 8,000 | 3,000 |
| Spi | 7,000 | 5,000 |
| All others | 16,000 | 20,000 |
| **Sum** | **50,000** | **100,000** |

The row of `neo_Gtm` stands out. This driver carries the program images for the small processors inside
the timer module, see [note 08](08_generic_timer_module_driver.md). In other drivers the generator writes
mostly tables. `neo_Mpu` is the exception: there it writes C functions
([note 09](09_dma_mpu_and_extra_drivers.md)).

**The linker places functions, not drivers.** A core reads code faster from flash that is near to it. A
generated relocation list assigns single functions to flash areas and shows an access count beside
each entry. So the parts of one driver can lie in different areas:

- A function that only one core calls goes near this core.
- A driver with clients on several cores, such as Spi, is spread over several areas.
- An interrupt function goes near the core that takes the interrupt.

Functions without a caller are dropped. So the image can hold less than the objects.

#### 3. Worked Example

How much of the invented MCAL is driver code that somebody wrote by hand?

1. Total of both columns: $50{,}000 + 100{,}000 = 150{,}000$ bytes.
2. Hand-written share: $50{,}000 / 150{,}000 = 33.3$ %.
3. Assume that the timer images take 60,000 of the 70,000 generated bytes of `neo_Gtm`. That is
   $60{,}000 / 150{,}000 = 40$ % of the total.
4. Without the images, the generated part is $100{,}000 - 60{,}000 = 40{,}000$ bytes.
5. Now the hand-written share is $50{,}000 / (50{,}000 + 40{,}000) = 55.6$ %.

So the answer depends on what you count. "Most of the MCAL is generated" is true for the bytes of this
example. It is not true for program logic. State the method when you quote such a number: which map
file, before or after unused parts were removed, with or without debug data.

#### 4. Elsewhere

Many suppliers deliver the MCAL as a separate product of the chip maker, with one
source tree per device and its own configuration tool. The project then swaps the whole package
when the chip changes. The reference package keeps both families in one tree, so shared logic is
maintained once, but every reader must know which half is active.

A build could also skip unused files in its file list. That compiles faster and keeps the object
folder short. The file list then becomes one more thing that must match the configuration.

**Related**
- [02 · Driver file pattern and device variants](02_driver_file_pattern_and_device_variants.md)
- [08 · Generic timer module driver](08_generic_timer_module_driver.md)
- [Anatomy of a BSW module](../../../01_Architecture-Overview/01_learning/06_anatomy_of_a_bsw_module.md)
- [Reading the map file](../../../06_Compiler-and-Linker/01_learning/10_reading_the_map_file.md)
- [MCAL (general)](../../../../../02_Software/19_AUTOSAR/11_MCAL/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
