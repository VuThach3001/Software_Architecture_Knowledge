---
id: ecu-post-build-n-02-address-calculation
title: Address calculation
kind: flow
packages: [generated_intermediates, configuration_output, NeoSwSCust, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "3.6.1.29" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.4" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/asap2" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/asap2/opt" }
    - { package: configuration_output, path: "_neoout" }
    - { package: logs, path: "_neolog/neobuild/module/asap2" }
status: reviewed
---

# Cornell Notes

## Topic: Address calculation

### Cue Column
- Why can no A2L address be known before the absolute link?
- What does DWARF debug information add to the ELF symbol table for address calculation?
- What is an ADX file, and which two ADX files does the reference package build?
- Where does the net gain of 82,733 elements in the final ADX come from?
- How does a struct member or a bit field get its own address?
- Which later steps read the final ADX besides the A2L merge?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    ELF["Absolute ELF"] --> SYM["Symbol table<br/>name, address, size"]
    ELF --> DW["DWARF debug info<br/>types, members, offsets, bit fields"]
    SYM --> CALC["Address calculation"]
    DW --> CALC
    MAP["Name mapping<br/>A2L name to C symbol"] --> CALC
    CALC --> TAB[("Address table<br/>one entry per addressable element")]
    TAB --> A2L["A2L: ECU_ADDRESS of every<br/>CHARACTERISTIC and MEASUREMENT"]
```
*Addresses come from the linked ELF; the debug information breaks variables down to members and bits; a name mapping connects A2L names to C names.*

A measurement or calibration tool reads and writes ECU memory by address. Each
`CHARACTERISTIC` and `MEASUREMENT` of an A2L file therefore carries an address, and that
address exists only after the absolute link. AUTOSAR lists the "Map of the ECU
Executable" as an input of the task "Generate A2L" (TR_Methodology 3.6.1.29).

The symbol table alone is not enough:
- **Members.** A calibration curve may be one member of a structure; the symbol table
  only knows the structure. The DWARF type information gives each member's offset from
  the start of its root symbol.
- **Arrays and bit fields.** DWARF gives element size and count, and for bit fields the
  bit position and width inside the storage unit.
- **Names.** The A2L name of an object is not always its C symbol. The RTE, for example,
  describes its measurable data in the measurement and calibration support data and
  exports it with its own names (SWS_RTE 4.2.9.4); a mapping links both.

The result is an address table: one entry per addressable element, with name, address,
size and type details. The A2L template then only has to look names up.

The A2L format itself and the general ADX layout are covered in
[Description Formats](../../04_Description-Formats/README.md) (notes 05 and 08). This
note follows only the steps.

#### 2. In the Reference Package

```mermaid
flowchart LR
    ELF["_bin/neobuild/&lt;project&gt;.elf"] --> ADC["asap2.adc.greenhills<br/>address calculator, 13 s"]
    ADC --> A1[("&lt;project&gt;_adc.adx<br/>1,081,344 elements")]
    A1 --> MRG["ADX processing<br/>first part of asap2.a2lmerge"]
    MAP["mapping ADX files<br/>adlcal_mapadl.lst"] --> MRG
    CUS["16 extra ADX files<br/>customer_adl.lst"] --> MRG
    CORE["core export list"] --> MRG
    MRG --> A2[("&lt;project&gt;.adx<br/>1,164,077 elements")]
    A2 --> USE["A2L template,<br/>hex merge, hooks preparation,<br/>resource model"]
```
*Two ADX files: one straight from the ELF, one merged with mappings and extra files. The merged one is used by four later steps.*

##### Step 1: from the ELF (`asap2.adc.greenhills`)
The action runs the compiler-suite layer's `addresscalc` task, configured in
`_neogen/neobuild/module/asap2/opt/…_addresscal.opt`: input `_bin/neobuild/<project>.elf`, output
`_neogen/neobuild/module/asap2/<project>_adc.adx`, log `_neolog/neobuild/module/asap2/address_calculator.log`.
It takes about 13 seconds and writes an XML file of 448 MB with **1,081,344** memory
elements. Each element carries a label name, a category, an absolute address and a
size; most also carry the compilation unit and its folder and an offset from their root
symbol; arrays carry element count and element size, bit fields their bit position and
width, functions often a stack consumption (15,760 of them).

<details>
<summary>Elements by category in the ELF-derived ADX</summary>

| Category | Elements |
|---|---|
| DATA | 854,714 |
| ARRAY | 70,128 |
| COMPILER (linker-generated labels) | 67,636 |
| STRUCTURE | 41,338 |
| FUNCTION | 30,517 |
| POINTER | 11,843 |
| LABEL | 4,992 |
| UNION | 176 |

</details>

##### Step 2: merge (`asap2.a2lmerge`, first part)
The A2L merge action starts with "ADX processing" (options in
`_neogen/neobuild/module/asap2/opt/a2lmerger_internal.opt`, switch `--enable_adc`). It reads:
- the ELF-derived ADX above;
- the **mapping ADX files** listed in `adlcal_mapadl.lst`: one from the RTE's A2L part
  generator (`ar_a2lgen_mapping.adx`, 463 name mappings) and two from the data stage;
- **16 extra ADX files** listed in `customer_adl.lst`: one address-offset file from the
  customer shared software (`NeoSwSCust/NeoSwSCust_Common`) and 15 generated into `_neoout` by the
  fault-management and diagnostic configuration;
- the list of core configuration exports, used to shift the addresses of affected elements.

It writes `_neogen/neobuild/module/asap2/<project>.adx`: 474 MB and **1,164,077** elements, of
which 221,357 carry a mapping label name next to their ELF label name, and 13 have the
category "unknown". The log line order shows the inputs: ADX, optimised labels, mapping
list, customer ignore list, customer ADX list, core list, then sorting and writing.

##### Who reads the final ADX
- The **A2L template** of the data stage holds a placeholder for every address, a call
  that looks a name up in the ADX. The merge fills them in ([note 03](03_a2l_parts_and_merge.md)).
- The **hex merge** gets the ADX as its project address file ([note 06](06_hex_merge_and_checksums.md)).
- The **hooks preparation** lists it among its inputs ([note 07](07_hooks_preparation.md)).
- The **resource analysis** after the build reads it for stack usage ([note 10](10_resource_model.md)).

> [!TIP]
> When an A2L object has no address, check the final ADX first: if the name is missing
> there, the problem is a mapping or a name, not the linker. The merge option
> "skip elements with missing address" means such objects silently disappear from the A2L.

#### 3. Worked Example
**One member, one bit.** A self-made structure `Demo_st` holds a `uint16` curve of
eight points at offset 0x0C and a status byte with a 3-bit field at bit position 2.

| Step | Source | Value |
|---|---|---|
| Root symbol address | symbol table | 0x6000_1000 |
| Member offset | DWARF member location | 0x0C |
| Member address | root + offset | 0x6000_100C |
| Array element size and count | DWARF array type | 2 bytes × 8 |
| Last element address | 0x6000_100C + 7 × 2 | 0x6000_101A |
| Bit field | DWARF bit position and width | bit 2, 3 bits, mask 0x1C |

An ADX entry for the curve would carry the root offset 0x0C, the element size and count;
the A2L `CHARACTERISTIC` gets the member address 0x6000_100C, and an A2L `BIT_MASK`
of 0x1C describes the bit field. If the A2L calls the curve `Demo_Curve_C` while the C
member is `Demo_st.curve`, a mapping entry links both names.

**Counts.** 1,164,077 − 1,081,344 = 82,733 is a *net* gain. The merge log shows both
directions: it first drops 219 root symbols (with all their sub-elements) that are not
unique, leaving 1,080,458 elements; the three mapping files bring it to 1,081,343; the
16 extra ADX files and the core list make up the rest.

#### 4. Elsewhere

| Toolchain | Address source | Tool |
|---|---|---|
| Reference package | ELF + DWARF to ADX, merged | address calculator + A2L merger |
| Vector | ELF/DWARF or map | ASAP2 Updater (to verify) |
| ETAS | ELF/DWARF or map | INCA address update from the linker output (to verify) |
| Open source | ELF/DWARF | `a2ltool` can update A2L addresses from an ELF (to verify); `pyelftools` for own scripts |

What every variant needs: the *absolute* ELF of the same build, debug information kept
in it (stripped ELFs lose members and bit fields), and a defined name mapping. A map
file gives symbol addresses but no member offsets.

**Related**
- [A2L parts and merge](03_a2l_parts_and_merge.md) (where the addresses are filled in) · [Hex merge and checksums](06_hex_merge_and_checksums.md)
- [Description Formats](../../04_Description-Formats/README.md) (A2L and ADX as formats) · [Compiler and Linker](../../06_Compiler-and-Linker/README.md)
- General: [XCP](../../../../03_Interfaces-and-Protocols/05_Automotive/06_XCP/README.md) · [AUTOSAR measurement and calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
