---
id: ecu-rte-and-legacy-processes-n-08-export-import-declarations
title: Export and import declarations
kind: concept
packages: [NeoCoEng, NeoAirMod, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "4.2.2.1" }
    - { release: R19-11, document: EXP_VFB, section: "4.3" }
  code:
    - { package: NeoCoEng, path: "NeoCoEng/NeoCoEng_StAdpr/neocoeng_stadpr_neoparvar.xml" }
    - { package: NeoCoEng, path: "NeoCoEng/NeoCoEng_StAdpr/neocoeng_stadpr.c" }
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_Mon/neoegrclglp_mon_neoparvar.xml" }
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_Mon/neoegrclglp_mon_inf.h" }
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_Mon/neoegrclglp_mon_priv.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/neomsgcp/neocoeng_msg.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/neomsgcp/neoegrclglp_msg.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/data/neomsgcp/neomsgcp_adaptrefs.txt" }
status: draft
---

# Cornell Notes

## Topic: Export and import declarations

### Cue Column
- How do you find a common variable among two features’ interfaces?
- Which record tells you whether a named service reads or writes a variable?
- How would you investigate a missing import when an older header still compiles?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  subgraph P["Producer description"]
    E["Exported variable references"]
    W["Service access · WRITE"]
  end
  subgraph C["Consumer description"]
    I["Imported variable references"]
    R["Service access · READ"]
  end
  E --> M["Same variable name"]
  I --> M
  M --> D["Check the direction of access"]
  W --> D
  R --> D
  D --> H["Verify both generated headers"]
  classDef app fill:#cfe8ff
  class E,W,I,R app
```
*Start with the intersection of two interface lists. Use the service records to identify the functions that actually need the data.*

If two source files refer to the same external variable, how can you tell which component supplies it? A
declaration gives the object a name and a type. Either side can have that declaration. To establish
direction, look for a feature offering the variable, a feature requesting it and a record of what each
function does with it.

AUTOSAR describes the elements exchanged through a sender-receiver interface in the Software Component
Template. The reference package also has a legacy description format, `NeoParVar`, with feature
interfaces and records of variable usage. Keep the two vocabularies separate. Finding an exported
variable in a legacy description gives you a place to start looking for a writer. A claim about a
particular AUTOSAR port or connector needs its own component description.

#### 2. In the Reference Package

##### Compare two feature interfaces

The producer in this trace is the adapter `NeoCoEng_StAdpr` in `NeoCoEng`. Its description is
`neocoeng_stadpr_neoparvar.xml`. The consumer is the monitoring component `NeoEGRClgLP_Mon` in
`NeoAirMod`, described by `neoegrclglp_mon_neoparvar.xml`.

In each file locate the `SW-FEATURE-INTERFACE` elements. Record their short names and categories before
counting anything. The adapter file has two export interfaces. The first contains no variable references.
The second contains the list we need. A search that stops at the first export would miss the producer.

| Description | Interface to inspect | Variable references |
|---|---|---:|
| Adapter | `NeoCoEng_StAdpr_Ex` under `EXPORT` | 17 |
| Monitor | `NeoEGRClgLP_Mon_Im` under `IMPORT` | 12 |
| Monitor | Its own `EXPORT` interface | 0 |

Within the selected interface, follow the export or import branch to `SW-FEATURE-ELEMENTS` and its list
of `SW-VARIABLE-REF` entries. The two sets of 17 and 12 names have one name in common,
`NeoCoEng_tiNormal`. That intersection identifies the particular exchange to test. The other eleven
monitor inputs require separate searches for their providers.

A report lists 33 imported references for the monitor. Is the table missing 21 inputs? Group the
references inside the import branch by kind. There are 12 variables, 11 services, eight system constants
and two calibration parameters. Only the 12 variable references belong in the comparison above. A second
filter, the intersection with this adapter's exports, reduces the search to one variable.

##### Find the access in a named service

Both descriptions contain an `SW-VARIABLE` entry for the selected name. If that entry alone were evidence
of production, the monitor would look like a second provider. Use the service descriptions for a stronger
test.

Find `SW-ACCESSED-VARIABLE` records containing the exact variable reference. Read `SW-VARIABLE-USAGE`
alongside the reference and trace the record back to its enclosing `SW-SERVICE`. The adapter records a
write for `NeoCoEng_StAdpr_Proc`. Another service in the adapter also records a write to this variable.
The monitor records a read for `NeoEGRClgLP_Mon_Proc`. One exported name can therefore lead to several
places to check for changes.

##### Check what reaches C

The adapter source includes `neocoeng_msg.h`. On the monitor side `neoegrclglp_mon_inf.h` includes
`neoegrclglp_msg.h`. Both generated headers under `_neogen/neobuild/filegroup/includes/neomsgcp` declare
the same base variable as an external `uint32` object. The adapter C file contains assignments to it. On
the monitor side, the use appears in the cyclic section of the private header.

Now compare the service records with the adaptation records for the same variable.

| Question | Count | What you counted |
|---|---:|---|
| Which variable connects this pair? | 1 | Name in both interface lists |
| How many adapter services declare a write? | 2 | Service records with `WRITE` for this name |
| Which adapter functions select the writer copy? | 3 | Cyclic process, restart process and its helper |

The last count includes the restart function that can call the helper. The direct assignments are in
the cyclic process and the helper. An adaptation record identifies storage. To decide whether a
particular invocation writes the value, follow the call and its guards in C. Note 07 shows how a
second assignment can occur before publication.

#### 3. Worked Example

Suppose a change removes the variable from the monitor's import list while its cyclic function still
reads it. You have the old generated headers and the edited description. The declaration still appears in
the old header. Does the updated feature description still account for the read?

Repeat the intersection using the edited list. The one matching name disappears. Next inspect the read
record for the cyclic service and the use in the private header. If both remain, the declaration of the
dependency and the intended use now disagree. Resolve that discrepancy and regenerate before comparing
headers. The previous header can explain how an earlier build compiled, but it cannot predict the result
of regenerating with changed inputs.

Take the opposite failure as a second check. If the variable remains in both interface lists but the
consumer no longer has a read record, the name intersection still passes. Follow the service references
and inspect the active C body to see whether the dependency is still used. This is why a report of
matching interface names and a report of service access should be kept separate. Each test can pass while
the other reveals a stale declaration.

#### 4. Elsewhere

For a native component, follow the relevant port to its interface, select the data element and check the
runnable's access description. For this legacy pair, the equivalent investigation begins with the two
feature interfaces and continues through the service records. In either case, check the exact item inside
the interface. An interface name alone can cover many distinct quantities.

**Related**
- [Ports and interfaces](../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/01_learning/03_ports_and_interfaces.md)
- [AUTOSAR Software Components and VFB](../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/README.md)
- [06 · Process concept](06_process_concept.md)
- [07 · Message-based data exchange](07_message_based_data_exchange.md)
- [10 · Native component vs legacy process](10_native_component_vs_legacy_process.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
