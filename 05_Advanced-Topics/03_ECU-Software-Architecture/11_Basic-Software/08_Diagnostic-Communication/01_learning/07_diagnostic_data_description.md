---
id: ecu-bsw-diagnostic-communication-n-07-diagnostic-data-description
title: Diagnostic data description
kind: tool
packages: [NeoComDia, NeoDiaApl, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.8, 7.8.1" }
  code:
    - { package: NeoComDia, path: "NeoComDia/NeoODXCore/neoodxcore.xpt" }
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_DID/dcmdspuds_did_verbalconversiongen.xpt" }
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_DID/dcmdspuds_did_overview_docugen_fs.xpt" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_DID" }
    - { package: configuration_output, path: "_neoout/odxinformation.xml" }
    - { package: configuration_output, path: "_neoout/DcmDspUDS_DID_VerbalConversion_Cfg_neoparvar.xml" }
    - { package: configuration_output, path: "_neoout/DcmDspUds_DID_OverViewPart_FS.xml" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_DspUds.c" }
status: draft
---

# Cornell Notes

## Topic: Diagnostic data description

### Cue Column
- What does a tester need to know that is not in the response bytes?
- Why should the description come from the same model as the code?
- Which parts of a full description are missing in the generated file?
- What happens to a DID range on the way into the description?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  M["Dcm configuration<br/>ECUC model"] --> G["Generators"]
  G --> C["C tables<br/>for the ECU"]
  G --> O["odxinformation.xml<br/>for the tester data"]
  G --> V["Number to text<br/>for the calibration tool"]
  G --> F["Overview tables<br/>for the documentation"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef os fill:#e0e0e0,color:#222222
  classDef svc fill:#e6d9ff,color:#302448
  class M app
  class G os
  class C,O,V,F svc
```
*One model, four products. If a DID changes, all four change with the next build.*

A response such as `62 A1 01 0F A0` contains no names and no units. The tester needs a description: which DID
is this, how is it divided, and how does a raw number become a temperature? *Open Diagnostic Data Exchange* (ODX, ISO 22901)
is the usual format for this. It is an XML standard of its own and not part of the Dcm specification.

The risk is a description that does not fit the software. The best protection is to generate both from one source.

#### 2. In the Reference Package

The source is the merged Dcm configuration from [note 05](05_diagnostic_application_layer.md). `NeoComDia` contains several
generators that read it. They use templates: text with loops over the elements of the model.

##### The file for the tester data

The template in `NeoComDia/NeoODXCore` writes `odxinformation.xml`. Counted by XML element, the file of this build contains:

| Element | Count | Content |
|---|---|---|
| Single DID | 149 | Short name, number, reference to an info block |
| DID info block | 22 | Shared settings that many DIDs use |
| Data element | 164 | Length in bits, names of the read, write and control functions |
| Routine | 35 | 27 request and 37 response parts, each value with length and position |

The numbers of DIDs and routines are the same as in the generated C tables. This is what one expects from a common
source, and it is an easy check after a change.

The number of data elements is not the same: 164 here, but 162 rows in the C table. Two DIDs of the model have a
variation point whose condition is false. Their data elements have no such condition, so they stay in the model. This template
lists every data element. The C table contains only those that a DID uses.

##### What the file does not contain

The file is an input for an ODX author, not a finished ODX database. Compared with a full description, these parts are
missing:

| Full description | This file |
|---|---|
| Unit and scaling of a value | Only the length in bits |
| Position of a value inside a DID | Given for routines, not for DIDs |
| Link from a DID to its data elements | Only through similar names |
| DIDs from ranges | Not included |
| Routines from the range | Not included |

The last two rows follow from the model. A range has only a lower and an upper limit. Which numbers exist behind it is
decided by lists in the ECU, and Dcm does not know them. The end-of-line tests of
[note 06](06_end_of_line_services.md) and the signals of the long list in note 05 therefore need another way into the
tester data.

`NeoComDia` also contains an older generator that could write units and byte positions. It takes its data from a
separate configuration. In this build it gets no definitions, and its output has no content.

##### A dictionary for the calibration tool

Another template writes a conversion table for the calibration tool. The tool can then show a text such as `DID 0xA101`
instead of a decimal number. The table has 1,190 entries, many more than 149. They come from three sources:

- one entry "unused" for the number 0,
- one entry for each single DID that has a read function,
- one entry for every number between the lower and the upper limit of a range. These are 1,041 entries from six ranges.
  The seventh range, the catch-all, is left out.

So two generators read the same model and treat ranges differently. One leaves them out, the other one unfolds them.

##### Tables for the documentation

Two more templates write tables for the function documentation. They list which DIDs can be read, written or controlled.
Nobody has to copy them by hand.

#### 3. Worked Example

We follow one invented DID through the generators. The model of a project gets DID `A101` with one data element of 16 bits.

1. **Fragment.** An ECUC fragment gets a container for the DID, with a data element and the name of the read function.
2. **Condition.** The container has a variation point. The condition is true for this product. If it were false, all
   later steps would not see the DID.
3. **Code.** The Dcm generator writes the C tables. They grow from 149 to **150** single DIDs.
4. **Tester data.** `odxinformation.xml` also grows to 150 DIDs and gets one new data element with length 16.
5. **Dictionary.** The table for the calibration tool grows from 1,190 to **1,191** entries, because the DID has a read
   function.
6. **Rest by hand.** Somebody must still add to the ODX database: "bytes 0 and 1, high byte first, factor 0.02, unit V".

Now the tester receives `62 A1 01 0F A0`. The value in the response is `0FA0` = 4,000. With the factor from step 6 the
tester shows 4,000 · 0.02 = **80 V**. Without step 6 it can show the name, but only the raw number.

#### 4. Elsewhere

AUTOSAR has its own exchange format for this, the *Diagnostic Extract*. A vehicle manufacturer can describe DIDs, routines and
faults in it, and a supplier imports it to configure Dcm and the fault memory. The direction is then the opposite:
the description comes first and the configuration follows from it. In small projects, a spreadsheet often plays the
role of the common source.

**Related**
- [03 · UDS services](03_uds_services.md)
- [05 · Diagnostic application layer](05_diagnostic_application_layer.md)
- [06 · End-of-line services](06_end_of_line_services.md)
- [Diagnostic stack, general topic](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
