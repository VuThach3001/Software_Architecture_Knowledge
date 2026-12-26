---
id: open-toolchain-ecu-platform-n-06-calibration-toolchain-alternatives
title: Calibration toolchain alternatives
kind: flow
packages: [NeoTOOLCONF, generated_intermediates, binaries]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "3.6.1.29" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.4" }
    - { release: R19-11, document: SWS_XCP, section: "7.1, 7.3" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/asap2" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/hexmod" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/AGI" }
    - { package: binaries, path: "_bin/neobuild" }
status: reviewed
---

# Cornell Notes

## Topic: Calibration toolchain alternatives

### Cue Column
- Which four file formats hold a calibration chain together?
- Why are the ELF file and the A2L file always a pair?
- Which link of the chain has the weakest free offer on CAN?
- What must be calculated again after one value in a hex file has changed?
- How can an optimising compiler make a calibration value useless?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  E["ELF<br/>addresses, types"] --> A["A2L<br/>names, scaling, limits"]
  L["Description list<br/>of your parameters"] --> A
  A --> M["Calibration tool<br/>XCP master"]
  M <-->|"XCP"| S["ECU<br/>XCP slave"]
  M --> F["MDF<br/>measurement file"]
  A --> P["Patch tool"]
  E --> H["Hex file"] --> P
  P --> N["New hex file<br/>new checksum"]
  classDef svc fill:#e6d9ff,color:#302448
  class S svc
```
*Two ways to change a value: through XCP while the ECU runs, or in the hex file before flashing. Both need the A2L.*

Calibration means changing constants of a finished program without building it again. The tools of the chain
are replaceable because the files between them are public formats:

| Format | Content | Standard |
|---|---|---|
| ELF with debug information | symbols, addresses, types | public |
| A2L | name, address, conversion and limits of each parameter and measurement | ASAM MCD-2 MC. Members get it free, others buy it |
| Intel HEX or S-Record | bytes with addresses | public |
| MDF | recorded measurements | ASAM |

An address is only valid for one link result. **ELF and A2L are a pair**: after each link, the addresses in
the A2L must be updated. AUTOSAR shows the map of the executable among the inputs of the task "Generate
A2L", and says that elements of structures need the ELF or a similar file as well (TR_Methodology 3.6.1.29).

#### 2. In the Reference Package

The [Post-Build](../../../05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build/README.md) notes follow
this chain step by step. The table puts a free candidate next to each step.

| Step | In the package | Free candidate | Gap |
|---|---|---|---|
| Describe parameters | Description files per component, and data from the RTE generator (SWS_RTE 4.2.9.4) | An own list, or comments in the source | No link to an RTE |
| Get addresses | Address calculator reads the ELF file | `a2ltool`, or `pyelftools` in a script | Bit fields and nested structures need care |
| Merge A2L parts | A2L merger with templates | `a2ltool` | Vendor sections for the access hardware |
| Read an A2L in a script | – | pyA2L (`pya2ldb`) | Licence file and package data say GPL-2.0, a badge in the README says LGPL: ask first |
| Change the hex file | Hex modification step | `bincopy` in a script | Checksums are your own work |
| Record and view | Outside the package | `asammdf` | – |
| XCP master | Outside the package | `pyXCP` | Its authors call it a development and test tool |
| XCP slave | Module of the basic software | XCPlite for Ethernet, the XCP module of AS for CAN | See below |

##### XCP on the ECU side

AUTOSAR describes XCP on several buses, among them CAN (SWS_XCP 7.1) and Ethernet (7.3). The free offer is
uneven:

| Slave | Transport | Licence | Limits named by its documentation |
|---|---|---|---|
| XCPlite (Vector) | Ethernet, TCP or UDP | MIT | No CAN |
| XCP module of AS | CAN through CanIf | GPL-3.0 or commercial | No CAN FD, no Ethernet. Flash access and the access protection are left to the integrator |
| XCPbasic (Vector) | CAN | Called free by the XCPlite README | Terms not checked here |

This topic did not build or test any of them. A first platform has four choices: Ethernet with XCPlite, CAN with the AS
module, CAN with a small slave of your own, or no XCP at all and only the hex path. A small slave needs few
commands: connect, disconnect, status, set address, upload
and download.

##### Keep the identity check

An A2L that does not fit the program shows wrong values without an error. The package stores an
identification string, the EPK, in the A2L and in the hex file, so that the calibration tool can compare both.
This costs a constant
string at a fixed address and one line in the A2L. Take it over from the first day.

> [!WARNING]
> A tool that writes ECU memory can move real actuators. Try each new chain on a PC or a bench without power
> stages first.

#### 3. Worked Example

**One limit goes from 80.0 to 90.0 km/h.** The skeleton of [note 07](07_minimal_skeleton.md) holds the value
`Rte_Cal_Limit_value` as a `uint16` with 0.1 km/h per bit. The invented address is `0x00040000`. Its A2L entry:

```text
/begin CHARACTERISTIC Rte_Cal_Limit_value "lamp limit"
  VALUE 0x00040000 RL_UWORD 0 CM_Speed 0.0 300.0
/end CHARACTERISTIC
/begin COMPU_METHOD CM_Speed "" LINEAR "%5.1" "km/h"
  COEFFS_LINEAR 0.1 0
/end COMPU_METHOD
```

1. Raw value: 90.0 / 0.1 = **900** = `0x0384`. The limits 0 to 300 allow it.
2. Bytes in memory, lowest first: `84 03`. Before the change they were `20 03` (800).
3. The Intel HEX record has a length byte, a 16-bit address, a type, the data and a checksum. The upper half
   of the address stands in a record before it: `:020000040004F6`.
4. Checksum: 02 + 00 + 00 + 00 + 84 + 03 = `0x89`. The two's complement is `0x100 − 0x89` = `0x77`.

| | Record |
|---|---|
| Before | `:020000002003DB` |
| After | `:02000000840377` |

The checksum in the record protects only this line. If the program checks its flash with a checksum over the
whole block, that value must be calculated again as well.

##### The value that no tool can change

The skeleton was compiled twice on a PC (GCC 15.2.0, `-O2`), and the machine code was inspected:

| Build | Where is the 800? |
|---|---|
| Each file alone | In section `.caldata`. The code loads it from memory |
| With `-flto` | Inside a compare instruction. The section `.caldata` is **gone** |

With link-time optimisation the compiler sees that the constant never changes, and uses the number itself.
C allows this. A patch at the old address would then have no effect. The same happens **without** `-flto` when the
constant and its reader stand in one file: a test at `-O2` compared with 800 directly.

Declare calibration objects `const volatile`. In a repeated test with `-flto` the section stayed and the code read
it. An attribute such as `used` is not enough: it kept the section, but the compare instruction still held the 800.
Check the map file and one access in the machine code after each change of options.

#### 4. Elsewhere

| Way | When it fits |
|---|---|
| Commercial measurement and calibration tool with your own A2L | You have a licence, and only the ECU side is open |
| Parameter block in non-volatile memory, changed by a diagnostic service | Few parameters, changed in the workshop |
| Build again with a new constant | A learning project. Slow, but nothing can get out of step |

To bring the new hex file into the ECU you need a bootloader. OpenBLT is one with an open licence (GPL-3.0) and a
commercial one. All links and versions: [03_resources/links.md](../03_resources/links.md).

**Related**
- [02 · Compiler and linker port](02_compiler_and_linker_port.md)
- [Measurement and calibration support](../../../02_Software/19_AUTOSAR/04_RTE/01_learning/08_measurement_and_calibration_support.md)
- [A2L](../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/05_a2l.md)
- [Address calculation](../../../05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build/01_learning/02_address_calculation.md)
- [Hex merge and checksums](../../../05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build/01_learning/06_hex_merge_and_checksums.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
