---
id: ecu-multicore-and-variants-n-05-software-switches
title: Software switches
kind: flow
packages: [NeoSysVar, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "7.6.4" }
    - { release: R19-11, document: SWS_RTE, section: "4.7.2.7" }
  code:
    - { package: NeoSysVar, path: "NeoSysVar/NeoSSwtS/neosswts_process.pm" }
    - { package: NeoSysVar, path: "NeoSysVar/NeoSSwtS/neosswts_getswt.c" }
    - { package: NeoSysVar, path: "NeoSysVar/NeoSSwtS_CbF/neosswts_cbf.c" }
    - { package: NeoConf, path: "NeoConf/NeoSysVar/NeoSSwtS/neosswts_confdata.xml" }
    - { package: configuration_output, path: "_neoout/neosswts_auto_conf.h" }
    - { package: configuration_output, path: "_neoout/neosswts_auto_conf.c" }
status: reviewed
---

# Cornell Notes

## Topic: Software switches

### Cue Column
- What is fixed at build time, and what can still change later?
- Who defines a switch, and who defines the order?
- How does the generator pack switches into bytes?
- Why must a removed switch leave a gap?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    B["Build<br/>the switch exists,<br/>its position is fixed"] --> D["Data set<br/>default value,<br/>source selection"]
    D --> M["Non-volatile memory<br/>own value of this ECU"]
    M --> R["Running software<br/>if (switch == 1)"]
    classDef os fill:#e0e0e0,color:#222222
    classDef srv fill:#e6d9ff,color:#302448
    classDef app fill:#cfe8ff,color:#152f43
    class B,D os
    class M srv
    class R app
```
*One switch is decided at three moments. Only its existence belongs to the build.*

A **software switch** is a small number that the running program asks for. Both branches are in the binary. So
one program fits several products, and the difference is only data. In AUTOSAR terms this is late variability: the code
must contain all variants and decides with normal C statements (compare SWS_RTE 4.7.2.7).

Compare it with a [system constant](04_system_constants.md):

| | System constant | Software switch |
|---|---|---|
| Unused code | Removed | Stays, costs flash and run time |
| Change needs | A new build | New data |
| Two ECUs with the same program | Always equal | Can differ |

#### 2. In the Reference Package

The component `NeoSSwtS` in the package `NeoSysVar` manages all switches. The basic idea, calibration or memory as the source, is described in
[Application Architecture](../../12_Application-Software/01_Application-Architecture/README.md). This note shows how the generator
builds the storage.

##### Two kinds of configuration

| Configuration | Written by | Content |
|---|---|---|
| Definition of one switch | The component that needs it | Id, description, size in bits, name and value of the calibration label |
| Master file in `NeoConf` | The project | Properties of the memory block, the **order** of the switches and their first values in the memory |

A developer can add a switch without touching a central file. But the order is a project decision, because it determines the
position in the memory.

##### What the generator does

```mermaid
flowchart TB
    D["Definitions of<br/>the components"] --> C["Collect and check"]
    O["Order list of<br/>the project"] --> C
    C --> P["Pack bits into bytes"]
    P --> H["Header<br/>one id per switch"]
    P --> T["C table<br/>byte, bit, size"]
    P --> L["Calibration structure<br/>and labels"]
    P --> N["Definition of the<br/>memory block"]
    classDef os fill:#e0e0e0,color:#222222
    classDef srv fill:#e6d9ff,color:#302448
    class D,O,C,P,H,T,L os
    class N srv
