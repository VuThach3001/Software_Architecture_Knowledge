# Libraries

> 🟧 Recommended · Zone: Software · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Standard libraries: fixed- and floating-point math, interpolation and bit handling.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ AUTOSAR Basics | AUTOSAR Tutorial | Architecture | Automotive](https://www.youtube.com/watch?v=7b5BY1IAfwY)
  - [🎞️ Introduction to AUTOSAR](https://www.youtube.com/watch?v=NfZI8wvgZPo)
  - [🎞️ Udemy - Autosar Architecture (Learn from Scratch with Demo)](https://www.udemy.com/course/autosar-architecture/)
- 📝 Articles:
  - [📝 OSEK OS Overview](https://www.autosartoday.com/posts/osek_os_overview)
- 🔗 Links:
  - [🔗 AUTOSAR Standards](https://www.autosar.org/standards)
  - [💎 🔗 OSEK/VDX Operating System Specification 2.2.3](https://www.osek-vdx.org/mirror/os223.pdf)
  - [💎 🔗 OSEK/VDX OIL (OSEK Implementation Language) Specification 2.4.1](https://www.osek-vdx.org/mirror/oil241.pdf)
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_MFXLibrary.pdf` — Libraries (R19-11)
  - `AUTOSAR_SWS_MFLLibrary.pdf` — Libraries (R19-11)
  - `AUTOSAR_SWS_IFXLibrary.pdf` — Libraries (R19-11)
  - `AUTOSAR_SWS_IFLLibrary.pdf` — Libraries (R19-11)
  - `AUTOSAR_SWS_BFXLibrary.pdf` — Libraries (R19-11)
  - `AUTOSAR_SWS_EFXLibrary.pdf` — Libraries (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Fixed-point math (Mfx, Efx)
- Floating-point math (Mfl)
- Interpolation (Ifx, Ifl)
- Bit handling (Bfx)

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Fixed and float math | `01_learning/01_fixed_and_float_math.md` | planned |
| 02 | Interpolation | `01_learning/02_interpolation.md` | planned |
| 03 | Bit handling | `01_learning/03_bit_handling.md` | planned |

## In the Reference Package
- `NeoSrvLibs` implements Bfx, Efx, Ifl, Ifx, Mfl, Mfx with core-specific variants.
- Package pages: [NeoSrvLibs](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/17_AUTOSAR-Libraries/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
