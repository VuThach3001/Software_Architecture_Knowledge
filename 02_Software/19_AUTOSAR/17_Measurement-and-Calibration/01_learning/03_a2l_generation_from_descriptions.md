---
id: ar-measurement-and-calibration-n-03-a2l-generation-from-descriptions
title: A2L generation from descriptions
kind: concept
packages: [generated_intermediates, configuration_output, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.3.5.7, 4.2.9.4, 4.2.9.4.1, 4.2.9.4.3" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "2.2.3.2, 5.4.1, 5.4.3, 5.5.1, 5.5.1.5, 5.5.1.7, 5.5.3, 5.5.5.1" }
    - { release: R19-11, document: SWS_XCP, section: "7" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/corepost/Rte_McSupportData_updated.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/asap2/ar_a2lgen.a2l" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/asap2/ar_a2lgen_mapping.adx" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/asap2/damos_msr.a2ltpl" }
    - { package: configuration_output, path: "_neoout/Xcp_A2L.a2l" }
    - { package: logs, path: "_neolog/neobuild/module/asap2" }
status: reviewed
---

# Cornell Notes

## Topic: A2L generation from descriptions

### Cue Column
- Where does AUTOSAR end and the A2L tool begin?
- Which description element fills which A2L field?
- Why must the conversion formula be turned around?
- Why is the address the last value to arrive?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  D["Component descriptions<br/>type, unit, limits, access"] --> R["RTE generator"]
  R --> M["McSupportData<br/>self-contained copy"]
  R --> C["Rte.c · symbols"]
  M --> G["A2L generator"]
  C --> L["Compiler and linker"]
  L -->|"addresses"| A[("A2L file")]
  G -->|"blocks"| A
  X["XCP generator · IF_DATA"] --> A
  classDef app fill:#cfe8ff,color:#17324d
  classDef rte fill:#ffe4b3,color:#4a3310
  classDef svc fill:#e6d9ff,color:#302448
  class D app
  class R,M,C rte
  class X svc
```
*Meaning comes from the descriptions, addresses come from the linker. The A2L file joins both.*

A calibration tool needs to know that the byte at some address is a temperature in steps of half a
degree. The compiler has lost this knowledge. The descriptions still have it. A2L generation carries
it to the tool, so nobody has to type it a second time.

AUTOSAR does not specify the A2L file itself. It is an ASAM format. AUTOSAR stops at
`McSupportData`, a part of the implementation description that the RTE generator writes. This part
is **self-contained**: all needed properties are copied into it. The A2L generator does not have to
read the component descriptions again.

##### From element to field

| A2L field | Filled from |
|---|---|
| `MEASUREMENT` or `CHARACTERISTIC` | variable instance or parameter instance |
| Name | short name of the flat instance |
| Kind, such as `VALUE` | `category` |
| Data type or record layout | base type, `swRecordLayout` |
| Conversion and unit | `compuMethod`, `unit` |
| Limits | data constraints |
| Writable or not | `swCalibrationAccess` |
| Address | `symbol`, resolved after linking |

##### Three rules that prevent wrong files

- **The closer definition wins.** A property can be set on the type, on the data element, on the
  instance and on the access. The RTE generator resolves this order and exports only the result.
- **Limits have two levels.** With one rule of level 0, this rule gives the normal limits. With
  rules 0 and 1, level 1 gives the normal limits and level 0 the extended limits. The user may pass
  the normal limits after a confirmation.
- **Not everything fits.** A2L has no good match for a conversion with several linear ranges plus a
  text table. Choose simpler conversions for data that must be calibrated.

`constantMemory` parameters are missing in `McSupportData`, because the RTE does not allocate them
([note 02](02_calibration_parameters_in_components.md)). They need another path into the A2L file.

The transport also needs a description: buses, events and DAQ limits. The XCP generator writes this
as an `IF_DATA` section.

#### 2. In the Reference Package

The RTE part can be counted from end to end:

| Stage | Parameters | Variables |
|---|---:|---:|
| Direct entries in `McSupportData` | 128 | 1,163 |
| Blocks in `ar_a2lgen.a2l` | 197 `CHARACTERISTIC` | 5,385 `MEASUREMENT` |
| Found again in the merged A2L | 197 | 5,380 |

The number of blocks grows because structures and arrays are split. Four of the 128 parameters have
sub-elements. Two of them are arrays that give 35 blocks each, with names such as `name[0].field`.

- **Addresses come later.** All 197 parameter blocks have the address `0x0` when they are generated.
  After the merge none of them does. For a parameter the linker symbol equals the A2L name, so the
  address is looked up directly. For 463 variable objects the names differ, and a mapping file pairs
  the linker symbol with the name shown to the engineer.
- **Gaps are filled silently.** If an instance has no conversion method, the tool assigns an
  identity conversion. If a parameter has no record layout, it creates one from the base type. Both
  are only information lines in the log. A missing conversion therefore looks like a raw number in
  the calibration tool, not like an error.
- **The RTE part is small.** The merged file has 118,262 `CHARACTERISTIC` blocks. The template from
  the package's own description format brings 94,877 of them. It shares no name with the 197 from
  the RTE.

The merge itself is explained in [A2L parts and
merge](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build/01_learning/03_a2l_parts_and_merge.md).

#### 3. Worked Example

Invented parameter: `Fan_tOn_P`, the temperature that starts a fan. The description says:

- base type `uint8`, category `VALUE`, access `readWrite`
- physical = −40 + 0.5 × internal, in °C. AUTOSAR writes this as numerator (−40, 0.5) and
  denominator (1).
- constraint level 1: 60 to 80 °C. Constraint level 0: 40 to 87.5 °C.

The A2L conversion `RAT_FUNC` works in the **other direction**, from physical to internal. So solve
the formula first:

internal = (physical + 40) / 0.5

`COEFFS a b c d e f` means internal = (a·p² + b·p + c) / (d·p² + e·p + f). This gives b = 1, c = 40
and f = 0.5. The others are 0.

```text
/begin CHARACTERISTIC Fan_tOn_P "Fan start temperature"
  VALUE 0x0 RL_U8 0 CM_Temp 60 80
  EXTENDED_LIMITS 40 87.5
/end CHARACTERISTIC
/begin COMPU_METHOD CM_Temp "0.5 degC per bit"
  RAT_FUNC "%6.1" "degC"
  COEFFS 0 1 40 0 0 0.5
/end COMPU_METHOD
/begin RECORD_LAYOUT RL_U8
  FNC_VALUES 1 UBYTE COLUMN_DIR DIRECT
/end RECORD_LAYOUT
```

Now the engineer enters 75 °C:

1. 75 is between 60 and 80, so there is no question.
2. internal = (75 + 40) / 0.5 = 230. It fits into a `uint8`.
3. The tool sends the byte 230 to the address of `Fan_tOn_P`.
4. Check: −40 + 0.5 × 230 = 75 °C.

If someone copies the AUTOSAR numbers directly as `COEFFS 0 0.5 -40 0 0 1`, the tool calculates 0.5
× 75 − 40 = −2.5. The file is still valid A2L. Only a check with a known value finds this error.

At this moment the address is still `0x0`. After linking, a later step finds the symbol and writes
the real one. An A2L file therefore belongs to exactly one build.

#### 4. Elsewhere

Without AUTOSAR, some projects write special comments next to the variables, and a tool builds the
A2L from source code and the ELF file. This is quick to start. But units and limits then exist only
in comments, and no generator checks them against an interface. Tools that read only the debug
information get names, types and addresses, but no units.

**Related**

- [XCP module](01_xcp_module.md): the user of the addresses.
- [A2L](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/05_a2l.md): the block kinds in detail.
- [A2L extension](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build/01_learning/04_a2l_extension.md): what happens after the merge.
- [Measurement and calibration support](../../04_RTE/01_learning/08_measurement_and_calibration_support.md): how the RTE creates the data.

### Summary Section

<!-- Written by me, from memory, after practising. -->
