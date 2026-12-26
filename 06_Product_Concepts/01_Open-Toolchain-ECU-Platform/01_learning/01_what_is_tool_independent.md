---
id: open-toolchain-ecu-platform-n-01-what-is-tool-independent
title: What is tool independent
kind: concept
packages: [Rte, NeoOs, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "3.1.1, 5.1.2.1" }
    - { release: R19-11, document: SWS_OS, section: "7.1.1" }
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.1, 2.2" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/src_lists/_prj_c_compilegroup.lst" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/armemmap" }
status: reviewed
---

# Cornell Notes

## Topic: What is tool independent

### Cue Column
- Which three kinds of things survive a change of tool?
- Why does "standard format" not mean "no work"?
- Which parts are hard to replace, and why is one of them a legal question?
- How many C files would change their content if only the RTE generator changed?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  subgraph STAY["Stays"]
    A["Layers and interfaces"]
    B["Your source code"]
    C["Descriptions<br/>ARXML, A2L, hex"]
  end
  subgraph PORT["Ported by hand"]
    D["Linker script, section keywords"]
    E["Start-up, drivers, OS port"]
  end
  subgraph NEW["Made again by the new tool"]
    F["RTE, kernel and<br/>configuration code"]
  end
  C -->|"input"| F
  B -->|"compiled with"| D
  E -->|"uses symbols of"| D
  classDef app fill:#cfe8ff,color:#102a43
  classDef rte fill:#ffe4b3,color:#4a3000
  classDef mcal fill:#ffd6d6,color:#512321
  class A,B,C app
  class F rte
  class D,E mcal
