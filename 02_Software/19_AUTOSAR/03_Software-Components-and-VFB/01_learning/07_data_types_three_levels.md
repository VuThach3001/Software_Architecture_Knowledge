---
id: ar-software-components-and-vfb-n-07-data-types-three-levels
title: Three levels of data types
kind: concept
packages: [NeoESC, configuration_output]
sources:
  spec:
    - { release: R19-11, document: EXP_VFB, section: "3.3.3" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "5.2.2, 5.2.4, 5.2.5, 5.2.6" }
  code:
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml" }
    - { package: configuration_output, path: "_neoout/Platform_Types.arxml" }
    - { package: configuration_output, path: "_neoout/PlatformBase_Types.arxml" }
status: draft
---

# Cornell Notes

## Topic: Three levels of data types

### Cue Column
- Which type gives a value its application meaning?
- How does a mapping select the representation used in C?
- Where can you verify the number of bits?
- Why might the network carry fewer bits than the component uses?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  P["Port data element"] -->|type reference| A["Application type · travel in mm"]
  M["DataTypeMap"] -->|application reference| A
  M -->|implementation reference| I["Implementation type · uint16"]
  I -->|base type reference| B["SwBaseType · 16 bits"]
  A -->|conversion rule| C["One count represents 0.1 mm"]
  classDef app fill:#cfe8ff,color:#142d46
  class P,A,C app
```
*In this illustrative scalar model the mapping refers to both types. The conversion explains the meaning of a count, and the base type establishes the available width.*

A debugger shows 1250. One engineer reads that as millimeters and another reads it as tenths of a
millimeter. Both engineers agree that the value fits in an unsigned 16-bit integer. How could they settle
the disagreement?

AUTOSAR gives a reviewer several places to look. The application type describes the kind of quantity. The
implementation type describes the representation used by the software. A base type supplies details such
as size and encoding at the end of the definition. For a simple integer these three levels can look
similar, especially when two of them share the same short name.

##### Begin with the meaning

Take a port carrying the travel of a sliding mechanism. A useful contract specifies the unit, the valid
range and the relationship between stored counts and physical travel. In this example each count
represents 0.1 mm and the travel range is 0 to 300 mm. A count of 1250 therefore represents 125 mm. A
count of 4000 fits in the same integer but falls outside the agreed travel range.

Start with the type reference on the data prototype. When it targets an `ApplicationPrimitiveDataType`,
inspect its properties and follow the applicable conversion method, unit and constraints. A conversion
method can also associate numerical codes with named states. Applying a distance scale to a state code
would produce a number with no useful meaning.

An application type can also describe an array or a record. For a record holding travel and operating
state, repeat the interpretation check for each field. Even if both values occupy the same number of
bits, each field can have its own meaning.

##### Locate the mapping in context

A data prototype can refer to an application type or directly to an implementation type. Inspect the
reference's destination before assuming that every search must pass through a mapping. For an application
type, find the relevant `DataTypeMappingSet` and inspect its `DataTypeMap` entries. Each entry points to
an application type and an implementation type. Matching the complete application reference identifies
the other end.

The scope of the mapping matters. Under `constr_1004`, an application type maps to exactly one
implementation type within the data type mapping of an atomic component's internal behavior. If a global
search reports several candidates, first select the mapping sets referenced by the behavior you are
analyzing. Conversely, several application types can use the same integer representation. Searching
backwards from the integer alone can return several unrelated quantities.

##### Follow the implementation to its leaves

An `ImplementationDataType` affects the contract seen in source code. For a simple scalar in category
`VALUE`, follow the base type reference in its data definition properties. For category `TYPE_REFERENCE`,
follow the referenced implementation type. For a structure, inspect the individual elements and continue
through their definitions. Stop when you can account for the representation of each leaf.

The `SwBaseType` identifies such properties as the size in bits and the encoding. When a native
declaration is present, the RTE generator can use it to create a C type definition. Without a native
declaration, `constr_1010` requires the corresponding implementation type to have a name from the
predefined AUTOSAR platform or standard types.

| Review question | Evidence |
|---|---|
| What does 1250 mean? | Physical unit and conversion for the quantity |
| Is the value permitted? | Applicable data constraints |
| Which representation reaches the component contract? | Selected mapping and implementation type |
| How many bits does a scalar occupy? | Base type size |
| What travels across the network? | Communication configuration and any applicable data type policy |

##### Check the network separately

EXP_VFB 3.3.3 describes how an integrator can apply a compatible data type policy to reduce the number of
transmitted bits. A reduction can introduce quantization. Compare the smallest steps represented at the
two ends before interpreting a small difference between a local watch and a network trace.

#### 2. In the Reference Package

In the reference package, `NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml` contains one mapping set with 33
entries. Its internal behavior references that set. Resolve the application references against primitive
types in the same file and the implementation references against `_neoout/Platform_Types.arxml`. This
particular lookup matches 27 entries.

Follow their base references into `_neoout/PlatformBase_Types.arxml`. Thirteen mappings use the platform
implementation type `uint32`, whose base definition gives a width of 32 bits. The six entries outside the
27 require a wider search. The three-file lookup alone cannot classify those six as broken references.

#### 3. Worked Example

Return to the travel example. The full range from 0 to 300 mm in steps of 0.1 mm requires 3001 distinct
values, including both endpoints. Eleven bits provide 2048 patterns. Twelve provide 4096. Assuming
unsigned counts starting at zero and no reserved patterns, twelve bits suffice for the range and
resolution. A 16-bit software representation leaves headroom.

Now suppose the network design allocates only eight bits and the team proposes a step of 1 mm. Its 256
patterns cover 0 through 255 mm with zero offset. That loses the upper 45 mm as well as precision. Check
the maximum value and the resolution independently before accepting the change.

#### 4. Elsewhere

A plain C project might use a named integer type, a conversion function and a separate message
specification. A reviewer can apply the same three checks. Identify the physical quantity, follow its
software representation and verify the underlying storage. Then test the communication boundary with a
value close to each limit.

**Related**
- [03 · Ports and interfaces](03_ports_and_interfaces.md)
- [04 · Sender–receiver communication](04_sender_receiver.md)
- [RTE · RTE API](../../04_RTE/01_learning/02_rte_api.md)
- [Reference package · Native component vs legacy process](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/10_native_component_vs_legacy_process.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
