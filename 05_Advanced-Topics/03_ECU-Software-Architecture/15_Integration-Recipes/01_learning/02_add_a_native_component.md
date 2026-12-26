---
id: ecu-integration-recipes-n-02-add-a-native-component
title: Add a native component
kind: recipe
packages: [NeoConf, generated_intermediates, root_files]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "3.3, 3.3.3, 7.2" }
    - { release: R19-11, document: SWS_RTE, section: "3.1.1, 4.2.2.6, 5.2.7" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoConfAr/NeoSysC_Ladp" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_toplvlcomposition_swcd.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_flatview_swcd.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_extr.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_sys_extr.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/neortecfggen/NeoRteCfgGen_Rte_EcucValues.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Add a native component

### Cue Column
- What is the difference between a component type and a prototype?
- In which five project files must the new component appear?
- How does its event get into a task?
- What happens when a port has no connector?
- Which generated line proves that the component runs?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  T["Type<br/>ports, runnable, event"] --> P["Prototype<br/>one instance in the composition"]
  P --> C["Connectors<br/>port to port"]
  P --> E["ECU view<br/>flat view, flat map, extract"]
  E --> M["Event to task mapping"]
  M --> R["Call in the task body"]
  classDef app fill:#cfe8ff,color:#17324d
  classDef rte fill:#ffe4b3,color:#4d3410
  class T,P,C app
  class E,M,R rte
```
*Each arrow is a separate decision, and each one needs its own entry.*

A **native component** is an AUTOSAR software component. An XML file describes its **type**: ports, runnables and
events. A **prototype** is one instance of this type inside a composition, and **connectors** join its ports
with other prototypes (TPS_SoftwareComponentTemplate 3.3). From the type alone, the RTE generator can write
the header for the developer (SWS_RTE 3.1.1). The component can therefore compile long before it is part of
an ECU.

More: [Compositions and connectors](../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/01_learning/08_compositions_and_connectors.md).

#### 2. In the Reference Package

The recipe follows `NeoConf/NeoConfAr/NeoSysC_Ladp`. This is a small adapter: it reads legacy messages
and provides them on AUTOSAR ports. It has four files, two data ports, one trigger port and one runnable.
[Native component or legacy process](../../10_RTE-and-Legacy-Processes/01_learning/10_native_component_vs_legacy_process.md)
compares the two worlds.

##### What you need first

- The interface and data type of the partner port. Reusing them is the simplest way. With an own interface, as in the
  example, check that both sides are compatible.
- The event that starts the runnable, and the task that shall run it.
- A free prototype name. The package uses the prefix `CPT_`.

##### The steps

| # | File | Change | Check |
|---|---|---|---|
| 1 | `fandemoar.arxml` | Describe the type: ports, runnable, event, data access, and the implementation | The file is in `autosar_files_all.lst` |
| 2 | `fandemoar.c` | Include `Rte_FanDemoAr.h` and write the runnable. Put the code between the memory section markers | `Rte_FanDemoAr.h` exists and has the access you need |
| 3 | `fandemoar_EOC.arxml` | Optional: document which event must come before which | Compare it with the order of the lines in the schedule file |
| 4 | `config_toplvlcomposition_swcd.arxml` | Add the prototype and one connector per port | Each port has a connector, and `build.log` does not list your port as "not connected" |
| 5 | `config_ecu_flatview_swcd.arxml` | Add the same prototype and connectors to the flat view | The connector has both ends |
| 6 | `config_ecu_flatmap.arxml`, `config_ecu_extr.arxml`, `config_sys_extr.arxml` | Flat map: add the instance entries. Both extracts: add the mapping to the ECU and to the implementation | The prototype path is the same in all files |
| 7 | `neo_osarschedextn_schedcfg.neosched` | Add the line `Event CPT_FanDemoAr :: <event name>` to the task block | A mapping with your event in the generated RTE values |
| 8 | – | Build | The task body calls the runnable |

Steps 4 to 6 all happen in `NeoConf/__CONFIG`. A settings file for automatic connections and a connection
table are in the same folder. So an authoring tool probably writes these files, and you should
change them with this tool and not by hand (to verify). The diff should still show the five files.

**Step 7** surprises people who know other AUTOSAR projects. There, you map the event in the RTE
configuration. Here you write it into the same schedule file as the legacy processes, with the
word `Event`. The configuration step of the RTE then creates the mapping: position in the task, offset and task. The order
that runs is the order of the lines in this file.

If the component exchanges data with the legacy world, as the example does, it needs one more
file. A small data description `_neoparvar.xml` names the messages that it reads, as in
[note 01](01_add_an_application_component.md).

##### What is generated

| Output | Content |
|---|---|
| `Rte_<type>.h`, `Rte_<type>_Type.h` | Access functions and types for the C code |
| `NeoRteCfgGen_Rte_EcucValues.arxml` | One entry per instance, with the event-to-task mapping |
| `NeoRteCfgGen_EcucPartition_EcucValues.arxml` | The partition, and therefore the core, of the instance |
| `Rte.c` | The data of the RTE, for example the buffers of each task for implicit access |
| `<task>.c` | The call, between a start hook and a return hook |

##### Verify from the end

1. **Task body.** Search the runnable in the generated task file. The call stands between a start hook and a return
   hook. Comments mark the begin and the end of each component instance.
2. **Connection.** Find the connector in the composition and check both ends. Then compare the generated headers of
   sender and receiver. If the write macro and the read macro use the same buffer or variable, the path is closed.
   The sender's buffer alone is no proof, because it belongs to the task.

> [!NOTE]
> The build log contains the information that a prototype is "not configured in the input files". It appears
> for the example too, and it says that the tool creates the entry itself.

##### What to check

| Check | Why | Where |
|---|---|---|
| Each port has a connector | Otherwise the receiver keeps its start value | Composition and flat view. The flat map marks open ports with a name that starts with `Unconnected_` |
| The event is in the schedule file with the right spelling | The mapping is created from this line | Event-to-task mapping, and the table "undefined AUTOSAR events" in the schedule report |
| All five files use the same path | They describe the same instance | Search the prototype name |

The standard also defines the behaviour of an unconnected port. A call behaves as if the port were connected but the other
side did nothing (SWS_RTE 5.2.7). Some ports are open on purpose, so search for the name of your own port.

#### 3. Worked Example

`FanDemoAr` offers the fan duty of `FanDemo` on a port. All names and numbers are invented.

| Item | Value |
|---|---|
| Type and prototype | `FanDemoAr`, `CPT_FanDemoAr` |
| Provided port | `PP_FanDuty` with the element `rDuty`, 0.5 % per bit |
| Runnable | `RE_FanDemoAr_Step` with a data write access |
| Event | `TE_FanDemoAr_100ms` |

```c
void RE_FanDemoAr_Step(void)     /* invented example */
{
    Rte_IWrite_RE_FanDemoAr_Step_PP_FanDuty_rDuty((uint8)(FanDemo_rDuty * 2u));
}
```

A duty of 30 % becomes the raw value 30 / 0.5 = 60.

The display component shows 0 % in the first test. The search goes backwards:

1. **Is the runnable called?** Yes, the 100 ms task file contains it.
2. **Is the value written?** Yes, the debugger shows 60 in the buffer in `Rte.c`.
3. **Is the port connected?** No, the composition has the prototype but no connector for `PP_FanDuty`.

After step 4 is complete, the display shows 30 %. Three questions, three files: each answer makes the remaining path
shorter.

#### 4. Elsewhere

Other AUTOSAR projects often do the same job in one graphical tool, which also writes the extract and the flat view.

| Task | Reference package | Usual AUTOSAR project |
|---|---|---|
| Map an event to a task | Line in the common schedule file | Table in the RTE configuration |
| Order inside the task | Order of the lines | Position number |
| See everything in one task | Schedule file, also with legacy processes | RTE configuration, only AUTOSAR parts |

**Related**
- [Top-level composition and flat view](../../10_RTE-and-Legacy-Processes/01_learning/02_top_level_composition_and_flat_view.md) · [ECU extract and flat map](../../10_RTE-and-Legacy-Processes/01_learning/03_ecu_extract_and_flat_map.md)
- [RTE configuration generation](../../05_Code-Generation/01_learning/01_rte_configuration_generation.md)
- Next: [Add a BSW module configuration](03_add_a_bsw_module_configuration.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
