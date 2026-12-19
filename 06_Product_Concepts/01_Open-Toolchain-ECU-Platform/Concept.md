# Open-Toolchain ECU Platform — Concept

## 1. Product Overview

A minimal AUTOSAR-Classic-style ECU software platform built only with open or freely
available tools, using the architecture of the reference package as the blueprint.
The aim is to prove that the knowledge in this repository is independent of the
commercial tools the reference package happens to use.

## 2. What is kept from the reference package

| Concept | Kept as |
|---------|---------|
| Layered architecture (MCAL → services → RTE → application) | Same layers, fewer modules |
| Configuration → generation → compile → link → post-build | Same phases, open tools |
| Static OS with tasks per raster | An OSEK/AUTOSAR-like open kernel |
| Ports, runnables and a generated RTE | A small generator written in this repo |
| Memory layout from an inventory | Linker script generated from a TOML layout |
| Calibration and measurement | XCP over CAN with an open A2L toolchain |

## 3. Tool mapping (to be filled by the notes)

| Job | Reference package uses | Open alternative |
|-----|------------------------|------------------|
| Compiler and linker | commercial Arm compiler | GCC / LLVM for Arm |
| Operating system | commercial AUTOSAR OS | open OSEK/AUTOSAR-like kernel |
| RTE generation | commercial RTE generator | own generator |
| BSW configuration | Eclipse-based configuration framework | TOML + templates |
| Calibration data and A2L | commercial data tools | open A2L/hex tools |

## 4. Phases

1. Skeleton: startup, one task, one CAN message (`07_minimal_skeleton`).
2. Configuration and generation chain.
3. NV data, diagnostics and calibration.

See [Learning_Tracker.md](Learning_Tracker.md).
