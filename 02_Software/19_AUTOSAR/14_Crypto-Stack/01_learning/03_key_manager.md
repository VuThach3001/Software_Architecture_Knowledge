---
id: ar-crypto-stack-n-03-key-manager
title: Key manager
kind: concept
packages: [NeoSecServices, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_KeyManager, section: "1, 1.1, 7, 7.1, 7.1.1, 7.2, 7.2.1, 7.2.2, 7.2.3, 7.2.4, 8.3.2, 8.3.3, 8.5.2, 8.6.3, 9.2" }
    - { release: R19-11, document: SWS_CryptoServiceManager, section: "8.3.8.6" }
    - { release: R19-11, document: SWS_CryptoDriver, section: "7.2.4" }
  code:
    - { package: configuration_output, path: "_neoout/KeyM.c" }
    - { package: configuration_output, path: "_neoout/KeyM_Prv.c" }
    - { package: configuration_output, path: "_neoout/KeyM_Prv.h" }
    - { package: configuration_output, path: "_neoout/KeyM_Prv_x509.c" }
    - { package: configuration_output, path: "_neoout/neo_CryptoHSM_KeyElementSet.c" }
    - { package: configuration_output, path: "_neoout/neo_CryptoHSM_KeySetValid.c" }
status: reviewed
---

# Cornell Notes

## Topic: Key manager

### Cue Column
- Csm already has functions to set a key. What does KeyM add?
- When does a new key become usable?
- In which order is a chain of certificates checked?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  K["Key master · backend or another ECU"] -->|"diagnostic request"| A["Dcm and an SWC"]
  A -->|"key name and data"| M["KeyM · crypto key submodule"]
  A -->|"certificate"| Z["KeyM · certificate submodule"]
  M -->|"set element, set valid"| C["Csm"]
  Z -->|"verify signature"| C
  C --> D["CryIf and crypto driver"]
  M -.->|"optional copy"| N["NvM"]
  Z -.->|"stored certificates"| N
  classDef app fill:#cfe8ff,color:#17324d
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  class A app
  class M,Z,C,N svc
  class D ecu