```
*From many small definitions to one table. A report lists every position.*

**Checks.** The build stops if an id is missing or used twice, if the calibration label is missing, if the size is not a whole number from 1 to 8,
if a first value in the order list does not fit into the size, or if the order list names an unknown switch.

**Packing.** The generator goes through the order list and fills each byte from bit 0 upwards. A switch never crosses a byte
border. If it does not fit into the remaining bits, it starts in the next byte.

**Gaps.** The order list can also contain a gap: reserved bits without a switch. A gap keeps the later positions stable when a
switch is removed.

**Switches without a place.** A defined switch that is not in the order list still gets an id, but behind the counted range. The software can ask
for it, and always receives the value of the data set. Writing it returns an error.

##### Reading a switch
The function gets an id and returns the value and a status:

1. Is the id in the counted range, and does the global selection say "memory"? If not, take the value of the data set.
2. Check the initial status of the memory block. If it is not valid, take the value of the data set and report the error.
3. Read the byte from the RAM copy, extract the bits with the table entry, return them.

The first values in the order list are the generated start content of the block. The master file can also name a callback. The one in `NeoSSwtS_CbF`
copies values of the data set into the block. A table that is fixed at build time says which bytes it covers. The whole block
only exists if the project has at least one switch or gap in the order list.

##### Who decides when?

| Question | Moment | Decided by |
|---|---|---|
| Does the switch exist? How big? Where? | Configuration process | Developer and project |
| Data set or memory? | Calibration | Calibration engineer |
| Which value in this ECU? | Production or later | Writer of the memory block |
| Which branch runs now? | Run time | The `if` in the function |

#### 3. Worked Example
Invented switches, in this order: `FILT_TYP` (2 bits, first value 2), `DISP` (1 bit, 1), a gap of 2 bits, `LIM_SET` (4 bits, 9), `MODE` (3 bits, 5).

| Entry | Free bits before | Position | Contribution |
|---|---:|---|---:|
| `FILT_TYP` | 8 | byte 0, bit 0, size 2 | 2 |
| `DISP` | 6 | byte 0, bit 2, size 1 | 1 × 4 = 4 |
| gap | 5 | byte 0, bits 3 to 4 | 0 |
| `LIM_SET` | 3, too few | byte 1, bit 0, size 4 | 9 |
| `MODE` | 4 | byte 1, bit 4, size 3 | 5 × 16 = 80 |

Byte 0 = 2 + 4 = 6 = **0x06**. Byte 1 = 9 + 80 = 89 = **0x59**.

Read `MODE`: shift right by 4 and keep 3 bits. 89 >> 4 = 5, and 5 & 7 = **5**. Correct.

**A new program version removes `DISP` and its gap.** Now 6 bits are free after `FILT_TYP`, so `LIM_SET` moves to byte 0, bit 2.
The ECU keeps its old memory after the update:

- Old byte 0 is 0x06 = 0000 0110 in binary.
- `LIM_SET` = (6 >> 2) & 15 = **1** instead of 9.

No check finds this, because 1 is a legal value. The right way: replace `DISP` by a gap of 1 bit. Then 1 + 2 = 3 gap bits stay in byte 0 and
`LIM_SET` stays at byte 1, bit 0. New switches go to the end of the list.

`Demo_Filt` uses the first switch like this:

```c
uint8 typ = DEMO_TYP_SIMPLE;              /* safe default */
(void)Demo_ReadSwitch(DEMO_ID_FILT_TYP, &typ);
if (typ == DEMO_TYP_FAST) {
    Demo_FiltFast();
} else {
    Demo_FiltSimple();                    /* also for unknown values */
}
```

A field of 2 bits can hold four values, but only some have a meaning. The `else` branch covers the rest.

#### 4. Elsewhere

| Technique | Decision | Difference |
|---|---|---|
| AUTOSAR post-build selectable | At initialisation | Selects a whole configuration set, not single features |
| Variant coding by a diagnostic tester | In production or workshop | Usually a readable structure with own checks |
| Feature flags of a server | At run time from a central service | Needs a connection |
| Fuses in the chip | Once | Cannot be changed back |

**Related**
- [04 · System constants](04_system_constants.md)
- [Memory Stack](../../11_Basic-Software/02_Memory-Stack/README.md)
- [Diagnostic Communication](../../11_Basic-Software/08_Diagnostic-Communication/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
