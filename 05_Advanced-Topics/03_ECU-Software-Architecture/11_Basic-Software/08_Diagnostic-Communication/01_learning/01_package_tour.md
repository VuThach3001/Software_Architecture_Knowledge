---
id: ecu-bsw-diagnostic-communication-n-01-package-tour
title: Package tour
kind: concept
packages: [NeoComDia, NeoDiaApl, NeoDiaBas, NeoDiaSrv, NeoComEOL, NeoComPtc, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.2.1, 7.5.2.6, 7.5.2.15" }
  code:
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_General_MainFunction.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_RDBI/DcmDspUds_Rdbi.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd_Appl" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_DID" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_Std" }
    - { package: NeoComPtc, path: "NeoComPtc/neo_DiagAdapt" }
    - { package: NeoComEOL, path: "NeoComEOL/NeoBasSvrAppl_St" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_DspUds.c" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_Dsd.c" }
status: draft
---

# Cornell Notes

## Topic: Package tour

### Cue Column
- Which package knows the diagnostic protocol, and which one knows the engine?
- Where would you look for the function that reads one data identifier?
- Why is the package `NeoComDia` larger than the part of it that runs?
- What connects a generic handler to a product function?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  T["Transport protocols"] --> C["NeoComDia<br/>Dcm: protocol, session, UDS services"]
  C --> G["Generated tables<br/>in _neoout"]
  G --> A["NeoDiaApl<br/>product data and routines"]
  G --> P["neo_DiagAdapt<br/>adapter in NeoComPtc"]
  P --> B["NeoDiaBas + NeoDiaSrv<br/>OBD services, signal lists"]
  A --> B
  A --> E["NeoComEOL<br/>end-of-line test sequences"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#4a3c00
  classDef gen fill:#e0e0e0,color:#222222
  class C svc
  class A,E app
  class P,B cdd
  class G gen
```
*The protocol code sits at the top and knows nothing about the engine. Generated tables lead from it to the packages that do.*

The Diagnostic Communication Manager (Dcm) receives complete requests from the transport protocols,
checks them and builds the response. Its three parts are DSL (session and time), DSD (dispatch) and DSP
(services). The [general topic on the diagnostic stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)
explains them. This topic shows where the parts live in a real package and what stands behind them.

#### 2. In the Reference Package

Five packages carry most of the code. The table counts folders and C files on disk. It does not say how
much of this code is active in the build.

| Package | Folders | C files | Job |
|---|---|---|---|
| `NeoComDia` | 42 | 219 | Dcm core, UDS services, configuration and generators |
| `NeoDiaApl` | 24 | 45 | Read, write, control and routine functions of the product |
| `NeoDiaBas` | 17 | 121 | OBD services and lists of signals, actuators and adjustment values |
| `NeoDiaSrv` | 12 | 17 | Extensions of `NeoDiaBas`, for example for single OBD services |
| `NeoComEOL` | 70 | 72 | End-of-line and workshop test sequences |

A sixth package, `NeoComPtc`, adds the small adapter between Dcm and the OBD code.

##### Inside NeoComDia

The 42 folders fall into four groups:

- **3 for the core.** `DcmCore_DslDsd` holds DSL and DSD. `DcmCore_DslDsd_Appl` holds the functions that the
  core calls to ask the product. The third one is a utility folder.
- **20 named `DcmDspUDS_*`.** Most hold one UDS service, for example `DcmDspUDS_RDBI` for
  ReadDataByIdentifier and `DcmDspUDS_RC` for RoutineControl. A few hold shared code.
- **8 named `DcmDspOBD_*`.** This is an OBD implementation inside Dcm. Its switches are off here.
- **11 others.** They hold the base configuration, the generator, documentation tools and older layers.

Two groups therefore explain why the package is larger than what runs: alternative solutions and tools.

##### Protocol code and product code

Two C files show the split. `DcmDspUds_Rdbi.c` can read any identifier, but contains no identifier of the
product. The generated file `Dcm_Lcfg_DspUds.c` contains the identifiers and a pointer to a read function
for each data element. The read functions are written by hand and live mostly in `NeoDiaApl`.

The generated table has 162 rows for data elements. A script searched for the definition of each read
function in the source folders:

| Read function | Rows |
|---|---|
| C function in `NeoDiaApl` | 125 |
| C function in another package or in `NeoConf` | 28 |
| Call through the RTE, or no read function | 9 |

One file of `NeoDiaApl` provides 64 of the 125. It is a gateway: these values belong to other control units
that sit behind this ECU.

##### The callout folder

A *callout* is a function that a module calls but does not implement. The product must supply it. The Dcm
generator owns 86 template files for callouts. `DcmCore_DslDsd_Appl` holds 88 C files. Compared by file
name, 77 of them match a template, and all 77 differ from the template text.

- Nine templates have no file with the same name in the callout folder.
- Eleven files have no template. The project added them.
- A file can hold much more than its callout. The file for the start of a protocol has 444 lines of code,
  against 17 in the template. Most of them are an additional state machine that the project placed there.

So a callout folder is not boilerplate. It is one of the first places to read when the ECU behaves
differently from the specification.

#### 3. Worked Example

A tester reports that one value is wrong. The identifier `A101` is invented. Where do you look?

1. **Is the identifier configured?** Search `Dcm_DIDConfig` in `_neoout/Dcm_Lcfg_DspUds.c`. It lists 149
   single identifiers.
2. **Which data element belongs to it?** The row leads to a signal list, and this leads to a row of the
   data table.
3. **Which function reads it?** The data row names the function.
4. **Where is the function?** Search the name in `NeoDiaApl` first. The chance to find it there is
   125 of 162, or **77 %**.
5. **Does the value come from this ECU?** With 64 of 162, or **40 %**, the function is in the gateway file.
   Then the search continues in another control unit.

You never had to read the protocol code. If the value were right but arrived too late, you would start at the
other end, in `DcmCore_DslDsd`.

#### 4. Elsewhere

A small ECU can put everything into one package: a table of identifiers, a `switch` over the service number
and direct access to variables. This is easy to follow. It becomes hard to maintain when the same software
must serve several products, because protocol and product then change in the same file. Commercial AUTOSAR
stacks make the same split as here, with a static core, generated tables and callouts.

**Related**
- [02 · Session and service dispatch](02_session_and_service_dispatch.md)
- [05 · Diagnostic application layer](05_diagnostic_application_layer.md)
- [Diagnostic stack, general topic](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)
- [Transport and measurement protocols](../../05_Transport-and-Measurement-Protocols/README.md)
- [Package pages of the communication stack](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
