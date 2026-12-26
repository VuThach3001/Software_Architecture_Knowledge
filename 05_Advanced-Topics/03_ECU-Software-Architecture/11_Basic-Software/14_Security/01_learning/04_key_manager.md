---
id: ecu-bsw-security-n-04-key-manager
title: Key manager
kind: concept
packages: [NeoSecServices]
sources:
  spec:
    - { release: R19-11, document: SWS_KeyManager, section: "1, 1.1, 5.1, 7, 7.1, 7.1.1" }
    - { release: R19-11, document: SRS_CryptoStack, section: "5.1.2.1.4, 5.1.2.1.5, 5.1.2.3.1, 5.1.2.3.2, 5.1.2.4.2, 5.1.2.5.1" }
    - { release: R19-11, document: SWS_CryptoDriver, section: "7.2.4" }
  code:
    - { package: NeoSecServices, path: "NeoSecServices" }
status: reviewed
---

# Cornell Notes

## Topic: Key manager

### Cue Column
- Which stations does a key pass from its birth to its end?
- How many vehicles are affected when one key becomes known?
- What makes the replacement of an ECU difficult?
- How does an ECU recognise an old key update?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  [*] --> Created: generate or derive
  Created --> Installed: transport and store
  Installed --> Active: prove and enable
  Active --> Installed: replace with a new key
  Active --> Revoked: key is no longer trusted
  Active --> Destroyed: end of life
  Revoked --> Destroyed
  Destroyed --> [*]
```
*The life of a key. An attacker needs only one weak station.*

Good algorithms are easy to get. Good **key management** is harder, because it involves factories, workshops and
many years. Whoever holds a key can do what the key allows. The strength of the algorithm does not change
that.

##### The stations

| Station | Question for the design | Typical weakness |
|---|---|---|
| Create | Inside the ECU or outside? How good is the random source? | Predictable keys |
| Transport | Is the key encrypted for exactly this receiver? | A plain key in a file or an e-mail |
| Install | How does the sender know that it worked? | A key that nobody ever tested |
| Use | Which function may use it, and only for what? | One key for many purposes |
| Replace | How does the ECU recognise an old update? | Replay of an earlier key |
| Revoke | How do all partners learn that a key is bad? | No plan for this case |
| Destroy | Is the old value really gone, in RAM too? | Keys on scrapped parts |

The AUTOSAR requirements cover several rows. Keys can be derived from a common secret, or be generated on board.
A key that is empty or damaged is invalid and must not be used. The key server can get a proof that the
right key arrived. Keys in RAM should be cleared at shutdown. Default values for keys exist as an option,
with system tests during development as the use case. So a release process needs a step that proves that no
such value remains.

##### Who controls the keys?

One authority outside the single ECU decides about the keys. This role is the **key master** or key server. It can be a
backend, or a particular ECU in the vehicle that coordinates the others. The **key manager** (KeyM) in the ECU is its
counterpart. It receives key data, finds the right place and passes it to the crypto services. A second part of KeyM
handles certificates. The R19-11 specification calls itself a skeleton and leaves freedom to the implementation. Many
formats and procedures are therefore a matter of the project.

So the architect must agree on the following with the manufacturer:

1. Which keys exist, and who may create each one?
2. How large is the group that shares a key?
3. What happens at first assembly, at the replacement of an ECU and at its return to the supplier?
4. How does an ECU behave before it has its keys?

##### The replacement problem

A workshop installs a new ECU. The new unit does not know the shared secrets of the vehicle, so its
neighbours reject its messages. Either all partners learn a new common key, or the new unit receives the
existing one. Both need an authorised connection to the key master. A design that forgets this works on
the test bench and fails in the first workshop.

##### Shared keys or certificates

With symmetric keys, both sides hold the same secret. With certificates, each unit has its own private key and a
signed statement about its public key. Then only public data travels. The price is a longer
calculation, longer messages and a new duty: certificates expire, so the ECU needs a trustworthy time
and a plan for renewal.

#### 2. In the Reference Package

KeyM is a public AUTOSAR module name. The module belongs to
[`NeoSecServices`](../../../18_Package-Atlas/17_AUTOSAR-Libraries/README.md), cluster 17 AUTOSAR Libraries. Its
main partner in the AUTOSAR model is Csm: KeyM sets and checks keys through it, and jobs of Csm use them.
The steps of an update session
and the check of a certificate chain are in the
[Crypto stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md) topic.

Nothing here describes the keys, the key process or the protection of a particular build.

#### 3. Worked Example

**How far does the damage reach?** An invented fleet has 100,000 vehicles with 6 ECUs each. One ECU is taken
apart in a laboratory and its symmetric key becomes known.

| Scheme | Keys to manage | ECUs that must no longer trust the key |
|---|---|---|
| One key for the whole fleet | 1 | 600,000 |
| One key per vehicle | 100,000 | 6 |
| One key per pair of ECUs in each vehicle | 15 × 100,000 = 1,500,000 | 2 for each key found |

With 6 ECUs there are 6 × 5 / 2 = **15** pairs. Each ECU then holds 5 keys, so an opened ECU reveals 5 of them.
The other 10 keys of the vehicle stay secret.
The second scheme is a common compromise. The first one is cheap until the first incident. Then the whole
fleet needs new keys at the same time.

**How does an ECU reject an old update?** In this invented scheme, each key update carries a counter
inside the authenticated data. The ECU accepts an update only if the proof is right *and* the counter is larger
than the stored one. The stored value is 4.

| Update | Counter | Proof | Decision | Stored counter |
|---|---|---|---|---|
| A | 5 | right | Accept | 5 |
| A again, recorded and repeated | 5 | right | Reject: 5 is not larger than 5 | 5 |
| B | 6 | wrong | Reject: not genuine | 5 |
| C | 9 | right | Accept: gaps are allowed | 9 |
| D, delayed in transport | 6 | right | Reject: too old | 9 |

Look at update B. The stored counter stays at 5. If the ECU took over the counter before it checked the proof,
a forged update with the largest possible number would block all later updates. The order "check first, then
store" prevents this.

Update D was genuine and is rejected all the same. The key master must learn this. Therefore it reads the
answer of the ECU and does not assume success.

#### 4. Elsewhere

IT systems use a key management service or a central HSM and can replace keys automatically and often.
A vehicle may be offline for months, so its scheme must work without a connection. Smart cards get their first
keys in a protected factory step, the *personalisation*.

**Related**
- [02 · HSM firmware and driver](02_hsm_firmware_and_driver.md): the protected place for keys
- [03 · Crypto services](03_crypto_services.md)
- [07 · Software update](07_software_update.md): a counter against old software
- [Crypto stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