```
*Three groups. A tool change is cheap where a standard description feeds a generator, and expensive where people wrote text for one tool.*

The notes on the [ECU software architecture](../../../05_Advanced-Topics/03_ECU-Software-Architecture/README.md)
describe a product that uses commercial tools at every step. This topic asks what remains when those
tools go away. The answer has three groups.

**It stays.** AUTOSAR standardises interfaces and descriptions, not tools. A component calls
`Rte_Read_<port>_<data>`, whoever generated the function (SWS_RTE 3.1.1). The OS core is based on OSEK OS
(SWS_OS 7.1.1), so tasks, resources and alarms mean the same in every conforming kernel. Configuration is
split into a parameter definition and a value file, both in XML (TPS_ECUConfiguration 2.2).

**It is ported.** A linker script, a section keyword, a start-up routine and a device driver are written
for one compiler or one chip. No standard format describes them completely.

**It is made again.** Generated code is not ported. The new generator reads the same description and
writes its own files. They will look different, and nobody should depend on how they look.

#### 2. In the Reference Package

The table goes through the chain. "Interface to keep" is what the new tool must respect.

| Job | Used here | Interface to keep | What is tied to the tool |
|---|---|---|---|
| Compile and link | Green Hills for Arm | C, the Arm procedure call standard, ELF | flags, section pragmas, linker files, prebuilt libraries |
| Operating system | ETAS RTA-OS | AUTOSAR OS services, OS part of the ARXML | port for core **and** compiler, vendor containers |
| RTE | ETAS RTA-RTE | `Rte_` and `SchM_` names, component ARXML | wrapper, option file, generated layout |
| Basic software configuration | Eclipse-based framework | parameter definitions and values | generators in Java, Xpand and Perl |
| Calibration data | commercial data tools | A2L, Intel HEX, XCP, MDF | templates, address files, checksum step |

##### Standard format, vendor content

A standard file can still hold content that only one tool understands, because the same XML elements describe
standard and vendor-specific parameters (TPS_ECUConfiguration 2.1). The OS configuration of the package is an
AUTOSAR value file. It also names the port of the kernel in a vendor container ([Target port layer](../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/06_target_port_layer.md)).
Another kernel can read the tasks and ignore that container, but then someone must supply the same information
in the new tool's way. The same happens with vendor-specific parameters of every module.

##### Object code is less portable than source code

AUTOSAR defines two operating modes for RTE generators. In *compatibility mode*, a component delivered as
object code works with the RTE of another vendor. In the optional *vendor mode*, the generators of two
vendors are unlikely to fit together. In both modes, component and RTE must be built with the same
compiler and compatible options (SWS_RTE 5.1.2.1). So a prebuilt library ties you to a compiler even if
its interface is standard.

##### What is hard to replace

| Hard part | Why |
|---|---|
| Microcontroller drivers (MCAL) | They follow the chip's register map. The chip vendor usually supplies them for a few compilers only. |
| The integrated basic software | Hundreds of configured modules. Open stacks exist, but cover fewer modules or use their own API ([note 05](05_bsw_configuration_alternatives.md)). |
| Evidence for safety | A certificate belongs to one product version with its manual. It does not move to another tool. See the next table. |
| The right to use the standard | The AUTOSAR documents are published for information. Their disclaimer says that commercial exploitation needs a licence. A learning project is not a product: ask before it becomes one. |

##### What open tools cannot replace today

State on 2026-12-22. No complete open RTE generator, no open MCAL for a Cortex-R52 chip, and no open kernel or
stack with a certificate for this use was found. A platform from open parts is therefore a learning project or a
prototype. A project with a safety goal under ISO 26262 would still need:

| Needed | Typical source |
|---|---|
| Confidence in each tool whose error could reach the product unnoticed | Qualification kit of a supplier, or an own qualification |
| Software parts developed or qualified for the target ASIL (OS, drivers, libraries) | Products with a safety manual, or own evidence |
| Drivers with the chip vendor's safety documents | Chip vendor |
| Hazard analysis, safety concept, verification and assessment | The project itself. No tool supplies them |

#### 3. Worked Example

![Five tools are replaced one after the other while the interface above each of them stays](assets/01_what_is_tool_independent-stays-and-replaced.svg)
*Animated: one tool changes at a time. As a still picture: the upper row is what a new tool must respect, the lower row is what it replaces.*

**Only the RTE generator changes. How much source text changes?**

1. The project compile list has 6,551 C files. The RTE generator wrote 99 of them, together with 2,685
   headers.
2. Files made again: 99 + 2,685 = **2,784**.
3. C files that keep their content: 6,551 − 99 = **6,452**, or 98.5 %.
4. 382 C files include an `Rte_…` header directly (text search, upper and lower case). 99 of them are the
   generator's own files, so
   382 − 99 = **283** others use the RTE by name. They must compile against the new headers without an edit.

Those 283 files are the real test of "standard interface". Each error there shows a place where the code
used something that only the old generator provided. (The count sees direct includes only.)

Now change the compiler instead. Every object must be built again, and the memory-mapping headers that hold a
compiler pragma must be generated in another form ([note 02](02_compiler_and_linker_port.md)). The C text mostly
stays, but far more of the build is touched. The order of work follows from this: change **one** tool at a time,
and keep the rest as the reference.

#### 4. Elsewhere

| Approach | What stays | What you give up |
|---|---|---|
| Another commercial AUTOSAR stack | component code, ARXML, methodology | vendor modules, templates, special build steps |
| Open AUTOSAR-like parts (Trampoline as kernel, an own RTE) | component code, a subset of ARXML | completeness, support, certificates |
| Another architecture (Zephyr, Eclipse OpenBSW) | the algorithms and the CAN database | `Rte_` calls, module interfaces |

The third row is a real option. If nothing you own is written for AUTOSAR, its interfaces save you no
work. States, licences and links of all tools are in [03_resources/links.md](../03_resources/links.md).

**Related**
- [02 · Compiler and linker port](02_compiler_and_linker_port.md)
- [07 · Minimal skeleton](07_minimal_skeleton.md)
- [Standardized and abstract interfaces](../../../02_Software/19_AUTOSAR/01_Layered-Architecture/01_learning/03_standardized_vs_abstract_interfaces.md)
- [Tool inventory of the reference package](../../../05_Advanced-Topics/03_ECU-Software-Architecture/16_Tool-Inventory/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
