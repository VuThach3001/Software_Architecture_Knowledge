---
id: ecu-post-build-n-08-signature
title: Signature
kind: concept
packages: [NeoSecServices, NeoSecuMgr]
sources:
  spec:
    - { release: R19-11, document: SWS_CryptoServiceManager, section: "8.3.6, 8.3.6.1, 8.3.6.2" }
    - { release: R19-11, document: SWS_CRCLibrary, section: "7.2.3" }
    - { release: R19-11, document: EXP_FirmwareOverTheAir, section: "3.3.4" }
  code:
    - { package: NeoSecServices, path: "NeoSecServices/Csm" }
    - { package: NeoSecuMgr, path: "NeoSecuMgr" }
status: reviewed
---

# Cornell Notes

## Topic: Signature

### Cue Column
- What does a signature prove that a checksum cannot?
- Who holds the private key, and who holds the public key, in code signing for an ECU?
- Why must signing be the very last change to an image?
- What must a build and a release process agree on before an image can be signed?
- Why does the caller of a signature check have to read two results?
- What does one signature per block cost, and what does it bring?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant B as build
    participant S as signing service (private key)
    participant T as flash tool
    participant E as ECU (public key)
    B->>S: finished image (or its hash)
    S->>S: hash, sign with the private key
    S-->>B: signature (+ certificate)
    B->>T: signed image
    T->>E: program blocks, then signature
    E->>E: hash the blocks, verify the signature
```
*General pattern: only the signing service ever sees the private key; the ECU needs only the public key to tell genuine software from anything else.*

A **checksum** (or CRC, SWS_CRCLibrary 7.2.3) tells whether bytes were damaged. Anyone who
changes the bytes can also re-compute it ([note 06](06_hex_merge_and_checksums.md)). A
**signature** tells who released the bytes: it is made with a private key that only the
releasing party holds, and checked with the matching public key.

The usual steps are:
1. Hash the image, or each block, for example with SHA-256.
2. Sign the hash with RSA or an elliptic-curve method such as ECDSA.
3. Store the signature beside the data. Often a **certificate** goes with it, which binds
   the public key to the signer.
4. The receiver computes the hash again and checks the signature with the public key.

A symmetric MAC such as CMAC is a faster alternative when the verifier can keep a secret
key, for example inside a hardware security module (HSM).

Two rules follow:
- **Sign last.** Every later change of a byte, including a calibration patch or a
  checksum update, invalidates the signature. Changed calibration data means re-signing.
- **Keep keys out of builds.** The private key lives in a signing server or an HSM, never
  in a workspace. Many people and machines can read a workspace; few may sign.

##### What the build and the release process must agree on

| Question | Typical answers |
|---|---|
| What is signed? | the whole image; each block; a list with the hash of each block |
| Where does the signature go? | beside the image in a container; in a field that the memory layout keeps free |
| Which bytes are covered? | everything except the signature field itself |
| Who signs? | a separate service with its own access control and a record of each request |
| How is a test release told apart? | another key, so that a test signature is worthless in series |

The third row is easy to get wrong. A signature cannot cover its own bytes, because they
are not known before it is computed. Signer and verifier must leave out exactly the same
range, or a genuine image fails the check.

#### 2. In the Reference Package

```mermaid
flowchart LR
    CALL["caller<br/>data, signature, job id"] --> CSM["Csm<br/>signature interface"]
    CSM --> CIF["CryIf<br/>selects the driver"]
    CIF --> DRV["Crypto driver<br/>software or HSM"]
    DRV -->|"match or no match"| CALL
