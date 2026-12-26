---
id: ar-crypto-stack-n-02-secure-onboard-communication
title: Secure onboard communication
kind: concept
packages: [NeoSecServices, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_SecureOnboardCommunication, section: "7.1.1.1, 7.1.1.2, 7.1.1.3, 7.1.2, 7.1.3, 7.1.3.1, 7.1.4, 7.2, 7.4, 7.5, 11.1, 11.2" }
  code:
    - { package: configuration_output, path: "_neoout/SecOC.c" }
    - { package: configuration_output, path: "_neoout/SecOC_PduRIF.c" }
    - { package: configuration_output, path: "_neoout/SecOC_Prv.c" }
    - { package: configuration_output, path: "_neoout/SecOC_Prv_CryptIF.c" }
    - { package: configuration_output, path: "_neoout/SecOC_Prv_FreshIF.c" }
status: reviewed
---

# Cornell Notes

## Topic: Secure onboard communication

### Cue Column
- Which two attacks does a message authentication code alone stop, and which one does it not stop?
- Why does the bus carry only a few bits of the freshness value?
- What does the receiver do with a message whose check fails?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant U as COM
  participant R as PduR
  participant S as SecOC
  participant F as Freshness manager
  participant C as Csm
  U->>R: transmit authentic I-PDU
  R->>S: SecOC_IfTransmit
  S-->>R: E_OK, data copied
  R-->>U: E_OK
  Note over S: next transmit main function
  S->>F: get freshness for transmission
  S->>C: Csm_MacGenerate
  C-->>S: authenticator
  S->>R: transmit secured I-PDU
  R->>R: route to a bus interface or transport protocol
```
*SecOC sits next to the PDU Router. COM and the bus modules do not notice it.*

A receiver on a vehicle bus cannot see who sent a message. Secure Onboard Communication (SecOC) adds
a proof to selected messages. Sender and receiver share a secret key. The sender computes a
**message authentication code** (MAC) over the data. Only someone with the key can produce a
matching MAC. So the receiver notices a forged message and a changed one.

A MAC alone does not stop a **replay**. An attacker can record a valid message and send it again
later. SecOC therefore includes a **freshness value**, for example a counter that both sides follow.
An old message carries an old value and fails the check.

SecOC does not encrypt. Everyone on the bus can still read the data.

##### What is on the bus and what is in the MAC

| Item | Used to compute the MAC | Sent on the bus |
|---|---|---|
| Data ID (16 bit) | yes | no, both sides know it from their configuration |
| Authentic I-PDU (the original message) | yes, or a configured part of it | yes, complete |
| Freshness value | yes, complete | only the lowest bits, or none |
| MAC, also called authenticator | it is the result | only the highest bits |

The result is the **secured I-PDU**. An optional header comes first, then the authentic I-PDU, the
truncated freshness value and the truncated MAC. The Data ID ties the MAC to one message. An
attacker cannot copy a valid MAC from another message with the same content.

With an asymmetric method, a signature replaces the MAC. A signature cannot be truncated, because
the receiver needs all of it for the check.

##### The receive side

1. SecOC copies the secured I-PDU and returns. The next receive main function continues.
2. It splits the message into data, freshness bits and MAC bits.
3. It asks the freshness manager for the complete freshness value.
4. It builds the same input as the sender and lets Csm verify the MAC.
5. It reports the result.
6. If the check passed, it hands the authentic I-PDU to the PDU Router, which passes it to COM.

If the check still fails after the permitted attempts, SecOC drops the message. COM sees no error,
only a missing message. So the receiving function needs a timeout or a safe substitute value.

Two counters limit the attempts. The **build counter** counts problems before a check was possible,
such as a busy Csm. The **verify counter** counts checks that ran and failed. SecOC repeats the work
in the next main function call until a counter reaches its limit.

#### 2. In the Reference Package

The SecOC code is generated into `_neoout`. `SecOC_PduRIF.c` holds the functions that PduR calls.
They copy data only. The receive and transmit main functions in `SecOC.c` do the work as a state
machine per message. They are called from two different OS tasks, so the two directions run at
different times.

| Point | The standard says (R19-11) | This package does |
|---|---|---|
| Freshness manager | Outside SecOC, reached by C calls or through the RTE | A component outside `NeoSecServices`, reached by C calls |
| Truncated freshness for sending | SecOC sends the lowest bits | SecOC asks for the complete value and cuts it itself |
| Retry after a failed attempt | In the next main function call | The same |
| Verify result before the check | Not prescribed in the sections cited here | Set to "not verified" before Csm is called |

The last row is a good habit to copy. If the crypto call returns early or never writes a result, the
variable still says that the message is not trusted.

The code also clears the buffer with the authenticator after use. Its state machine has a waiting
state for asynchronous Csm jobs, so it supports both kinds of jobs from [note
01](01_csm_cryif_crypto_driver.md).

This note describes how the module works. It makes no statement about what a particular build
enables.

#### 3. Worked Example

All values are invented to keep the arithmetic short. They are not from a standard profile, and the
note makes no statement about lengths in the package. The message has 8 bytes. The complete counter
has 32 bits. The bus carries 4 freshness bits and 36 MAC bits.

**Size.** Freshness and MAC bits need 4 + 36 = 40 bits, or 5 bytes. The secured I-PDU has 8 + 5 =
**13 bytes**. It no longer fits into a classic CAN frame with 8 data bytes. The MAC input holds
2 + 8 + 4 = **14 bytes**, because it includes the Data ID and the complete counter.

**Rebuilding the counter.** The last accepted counter was 30, or `0x1E`. A message arrives with the
freshness bits `0x3`. The manager can use the counter method from Annex A of the standard:

1. Compare `0x3` with the stored lowest four bits `0xE`. The new value is not larger, so the lower
   part wrapped.
2. Add 1 to the upper part: `0x1` becomes `0x2`.
3. Join both parts: `0x23`, or **35**.

The sender used 31 to 34 for messages that got lost. The check still passes, because the receiver
found the right complete value. Four bits distinguish 16 values, so the method bridges up to 15 lost
messages in a row. Keeping both sides in step is the job of the freshness manager, not of SecOC.

**Replay.** Now an attacker repeats the old message with counter 30 and bits `0xE`. The stored
counter is 35, or `0x23`. `0xE` is larger than `0x3`, so the receiver builds `0x2E`, which is 46.
The recorded MAC was computed with 30. The MACs differ and SecOC drops the message.

#### 4. Elsewhere

End-to-end protection (E2E) also adds a counter and a check value, but its checksum uses no secret.
It finds random errors, not attackers. A system can use both. On Ethernet, IPsec, TLS or MACsec can
protect a whole connection instead of single messages.

**Related**
- [01 · Csm, CryIf and the crypto driver](01_csm_cryif_crypto_driver.md)
- [03 · Key manager](03_key_manager.md) brings the shared keys into the ECU
- [End-to-end protection](../../15_End-to-End-Protection/README.md)
- [Reference package · Security](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/14_Security/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