```
*KeyM brings keys and certificates in. Csm and the driver use them.*

SecOC needs the same secret key in several ECUs. A workshop may replace one of them, so its keys
must be installed late in the life of the car. Someone outside, the **key master**, controls this.
The Key Manager (KeyM) is the ECU's counterpart. It takes the delivered data, finds the right Csm
key and puts the material there.

KeyM has two independent submodules. Each one can be switched off completely.

| Submodule | Input | Output |
|---|---|---|
| Crypto key | A key name and key data | An updated, valid Csm key |
| Certificate | A certificate | A status, its elements and a trusted public key |

The R19-11 specification warns that it is a skeleton: not every function is completely specified.
Expect vendors to differ.

##### A key update session

1. `KeyM_Start` opens the session. A configured key handler can check here whether the request is
   genuine.
2. `KeyM_Prepare` is optional and only useful with a key handler.
3. `KeyM_Update` runs once per key. It writes the data as key element 1 of the target Csm key, or
   derives the target key from a common key.
4. `KeyM_Finalize` sets **all** updated keys to valid and closes the session.

`KeyM_Verify` is not a step of the session. It can run at any time and uses a configured crypto job
to prove that a key works. The session can also be configured away. Then each update sets its key
valid at once.

A **key handler** is a set of callbacks that the project writes. It is the place for a
manufacturer's own container format or encryption, because the standard defines neither.

KeyM does not calculate a **key exchange** itself. In an exchange, two sides send each other public
values and each computes the same secret. The calculations are Csm services:
`Csm_KeyExchangeCalcPubVal` and `Csm_KeyExchangeCalcSecret`. KeyM only offers a place to start a
manufacturer's own negotiation, the key handler behind `KeyM_Prepare`.

##### Valid and invalid

A driver key has a state. `KeyElementSet` makes it invalid, and a job with an invalid key returns
`CRYPTO_E_KEY_NOT_VALID`. The key becomes usable when step 4 sets it valid. This is deliberate: a
half-written key must not work.

##### Certificates

Certificates form a chain from a **root** over **intermediate** certificates to the **target**. KeyM
knows the chain from its configuration.

`KeyM_SetCertificate` stores a certificate temporarily for a check. `KeyM_ServiceCertificate`
installs one permanently. Storing starts the **parsing**, which checks the format and the configured
elements. The **verification** is a separate request, for example with `KeyM_VerifyCertificate`. The
standard asks for these steps in this order:

1. Work from the top of the chain to the bottom.
2. Every certificate above must be present, parsed and valid.
3. No certificate may be on the revocation list, if there is one.
4. The issuer field must match the subject field of the certificate above.
5. The current time must lie inside the validity period.
6. The signature must match the public key of the certificate above.

A callback reports the result. Parsing and checking take long, so they belong in the background
function.

#### 2. In the Reference Package

The KeyM source is generated into `_neoout`. This note describes how the module works. It makes no
statement about what a particular build enables.

| Point | The standard says (R19-11) | This package's source does |
|---|---|---|
| `KeyM_Update` | Asynchronous, result through a callback | Puts the request into a queue. The background function takes one request at a time |
| `KeyM_Finalize` | Sets all updated keys valid, and goes on if one of them fails | The same, in the background function. The callback reports the overall result |
| Key derivation | Writes the request data into the source key, then calls `Csm_KeyDerive` | The same |
| Certificate formats | X.509 and others by configuration | One parser for X.509 and one for card-verifiable certificates |

The background function is a chain of small steps. An update without NvM storage needs three
background calls: fetch the request, write the key, then notify. With NvM storage, further calls
wait until NvM has finished. The success callback comes only after that.

The hardware driver follows the valid rule. `neo_CryptoHSM_KeyElementSet.c` clears the valid state
before it writes. It checks the length and the write permission before that, so a refused request
leaves a working key alone.

#### 3. Worked Example

All values are invented. A workshop tool installs four keys in one session and sends each update
right after the previous callback. No key uses NvM storage in KeyM. The background function runs
every 10 ms.

```mermaid
sequenceDiagram
  participant T as Diagnostic handler
  participant M as KeyM
  participant C as Csm
  T->>M: KeyM_Start
  M-->>T: E_OK
  loop four keys
    T->>M: KeyM_Update
    M-->>T: E_OK, request queued
    Note over M: background steps
    M->>C: Csm_KeyElementSet, key is now invalid
    M-->>T: update callback
  end
  T->>M: KeyM_Finalize
  Note over M: background steps
  M->>C: Csm_KeySetValid for each updated key
  M-->>T: finalize callback
```
*The return value accepts a request. Only the callback reports its result.*

Four updates take 4 × 3 = 12 background calls. Finalizing takes 2 more: one fetches the request and
one sets all keys valid. That is 14 calls, or about **140 ms**.

The keys become valid together, in the last call. A key update is therefore planned for a time when no
function needs these keys, for example a workshop session.

Suppose the third update fails because its data is too long. The callback reports the error and the
driver keeps the old third key. The other three keys are new, and finalizing makes them valid. The
standard wants this: one failed key does not stop the others. So the key master must read every
callback and repeat the third key.

#### 4. Elsewhere

A small ECU can receive keys already encrypted for its hardware, as in the Secure Hardware Extension
(SHE) format. The hardware checks and unpacks them, and software never sees the plain key. KeyM
supports this format too. In a fleet with a backend, a public key infrastructure avoids shared
secrets: only public keys and certificates travel.

**Related**
- [01 · Csm, CryIf and the crypto driver](01_csm_cryif_crypto_driver.md)
- [02 · Secure onboard communication](02_secure_onboard_communication.md)
- [NVRAM manager](../../09_Memory-Stack/01_learning/02_nvram_manager.md)
- [Reference package · Security](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/14_Security/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
