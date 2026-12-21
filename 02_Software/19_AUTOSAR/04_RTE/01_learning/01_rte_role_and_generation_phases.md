---
id: ar-rte-n-01-rte-role-and-generation-phases
title: RTE role and generation phases
kind: concept
packages: [Rte, NeoESC, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SRS_RTE, section: "4.1.7" }
    - { release: R19-11, document: SWS_RTE, section: "2.3, 3.1.1, 3.1.2, 3.2, 3.3, 3.4.1, 3.4.2, 5.2.6.1, 5.2.6.2" }
    - { release: R19-11, document: EXP_VFB, section: "3.6" }
  code:
    - { package: Rte, path: "Rte" }
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/autosar_files_all.lst" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/neortecfggen/NeoRteCfgGen_Rte_EcucValues.arxml" }
    - { package: logs, path: "_neolog/neobuild/module/rtegen/rtegen.log" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_neoesc_stack.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/SchM_NvM.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c" }
status: reviewed
---

# Cornell Notes

## Topic: RTE role and generation phases

### Cue Column
- Which parts of a component can you define before deployment?
- What does the RTE contract phase produce for a component supplier?
- Which inputs determine the implementation for one ECU?
- How can a deployment change affect timing without changing the source API?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  D["Component description"] --> K["RTE contract phase"]
  K --> H["Application header"]
  H --> A["Develop and compile component"]
  D --> I["Configure one ECU"]
  E["ECU extract"] --> I
  T["OS tasks and event mappings"] --> I
  I --> G["RTE generation phase"]
  G --> F["Integrated headers and runtime code"]
  F --> B["Build the ECU software"]
  A --> B
  classDef app fill:#cfe8ff
  classDef rte fill:#ffe4b3
  classDef os fill:#e0e0e0
  class D,A app
  class K,H,G,F rte
  class T os
```
*The component team can check an API before the integrator has chosen a task. Both paths contribute to the ECU build.*

A controller reads a speed value. Its supplier can implement the calculation before knowing whether the
speed comes from another function on the same processor or from a different ECU. What information lets
the supplier start, and what must wait for integration?

##### From the virtual bus to one ECU

The Virtual Functional Bus (VFB) lets a designer connect software components using their ports and
interfaces. At this level the connection expresses a communication need. It says little about the
physical distance between the endpoints. Once the components have been allocated to ECUs, each ECU needs
a concrete implementation of its part of that connection.

The Runtime Environment (RTE) provides the application-facing interface on an AUTOSAR Classic ECU. On a
local route, the generated implementation might access a buffer. For a route across ECUs, the local RTE
can work with communication services that carry the value over a network. The component still asks for
its speed input through its own API. Moving a provider can change delivery time even when the receiver
source stays identical.

##### What can be decided at contract time?

The generator starts with the description of a software component. Its ports identify the interfaces
available to the component. Its internal behavior describes runnable entities and the accesses they need.
The RTE contract phase produces the application header that the component developer can use to compile
against that description.

A change to the requested access is a reason to check the contract again. Suppose the developer adds a
read of a second data element. The interface may already define that element, yet the runnable may have
no modeled access to it. Check the internal behavior and regenerate the header before diagnosing an
apparent compiler problem.

There is a similar contract for basic software. A module uses the scheduler’s interlink header and its
companion types header. Note 05 follows that interface into a scheduled main function.

| Question | Evidence available at this stage |
|---|---|
| Can the runnable use a particular read API? | Modeled access and generated application header |
| Which definitions apply to a precompile variant? | Selected variation conditions and configuration header |
| Which task calls this particular instance? | Requires the integrated event mapping |
| How long does a remote update take to arrive? | Requires deployment and timing evidence |

##### What changes at integration?

The ECU extract supplies the component instances and their relationships for the target ECU. The
integrator also needs the OS configuration and decisions about how events reach tasks. These inputs
affect one another. A proposed event mapping may require a task that the current OS configuration cannot
supply. Resolve the discrepancy before relying on a generated caller.

The requirements in SRS_RTE 4.1.7 explain why this step can involve many files. `SRS_Rte_00048` covers
combining generator inputs and checking that they agree. `SRS_Rte_00018` addresses invalid
configurations. A valid XML file can still reference an instance that is missing from the selected input
set.

During generation, the tool can now produce an implementation for this ECU. For a component supplied as
source, the generator can adapt the API mappings in the headers. The build then compiles the source
against those headers. A component delivered as object code already depends on the contract under which
it was compiled. The generated implementation has to honor those expectations. This distinction matters
when replacing headers in an existing build.

> [!NOTE]
> Contract and generation describe different decisions. A tool can expose more steps. For example, precompile variability can require a separate prebuild data set to supply condition macros.

#### 2. In the Reference Package

In the reference package, the input list `_neogen/neobuild/module/rtegen/autosar_files_all.lst` includes
`neoesc_stack_SWCD.arxml`, the configured ECU extract and `NeoRteCfgGen_Rte_EcucValues.arxml`. The RTE
generation log also identifies these files.

Under `_neogen/neobuild/filegroup/` compare `includes/rtegen/Rte_neoesc_stack.h` with
`src_files/rtegen/Rte.c`. The former exposes component accesses. The latter contains integrated runtime
code. Alongside the application headers, `SchM_NvM.h` exposes a basic software interface. A final build
directory alone cannot establish whether a supplier previously ran a separate contract tool.

#### 3. Worked Example

Assume a speed provider moves to a second ECU and the controller keeps exactly the same data type,
interface and access description. Start by comparing the application contract. The read can stay
unchanged. Then follow the new deployment through the ECU extract, the configured communication route and
the generated implementation.

Suppose the controller runs every 10 ms and the new route publishes every 20 ms. Two controller periods
fit within one publication period. Seeing the same value on consecutive invocations can therefore be
expected. To distinguish an unchanged measurement from a missing update, trace publication and reception
times along with the value. A successful compilation verifies neither timing nor freshness.

#### 4. Elsewhere

A manually integrated system could isolate a controller behind a handwritten function that returns speed.
The team would still have to agree on the function signature and choose a transport. In an AUTOSAR
integration, the component description and generated headers make those decisions traceable across
suppliers and builds.

**Related**
- [02 · RTE API](02_rte_api.md)
- [04 · Task mapping of runnables](04_task_mapping_of_runnables.md)
- [05 · BSW scheduler](05_bsw_scheduler.md)
- [Reference package · RTE package tour](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/01_rte_package_tour.md)
- [Reference package · Generated RTE files](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/04_generated_rte_files.md)
- [Software components and the VFB](../../03_Software-Components-and-VFB/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
