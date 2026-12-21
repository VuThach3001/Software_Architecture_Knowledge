---
id: ecu-post-build-n-04-a2l-extension
title: A2L extension
kind: flow
packages: [NeoTOOLCONF, configuration_output, generated_intermediates, binaries, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.9, 3.6.1.29" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/asap2" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake/swbuild_config.xml" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake" }
    - { package: configuration_output, path: "_neoout" }
    - { package: binaries, path: "_bin/neobuild" }
    - { package: logs, path: "_neolog/neobuild/module/asap2" }
status: reviewed
---

# Cornell Notes

## Topic: A2L extension

### Cue Column
- Why edit a generated A2L by script, inside the build, instead of by hand?
- What do the two extension runs `asap2.a2lext1` and `asap2.a2lext2` do, and which file does each write?
- Which two system constants are added, and who reads them?
- How many objects are deleted, from which lists, and why might they be hidden?
- What are the 101 new `FUNCTION` groups?
- How do the block counts prove what each run did?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    M[("merged A2L")] --> E1["Run 1: add"]
    C1["command file<br/>add system constants"] --> E1
    E1 --> I[("internal A2L")]
    I --> E2["Run 2: delete and group"]
    C2["command file<br/>delete lists, add functions"] --> E2
    L1["deletion lists<br/>project + generated"] --> E2
    E2 --> N[("A2L without hooks")]
```
*An extender applies command files to an A2L object model and writes a new file; each run is repeatable and leaves its input untouched.*

A merged A2L is complete but not yet what the calibration engineer should get. Three
kinds of edits are typical:
- **Add** project facts that no generator knows, e.g. system constants that configure the
  calibration tool.
- **Remove** objects that must not be visible or writable for this delivery: internal
  tuning values, test switches, objects owned by another party.
- **Group** objects into `FUNCTION` blocks, so the tool shows a tree (per package or per
  function) instead of 100,000 flat names.

Doing this by hand breaks with every build. The robust way is a small set of command
files under version control and a tool that applies them to the A2L's object model in
every build. AUTOSAR's calibration overview (TR_Methodology 2.9) expects calibration
artefacts to be regenerated before the final build; the extension step is where the
project's own rules are applied to them.

#### 2. In the Reference Package

```mermaid
flowchart LR
    MER[("_merged.a2l<br/>118,262 CHAR")] --> X1["asap2.a2lext1, 18 s<br/>+2 SYSTEM_CONSTANT"]
    X1 --> INT[("_bin/neobuild/&lt;project&gt;_internal.a2l<br/>118,262 CHAR · 78,964 MEAS · 3,068 FUNC")]
    INT --> X2["asap2.a2lext2, 20 s<br/>104 commands"]
    X2 --> NOE[("_bin/neobuild/&lt;project&gt;_no_ehooks.a2l<br/>113,534 CHAR · 78,944 MEAS · 3,169 FUNC")]
    INT --> CDP["calibration check (note 05)"]
    NOE --> EH["hooks preparation (note 07)"]
