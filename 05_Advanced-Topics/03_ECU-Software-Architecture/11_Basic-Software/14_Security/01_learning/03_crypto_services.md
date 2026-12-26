---
id: ecu-bsw-security-n-03-crypto-services
title: Crypto services
kind: concept
packages: [NeoSecServices]
sources:
  spec:
    - { release: R19-11, document: SWS_CryptoServiceManager, section: "4.3, 5" }
    - { release: R19-11, document: SRS_CryptoStack, section: "4.1, 5.1.1.2.1" }
    - { release: R19-11, document: EXP_UtilizationOfCryptoServices, section: "4.2, 4.3" }
  code:
    - { package: NeoSecServices, path: "NeoSecServices" }
status: reviewed
---

# Cornell Notes

## Topic: Crypto services

### Cue Column
- Which service fits which goal?
- Why does a hash alone not protect a file against an attacker?
- When is a signature worth its higher cost?
- What does the service layer not decide for you?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  Q{"What must be true?"}
  Q -->|"nobody else can read it"| E["Encryption"]
  Q -->|"it was not changed,<br/>and I know the source"| K{"Who checks it?"}
  Q -->|"nobody can guess it"| R["Random numbers"]
  K -->|"a partner that<br/>shares a secret"| M["MAC"]
  K -->|"many receivers<br/>without a secret"| S["Digital signature"]
  E --> N["Add authentication:<br/>authenticated encryption"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef ask fill:#e0e0e0,color:#222222
  class E,R,M,S,N svc
  class Q,K ask
```
*Start with the property you need. The algorithm comes last.*

##### The tools and their limits

| Tool | Gives you | Does not give you | Common examples |
|---|---|---|---|
| Hash | A short fingerprint of any data | Proof of the source. Everybody can compute it | SHA-2, SHA-3 |
| MAC | Proof that a holder of the secret key made it | Proof *which* holder. All of them can make it | CMAC, HMAC |
| Signature | Proof from one private key, checkable with a public key | Speed and short size | RSA, Ed25519 |
| Encryption | Confidentiality | Detection of changes | AES in counter mode |
| Authenticated encryption | Confidentiality and detection of changes | Protection if a nonce is used twice with one key | AES-GCM |
| Random numbers | Values nobody can predict | Anything, if the seed is weak | True generator plus deterministic generator |

A **nonce** is a number used only once. Counter-based modes depend on this rule.

The MAC is the usual choice for messages on a vehicle bus: it is short and fast, and sender and receiver
already share a key. The signature is the usual choice for software: millions of vehicles check it, and none
of them may hold anything that could create it.

##### What a service layer adds

A crypto service manager gives all callers one interface. The caller names a prepared job, and the
configuration decides the algorithm, the key and the place of execution. This has three consequences:

- **Exchange.** An algorithm can often be replaced without a change in the callers. This is **crypto agility**. It
  matters because a vehicle lives longer than some algorithms do. Leave room in message formats and in
  memory, because a new algorithm often needs longer keys and signatures.
- **Economy.** Functions that nobody uses are left out of the program. AUTOSAR requires this.
- **Review.** All uses of cryptography are listed in one place and can be checked against the threat analysis.

##### What it leaves to you

The AUTOSAR specification says openly that Csm has no user management. It does not check *who* calls a
service. If only some callers may use a job, the design must ensure it in another way: with memory
partitions, with separate jobs and keys, or with checks in the driver.

Three rules help in every design:

1. **Do not invent algorithms or formats.** Use public ones with public review.
2. **One key, one purpose.** Then a problem in one function stays there.
3. **Fail closed.** The state "verified" exists only after a check that ran and succeeded. An error, a timeout
   and a refused job all count as "not verified".

#### 2. In the Reference Package

The crypto services belong to
[`NeoSecServices`](../../../18_Package-Atlas/17_AUTOSAR-Libraries/README.md), cluster 17 AUTOSAR Libraries, with
the public AUTOSAR modules Csm, CryIf and Crypto. The same package also contains SecOC, KeyM and
IdsM. In the AUTOSAR model, Csm passes a request to CryIf, and CryIf passes it to the right crypto driver.
How jobs, queues and drivers work together is explained in the
[Crypto stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md) topic.

This note does not say which algorithms or services a particular build uses or how it is protected.

#### 3. Worked Example

A **toy hash** makes the difference between a hash and a MAC visible. It is invented and has no security at all.
Start with 7. For every byte *b*, compute the new value as (old value × 5 + *b*) mod 97.

| Data | Step 1 | Step 2 | Result |
|---|---|---|---|
| 12, 30, 5 | 47 | 71 | **69** |
| 12, **31**, 5 | 47 | 72 | **74** |

One changed byte gives another result, so the hash finds the change. Now suppose that the data and the hash
travel together. Someone changes 30 to 31, computes 74 and replaces the hash as well. The receiver computes 74
too and sees no problem. The hash finds accidents. It does not find an attacker.

**The keyed version.** Sender and receiver replace the start value 7 with a shared secret, 40. The
original data now gives 18, 23 and the tag **23**. A person without the secret cannot run the calculation
from the start.

The toy still fails for another reason. The change from 30 to 31 moved the hash by 5, from 69 to 74. It moves
the tag by 5 as well, from 23 to 28. The effect of a change is predictable, so the secret does not help.
In a real MAC, every bit of the result depends on the data and the key in a way that nobody can
predict. This is why self-made cryptography is a risk even if it looks complicated.

**How long must a tag be?** Take an invented tag length of 30 bits. A random tag is right with a chance of 1 in 2³⁰, which
is 1 in 1,073,741,824. At 100 attempts per second, 2³⁰ attempts take 10,737,418 seconds, or about 124 days. A
receiver that counts failures and reacts would notice this long before. So the tag length and the reaction
to failures belong to the same decision.

#### 4. Elsewhere

Linux systems often use OpenSSL or the kernel's crypto interface. Small devices use libraries such as Mbed TLS,
or the crypto interface of Arm's Platform Security Architecture, which also
addresses keys by identifier. AUTOSAR Adaptive has its own crypto interface, `ara::crypto`.

**Related**
- [04 · Key manager](04_key_manager.md)
- [08 · Intrusion detection](08_intrusion_detection.md): what to do with failed checks
- [Cryptography](../../../../../02_Software/15_Embedded-Security/02_Cryptography/README.md)
- [Secure onboard communication](../../07_Protected-Communication/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
