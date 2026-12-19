# File Systems

> 🟧 Recommended · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
Storing many small records on flash: log-structured layouts for NV blocks.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
  - [📝 Flash filesystems](https://hugh712.gitbooks.io/embeddedsystem/content/flash_filesystems.html)
  - [📝 Block filesystems](https://hugh712.gitbooks.io/embeddedsystem/content/block_filesystems.html)
  - [📝 Understanding the UBI File System in Embedded Devices](https://serhack.me/articles/understanding-ubi-file-system-embedded-devices-reolink/)
  - [📝 UBI File System](https://docs.kernel.org/filesystems/ubifs.html)
  - [📝 JFFS : The Journalling Flash File System](https://sourceware.org/jffs2/jffs2-html/)
  - [📝 Preventing Filesystem Corruption In Embedded Linux](https://www.embeddedts.com/assets/preventing-filesystem-corruption-in-embedded-linux)
- 🔗 Links:
  - [🔗 LittleFS - A high-integrity embedded file system](https://os.mbed.com/blog/entry/littlefs-high-integrity-embedded-fs/)
  - [🔗 SPIFS - Wear-leveled SPI flash file system for embedded devices](https://github.com/pellepl/spiffs)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Log-structured storage
- Garbage collection
- Power-fail safety

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Flash file system for NV blocks | `01_learning/01_flash_file_system_for_nv_blocks.md` | planned |

## In the Reference Package
- `rba_FeeFs2` and `rba_FeeFs3` in `Mem` keep NV blocks in a log-structured layout on data flash.
- Package pages: [Mem](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/14_Memory-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
