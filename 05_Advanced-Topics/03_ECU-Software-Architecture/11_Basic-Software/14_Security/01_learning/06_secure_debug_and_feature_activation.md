---
id: ecu-bsw-security-n-06-secure-debug-and-feature-activation
title: Secure debug and feature activation
kind: concept
packages: [NeoSecuMgr]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.3.4.11, 7.3.4.13, 7.5.2.8, 7.5.2.10, 7.5.2.10.3" }
    - { release: R19-11, document: SRS_CryptoStack, section: "5.1.1.4.4, 5.1.1.4.8" }
  code:
    - { package: NeoSecuMgr, path: "NeoSecuMgr" }
status: reviewed
---

# Cornell Notes

## Topic: Secure debug and feature activation

### Cue Column
- What do opening a debug port and selling a feature have in common?
- Why does the ECU send a fresh number first?
- Which facts must a permission contain?
- Why should a debug permission end by itself?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant T as Tool
  participant B as Backend with private key
  participant E as ECU with public key
  T->>E: ask for a permission
  E-->>T: device identity and fresh random number
  T->>B: who I am, which device, what I need
  Note over B: check the person and the reason, write a log
  B-->>T: signed permission
  T->>E: signed permission
  Note over E: check signature, identity, number, scope
  E-->>T: accepted or refused
```
*The ECU trusts the backend, not the tool. The backend decides about people.*

Both subjects are the same problem. By default something is closed: a debug port or a paid function. An
authorised party must be able to open it, on one device, for a defined purpose.

##### Why debug access is special

A debug port can read memory, stop the processor and change values. Developers need it every day. In the field it
would bypass almost every other protection. Closing it forever is safe but has a price, because a supplier
could then no longer analyse a returned unit. So the access depends on the **life cycle** of the device.

| Phase | Debug access |
|---|---|
| Development | Open, with development keys only |
| Production | Closed at a defined step of the line |
| Field | Closed |
| Analysis of a returned unit | Opened by a signed permission for this unit |

Moving forward through the phases should be simple, and moving back impossible. An analysed unit must not return
to a vehicle. A good design also makes the operational keys unusable before the port opens.

##### Challenge and response

The method is general. The checking side sends a **challenge**, a fresh random number. The other side
returns a **response** that only the owner of a key can compute from it. The key itself is never sent, and a
recorded response is useless next time, because the next challenge is different.

UDS, the diagnostic protocol of ISO 14229, has two services for this:

| Service | Idea | In AUTOSAR R19-11 |
|---|---|---|
| `0x27` SecurityAccess | The ECU sends a *seed*, the tester returns a matching *key* | Dcm manages levels, failed attempts and delays. The calculation belongs to the project |
| `0x29` Authentication | The tester shows a certificate and proves that it owns the private key | Dcm uses KeyM and Csm. It supports the certificate variant |

The second service has an advantage in a large organisation: tools do not share one secret. Each has a certificate
with a role and an end date.

##### Feature activation

A vehicle may leave the factory with functions that a customer can order later. A signed permission, often
called a **token**, activates them. The same questions arise again, plus some new ones:

- **Binding.** The token names one vehicle or ECU. Otherwise one purchase would serve everybody.
- **Duration.** For a limited time, the ECU needs a time source that the user cannot turn back.
- **Repair.** A replaced ECU needs a new token without a new payment.
- **Safety.** A change takes effect only in a safe state, never in the middle of a drive.
- **Integrity.** The ECU checks the token again at each start, not only a stored "yes" bit.

#### 2. In the Reference Package

Both subjects belong to [`NeoSecuMgr`](../../../18_Package-Atlas/12_Infrastructure/README.md), cluster 12
Infrastructure in the layer map. The two UDS services of part 1 are public standards. How a diagnostic stack handles
services in general is the topic [Diagnostic communication](../../08_Diagnostic-Communication/README.md).

This note explains the general idea. It does not describe the access methods, the states or the protection of a
particular build.

#### 3. Worked Example

**Checking a permission.** The device is invented. Its identity is 4711. For this session it sent the random number
82. It checks four rules and opens only if all are true.

| Permission | Signature | Device | Number | Requested action allowed? | Result |
|---|---|---|---|---|---|
| P1 | valid | 4711 | 82 | read trace: yes | **Accept** |
| P2 | valid | 4712 | 82 | read trace: yes | Refuse: another device |
| P3 | valid | 4711 | 57 | read trace: yes | Refuse: from an earlier session |
| P4 | valid | 4711 | 82 | write memory: no | Refuse: outside the scope |

P2, P3 and P4 all have a **valid** signature. The signature proves who wrote the permission. It does not prove that
the permission fits this device, this moment and this action. A check that stops after "signature valid" is one of
the classic design errors.

**How much do attempt limits help?** An ECU allows 3 wrong responses. Then it waits 10 minutes. That gives at most
3 × 144 = **432** attempts per day. Every attempt has to answer a new challenge, so a wrong guess rules nothing out. With N
possible values, a guess needs N attempts on average.

| Length of the response | Possible values | Average time to guess |
|---|---|---|
| 16 bit | 65,536 | 65,536 / 432 ≈ 152 days |
| 32 bit | about 4.29 × 10⁹ | about 27,200 years |

The delay is only effective if it survives a power cycle. AUTOSAR Dcm can therefore hand the attempt
counter to the application for storage, and start with a delay after boot. And the calculation covers guessing only. If a shared secret leaks
from one tool, no attempt limit helps. This is the strongest argument for individual certificates.

#### 4. Elsewhere

Arm has published a specification for authenticated debug access (ADAC) that uses a challenge, certificates and a signed
token. Some microcontrollers offer a password for the
debug port. This is simple, but a password is the same every time and can be recorded. For very sensitive
devices, the port is disabled permanently and the analysis relies on built-in logs.

**Related**
- [04 · Key manager](04_key_manager.md)
- [09 · Immobiliser and access](09_immobiliser_and_access.md): roles and access levels
- [Diagnostic stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)
- [UDS and OBD](../../../../../03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
