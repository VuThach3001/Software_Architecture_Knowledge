---
id: ecu-post-build-n-08-signature
title: Signature
kind: concept
packages: [NeoBootCtrl, NeoCB, NeoSecuMgr, NeoTOOLCONF, binaries, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_CryptoServiceManager, section: "8.3.6" }
    - { release: R19-11, document: SWS_CRCLibrary, section: "7.2.3" }
  code:
    - { package: NeoBootCtrl, path: "NeoBootCtrl/neo_NeoBootCtrl/neobootctrl/hexgen" }
    - { package: NeoCB, path: "NeoCB/FlashConfig" }
    - { package: NeoSecuMgr, path: "NeoSecuMgr" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/DamSev" }
    - { package: logs, path: "_neolog/neobuild/module/asap2" }
status: reviewed
---

# Cornell Notes

## Topic: Signature

### Cue Column
- What does a signature prove that a checksum cannot?
- Who holds the private key, and who holds the public key, in code signing for an ECU?
- Why must signing be the very last change to an image?
- Does the reference package's build sign anything? What evidence answers that?
- Which fields does the boot epilogue reserve, and what do they contain after the build?
- Where else do signatures appear in the build, besides the image?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant B as build
    participant S as signing service (private key in an HSM)
    participant T as flash tool
    participant E as ECU boot and HSM (public key)
    B->>S: unsigned image (or its hash)
    S->>S: hash, sign with the private key
    S-->>B: signature (+ certificate)
    B->>T: signed image
    T->>E: program blocks, then signature
    E->>E: hash the blocks, verify the signature
    Note over E: valid: mark blocks valid, start<br/>invalid: stay in the bootloader
```
*Only the signing service ever sees the private key; the ECU needs only the public key to tell genuine software from anything else.*

A **checksum** (or CRC) tells whether bytes were damaged: anyone who changes the bytes can
also re-compute it ([note 06](06_hex_merge_and_checksums.md)). A **signature** tells who
released the bytes: it is made with a private key that only the releasing party holds,
and checked with the matching public key. The usual pattern: hash the image (or each
block) with SHA-256, sign the hash with RSA or ECDSA, store the signature and often a
**certificate** that binds the public key to the signer. The ECU verifies before it marks
a block valid (secure flashing) or before it jumps into it (secure boot). A symmetric
MAC such as CMAC is a cheaper alternative when the verifier can keep a secret key, for
example inside an HSM. In AUTOSAR the software side is the crypto service manager's
signature interface, with signature generation and verification jobs
(SWS_CryptoServiceManager 8.3.6).

Two rules follow:
- **Sign last.** Every later change of a byte, including a calibration patch or a
  checksum update, invalidates the signature. Changed calibration data means re-signing.
- **Keep keys out of builds.** The private key lives in a signing server or HSM, never in
  a workspace; a build only reserves room for what the signer will add.

Background: [Cryptography](../../../../02_Software/15_Embedded-Security/02_Cryptography/README.md)
and [Secure boot and firmware update](../../../../02_Software/15_Embedded-Security/03_Secure-Boot-and-Firmware-Update/README.md).

#### 2. In the Reference Package

```mermaid
flowchart LR
    subgraph BUILD["inside the build"]
        EPI["boot epilogue generator<br/>reserves signature and<br/>certificate fields"] --> HEX["final hex<br/>placeholders in place"]
        TRL["480-byte trailer per block<br/>mostly placeholder pattern"] --> HEX
    end
    HEX --> SIGN["signing<br/>outside the workspace (to verify)"]
    SIGN --> ECU["ECU: HSM verifies<br/>during programming"]
    FC["NeoCB/FlashConfig<br/>signature support options"] -.-> ECU
```
*The build prepares space and configuration; the signature itself is added later, by a process the workspace does not contain.*

##### The build does not sign
None of the 47 build actions signs the image, no signing tool appears in the build log,
and the workspace holds no key or certificate files for the image. What the build does is
**reserve room** and **configure the verifier**.

##### Reserved room: the boot epilogue
The boot-control package generates a small hex piece, `neo_NeoBootCtrl_Epilogue.hex`, with
a generator class in `NeoBootCtrl/neo_NeoBootCtrl/neobootctrl/hexgen`. In own words, its
1,312 bytes hold, in order: a reserved word, a component identifier, the signature length
(256), the certificate length (1,024), a 256-byte **signature field**, a 1,024-byte
**certificate field**, a check value and a CRC-32 over the epilogue (8 + 8 + 4 + 4 + 256 +
1,024 + 4 + 4 = 1,312). The generator fills the signature and certificate fields with a
repeating four-byte placeholder pattern. The hex merge places the epilogue at the end of
the boot block and names its address in the first link of the info block chain
([note 06](06_hex_merge_and_checksums.md)).

In the final hex (`_bin/neobuild/<project>.hex`) those 1,280 bytes still hold the placeholder:
**the delivered image is unsigned.** A 256-byte signature matches an RSA-2048 signature;
an ECDSA P-256 signature would need only 64 bytes (the algorithm is not visible in the
workspace, to verify).

The application and data blocks end in a 480-byte trailer that is mostly the same
placeholder pattern, with 16 bytes set by the hex merge; it probably reserves room for a
per-block signature too (to verify).

##### The verifier's configuration
The flash configuration in `NeoCB/FlashConfig` defines the programming sequence's options:
signature verification by the HSM in the flash sequence (on by default, valid only with
the HSM security software), support for a customer signature, and the verification type
(CMAC plus signature, with a certificate or with a key identifier). The security package
`NeoSecuMgr` brings the HSM driver, secure boot, secure flash and software update parts;
its HSM interface has signature generate and verify services. In the RTE, the crypto
service manager provides signature-verify jobs that secure diagnostics use; the
generated `Csm_Signature.c` is one of the 6,551 files of the project's main C compile group.

##### A second use: signed tool inputs
Signatures also protect the build itself. The severity lists that decide which data and
A2L messages are errors (`NeoTOOLCONF/ToolConfig/DamSev`) are verified against a public key
of the tool installation before use; the reports
`_neolog/neobuild/module/asap2/msra2l_signature_verify_severity_list_report.log` and
`neoparvalosp_…_report.log` (written by two data-stage actions) both report a successful
verification of the same list. Editing the list to silence an error would break that check.

> [!WARNING]
> Never copy keys, certificates or passwords into notes, issues or logs you share. The
> workspace contains tool configuration with such values; a note only says that a
> signing or encryption step exists.

#### 3. Worked Example
**What breaks a signature?** The image is signed per block. Afterwards:

| Change | Signature still valid? | Why |
|---|---|---|
| A flasher re-orders hex records | yes | the bytes per address are the same |
| Calibration engineer writes a new value into a data block | no (that block) | one byte differs, the hash differs |
| Calibration tool re-computes the block checksum | no | checksum bytes are inside the signed range (to verify for this layout) |
| Another block is replaced | that block's signature fails; compatibility check may fail | blocks are signed separately |

So a calibrated dataset that goes to production must pass through the signing service
again, and the signing step must come after the last post-treatment.

#### 4. Elsewhere

| Need | Reference package | Common alternatives |
|---|---|---|
| Room for signature | epilogue and block trailers with placeholders | MCUboot TLV trailer; ODX-F flash container holding the signature |
| Signing | outside the workspace (to verify) | signing server with HSM; `openssl dgst -sha256 -sign`; MCUboot `imgtool sign` |
| Verify on the ECU | HSM in the flash sequence, secure boot | MCUboot in the bootloader; ROM secure boot of the microcontroller |
| Protocol | UDS programming sequence (to verify) | ISO 14229 RequestDownload / TransferData / RoutineControl "check memory" |

**Related**
- [Hex merge and checksums](06_hex_merge_and_checksums.md) · [Final deliverables](09_final_deliverables.md)
- [Security](../../11_Basic-Software/14_Security/README.md) · [Infrastructure packages](../../18_Package-Atlas/12_Infrastructure/README.md) (`NeoBootCtrl`, `NeoCB`, `NeoSecuMgr`) · [Startup and Shutdown](../../08_Startup-and-Shutdown/README.md)
- General: [Cryptography](../../../../02_Software/15_Embedded-Security/02_Cryptography/README.md) · [Secure boot and firmware update](../../../../02_Software/15_Embedded-Security/03_Secure-Boot-and-Firmware-Update/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
