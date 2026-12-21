---
id: ar-software-components-and-vfb-n-08-compositions-and-connectors
title: Compositions and connectors
kind: concept
packages: [NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_VFB, section: "3.4, 3.4.1, 3.5" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "3.3.1, 3.3.2, 3.3.3" }
  code:
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_toplvlcomposition_swcd.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_flatview_swcd.arxml" }
status: draft
---

# Cornell Notes

## Topic: Compositions and connectors

### Cue Column
- What identifies an endpoint when a type is reused?
- Which composition owns a given connector?
- When is a pass-through connector useful?
- How can you trace a path across a nested assembly?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  subgraph SYS["Cooling system"]
    subgraph MOD["Measurement module"]
      P["Probe · Reading"] -->|assembly| F["Filter · Input"]
      F -.->|calculation| U["Filter · Result"]
      U -->|delegation| O["Module · Temperature"]
    end
    O -->|assembly| D["Display · Input"]
  end
  classDef app fill:#cfe8ff,color:#142d46
  class P,F,U,O,D app
```
*The solid arrows follow three connectors. The dotted step happens inside the filter and requires behavior of its own.*

A controller designer sees a single temperature output on a measurement module. A supplier sees a probe,
a filter and the connections inside that module. A **composition** lets both people describe the same
system at a useful level of detail. The outer user can connect to the published result while the supplier
can change how the module produces it.

A composition is itself a software component type. Its contents include **prototypes**, the named uses of
other component types, and **connectors**, which express how their ports participate in the design. A
child can itself be a composition. You can nest these definitions, provided the chain never leads back to
the type you started with.

##### Choose the connector by its endpoints

| Connector | Endpoints within the owning composition | Example |
|---|---|---|
| Assembly | Ports on two child prototypes | Probe output to filter input |
| Delegation | A child port and a port on the composition boundary | Filter result to module output |
| Pass-through | A required and a provided port on the boundary | Pass an incoming value straight to an output |

The first assembly in the diagram belongs to the measurement module. The second belongs to the cooling
system. Both join peers at their own level. Drawing a single assembly from the filter straight to the
display would skip the module boundary. That would leave the parent referring to a child it does not own.
Instead, expose the result through a compatible boundary port and use that port in the parent.

Delegation works for inputs too. Suppose the filter needs a reset command from outside. Give the module a
required port for the command and delegate it to the filter's required port. The parent can supply the
command without needing to know which internal child receives it.

A pass-through is useful when a variant omits some processing. Imagine a module with an external raw
temperature input and a processed temperature output. In the filtered variant, the two boundary ports
delegate to a filter. In a variant that needs the unchanged value, a compatible pass-through can join the
two boundary ports without adding a dummy child. Check that the surrounding connections cannot take the
result straight back to the input in a loop of connectors.

##### Resolve one endpoint at a time

Start with the connector's enclosing composition. For an assembly connector, follow the provider
reference to a child prototype and the port it provides. Do the same for the requester's required port.
The context picks the child. The port reference selects a declaration on the child's type. Keep both
pieces when recording the endpoint.

Suppose two measurement modules share one type. Both have a port named `Temperature`. The declaration
path for that port is identical in both cases. The context distinguishes the inlet module from the outlet
module. Go one level deeper and the same issue recurs. Each module has a child called `Filter`. Retain
the outer context throughout the descent.

For a delegation, follow the outer port to the inner reference and repeat the lookup there. More than one
delegation can refer to an outer port. If you are tracing distribution to multiple consumers, record
every matching branch. Stopping at the first successful match can conceal a second legitimate
destination.

> [!NOTE]
> A port left unconnected can be intentional in a particular variant. Check the port kind, the applicable variation conditions and the specified behavior for an absent partner before reporting a defect.

#### 2. In the Reference Package

Compare the two composition files under `NeoConf/__CONFIG/`. The top-level file has 200 assembly
connectors and no delegation connectors. The configured flat view has 292 assemblies and three
delegations. Two of those delegations reference an outer required port and one references an outer
provided port.

In the flat view, read `CONTEXT-COMPONENT-REF` alongside `TARGET-P-PORT-REF` for each assembly provider.
Grouping all 292 references by both paths gives 261 distinct provider pairs. Fourteen pairs occur more
than once, accounting for 31 extra uses. That is a count of endpoints used in the file, before selecting
variants. Counting connections and counting providers answer different questions.

#### 3. Worked Example

An engineer sees the raw temperature on the display even though the design requires a filtered value.
Trace the expected result backwards from the display in the diagram.

1. The system assembly should lead from the display input to the measurement module's outer port.
2. The module delegation should lead from that outer port to `Filter.Result`.
3. To find the filter's input, switch to its behavior. Then follow the inner assembly from `Filter.Input` to `Probe.Reading`.

Suppose the second step actually lands on `Probe.Reading`. The assembly at system level is correct, and
the filter can still run and produce a valid result. The wrong value escapes through the delegation.
Change its inner endpoint to the filter result after checking compatibility. Test with a changing input
for which the filtered value differs from the raw measurement.

#### 4. Elsewhere

A design tool might display a flattened view with the component hierarchy hidden. For a connection
review, keep a record of the original instance paths. If a viewer shows the probe as the display source,
those paths let you return to the owning composition and check precisely which boundary exposed the
reading.

**Related**
- [01 · Virtual functional bus](01_virtual_functional_bus.md)
- [03 · Ports and interfaces](03_ports_and_interfaces.md)
- [RTE · RTE role and generation phases](../../04_RTE/01_learning/01_rte_role_and_generation_phases.md)
- [Reference package · Top-level composition and flat view](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/02_top_level_composition_and_flat_view.md)
- [Reference package · ECU extract and flat map](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/03_ecu_extract_and_flat_map.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
