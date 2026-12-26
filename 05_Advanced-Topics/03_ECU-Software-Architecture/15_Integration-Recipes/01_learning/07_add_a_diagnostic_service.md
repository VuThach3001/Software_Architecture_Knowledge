---
id: ecu-integration-recipes-n-07-add-a-diagnostic-service
title: Add a diagnostic service
kind: recipe
packages: [NeoDiaApl, NeoDiaBas, configuration_output, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.2.4, 7.5.2.6, 10.2.5.7.1, 10.2.5.9.1" }
  code:
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_DID" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_DspUds.c" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_DspUds.h" }
    - { package: configuration_output, path: "_neoout/odxinformation.xml" }
    - { package: logs, path: "_neolog/neofw/project.log" }
status: reviewed
---

# Cornell Notes

## Topic: Add a diagnostic service

### Cue Column
- Do I really need a new service, or only a new identifier?
- Which containers make one readable value?
- What does the read function have to deliver, and in which byte order?
- Which three places in the generated files belong to one identifier?
- Which data for the tester does the build not know?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  T["Tester asks for<br/>an identifier"] --> D["DID<br/>number and layout"]
  D --> E["Data element<br/>size and type"]
  E --> F["Read function"]
  F --> V["Value of the application"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#17324d
  class T,D,E svc
  class F,V app
```
*One identifier points to its data elements, and each element points to the code that delivers the bytes.*

Most requests for "a new diagnostic service" do not need a new service. UDS already has a service for reading
values, `ReadDataByIdentifier`. What is new is a **data identifier (DID)**: a 16-bit number
that stands for one or more values. The Dcm looks for it in its configuration and collects the data
(SWS_DiagnosticCommunicationManager 7.5.2.6).

General topic: [Diagnostic Stack](../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md).

#### 2. In the Reference Package

The recipe follows a DID with one data element in `NeoDiaApl/NeoEcuDiagAppl_DID`. The folder contains C files
for groups of DIDs, each with its own piece of Dcm configuration beside it. The architecture is in
[Diagnostic Communication](../../11_Basic-Software/08_Diagnostic-Communication/README.md).

> [!NOTE]
> The project decides who may use the service. See the security concept. This note does not cover the question,
> and you must answer it before you start.

##### What you need first

- The identifier from the owner of the diagnostic specification. Do not choose a free number yourself.
- For each value: length, data type, unit, scaling and byte order in the response.
- The decision about access, from the security concept.
- The variable, and the task that writes it.

##### Is code necessary?

A second way exists for simple values. `NeoDiaBas` keeps lists of signals which one shared function can read. If the value is a
plain variable with a linear conversion, an entry in this list may be enough. The steps below are
for a value that needs its own function.

##### The steps

| # | File | Change | Check |
|---|---|---|---|
| 1 | `<group>.c`, `<group>.h` | Write the read function: put the bytes into the buffer in the order of the response, return OK | It compiles |
| 2 | `<group>_ecucvalues.arxml` | Add a `DcmDspData`: data type, size in **bits**, byte order, kind of interface, name of the read function | The prototype is in `Dcm_Lcfg_DspUds.h` |
| 3 | Same file | Add a `DcmDspDid`: identifier, one signal per data element with its position | The identifier has a row in `Dcm_Lcfg_DspUds.c` |
| 4 | Same file | Link the DID to an info container that already fits, or add one | Agreed with the security concept |
| 5 | – | Build | The table has a DID row, and `odxinformation.xml` lists the DID and its element |
| 6 | Tester database, outside the package | Add name, unit and scaling | Reviewed with the owner of the specification |
| 7 | Test bench | Read the DID and compare with the measured variable | Same physical value |

**Step 2 counts bits.** The package uses the older parameter `DcmDspDataSize`. In R19-11 it is called `DcmDspDataByteSize`
and counts bytes.

**Step 4 reuses.** The info container says how a DID can be used. In the example many DIDs share a few of these
containers. So look for one with the same purpose first.

**Step 6 is manual.** The Dcm needs only bits and bytes. It does not know that a value has the
unit "hours". The generated file for the tester contains names and lengths, but no unit and no scaling.

##### What is generated

The Dcm generator collects all pieces in the package and writes one common table. For one DID with one
element, three places belong together:

| Place in `Dcm_Lcfg_DspUds.c` | Content |
|---|---|
| Data row | Pointer to the read function, size, type |
| Signal row | Position of the element in the response, index of the data row |
| DID row | Identifier, reference to the signal rows, reference to the info |

The rows refer to each other by index. If you search only the name of the function, you find the data row.
Search the identifier in hexadecimal to find the DID row.

##### Verify from the end

1. Find the DID row and follow its references down to the function pointer.
2. Compare the length in the row with the specification. The configuration counts bits, and the
   specification usually counts bytes.
3. Open `odxinformation.xml`. It is the input for the tester database, so the DID must be there too.
4. Look into the action log. It shows the order: number generator, DID generator, collection for the tester, validator,
   documentation, Dcm generator.

##### What to check

| Check | Why | Where |
|---|---|---|
| The configuration names the read function | The generated table is built only from the configuration | Data row of the DID |
| The condition of the container is true in your variant | Some configuration pieces depend on a system constant | DID row in the generated table |
| Data type and byte order | The tester needs the bytes in the agreed order | Compare the raw bytes with the variable |

For the third check, look at who turns the bytes around. The standard asks the Dcm to do it for data that comes from a
port or from a Com signal (SWS_DiagnosticCommunicationManager 7.5.2.6). The example uses the other way: a function
writes into a byte buffer, and the data is configured as *opaque*, a plain row of bytes (7.2.4). Then the
function alone is responsible for the order.

#### 3. Worked Example

The workshop wants to read the operating time that `FanDemo` stores ([note 05](05_add_an_nv_block.md)). All
names and numbers are invented. In place of a real identifier we write `EX-01`.

| Item | Value |
|---|---|
| Data element | `FanDemo_TiRun`, row of 4 bytes (32 bits), opaque, 0.1 h per bit |
| Byte order in the response | Highest byte first |
| Read function | `FanDemo_ReadTiRun` |

```c
Std_ReturnType FanDemo_ReadTiRun(uint8 *data)   /* invented */
{
    uint32 ti = FanDemo_NvData.tiRun;
    data[0] = (uint8)(ti >> 24);
    data[1] = (uint8)(ti >> 16);
    data[2] = (uint8)(ti >> 8);
    data[3] = (uint8)ti;
    return E_OK;
}
```

**The expected answer.** The fan has run for 1,234.5 hours.

1. Raw value: 1,234.5 / 0.1 = 12,345.
2. Hexadecimal: 12,345 = 3039 hex.
3. Four bytes, highest first: `00 00 30 39`.
4. Complete response: 1 byte service, 2 bytes identifier, 4 bytes data = **7 bytes**.

**The first test** was made with an older version of the function. It copied the variable with `memcpy`, and the tester
showed 95,944,704 hours. The bytes on the bus were `39 30 00 00`. Read with the highest byte first, this is
959,447,040, and × 0.1 gives the strange number. On a core that stores the lowest byte first, the memory looks
exactly like this. The Dcm sent the row of bytes unchanged. The version above writes the bytes in the order of the
response, and it works on every core.

For byte order, always test with a number whose bytes are all different.

#### 4. Elsewhere

| Question | Reference package | AUTOSAR with a component | Own UDS server on an RTOS |
|---|---|---|---|
| Link from DID to code | Function name in the configuration | Port of a component, connected through the RTE | Table with function pointers in C |
| Where is the configuration? | Pieces next to the code | One Dcm configuration, often from a diagnostic extract | The same C table |
| Data for the tester | Names and lengths from the build, the rest by hand | From the diagnostic extract | Written separately |

The pieces next to the code keep one topic in one place. The price is that nobody sees all identifiers before the
generator has run. So the generated table is the only complete list.

**Related**
- [System constants and conditions](../../04_Description-Formats/01_learning/04_system_constants_and_conditions.md)
- [Configuration action phases](../../03_Configuration-Process/01_learning/04_action_phases_register_to_generate.md)
- Next: [Add a calibration parameter](08_add_a_calibration_parameter.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
