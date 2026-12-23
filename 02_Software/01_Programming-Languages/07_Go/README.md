# Go

> ⬜ Optional · Zone: Software · General knowledge

## Overview
Go for tools and services around embedded products: flash tools, log decoders, test servers and gateways on embedded Linux. Not a language for the ECU itself.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- One tool for building, testing, formatting and dependencies
- Slices, structs and what "pass by value" means for them
- Small interfaces that fit without being named
- Errors as values that carry their context
- Goroutines and channels, with cancellation through `context`
- Cross-compiling to one file per target; TinyGo for microcontrollers

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). They are written for Go 1.22 or later; newer features are marked with their version.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Toolchain, packages and modules](01_learning/01_toolchain_packages_and_modules.md) · [practice](04_practice/01_toolchain_packages_and_modules.toml) | `01_learning/01_toolchain_packages_and_modules.md` | draft |
| 02 | [Variables, types and functions](01_learning/02_variables_types_and_functions.md) · [practice](04_practice/02_variables_types_and_functions.toml) | `01_learning/02_variables_types_and_functions.md` | draft |
| 03 | [Arrays, slices, maps and loops](01_learning/03_arrays_slices_maps_and_loops.md) · [practice](04_practice/03_arrays_slices_maps_and_loops.toml) | `01_learning/03_arrays_slices_maps_and_loops.md` | draft |
| 04 | [Own types, methods and interfaces](01_learning/04_methods_and_interfaces.md) · [practice](04_practice/04_methods_and_interfaces.toml) | `01_learning/04_methods_and_interfaces.md` | draft |
| 05 | [Errors and files](01_learning/05_errors_and_files.md) · [practice](04_practice/05_errors_and_files.toml) | `01_learning/05_errors_and_files.md` | draft |
| 06 | [Testing](01_learning/06_testing.md) · [practice](04_practice/06_testing.toml) | `01_learning/06_testing.md` | draft |
| 07 | [Structs and embedding](01_learning/07_structs_and_embedding.md) · [practice](04_practice/07_structs_and_embedding.toml) | `01_learning/07_structs_and_embedding.md` | draft |
| 08 | [Pointers and value semantics](01_learning/08_pointers_and_value_semantics.md) · [practice](04_practice/08_pointers_and_value_semantics.toml) | `01_learning/08_pointers_and_value_semantics.md` | draft |
| 09 | [Goroutines and channels](01_learning/09_goroutines_and_channels.md) · [practice](04_practice/09_goroutines_and_channels.toml) | `01_learning/09_goroutines_and_channels.md` | draft |
| 10 | [Cross-compiling and Go around embedded products](01_learning/10_cross_compiling_and_embedded_tools.md) · [practice](04_practice/10_cross_compiling_and_embedded_tools.toml) | `01_learning/10_cross_compiling_and_embedded_tools.md` | draft |

## Map
```mermaid
flowchart LR
    A["Tools and basics<br/>01, 02"] --> B["Data<br/>03 slices and maps, 07 structs"]
    B --> C["Pointers and values<br/>08"]
    A --> D["Methods and interfaces<br/>04"]
    D --> E["Errors and files<br/>05"]
    E --> F["Testing<br/>06"]
    C --> G["Goroutines and channels<br/>09"]
    D --> G
    F --> H["Cross-compiling, embedded tools<br/>10"]
    G --> H
    classDef base fill:#e0e0e0,stroke:#666
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef gen fill:#fff3b0,stroke:#a89120
    class A,B,C base
    class D,E,F srv
    class G,H gen
```
*For a first small tool, 01 to 05 are enough.*

## In the Reference Package
No Go is recorded there, so this topic is general knowledge. Part 2 of each note names how C, the operating system or the generators there solve the same problem.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
Self-written, small programs. Run command and expected output are in the comment at the top of the main file. No Go compiler was at hand when they were written, so the outputs are worked out by hand.

| Note | Files | Checked |
|---|---|---|
| 01 | [go.mod](02_example/01_toolchain_packages_and_modules/go.mod) · [internal/crc8/crc8.go](02_example/01_toolchain_packages_and_modules/internal/crc8/crc8.go) · [main.go](02_example/01_toolchain_packages_and_modules/main.go) | not compiled yet (needs Go 1.22 or later) |
| 02 | [basics.go](02_example/02_variables_types_and_functions/basics.go) | not compiled yet (needs Go 1.22 or later) |
| 03 | [slices.go](02_example/03_arrays_slices_maps_and_loops/slices.go) | not compiled yet (needs Go 1.22 or later) |
| 04 | [sensor.go](02_example/04_methods_and_interfaces/sensor.go) | not compiled yet (needs Go 1.22 or later) |
| 05 | [limits.go](02_example/05_errors_and_files/limits.go) | not compiled yet (needs Go 1.22 or later) |
| 06 | [go.mod](02_example/06_testing/go.mod) · [limit.go](02_example/06_testing/limit.go) · [limit_test.go](02_example/06_testing/limit_test.go) | not compiled yet (needs Go 1.22 or later) |
| 07 | [frame.go](02_example/07_structs_and_embedding/frame.go) | not compiled yet (needs Go 1.22 or later) |
| 08 | [values.go](02_example/08_pointers_and_value_semantics/values.go) | not compiled yet (needs Go 1.22 or later) |
| 09 | [collect.go](02_example/09_goroutines_and_channels/collect.go) | not compiled yet (needs Go 1.22 or later) |
| 10 | [go.mod](02_example/10_cross_compiling_and_embedded_tools/go.mod) · [main.go](02_example/10_cross_compiling_and_embedded_tools/main.go) · [parse.go](02_example/10_cross_compiling_and_embedded_tools/parse.go) · [uptime_linux.go](02_example/10_cross_compiling_and_embedded_tools/uptime_linux.go) · [uptime_other.go](02_example/10_cross_compiling_and_embedded_tools/uptime_other.go) | not compiled yet (needs Go 1.22 or later) |
