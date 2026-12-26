---
id: ecu-integration-recipes-n-03-add-a-bsw-module-configuration
title: Add a BSW module configuration
kind: recipe
packages: [Mem, NeoConf, configuration_output, logs]
sources:
  spec:
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.3.2, 2.4.2" }
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.4, 7.1.11" }
    - { release: R19-11, document: TPS_BSWModuleDescriptionTemplate, section: "6.2.5, 6.7.2" }
  code:
    - { package: Mem, path: "Mem/MemIf" }
    - { package: NeoConf, path: "NeoConf/Mem/MemIf" }
    - { package: configuration_output, path: "_neoout/MemIf_Cfg.h" }
    - { package: configuration_output, path: "_neoout/MemIf_Report.txt" }
    - { package: configuration_output, path: "_neoout/MemIf_EcucValuesPro.arxml" }
    - { package: logs, path: "_neolog/neofw/project.log" }
status: reviewed
---

# Cornell Notes

## Topic: Add a BSW module configuration

### Cue Column
- Which files belong to the module and which belong to the project?
- Why does the values file of a module also contain a small RTE part?
- What does a template with the ending `_tpl` want from me?
- How do I prove that the generator used my value?
- Who calls the main function of the new module?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  D["Definition<br/>which parameters exist"] --> G["Generator action"]
  V["Project values<br/>which value they have"] --> G
  G --> H["Cfg.h or Cfg.c"]
  G --> B["Module description<br/>for the RTE"]
  G --> R["Report"]
  H --> O["Module object"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  class D,G svc
  class V,H,B,R,O ecu
```
*The module brings the questions, the project brings the answers, and the generator turns both into code.*

AUTOSAR separates the **definition** of parameters from their **values** (TPS_ECUConfiguration 2.3 and 2.4).
The module supplier writes the first, the project writes the second. Beside this, each module has a
description (BSWMD) with its main functions and exclusive areas, so that the RTE can call and protect them.

The general topic is [ECU Configuration](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/README.md).

#### 2. In the Reference Package

The recipe follows `MemIf`, because it is the smallest complete example: few parameters, one main function and one
generated header. The code is in `Mem/MemIf`, the project part in `NeoConf/Mem/MemIf`.

##### What you need first

- The module folder with code, parameter definition and build action manifest. If the manifest is
  missing, the module has no generator, and this recipe does not fit.
- The modules that it depends on, and their names in the configuration.
- The task for its main function, if it has one.

##### The steps

`FanIo` is an invented module in an invented package `NeoDemo`.

| # | File | Change | Check |
|---|---|---|---|
| 1 | `NeoDemo/FanIo/` | Add the module: C files, `_EcucParamDef_confrules.arxml`, `_NEOBAM.arxml`, generator code with its templates, metadata file. Register the files in the component list ([note 01](01_add_an_application_component.md)) | The actions of the module appear in `_neolog/neofw/project.log` |
| 2 | `NeoConf/NeoDemo/FanIo/FanIo_EcucValues.arxml` | Create the module configuration and set the parameters | `_neoout/FanIo_Report.txt` shows your value |
| 3 | Same file | Add the small RTE configuration for the module instance | `SchM_FanIo.h` is generated |
| 4 | `NeoConf/NeoDemo/FanIo/FanIo_Cfg_SchM.h` | Copy the template `_h_tpl`, choose the lock for each exclusive area, and complete it | The module compiles |
| 5 | `neo_osarschedextn_schedcfg.neosched` | Add the line `Event FanIo :: <event name>` to a task block | The task body calls the main function |
| 6 | Startup configuration | Add the init call at the right place | The init list contains the module before its first user |
| 7 | – | Build | Action finished, header generated, object in the map file |

**Step 2 and step 3 share a file.** The values file of `MemIf` holds two module configurations. One is for
`MemIf`. The other is for the `Rte` and has only one container. It points to the implementation in the
module description. With it, the RTE generator knows that the module exists. The project adds its part to
the RTE configuration from many files, and no central file has to list all modules.

**Step 4 needs a decision.** The generator cannot know how your project protects data between tasks and
cores. So the module delivers a template, and the project must complete it. Read
each exclusive area, ask who can interrupt whom, and fill in the matching lock.

**Step 6** depends on the module, and the example does not show it alone. See
[Init lists of the state manager](../../08_Startup-and-Shutdown/01_learning/07_state_manager_init_lists.md).

##### What is generated

| Output in `_neoout` | Reader | Content |
|---|---|---|
| `MemIf_Cfg.h` | Compiler | The values as macros |
| `MemIf_Cfg_BSWMD.arxml` | RTE generator | The generated part of the module description |
| `MemIf_EcucValuesPro.arxml` | Tools and you | All values after merging, forwarding and defaults |
| `MemIf_Report.txt` | You | Each parameter with value and description |

The RTE step adds `SchM_MemIf.h` and `SchM_MemIf_Type.h`. A separate step for the memory mapping writes `MemIf_MemMap.h`.

##### Verify from the end

1. Search the module in `project.log`. Each action has a start line and an end line.
2. Read the **report**, not your own values file. Your file shows what you wrote. The report shows what the
   generator used. Another module can forward a value into yours, and a default fills each gap.
3. Compare with `_EcucValuesPro.arxml` if the report has no line for the parameter.
4. Look for the main function in the task body, as in [note 01](01_add_an_application_component.md).

##### What to check

| Check | Why | Where |
|---|---|---|
| The values file contains the RTE part of step 3 | The scheduler header is generated from it | `SchM_<module>.h` in the RTE output |
| Somebody has reviewed the completed template | The locks depend on your tasks and cores | Review of `<module>_Cfg_SchM.h` |
| Nobody edits a file in `_neoout` | The next build writes it again | Change the values file, even for a quick test |

#### 3. Worked Example

The module `FanIo` reads the fan speed from an input. All names and numbers are invented.

**Values.** The project sets two parameters and leaves the third one empty.

| Parameter | In the values file | In the report |
|---|---|---|
| `FanIoMainFunctionPeriod` | 0.01 s | 0.01 s |
| `FanIoPulsesPerTurn` | 2 | 2 |
| `FanIoTimeoutCycles` | – | 20 |

The third line is a default from the definition. The engineer calculates what it means: 20 cycles × 10 ms =
**200 ms** without a pulse until the module reports "fan stands still".

At 600 turns per minute the fan makes 10 turns per second. With 2 pulses per turn, this gives 20 pulses per
second, one every 50 ms. The default fits.

**Task.** The engineer adds the event to a 20 ms task by mistake. The period in the values still says 10 ms, but this is only
the number that the module calculates with. The time-out is now 20 × 20 ms = 400 ms. The report shows the parameter, and the
task body shows the call. Only the comparison of both shows the difference.

So check two things after step 5: *that* the main function is called, and *where*.

#### 4. Elsewhere

| Question | Reference package | Configuration tool with a user interface | Zephyr |
|---|---|---|---|
| Where are the definitions? | ARXML in the module folder | Same format, loaded into the tool | `Kconfig` file |
| Where are the values? | One ARXML file per module, or several | One project database or ARXML | `prj.conf` |
| Who checks them? | Validator actions in the build | The tool while you type | The configuration step |
| Final values | Report and processed model | View in the tool | `.config` |

A tool with a user interface shows a wrong value at once. Files are easier to review and to merge.

**Related**
- [Project values per module](../../03_Configuration-Process/01_learning/02_project_values_per_module.md) · [Build action manifests](../../03_Configuration-Process/01_learning/03_build_action_manifests.md) · [Generated configuration code and reports](../../03_Configuration-Process/01_learning/08_generated_configuration_code_and_reports.md)
- [BSW scheduler headers](../../10_RTE-and-Legacy-Processes/01_learning/12_bsw_scheduler_headers.md) · [Anatomy of a BSW module](../../01_Architecture-Overview/01_learning/06_anatomy_of_a_bsw_module.md)
- Next: [Add a CAN signal](04_add_a_can_signal.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
