# Open-Toolchain ECU Platform — Concept

## 1. Product Overview

A minimal AUTOSAR-Classic-style ECU software platform built only with open or freely
available tools, using the architecture of the reference package as the blueprint.
The aim is to prove that the knowledge in this repository is independent of the
commercial tools the reference package happens to use. It is a learning project: it has no safety
claim, and a product based on AUTOSAR documents would need a licence for them. What open tools cannot replace
today is listed in [note 01](01_learning/01_what_is_tool_independent.md).

## 2. What is kept from the reference package

| Concept | Kept as |
|---------|---------|
| Layered architecture (MCAL → services → RTE → application) | Same layers, fewer modules |
| Configuration → generation → compile → link → post-build | Same phases, open tools |
| Static OS with tasks per raster | A small dispatcher at first, then an OSEK/AUTOSAR-like open kernel |
| Ports, runnables and a generated RTE | Written by hand at first, then by a small generator in this repo |
| Memory layout from an inventory | Linker script by hand at first, later generated from a TOML layout |
| Calibration and measurement | An open A2L and hex toolchain first. Then XCP: over Ethernet with XCPlite, or over CAN with the AS module or a small slave of our own |

## 3. Tool mapping

State on 2026-12-22. Licences and links: [03_resources/links.md](03_resources/links.md).

| Job | Reference package uses | Open alternative | Hard part | Note |
|-----|------------------------|------------------|-----------|------|
| Compiler and linker | Green Hills for Arm | GCC with GNU ld, or Clang with lld | Section placement, enum size, linker script | [02](01_learning/02_compiler_and_linker_port.md) |
| Operating system | ETAS RTA-OS | Trampoline (AUTOSAR-like). FreeRTOS or Zephyr with another API | Port for core and compiler, multicore | [03](01_learning/03_os_alternatives.md) |
| RTE generation | ETAS RTA-RTE | Own generator. No complete open one was found | Implicit access, communication between cores | [04](01_learning/04_rte_alternatives.md) |
| BSW configuration | Eclipse-based configuration framework | TOML with Python and Jinja2, or ARXML with `autosar-data` | Values that one module sets for another | [05](01_learning/05_bsw_configuration_alternatives.md) |
| Calibration data and A2L | Commercial data tools | `a2ltool`, `bincopy`, `asammdf`, pyXCP | XCP slave for CAN | [06](01_learning/06_calibration_toolchain_alternatives.md) |

## 4. Phases

1. Skeleton: three tasks, one component, one frame, on a PC
   ([07](01_learning/07_minimal_skeleton.md)). Then start-up and a CAN driver for one core.
2. Configuration and generation chain: signals, task table, RTE.
3. NV data, diagnostics and calibration.

In each phase only one tool or one layer changes, and the version before it is the reference.

See [Learning_Tracker.md](Learning_Tracker.md).
