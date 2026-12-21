---
id: ecu-rte-and-legacy-processes-n-10-native-component-vs-legacy-process
title: Native component vs legacy process
kind: concept
packages: [NeoESC, NeoAirMod, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: EXP_VFB, section: "3.8.2" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "7.2, 7.3, 7.5.1.3" }
    - { release: R19-11, document: SWS_RTE, section: "5.3.3, 5.3.6" }
  code:
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml" }
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_EOC.arxml" }
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack.c" }
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_inf.h" }
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_Mon" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Component_SWCD.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/neortecfggen/NeoRteCfgGen_Rte_EcucValues.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_neoesc_stack.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_NeoEGRClgLP_Mon.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/neomsgcp/neoegrclglp_msg.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C1_Q1_Ini.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C1_Q1_IniEnd.c" }
status: draft
---

# Cornell Notes

## Topic: Native component vs legacy process

### Cue Column
- Why can both integration styles produce an application header?
- Where does each component describe its data dependencies?
- Why could a breakpoint in one initialization task miss the other component?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  subgraph N["Native component"]
    A["Component SWCD"] --> B["Ports and runnable accesses"]
    B --> C["Component API header"]
    U["Component implementation"] -->|via interface header| C
  end
  subgraph L["Legacy process"]
    D["Schedule"] --> E["Generated wrapper SWCD"]
    E --> F["Component API header"]
    V["Process implementation"] -->|via interface header| M["Message header"]
  end
  B --> G["Event mappings"]
  E --> G
  G --> H["Generated task bodies"]
  classDef app fill:#cfe8ff
  classDef rte fill:#ffe4b3
  class A,U,V,M app
  class C,F,G,H rte
```
*Both paths produce component headers. Follow the include chain from the implementation to see which interface the application actually uses.*

Two generated headers sit side by side. One belongs to an application built around an AUTOSAR software
component. The other belongs to a collection of older process functions. Both have a component type,
runnable entities and events by the time the RTE generator sees them. How can you tell which input to
change when a signal is missing?

Here, **native** describes a component that supplies its own AUTOSAR software component description
(SWCD) and uses the resulting component API. **Legacy** describes a process whose scheduling information
enters the RTE through a generated wrapper. These are local descriptions of how the software is
integrated. Both examples use the runnable concept from the Virtual Functional Bus.

Look for two independent kinds of evidence. First establish where the model came from. Then trace the
data access from application C. An application header is associated with a component type. Its existence
alone says little about how a particular function reads its inputs.

#### 2. In the Reference Package

##### Compare the model inputs

Start with `NeoESC/NeoESC_Stack`. The supplied `neoesc_stack_SWCD.arxml` contains one application
component type and 19 runnable entities. The file also contains variation points. The counts below
describe the declarations in that file before selecting a specific set of alternatives. For the other
column, restrict the scheduling extension's output to the single component type `NeoEGRClgLP_Mon`.

| Declaration | `NeoESC_Stack` source SWCD | `NeoEGRClgLP_Mon` wrapper |
|---|---|---|
| Required ports | 16 trigger, 6 sender-receiver, 2 client-server | 2 trigger |
| Provided ports | 11 sender-receiver, 4 client-server | None |
| Runnable entities | 19 | 3 |
| Events | 8 external trigger, 8 operation invoked, 1 initialization | 2 external trigger, 1 timing |

Count the interface references by their destination types to reproduce the port breakdown. A required
port can receive a trigger or request an operation. Summing all required ports and calling that number
the quantity of incoming signals would mix three distinct jobs. In the wrapper both ports carry triggers.
A search through them for the monitored temperature would therefore fail even if the process reads it
correctly.

The accompanying `neoesc_stack_EOC.arxml` contains 13 execution order constraints. Inspect these when the
question concerns precedence between events. To find the chosen task for a particular event, follow the
RTE mapping as in note 09. The constraint count cannot tell you how many tasks are involved.

##### Follow the includes in the other direction

The native C file `neoesc_stack.c` includes `neoesc_stack_inf.h`, which in turn includes
`Rte_neoesc_stack.h`. A search confined to direct includes in the C file misses this dependency. The
source contains `Rte_DRead_` accesses, and the SWCD describes explicit receive points by value. For a
selected read, match the required port and data element in the receive point against the access in the
generated header. Check conditional compilation around the source call before assuming the access
survives in this build.

For a concrete check, collect distinct `Rte_DRead_RP_` names in the native C source. The file contains
five. Only two match macro definitions with the same spelling in this generated application header.
Before treating the other three as missing APIs, inspect their preprocessor guards. Counting every branch
of the source and comparing that total with a single generated header mixes different scopes.

For `NeoAirMod/NeoEGRClgLP_Mon`, follow `neoegrclglp_mon.c` to `neoegrclglp_mon_inf.h` and then
`neoegrclglp_msg.h`. The last header lives under `includes/neomsgcp`. The process source has no `Rte_`
calls. To investigate a missing message, inspect the import and export declarations and generated message
header described in notes 07 and 08. The generated `Rte_NeoEGRClgLP_Mon.h` remains useful to the task
code that invokes the process.

#### 3. Worked Example

Compare two initialization breakpoints. Both functions end in `_Proc_Ini`. In each internal
behavior, follow the start reference from the event to the runnable and read its `SYMBOL`.
Then take the event reference to the task mapping and check the exact call in the generated C file.

Use case-sensitive searches. The native source filename `neoesc_stack.c` uses lower case, while the
symbol preserves the capitals in `NeoESC_Stack`. Copying the spelling from the filename would miss
the definition even in the right translation unit.

| Evidence | Native initialization | Monitor initialization |
|---|---|---|
| Event kind | `INIT-EVENT` | External trigger |
| Runnable | `RE_NeoESC_Stack_Proc_Ini` | `RE_NeoEGRClgLP_Mon_Proc_Ini` |
| C symbol to break on | `RE_NeoESC_Stack_Proc_Ini` | `NeoEGRClgLP_Mon_Proc_Ini` |
| Caller | `NeoTask_C1_Q1_Ini` | `NeoTask_C1_Q1_IniEnd` |

A breakpoint in `NeoTask_C1_Q1_Ini` misses the monitor's setup. Stripping `RE_` happens to give
the monitor's process symbol, but doing the same for the native runnable loses part of its C name.
The symbol field settles both cases.

#### 4. Elsewhere

For a new component, an integrator could model only the scheduling of existing functions first, retaining
their current data exchange. Moving a message to an RTE port would be a separate change. Its acceptance
test should trace how the producer publishes, when the consumer reads and which value it observes if
their periods differ. Seeing a new runnable in a generated task would settle only the scheduling
question.

**Related**
- [Component types](../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/01_learning/02_component_types.md)
- [AUTOSAR Software Components and VFB](../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/README.md)
- [09 · Processes wrapped as runnables](09_processes_wrapped_as_runnables.md)
- [07 · Message-based data exchange](07_message_based_data_exchange.md)
- [08 · Export and import declarations](08_export_import_declarations.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
