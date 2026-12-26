---
id: ecu-bsw-security-n-05-secure-boot
title: Secure boot
kind: concept
packages: [NeoSecuMgr]
sources:
  spec:
    - { release: R19-11, document: SRS_CryptoStack, section: "4.1, 5.1.1.4.8, 5.1.1.4.9" }
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.3, 7.11.1" }
  code:
    - { package: NeoSecuMgr, path: "NeoSecuMgr" }
status: reviewed
---

# Cornell Notes

## Topic: Secure boot

### Cue Column
- Why must the first link of the chain be unchangeable?
- What is the difference between a check that stops and a check that only records?
- Where does the start-up time go?
- What should an ECU do when the check fails?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  R["Root of trust<br/>cannot be changed"] -->|"checks"| B["Bootloader"]
  B -->|"checks"| A["Application<br/>and data"]
  A --> G["Normal operation"]
  R -->|"check fails"| X["Defined reaction"]
  B -->|"check fails"| X
  classDef root fill:#ffe4b3,color:#3d2a00
  classDef sw fill:#cfe8ff,color:#17324d
  classDef bad fill:#ffd6d6,color:#512321
  classDef ok fill:#d9f2d9,color:#193c2c
  class R root
  class B,A sw
  class X bad
  class G ok
```
*Each stage checks the next one before it hands over control. Nobody checks the first stage.*

Secure boot answers one question at every start: **is this still the software that the manufacturer
released?** Each stage verifies the next stage before running it. This is the **chain of trust**.

The chain needs a beginning that is trusted without a check, the **root of trust**. It consists of a little code
and a reference value, such as a public key or its hash. Both must be unchangeable, for example in ROM or in
one-time programmable memory. If the reference can be rewritten, the whole chain proves nothing.

A checksum is not enough here. It finds a damaged bit. Whoever changes the software on purpose can also
compute a new checksum. The check needs a signature or a MAC with a protected key.

##### Decisions for the architect

| Decision | Option 1 | Option 2 |
|---|---|---|
| Proof | **Signature:** only a public key in the ECU, slower | **MAC:** faster, needs a secret in protected hardware |
| Moment | **Before the start:** safest, costs time | **In parallel:** starts at once, unchecked code runs for a while |
| Result | **Enforce:** failed software does not run | **Measure:** the result is recorded and used later |
| Coverage | **Everything**, including data | **Critical parts first**, the rest later |

A mixture of both proofs is common. The ECU checks the signature once, during the installation. Then the HSM
computes a MAC with a key that never leaves it. At each start only the fast MAC is checked.

The "measure" option is also called **authenticated boot**. The software starts in any case, but an HSM can refuse
to use certain keys after a failed check. The ECU runs, and its partners do not accept its messages.

##### When the check fails

The reaction needs as much thought as the check. A changed bit can come from an attack or from an ageing memory
cell. The ECU usually cannot tell the difference.

- Stay in a small, checked program that can only receive a genuine update.
- Start a second, checked copy of the software if there is one.
- Record the event so that somebody learns about it.
- Avoid an endless restart loop. It helps nobody and may drain the battery.

##### What secure boot does not do

It checks the software at the start. It does not find an error in genuine software, and it does not see an
attack at run time. It also accepts an *old* genuine release with a known weakness, unless a version check is
added ([note 07](07_software_update.md)). And data that is excluded from the check, such as learned values,
must be treated as untrusted input by the application.

#### 2. In the Reference Package

Secure boot is one of the subjects of
[`NeoSecuMgr`](../../../18_Package-Atlas/12_Infrastructure/README.md), cluster 12 Infrastructure in the layer map. The
start of an ECU in general is the topic [Startup and Shutdown](../../../08_Startup-and-Shutdown/README.md).

AUTOSAR leaves the first stages open: the bootloader is outside the standard. The state manager EcuM offers functions to
select and read the boot target, and its specification expects a reset between two separate program images.

This note makes no statement about whether or how a particular build checks its software at the start.

#### 3. Worked Example

**A toy chain.** It uses the invented toy hash from [note 03](03_crypto_services.md): start with 7, then
(old value × 5 + byte) mod 97. It has no real security. The numbers only show how the links depend on
each other.

- The application consists of the bytes 8, 3, 20. Its hash is 43.
- The bootloader consists of the bytes 12, 30, **43**. The last byte is the expected hash of the
  application. The hash of the bootloader is 10.
- The root of trust holds the number **10** in unchangeable memory.

| Change | Check of the bootloader | Check of the application |
|---|---|---|
| None | 10 = 10, passed | 43 = 43, passed |
| Application byte 3 becomes 4 | 10 = 10, passed | 48 ≠ 43, **failed** |
| The same, and the bootloader now expects 48 | 15 ≠ 10, **failed** | not reached |

Every attempt to repair one link breaks the link before it. The last link cannot be repaired, because the 10 is
unchangeable. This also shows a cost: a new application would need a new bootloader. Real systems therefore
store a public key instead of a hash. Then every correctly signed application passes.

**The time budget.** The start-up may take 150 ms for all checks. The hardware reads and hashes 32 MiB per
second, and one signature check takes 4 ms. All values are invented.

| Part | Size | Hash time |
|---|---|---|
| Bootloader | 512 KiB | 15.6 ms |
| Application | 6 MiB | 187.5 ms |

Checking everything first takes 15.6 + 187.5 + 2 × 4 = **211 ms**. That is too long. The team divides the application
into a critical part of 2 MiB and a rest of 4 MiB, each with its own signature. Before the start, the ECU checks the
bootloader and the critical part: 15.6 + 62.5 + 2 × 4 = **86 ms**. The rest follows in 125 + 4 = 129 ms while
the critical part already runs.

The plan has a condition: the critical part must not call or trust the rest before the second check is
finished. This is a design rule for the whole software, not only for the boot stage.

#### 4. Elsewhere

PCs use UEFI Secure Boot with signatures, and a platform module to record measurements. MCUboot is an open
bootloader for small devices that checks a signature and supports two image slots. Many microcontrollers bring a
first check in ROM.

**Related**
- [02 · HSM firmware and driver](02_hsm_firmware_and_driver.md)
- [07 · Software update](07_software_update.md)
- [Post-build](../../../07_Post-Build/README.md): the steps after linking
- [Secure boot and firmware update](../../../../../02_Software/15_Embedded-Security/03_Secure-Boot-and-Firmware-Update/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
