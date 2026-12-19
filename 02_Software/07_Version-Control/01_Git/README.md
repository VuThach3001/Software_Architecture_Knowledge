# Git

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package

## Overview
Versioning code, and in ECU projects versioning components: every package has its own version and a project pins a configuration of them.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️👶 Git Tutorial for Beginners: Learn Git in 1 Hour](https://www.youtube.com/watch?v=8JJ101D3knE)
  - [🎞️ Git for Professionals Tutorial - Tools & Concepts for Mastering Version Control with Git](https://www.youtube.com/watch?v=Uszj_k0DGsg)
- 📝 Articles:
- 🔗 Links:

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Commits, branches, merges
- Component versions and baselines
- Configuration management headers

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Component versions and configuration management | `01_learning/01_component_versions_and_configuration_management.md` | planned |

## In the Reference Package
- Every source file carries a configuration-management header with variant and revision.
- The component list `ProjectComponents.json` pins each package version for the project.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