```
*Two runs of one A2L extender. The internal A2L feeds the calibration check; the A2L without hooks feeds the hooks preparation.*

Both runs use the same A2L extender (a vendor tool, version 2.25 in this build), called
with an ini file that names a command file; every command file is generated into
`_neogen/neobuild/module/asap2` from the build switches in `NeoTOOLCONF/NeoMake/swbuild_config.xml`.

##### Run 1: `asap2.a2lext1` (18 s)
- Ini `a2lextd_ini_add.xml`, commands `a2lextd_main_add.xml`, which includes
  `a2lextd_add_const.xml`: three commands in total.
- Reads `_neogen/neobuild/module/asap2/<project>_merged.a2l`, builds the object model (with a few
  warnings about measurements whose model is not found), and adds two
  `SYSTEM_CONSTANT`s: **"external hex file post treatment name"** and **"… parameter"**.
  Their values name a hex post-treatment module and its start-block parameter; the keys
  and values come from the build switches `INCA_ASAP2_SYSCONST1_KEY/VAL` and
  `…2_KEY/VAL`.
- Writes `_bin/neobuild/<project>_internal.a2l` (93.7 MB) and a list of labels without a long
  name, `_neolog/neobuild/module/asap2/miss_long_names.txt` (2.4 MB).

The two constants are meant for the calibration tool (the switch names point at ETAS
INCA). The first names a post-treatment library of the hex tool, the second a block
start address (`BLK_START=`), which is also the start of the first linked block of the
hex merge ([note 06](06_hex_merge_and_checksums.md)). The likely purpose: when an
engineer saves a calibrated hex, the tool runs that library so that the block checksums
written by the hex merge are re-computed; the inputs do not show the tool side
(to verify).

##### Run 2: `asap2.a2lext2` (20 s)
- Ini `a2lextd_ini_del.xml`, commands `a2lextd_main_del.xml` (101 KB): **104 commands**.
- Three delete commands, each reading a list file:

| List | Where | Names (lines) | Deleted |
|---|---|---|---|
| Characteristics, project list | `NeoTOOLCONF/NeoMake/…_cal_del_characteristics.txt` | 6 (52) | 6 `CHARACTERISTIC` |
| Characteristics, generated | `_neoout/dsm_auto_cal_del_characteristics.txt` | 4,722 (4,730) | 4,722 `CHARACTERISTIC` |
| Measurements, project list | `NeoTOOLCONF/NeoMake/…_cal_del_measurements.txt` | 20 (21) | 20 `MEASUREMENT` |

The other lines are comment headers, so every listed name was found and deleted.

- **101 add-function commands**: 100 add one `FUNCTION` per package, named after the
  package (`NeoOs`, `NeoCanStack`, `NeoOxiCat`, `NeoFieDataMngt`, …), with a long name, a version
  and the package's existing functions as sub-functions; the 101st, `Unknown_BC`,
  collects functions without a package. The calibration tool can then show the
  functions as a tree by package.
- Writes `_bin/neobuild/<project>_no_ehooks.a2l` (91.8 MB).

The generated deletion list is written by the fault-management (`dsm`) scripts from the
module definition files; its header says it lists labels to be removed from the external
A2L. Its 4,722 names are pairs: for each of 2,361 diagnostic fault checks, one
`NeoDINH_FId.…` and one `NeoDINH_Lim.…` parameter of the fault inhibition. The lists do not
say why these are hidden.

> [!NOTE]
> `_internal.a2l` keeps the deleted objects. It is the file the build's own checks use
> (the calibration check reads it), while the customer-facing A2L is derived from
> `_no_ehooks.a2l`.

#### 3. Worked Example
**Prove each run from the block counts** (counted with a text search for `/begin <block>`):

| Block | `_internal.a2l` | `_no_ehooks.a2l` | Difference | Explained by |
|---|---|---|---|---|
| `CHARACTERISTIC` | 118,262 | 113,534 | −4,728 | 6 + 4,722 deleted |
| `MEASUREMENT` | 78,964 | 78,944 | −20 | 20 deleted |
| `FUNCTION` | 3,068 | 3,169 | +101 | 100 package groups + `Unknown_BC` |
| `SYSTEM_CONSTANT` | +2 vs. merged | same | 0 | added in run 1 |

Run 2 has 104 commands = 3 delete commands + 101 add-function commands. Every number of
the log adds up, which is a quick way to check that a change in a list really reached the
deliverable.

#### 4. Elsewhere

| Edit | Reference package | Alternatives |
|---|---|---|
| Add constants, groups | A2L extender command files | ASAP2 editor scripting (ETAS, Vector), `a2ltool` options (to verify), Python with an A2L parser such as `pya2l` |
| Hide objects | deletion lists | Mark `READ_ONLY` instead of deleting; separate A2L per audience |
| Where it runs | build action after the merge | a post-build script, or the merger's own rules |

Deleting is the strongest form of hiding: the object is gone from the tool. A softer
option is to keep it and mark it `READ_ONLY`, so it can still be measured. The rule that
counts everywhere: edits live in versioned command files and run in every build.

**Related**
- [A2L parts and merge](03_a2l_parts_and_merge.md) · [Calibration data patching](05_calibration_data_patching.md) · [Hooks preparation](07_hooks_preparation.md)
- [Fault Management](../../11_Basic-Software/09_Fault-Management/README.md) (where the generated deletion list comes from) · [Description Formats](../../04_Description-Formats/README.md)
- General: [AUTOSAR measurement and calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