```
*AUTOSAR's path for a signature check. The caller names a job and never touches the key.*

##### Where the subject lives
- `NeoSecServices` holds the AUTOSAR crypto stack: the crypto service manager (`Csm`), the
  crypto interface (`CryIf`), the crypto driver and the key manager.
- `NeoSecuMgr` groups the security subjects around it, such as the HSM driver and
  software update.
- The generator templates in `NeoSecServices/Csm` contain a file of their own for the
  signature services. The project's configuration decides which jobs are generated from it.

##### The signature interface of the standard
AUTOSAR does not say how an image is signed after a build. It only defines the services
for software that runs in the ECU:

| | `Csm_SignatureGenerate` (8.3.6.1) | `Csm_SignatureVerify` (8.3.6.2) |
|---|---|---|
| Goes in | job id, mode, data and its length | job id, mode, data, signature, both lengths |
| Comes out | the signature and its length | the result of the check |
| Key needed | private | public |
| Timing | set by the job: at once, or later | set by the job: at once, or later |

Two properties matter for the caller:
- **The job hides the key and the algorithm.** The caller passes a job id. A project can
  change the algorithm in the configuration, and the calling code stays the same.
- **There are two results.** The return value says whether the *request* worked. The
  result of the *check* is written to a separate variable. `E_OK` together with
  "no match" is a normal outcome, so a caller must read both.

##### Checks during an update
The AUTOSAR document on firmware over the air calls the check of new software
**verification** and leaves its implementation to the project (EXP_FirmwareOverTheAir
3.3.4). It places the first check of integrity and authenticity in the update master of
the vehicle. The ECU can repeat it. The topic
[Security](../../11_Basic-Software/14_Security/README.md) covers the design of updates and
of secure boot.

> [!NOTE]
> This note explains the mechanism. How images of this package are signed or checked is
> left out on purpose. The same care belongs in your own notes: never copy keys,
> certificates or passwords into notes, issues or logs that you share.

##### Signatures inside a tool chain
A signature can also protect the *inputs* of a build. A rule file that decides which
messages count as errors is a good example: if anybody can edit it, a red build turns green
without a fix. Signed tool packages and signed commits follow the same idea.

#### 3. Worked Example
All values are invented.

**What breaks a signature?** An image has five blocks. Each block has its own signature,
which covers the whole block including its checksum. Afterwards somebody makes a change:

| Change | Signature still valid? | Why |
|---|---|---|
| A tool re-orders the hex records | yes | the bytes per address are the same |
| A calibration engineer writes a new value into the data block | no, for this block | one byte differs, so the hash differs |
| The tool then re-computes the block checksum | no | the checksum bytes are signed too |
| Another block is replaced by an older, correctly signed one | yes | an old signature does not expire by itself; a version check must find this |

So a calibrated data set for production must go through the signing service again. The
signing step comes after the last post-treatment.

**What does it cost?** With RSA-3072 a signature has 384 bytes, with ECDSA on the curve
P-256 it has 64 bytes.
- Five blocks with RSA-3072: 5 × 384 = 1,920 bytes.
- Five blocks with ECDSA P-256: 5 × 64 = 320 bytes.
- One signed list for all blocks (five SHA-256 hashes of 32 bytes, one ECDSA signature):
  5 × 32 + 64 = 224 bytes.

With one signature per block, a new data block can be signed and flashed alone. With the
signed list, one change needs a new list, but the list also proves that the five blocks
belong together.

#### 4. Elsewhere

| Need | Common solutions |
|---|---|
| Room for the signature | MCUboot adds a trailer with typed entries behind the image; an ODX-F flash container carries it beside the data |
| Signing | signing server with an HSM; `openssl dgst -sha256 -sign`; MCUboot `imgtool sign` |
| Verifying | MCUboot in the bootloader; ROM code of many microcontrollers; UEFI Secure Boot on a PC |
| Protocol to the ECU | ISO 14229 (UDS): RequestDownload, TransferData, then a check started by RoutineControl |

Linux distributions sign their packages in the same way: the repository holds the
signature, and the package manager holds the public key.

**Related**
- [Hex merge and checksums](06_hex_merge_and_checksums.md) · [Calibration data patching](05_calibration_data_patching.md) · [Final deliverables](09_final_deliverables.md)
- [Security](../../11_Basic-Software/14_Security/README.md) · [Infrastructure packages](../../18_Package-Atlas/12_Infrastructure/README.md) (`NeoSecuMgr`)
- General: [Crypto stack](../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md) · [Cryptography](../../../../02_Software/15_Embedded-Security/02_Cryptography/README.md) · [Secure boot and firmware update](../../../../02_Software/15_Embedded-Security/03_Secure-Boot-and-Firmware-Update/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
