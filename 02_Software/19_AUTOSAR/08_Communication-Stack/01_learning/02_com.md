---
id: ar-communication-stack-n-02-com
title: Com
kind: concept
packages: [NeoComServices, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_COM, section: "7.2.3, 7.3.3, 7.3.5, 7.3.6.1, 7.4, 7.8, 7.9, 8.3.3.1, 8.3.3.3, 8.4.2, 8.5.2, 10.1.9, 10.1.14" }
  code:
    - { package: NeoComServices, path: "NeoComServices/Com/Com_SendSignal.c" }
    - { package: NeoComServices, path: "NeoComServices/Com/Com_ReceiveSignal.c" }
    - { package: NeoComServices, path: "NeoComServices/Com/Com_RxIndication.c" }
    - { package: configuration_output, path: "_neoout/Com_Model_Export.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Com

### Cue Column
- Where do the bits of a signal belong?
- When does a write lead to transmission?
- How can several fields change together?
- Can a new I-PDU carry an old reading?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant R as RTE
  participant C as Com
  participant P as PduR
  R->>C: Com_SendSignal with 7100
  C-->>R: E_OK
  R->>C: Com_SendSignal with 7200
  C-->>R: E_OK
  Note over C: Periodic transmission becomes due
  C->>P: PduR_ComTransmit with the I-PDU
  P-->>C: Request accepted
```
*Two writes reach the same pending signal before the next periodic transmission. The outgoing I-PDU carries 7200 counts for that signal.*

A wheel sensor updates its reading twice while the network trace shows just one transmission. To decide
whether anything went missing, ask what the sender promised. A display might need the latest speed every
20 ms. Sending each change individually would give the display a different service.

AUTOSAR **Com** connects the signal view used by the runtime environment (RTE) to the interaction layer
protocol data units (I-PDUs) exchanged with the PDU Router (PduR). Several signals can share an I-PDU.
For each one, the configuration answers two separate questions. Where does its value fit in the payload?
What should happen when someone writes a new value?

##### Locate the field

Start with an ordinary unsigned integer signal. Look up its type, bit position, size and byte order. The
type tells you how to interpret the number supplied to Com. The field width determines how many bits
travel. A value held in a 16-bit variable could occupy only 12 bits in a message. The other four bits of
those two bytes might belong to another signal.

| Setting | Example | How to use it |
|---|---|---|
| `ComSignalType` | `UINT16` | Interpret the supplied value as unsigned |
| `ComBitPosition` | 0 | Start at bit zero for this little-endian field |
| `ComBitSize` | 16 | Use two complete bytes here |
| `ComSignalEndianness` | `LITTLE_ENDIAN` | Place the low byte first |

These settings tell you how to recover a raw number. Converting that number to a speed also requires the
agreed scale and offset. Check the raw data first. A correct count displayed in the wrong unit calls for
a different investigation from a count whose bytes have been reversed.

##### Separate writes from transmission requests

Suppose an active transmit I-PDU uses periodic transmission. Its speed signal has the `PENDING` transfer
property. A successful `Com_SendSignal` updates the value for transmission. The signal itself supplies no
trigger. If the sender writes twice between successive transmissions, the later value can replace the
earlier one before PduR sees either.

For a different design, consider a `TRIGGERED` signal in an I-PDU operating in `DIRECT` mode. Writing
that signal can initiate transmission. Check the configured minimum delay between transmissions before
predicting when the next request can go out. Also check repetitions before inferring the number of
application writes from a trace. One trigger can account for several transmissions.

The I-PDU must be active. If it belongs to several I-PDU groups, starting any one of them activates it.
Stopping just one can leave it running through another group. For an I-PDU assigned to no group, Com
starts it at initialization.

##### Keep related fields together

A speed and its quality flag may need to describe the same measurement. Updating the two independently
leaves a window where a periodic send could pair the new speed with the preceding sample's quality. A
**signal group** provides a way to transfer related values together.

With the shadow buffer API, write each group signal into a staging area using `Com_SendSignal`. Then call
`Com_SendSignalGroup` to copy the group into the I-PDU together. The receiver can use
`Com_ReceiveSignalGroup` to take a snapshot before reading the members with `Com_ReceiveSignal`. This
keeps the member reads consistent even if another I-PDU arrives between them. The producer still has to
assemble a meaningful pair before committing it.

##### Check what the receiver accepted

For an ordinary interface route, PduR delivers an incoming I-PDU through `Com_RxIndication`. Depending on
configuration, Com can defer signal processing to a main function. A read immediately after arrival can
therefore precede processing of the new payload.

An optional **update bit** adds another check. When a complete I-PDU arrives with that bit clear, Com
disregards the corresponding signal or group. Other fields can still update. A set bit can accompany a
repeated numeric value, as when a wheel stays at a steady speed.

If reception deadline monitoring is enabled, inspect the timeout action too. With `NONE`, expiration
leaves the stored value in place. A display holding a steady number provides little evidence of freshness
by itself.

#### 2. In the Reference Package

In the reference package, `_neoout/Com_Model_Export.arxml` describes every signal and every I-PDU. Follow a
`ComIPduSignalRef` to see which field belongs to which payload. To measure a configuration, count the
definition references ending in `ComSignal` and `ComIPdu`. An **invented** project with 32 of the former
and 9 of the latter has about 3.6 signals per I-PDU. Such counts describe configuration entries across
the export. An active network trace can cover a much smaller subset.

In `NeoComServices/Com`, compare the service entry points in `Com_SendSignal.c` and `Com_ReceiveSignal.c`
with the incoming PDU callback in `Com_RxIndication.c`.

#### 3. Worked Example

In the wheel-speed example, the measured speed is 72 km/h. The agreed resolution is 0.01 km/h per count
with zero offset. Divide 72 by 0.01 to obtain 7200 counts, or `0x1C20`. For the little-endian field in
the table, expect `0x20` in payload byte zero and `0x1C` in byte one.

A display reports 82.20 km/h. Interpreting the same two bytes in reverse order gives `0x201C`, or 8220
counts. That result reproduces the symptom. Compare the receiver's byte order with the sender's and check
the raw count at the receiver before changing the scale.

#### 4. Elsewhere

A weather station might sample the temperature once a second and publish a report every minute. A
latest-value field can answer how warm it was at publication time. To recover the highest temperature
attained during the minute, the station would have to retain additional information between reports.

**Related**
- [01 · PDU concept and stack overview](01_pdu_concept_and_stack_overview.md)
- [03 · PDU Router](03_pdu_router.md)
- [09 · I-PDU multiplexer and Large Data COM](09_ipdu_multiplexer_and_large_data_com.md)
- [RTE API](../../04_RTE/01_learning/02_rte_api.md)
- [Software components and the VFB](../../03_Software-Components-and-VFB/README.md)
- [Reference package · Com Services](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/04_Com-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
