---
id: open-toolchain-ecu-platform-n-05-bsw-configuration-alternatives
title: BSW configuration alternatives
kind: concept
packages: [Mem, NeoComServices, NeoConf, build_framework_state]
sources:
  spec:
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.1, 2.2, 2.3.9" }
    - { release: R19-11, document: TR_Methodology, section: "2.7.4, 2.7.7" }
  code:
    - { package: Mem, path: "Mem/NvM/NvM_EcucParamDef_confrules.arxml" }
    - { package: Mem, path: "Mem/NvM/nvm/codegen/NvMCodeGen.java" }
    - { package: NeoComServices, path: "NeoComServices/Com" }
    - { package: build_framework_state, path: ".buildframework/default/actionLogging" }
status: reviewed
---

# Cornell Notes

## Topic: BSW configuration alternatives

### Cue Column
- Which four parts does every configuration tool have, whatever its name?
- When is ARXML worth its weight, and when is a small text format better?
- Which rules can a schema check, and which need program code?
- What does a build system already do that a configuration framework does too?
- How do you find two overlapping signals with one AND operation?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  S["Schema<br/>what may be set"] --> K["Checks"]
  V["Values<br/>what is set"] --> K
  K -->|"all rules hold"| T["Templates"]
  K -->|"a rule fails"| E["Message, no output"]
  T --> C["_Cfg.h and _Cfg.c"]
  classDef svc fill:#e6d9ff,color:#302448
  class S,V,K,T,C svc
```
*Schema, values, checks, templates. A tool may hide these parts behind an editor, but all four are there.*

Basic software modules are written once and configured for each ECU. AUTOSAR separates the **parameter
definition**, which says what may be set, from the **values**, which say what is set. Both are XML files
(TPS_ECUConfiguration 2.2), so an editor of one vendor can work with the module of another, even for
vendor-specific parameters (2.1). Validation conditions can be written into the definition (2.3.9). The
generator itself is not standardised: the methodology only expects it to read the values, check them and write
code (TR_Methodology 2.7.7).

This leaves room for free tools. The first decision is the format of the values:

| | ARXML | Own small format (TOML, YAML, JSON) | Kconfig |
|---|---|---|---|
| Good for | Exchange with suppliers and commercial tools | One team, few modules | Switches and limits with dependencies |
| Weak at | Reading, reviewing and merging by hand | No standard names, own schema | Lists of objects, such as 80 memory blocks |
| Free tools | `autosar-data` (read, change, validate, write), `autosar` (create) | Python and Jinja2 | Zephyr uses it and gets a header `autoconf.h` |

> [!TIP]
> You can use both. Keep small text files as the source, and export ARXML only where a partner needs it. The
> other direction works as well: read a supplier's ARXML and take the few values you need.

#### 2. In the Reference Package

The package uses an Eclipse-based framework with generators from three technology generations: Java with
FreeMarker, openArchitectureWare, and Perl. One recorded run logged 752 actions in about 48 minutes ([Action phases](../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/04_action_phases_register_to_generate.md)).

| What the framework does | Free counterpart |
|---|---|
| Parameter definition per module | JSON Schema, or a Python class with types |
| Typed access from generator code | The same Python class |
| Validate actions | Python functions that return a list of messages |
| Templates, such as the 24 of NvM | Jinja2 templates |
| Order of actions from the data they read and write | Dependencies in CMake (`add_custom_command`) or SCons |
| Forward actions: one module writes values for another | A step that fills derived values before the checks |

##### The last row is the hard one

In a real stack, modules configure each other. A module that needs a memory block, for example, can add that
block to the configuration of the memory module. AUTOSAR leaves the order of these steps open
(TR_Methodology 2.7.4). In the package, all actions read and write one shared model, and the framework
sorts them by the elements they declare to read and write.

A build system sorts by *files*. If two steps change one file, it cannot help you. The simple rule for an
own tool chain is: **a step never changes its input**. It writes a new file with the derived values, and the
next step reads both. Then the order follows from the file names, and each step can be repeated alone.

##### Do you also need the modules?

A configuration tool is of no use without modules to configure. Three sources are open:

| Source | What you get | Watch out for |
|---|---|---|
| Own small modules | Exactly what you need | All testing is yours |
| AS (`autoas/as`) | Modules after AUTOSAR 4.4, such as Com, PduR, CanIf, Dcm and NvM, with JSON configuration | One copyright holder. GPL-3.0, or a commercial licence for commercial use |
| Eclipse OpenBSW | CAN, diagnostics, storage and lifecycle in C++ under Apache-2.0 | Own API, not the AUTOSAR one. Named targets are POSIX and a few microcontrollers |

The commercial route is a stack with its own configuration tool, for example Vector's DaVinci Configurator
Classic. It configures, validates and generates basic software and RTE. Its generators belong to its modules,
so you change both or none.

#### 3. Worked Example

**One frame, three signals, one check.** The file `cfg/signals.toml` in the skeleton describes a received
frame. All values are invented:

```toml
[[signal]]
name = "GearAct"
start = 16
length = 4
```

`SpeedRaw` uses bits 0 to 15, `GearAct` 16 to 19, and `BrakeOn` bit 20. The script `gen_signals.py` builds one
mask per signal, `((1 << length) − 1) << start`, and keeps the OR of all masks:

| Signal | Mask | Bits |
|---|---|---|
| `SpeedRaw` | `0x00FFFF` | 16 |
| `GearAct` | `0x0F0000` | 4 |
| `BrakeOn` | `0x100000` | 1 |
| Used | `0x1FFFFF` | **21** of 64 |

**Decode by hand.** The bytes `E8 03 15` give, with the lowest byte first, `0x1503E8`. Speed is
`0x03E8` = 1000, or 100.0 km/h at 0.1 km/h per bit. The third byte `0x15` holds gear 5 in its lower four bits
and brake 1 in bit 4.

**Break it on purpose.** Set `start = 14` for `GearAct`. Its mask is `0xF << 14` = `0x3C000`. The AND with the
mask of `SpeedRaw` gives `0xC000`, so bits 14 and 15 are used twice. The script stops with
`GearAct: overlap, mask 0xC000` and writes no header. A schema cannot find this mistake: each value is legal
alone, and only the combination is wrong.

#### 4. Elsewhere

For CAN you do not have to write this generator. `cantools` reads DBC and ARXML files and writes C code with
pack, unpack, encode and decode functions, also for the messages of one node only. It knows signals and
frames. It does not know timing, routing or gateways, which are the work of Com and PduR.

Versions and licences are in [03_resources/links.md](../03_resources/links.md).

**Related**
- [04 · RTE alternatives](04_rte_alternatives.md)
- [Parameter definition and values](../../../02_Software/19_AUTOSAR/06_ECU-Configuration/01_learning/01_parameter_definition_and_values.md)
- [Generators and templates](../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/06_generators_and_templates.md)
- [Forwarding values between modules](../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/05_forwarding_values_between_modules.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
