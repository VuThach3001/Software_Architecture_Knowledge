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
status: draft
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

**The folder has 28 drivers and helpers.** Nine are standard drivers. The other 19 are extensions
of the supplier:

| Group | Folders |
|---|---|
| Standard drivers | Adc, Dio, Gpt, Icu, Mcu, Port, Pwm, Spi, Wdg |
| Shared hardware | `neo_Gtm` (timer module), `neo_Dma`, `neo_Mpu`, `neo_Emm` (error module) |
| Extra peripherals | `neo_Msc`, `neo_AdcDs`, `neo_C2c`, `neo_I2C`, `neo_Amu`, `neo_Dfa`, `neo_Acp` |
| Adapters to the I/O services | `neo_IoMcuAdc`, `neo_IoMcuDio`, `neo_IoMcuIcu`, `neo_IoMcuPwm`, `neo_IoMcuSpi` |
| Helpers | `neo_Reg` (register headers), `neo_McalSrv`, `neo_McalAdapt` |

**All of it is compiled, but not all of it produces code.** The folder has 230 C files directly in
the driver folders. Each has an object file. In 97 of these objects there is no code, no constant
and no variable. The build does not choose files. The preprocessor empties them.

| Why the object is empty | Files |
|---|---|
| The driver is not configured (Gpt, `neo_I2C`, `neo_C2c`, `neo_Amu`, `neo_Dfa`, `neo_Acp`) | 45 |
| The file is for the other microcontroller family | 26 |
| The file is for a simulated ECU on a PC | 12 |
| An option of a configured driver is off, or nothing is left to compile | 14 |

The advantage is a fixed file list for every project. The price is compile time, and a trap for
the reader: a function that you find in the sources may not exist in this ECU.

**Generated files are larger than hand-written ones.** The map of the relocatable link lists what
survives from each object. Code and constants were added up for each driver:

| Driver | Hand-written files (bytes) | Generated files (bytes) |
|---|---|---|
| Pwm | 19,272 | 1,236 |
| `neo_Emm` | 12,040 | 6,492 |
| `neo_Gtm` | 7,880 | 138,605 |
| Adc | 6,938 | 2,280 |
| Spi | 6,720 | 6,378 |
| `neo_AdcDs` | 6,408 | 1,868 |
| `neo_Msc` | 6,272 | 3,876 |
| Icu | 4,984 | 144 |
| `neo_Mpu` | 1,264 | 26,240 |
| All drivers | 80,543 | 193,257 |

Two rows stand out. `neo_Gtm` carries the program images for the small processors inside the timer
module, see [note 08](08_generic_timer_module_driver.md). For `neo_Mpu` the generator writes real
code, 21,816 bytes of it, and not only tables.

**The linker places functions, not drivers.** Each core has its own flash area that it can read
quickly. A generated relocation list assigns single functions to these areas and shows an access
count beside each entry. So the parts of one driver lie where their callers run:

- Pwm code lies mostly in the flash areas of cores 0 and 1.
- Adc code lies mostly in the area of core 3, where the ADC interrupts run.
- Spi code is spread over four areas, because clients on several cores call it.

Functions without a caller are dropped. Dio has nine C files, and only four remain in the image.

#### 3. Worked Example

How much of the MCAL is driver code that somebody wrote by hand?

1. Total of both columns: $80{,}543 + 193{,}257 = 273{,}800$ bytes.
2. Hand-written share: $80{,}543 / 273{,}800 = 29.4$ %.
3. The timer images alone take 135,564 bytes. That is $135{,}564 / 273{,}800 = 49.5$ % of the total.
4. Without the images, the generated part is $193{,}257 - 135{,}564 = 57{,}693$ bytes.
5. Now the hand-written share is $80{,}543 / (80{,}543 + 57{,}693) = 58.3$ %.

So the answer depends on what you count. "Most of the MCAL is generated" is true for bytes. It is
not true for program logic. State the method when you quote such a number: here, only
code and constants after unused parts were removed, with debug data left out.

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
