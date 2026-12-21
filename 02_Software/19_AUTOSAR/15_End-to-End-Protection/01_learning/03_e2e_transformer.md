---
id: ar-end-to-end-protection-n-03-e2e-transformer
title: E2E transformer
kind: concept
packages: [NeoE2EServices, NeoComServices, NeoComVeh, NeoMo, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_E2ETransformer, section: "4.1, 5, 7.2, 7.5.2, 7.6, 7.6.1, 7.6.2, 7.6.3, 8.3.1, 8.3.2" }
    - { release: R19-11, document: ASWS_TransformerGeneral, section: "7.1, 7.2, 7.2.1, 7.2.2, 7.2.3, 7.3, 7.3.2" }
    - { release: R19-11, document: SWS_E2ELibrary, section: "12.1, 12.1.1, 12.2, 12.2.1, 12.4" }
    - { release: R4.2.2, document: SWS_E2ELibrary, section: "7.5.1.2" }
  code:
    - { package: configuration_output, path: "_neoout/E2EXf.c" }
    - { package: configuration_output, path: "_neoout/E2EXf_Lcfg.c" }
    - { package: configuration_output, path: "_neoout/E2EXf_Generation_Report.txt" }
    - { package: configuration_output, path: "_neoout/E2EXf_Types.h" }
    - { package: configuration_output, path: "_neoout/neo_E2EWP_P02_Inl.h" }
    - { package: configuration_output, path: "_neoout/NeoComScl_NetMtrx_TxCallout.c" }
    - { package: configuration_output, path: "_neoout/Com_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/neocomscl_coor_pdu_cfg.c" }
    - { package: configuration_output, path: "_neoout/neocomscl_coor_pdu_cfg_cbk.c" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_MonPduErr/neocomscl_monpduerr.c" }
    - { package: NeoComServices, path: "NeoComServices/Com/Com_SendIpdu.c" }
    - { package: NeoMo, path: "NeoMo/NeoMoXFrm_Tx/neomoxfrm_tx.c" }
status: draft
---

# Cornell Notes

## Topic: E2E transformer

### Cue Column
- Who calls the E2E library when a software component only calls `Rte_Write`?
- Why must the serializer run before the protection?
- What do the two hexadecimal digits of the return code tell you?
- How do you find out which of the three routes a project really uses?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["Sender component<br/>Rte_Write"] --> B["Serializer<br/>data element to bytes"]
  B --> C["E2E transformer<br/>adds the E2E header"]
  C --> D["COM stack and bus"]
  D --> E["E2E transformer, inverse<br/>checks and removes the header"]
  E --> F["Deserializer<br/>bytes to data element"]
  F --> G["Receiver component<br/>data and return code"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef rte fill:#ffe4b3,color:#4a3208
  classDef bus fill:#e0e0e0,color:#222222
  class A,G app
  class B,C,E,F rte
  class D bus
```
*The RTE runs the orange steps, called transformers. The components only see `Rte_Write`, `Rte_Read` and a return code.*

A **transformer** takes a block of bytes or a data element from the RTE and returns a changed version.
Several transformers form a **chain**. A chain can hold at most one transformer of each class:

| Class | Task |
|---|---|
| Serializer | Turns a data element into a byte array |
| Safety | Detects unintended changes. The **E2E transformer** belongs here. |
| Security | Detects intended changes |
| Custom | Anything the standard does not define |

The E2E library works on bytes, so serialization comes first. On the receiving side the order is reversed.

##### Two functions per protected data element

The generator creates a pair of functions for each protected data element:

- `E2EXf_<transformerId>` moves the bytes to make room for the header and calls the protect function of the
  profile.
- `E2EXf_Inv_<transformerId>` calls the check function, maps the result to a general status, runs the
  E2E state machine and removes the header.

Before that, `E2EXf_Init` must have initialized all counters and states. Without it, every call
returns a hard error.

A transformer works **in place** (one buffer for input and output) or **out of place** (two buffers).
The first transformer of the sender and the last one of the receiver must work out of place. They
must not change the component's own data and must write into its buffer.

##### Reading the return code

| Range | Kind | What the RTE does |
|---|---|---|
| `0x00` | Success | Continues |
| `0x01` to `0x7F` | Soft error | Continues the chain and reports the code |
| `0x80` to `0xFF` | Hard error | Stops the chain. There is no usable output. |

On the receiver, the high digit is the state of the state machine: 0 valid, 2 no data, 3 init,
4 invalid. The low digit is the result for this message: 0 OK, 1 repeated, 2 wrong sequence,
3 error, 5 no new data. So `0x40` means "this message is good, but the communication is still
invalid". Two codes stand outside this pattern: `0x77` and `0xFF` report a soft and a hard runtime
error.

A soft error does **not** stop the data. The component gets the damaged value and must look at the code.

##### Three routes to the same library

| Route | Who calls the library | Code needed for the call |
|---|---|---|
| Transformer | The RTE | Produced by the E2EXf generator |
| Protection wrapper | The component, through functions around `Rte_Read` and `Rte_Write` | An extra wrapper layer per component |
| COM callout | A COM callout, one per I-PDU | An extra callout per I-PDU |

#### 2. In the Reference Package

The transformer module is generated, but it is **empty**. The generation report lists no
transformation. `_neoout/E2EXf.c` contains only the version, init and de-init functions, and the
internal init function does nothing. The return code constants exist in `_neoout/E2EXf_Types.h`, but
the linker map has no symbol of the module.

The package uses the **COM callout route** and takes only the configuration, the state objects and
a few functions from the wrapper module.

| Point | Standard wrapper or callout | This package |
|---|---|---|
| What the wrapper does | Calls the E2E library and the RTE | Calls only the library and works on raw bytes |
| Where received data is checked | Inside the COM callout | In a scheduled function after the callout |
| How bad data is stopped | The callout returns `FALSE` | The scheduled function does not call `Com_ReceiveSignalGroup` |

##### Receive path

1. COM calls the receive callout. It copies the bytes to a buffer and marks new data in the check state.
   The decision comes later, in step 4.
2. The scheduled function in `_neoout/neocomscl_coor_pdu_cfg.c` runs next. If a message arrived or a timeout
   expired, it calls the profile 2 check (note 02). Otherwise the status is simply "no new data".
3. It gives the status to the error monitor and reads back the combined result.
4. Only an error-free result leads to `Com_ReceiveSignalGroup`. Otherwise the signals in COM keep
   their earlier values.
5. Good or bad, the result goes to the second monitoring level and to the layer above.

##### Transmit path

`_neoout/NeoComScl_NetMtrx_TxCallout.c` has a callout for each of the eight messages. The COM
configuration decides when it runs:

| Messages | Who protects the message on the generated route |
|---|---|
| Three | The callout, inside COM's send function, before `PduR_ComTransmit` |
| One | The callout, inside `Com_TriggerTransmit`, when the bus interface fetches the data |
| Four | A second, independent monitoring level. The callout does not run. |

The last four carry values that the second level must approve:

1. COM skips the callout and passes the message to the PDU Router without protection.
2. The router gives it to a module in `NeoMo`, which is connected as a complex driver. It copies the message
   and writes its own monitored values into the copy.
3. It sets its own counter and computes the CRC with its own code. If a consistency check fails, it
   makes the CRC wrong, so receivers reject the message.
4. It sends the copy through the PDU Router to the bus interface. When the bus interface fetches the data
   later, it gets this copy and not the buffer of COM.

The callouts of these four are a safety net. They protect the message and then make the CRC wrong
**on purpose**. If the bus interface ever fetched the data from COM directly, every receiver would reject it.

#### 3. Worked Example

A serializer without its own header produces 8 bytes. The E2E transformer uses profile 4, whose header has
12 bytes: length 2, counter 2, data ID 4 and CRC 4. The header length is set to 12 × 8 = 96 bits.

**Sender.** The transformer places the header before the payload. The output length is
8 + 96 / 8 = **20 bytes**. COM must have room for 20 bytes. The header takes 12 / 20 = 60 % of
the message.

**Receiver.** The inverse function gets 20 bytes and returns 20 − 12 = 8 bytes to the deserializer.
Now follow the return code:

| Situation | State | Message result | Code | RTE |
|---|---|---|---|---|
| Normal operation | 0 | 0 | `0x00` | Continues |
| One damaged message, tolerated | 0 | 3 | `0x03` | Continues, soft error |
| Many damaged messages | 4 | 3 | `0x43` | Continues, soft error |
| First good message after that | 4 | 0 | `0x40` | Continues, soft error |
| Only 7 bytes arrive | not available | not available | `0xFF` | Stops, hard error |

In the last row the input is shorter than the 12-byte header, so the function cannot even remove it.

In row four the component must still not use the data. A test for "low digit is zero" would be
wrong. In row two the state is valid, but these bytes are damaged. The component should keep the last
good value.

#### 4. Elsewhere

- **SOME/IP on Ethernet:** the serializer puts its own header first. The E2E transformer can copy
  this header to the front and place the E2E header after it.
- **Protection wrapper:** useful when the RTE is not developed to the needed safety level, because the component
  protects its data itself. Every such component then has extra glue code.
- **COM callout:** useful for existing signal-based networks. COM and the RTE must then be
  trustworthy, because the data is unprotected above COM.
- **Transformer:** no hand-written glue code, but the RTE must be suitable for the safety level.

**Related**
- [02 · E2E profiles and state machine](02_e2e_profiles_and_state_machine.md)
- [COM](../../08_Communication-Stack/01_learning/02_com.md)
- [PDU Router](../../08_Communication-Stack/01_learning/03_pdu_router.md)
- [Protected communication in the reference package](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/07_Protected-Communication/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
