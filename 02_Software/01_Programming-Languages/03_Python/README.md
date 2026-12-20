# Python

> 🟧 Recommended · Zone: Software · 🔗 Linked to the reference package

## Overview
Python as the glue around an ECU build: helper scripts, report parsing and software-in-the-loop setup.

## Learning Resources
- 📘 Books:
  - [📘👶💎 Python Crash Course - Eric Matthes](https://a.co/d/hSMTJwE)
- 🎞️ Videos:
- 📝 Articles:
  - [📝 Python for embedded systems testing](https://www.elsys-design.com/en/python-embedded-systems-testing/)
  - [📝👶 The Python Handbook – Learn Python for Beginners](https://www.freecodecamp.org/news/the-python-handbook/)
- 🔗 Links:
  - [🔗💎 Real Python: Python Tutorials](https://realpython.com/)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Scripts around a build framework
- Parsing XML, ARXML and logs
- Patching description files for a virtual ECU

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Build and SIL helper scripts | `01_learning/01_build_and_sil_helper_scripts.md` | planned |

## In the Reference Package
- `NeoSIL_Tools/Common_SIL` holds Python scripts that create a virtual ECU, patch its A2L and run post-configuration steps.
- Package pages: [NeoSIL_Tools](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/20_Simulation-Support/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
