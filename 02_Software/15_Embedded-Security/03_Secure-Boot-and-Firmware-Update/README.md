# Secure Boot and Firmware Update

> ⬜ Optional · Zone: Software · 🔗 Linked to the reference package

## Overview
Chain of trust from the boot stage to the application, and the hardware security module that anchors it.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ Blinky To Bootloader: Bare Metal Programming Series (YouTube Playlist)](https://www.youtube.com/playlist?list=PLP29wDx6QmW7HaCrRydOnxcy8QmW0SNdQ)
  - [🎞️ MOOC - Security Part4 : STM32 security in practice (YouTube Playlist)](https://youtube.com/playlist?list=PLnMKNibPkDnF0wt-ZI74SflnsBV4yKzkO)
  - [🎞️ MOOC - Security Part5 : How to define your security needs (YouTube Playlist)](https://youtube.com/playlist?list=PLnMKNibPkDnGqh5OmQWw98ztpf9TeczbC)
  - [🎞️ MOOC - Security Part6: STM32 security ecosystem, from theory to practice (YouTube Playlist)](https://youtube.com/playlist?list=PLnMKNibPkDnGd7J7fV7tr-4xIBwkNfD--)
  - [🎞️ TPM (Trusted Platform Module) - Computerphile](https://www.youtube.com/watch?v=RW2zHvVO09g)
  - [🎞️ Securing Embedded Linux Systems with TPM 2.0 - Philip Tricca, Intel](https://www.youtube.com/watch?v=0qu9R7Tlw9o)
- 📝 Articles:
  - [📝 AVR231: AES Bootloader](https://www.microchip.com/en-us/application-notes/an2462)
  - [📝 TPM: Basic applications to embedded devices](https://witekio.com/blog/tpm-basic-applications-to-embedded-devices/)
- 🔗 Links:

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Chain of trust
- Signature verification
- Hardware security module
- Secure update

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Chain of trust | `01_learning/01_chain_of_trust.md` | planned |
| 02 | Hardware security module | `01_learning/02_hardware_security_module.md` | planned |

## In the Reference Package
- `NeoSecuMgr` (HSM driver, secure boot, secure debug, feature activation, software update); HSM firmware delivered as a hex file.
- Package pages: [NeoSecuMgr](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
