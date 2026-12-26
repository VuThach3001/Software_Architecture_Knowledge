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
status: reviewed
---

# Cornell Notes

## Topic: Package tour

### Cue Column
- Which package knows the diagnostic protocol, and which one knows the engine?
- Where would you look for the function that reads one data identifier?
- Why is the package `NeoComDia` larger than the part that one project needs?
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

Five packages carry most of the code:

| Package | Job |
|---|---|
| `NeoComDia` | Dcm core, UDS services, configuration and generators |
| `NeoDiaApl` | Read, write, control and routine functions of the product |
| `NeoDiaBas` | OBD services and lists of signals, actuators and adjustment values |
| `NeoDiaSrv` | Extensions of `NeoDiaBas`, for example for single OBD services |
| `NeoComEOL` | End-of-line and workshop test sequences |

A sixth package, `NeoComPtc`, adds the small adapter between Dcm and the OBD code.

##### Inside NeoComDia

The folders fall into four groups:

- **The core.** `DcmCore_DslDsd` holds DSL and DSD. `DcmCore_DslDsd_Appl` holds the functions that the
  core calls to ask the product.
- **`DcmDspUDS_*`.** Most of these folders hold one UDS service, for example `DcmDspUDS_RDBI` for
  ReadDataByIdentifier and `DcmDspUDS_RC` for RoutineControl. A few hold shared code.
- **`DcmDspOBD_*`.** This is an OBD implementation inside Dcm. It is the alternative to the OBD code in `NeoDiaBas`.
- **The rest.** These folders hold the base configuration, the generator, documentation tools and older layers.

The last two groups explain why the package is larger than what one project runs: it contains alternative
solutions and tools. The service table decides which OBD code is called. In this package it leads to `NeoDiaBas`.

##### Protocol code and product code

Two C files show the split. `DcmDspUds_Rdbi.c` can read any identifier, but contains no identifier of the
product. The generated file `Dcm_Lcfg_DspUds.c` contains the identifiers and a pointer to a read function
for each data element. The read functions are written by hand and live mostly in `NeoDiaApl`.

A read function can be in three places:

1. **In `NeoDiaApl`.** This is the normal case for the data of the product.
2. **In another package or in `NeoConf`.** The owner of the data then offers the function itself.
3. **Behind the RTE.** The table calls a port, and the RTE leads to a component.

The function does not have to own the value either. An ECU can answer for another control unit behind it. The read
function then only fetches the last value that this unit has sent.

The notes of this topic use one **invented** training project, the same as in the
[general topic](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md):

| Item | Training project (invented) |
|---|---|
| Single data identifiers | 20, with 25 data elements |
| Read functions of these elements | 20 in `NeoDiaApl`, 4 in other packages, 1 through the RTE |
| Identifier ranges | 2: one with 50 numbers, one catch-all for a long list of 100 values |
| Routines | 5 |
| Period of the Dcm main function | 10 ms |
| P2 and P2\* in the default session | 50 ms and 5 s |

##### The callout folder

A *callout* is a function that a module calls but does not implement. The product must supply it. The Dcm
generator owns a template file for each callout. The project takes the template and fills it. The filled files are in
`DcmCore_DslDsd_Appl`.

A comparison of this folder with the templates shows quickly where a project has added something:

- **A template without a file.** The callout is not used, or it is implemented in another place.
- **A file without a template.** The project added it.
- **A file that is much longer than its template.** It contains more than the callout, for example a state machine
  of the project.

So a callout folder is not boilerplate. It is one of the first places to read when the ECU behaves
differently from the specification.

#### 3. Worked Example

A tester reports that one value of the training project is wrong. The identifier `A101` is invented. Where do
you look?

1. **Is the identifier configured?** Search `Dcm_DIDConfig` in `_neoout/Dcm_Lcfg_DspUds.c`. In the training project
   it lists 20 single identifiers.
2. **Which data element belongs to it?** The row leads to a signal list, and this leads to a row of the
   data table.
3. **Which function reads it?** The data row names the function.
4. **Where is the function?** Search the name in `NeoDiaApl` first. In the training project the chance to find it
   there is 20 of 25, or **80 %**.
5. **Does the value come from this ECU?** Read the function. If it only fetches a value that another control unit has
   sent, the search continues there.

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
