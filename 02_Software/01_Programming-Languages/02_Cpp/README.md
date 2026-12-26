# C++

> 🟧 Recommended · Zone: Software · General knowledge

## Overview
Modern C++ (C++17) for embedded systems and their tools: classes and RAII, templates and compile-time code, the standard library, and which parts of the language fit a small target without dynamic allocation.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️💎 C++ in Constrained Environments - Bjarne Stroustrup - CppCon 2022](https://www.youtube.com/watch?v=2BuJjaGuInI)
  - [🎞️👶 C++ Tutorial for Beginners - Full Course](https://www.youtube.com/watch?v=vLnPwxZdW4Y)
  - [🎞️ C++ by The Cherno (YouTube Playlist)](https://youtube.com/playlist?list=PLlrATfBNZ98dudnM48yfGUldqGD0S4FFb)
  - [🎞️👶💎 Udemy - Beginning C++ Programming - From Beginner to Beyond](https://www.udemy.com/course/beginning-c-plus-plus-programming/)
  - [🎞️💎 CppCon Conferences - YouTube](https://www.youtube.com/@CppCon/playlists)
- 📝 Articles:
  - [📝 Modern C++ in Embedded Development: (Don't Fear) The ++](https://www.embeddedrelated.com/showarticle/1532.php)
  - [📝 C++ On Embedded Systems](https://blog.mbedded.ninja/programming/languages/c-plus-plus/cpp-on-embedded-systems/)
  - [📝💎 Bare Metal C++ - Alexey Rybachuk](https://arobenko.github.io/bare_metal_cpp/)
- 🔗 Links:

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- One-definition rule, namespaces and linkage with C
- Classes and RAII: the destructor gives every resource back
- Copy, move and who owns an object
- Interfaces with virtual functions, or with templates and concepts
- Templates and `constexpr`: work done by the compiler
- Containers, iterators, algorithms and lambdas
- Embedded subsets: no exceptions, no RTTI, no heap in the control loop

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). They follow C++17; what needs C++20 or C++23 is marked in the text. Most notes assume the [C topic](../01_C/) and explain what C++ does differently.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Program structure and compilation](01_learning/01_program_structure_and_compilation.md) · [practice](04_practice/01_program_structure_and_compilation.toml) | `01_learning/01_program_structure_and_compilation.md` | reviewed |
| 02 | [Namespaces and linkage](01_learning/02_namespaces_and_linkage.md) · [practice](04_practice/02_namespaces_and_linkage.toml) | `01_learning/02_namespaces_and_linkage.md` | reviewed |
| 03 | [Types, variables and initialisation](01_learning/03_types_variables_and_initialization.md) · [practice](04_practice/03_types_variables_and_initialization.toml) | `01_learning/03_types_variables_and_initialization.md` | reviewed |
| 04 | [Expressions, operators and conversions](01_learning/04_expressions_and_conversions.md) · [practice](04_practice/04_expressions_and_conversions.toml) | `01_learning/04_expressions_and_conversions.md` | reviewed |
| 05 | [Control flow](01_learning/05_control_flow.md) · [practice](04_practice/05_control_flow.toml) | `01_learning/05_control_flow.md` | reviewed |
| 06 | [Arrays, vectors and strings](01_learning/06_arrays_vectors_and_strings.md) · [practice](04_practice/06_arrays_vectors_and_strings.toml) | `01_learning/06_arrays_vectors_and_strings.md` | reviewed |
| 07 | [Functions and overloading](01_learning/07_functions_and_overloading.md) · [practice](04_practice/07_functions_and_overloading.toml) | `01_learning/07_functions_and_overloading.md` | reviewed |
| 08 | [Pointers and dynamic memory](01_learning/08_pointers_and_dynamic_memory.md) · [practice](04_practice/08_pointers_and_dynamic_memory.toml) | `01_learning/08_pointers_and_dynamic_memory.md` | reviewed |
| 09 | [References and value categories](01_learning/09_references_and_value_categories.md) · [practice](04_practice/09_references_and_value_categories.toml) | `01_learning/09_references_and_value_categories.md` | reviewed |
| 10 | [Classes and encapsulation](01_learning/10_classes_and_encapsulation.md) · [practice](04_practice/10_classes_and_encapsulation.toml) | `01_learning/10_classes_and_encapsulation.md` | reviewed |
| 11 | [Constructors and destructors](01_learning/11_constructors_and_destructors.md) · [practice](04_practice/11_constructors_and_destructors.toml) | `01_learning/11_constructors_and_destructors.md` | reviewed |
| 12 | [Copy and move](01_learning/12_copy_and_move.md) · [practice](04_practice/12_copy_and_move.toml) | `01_learning/12_copy_and_move.md` | reviewed |
| 13 | [Operator overloading](01_learning/13_operator_overloading.md) · [practice](04_practice/13_operator_overloading.toml) | `01_learning/13_operator_overloading.md` | reviewed |
| 14 | [Inheritance and composition](01_learning/14_inheritance_and_composition.md) · [practice](04_practice/14_inheritance_and_composition.toml) | `01_learning/14_inheritance_and_composition.md` | reviewed |
| 15 | [Virtual functions and interfaces](01_learning/15_virtual_functions_and_interfaces.md) · [practice](04_practice/15_virtual_functions_and_interfaces.toml) | `01_learning/15_virtual_functions_and_interfaces.md` | reviewed |
| 16 | [RAII and smart pointers](01_learning/16_raii_and_smart_pointers.md) · [practice](04_practice/16_raii_and_smart_pointers.toml) | `01_learning/16_raii_and_smart_pointers.md` | reviewed |
| 17 | [Exceptions and error handling](01_learning/17_exceptions_and_error_handling.md) · [practice](04_practice/17_exceptions_and_error_handling.toml) | `01_learning/17_exceptions_and_error_handling.md` | reviewed |
| 18 | [Streams and files](01_learning/18_streams_and_files.md) · [practice](04_practice/18_streams_and_files.toml) | `01_learning/18_streams_and_files.md` | reviewed |
| 19 | [Templates and generic programming](01_learning/19_templates.md) · [practice](04_practice/19_templates.toml) | `01_learning/19_templates.md` | reviewed |
| 20 | [constexpr and compile-time computation](01_learning/20_constexpr_and_compile_time.md) · [practice](04_practice/20_constexpr_and_compile_time.toml) | `01_learning/20_constexpr_and_compile_time.md` | reviewed |
| 21 | [Sequence containers](01_learning/21_sequence_containers.md) · [practice](04_practice/21_sequence_containers.toml) | `01_learning/21_sequence_containers.md` | reviewed |
| 22 | [Associative containers and adaptors](01_learning/22_associative_containers_and_adaptors.md) · [practice](04_practice/22_associative_containers_and_adaptors.toml) | `01_learning/22_associative_containers_and_adaptors.md` | reviewed |
| 23 | [Iterators and algorithms](01_learning/23_iterators_and_algorithms.md) · [practice](04_practice/23_iterators_and_algorithms.toml) | `01_learning/23_iterators_and_algorithms.md` | reviewed |
| 24 | [Lambdas and function objects](01_learning/24_lambdas_and_function_objects.md) · [practice](04_practice/24_lambdas_and_function_objects.toml) | `01_learning/24_lambdas_and_function_objects.md` | reviewed |
| 25 | [C++ on microcontrollers](01_learning/25_cpp_on_microcontrollers.md) · [practice](04_practice/25_cpp_on_microcontrollers.toml) | `01_learning/25_cpp_on_microcontrollers.md` | reviewed |

## Map
```mermaid
flowchart LR
    A["Files, names, types<br/>01–04"] --> B["Control flow, arrays, functions<br/>05–07"]
    B --> C["Pointers and references<br/>08, 09"]
    C --> D["Classes and their life<br/>10–13"]
    D --> E["Interfaces<br/>14, 15"]
    D --> F["Resources and errors<br/>16, 17"]
    B --> G["Generic and compile-time code<br/>19, 20"]
    G --> H["Containers, algorithms, lambdas<br/>21–24"]
    F --> H
    F --> I["Streams and files<br/>18"]
    E --> J["C++ on microcontrollers<br/>25"]
    F --> J
    G --> J
    classDef base fill:#e0e0e0,stroke:#666
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef gen fill:#fff3b0,stroke:#a89120
    class A,B,C base
    class D,E,F,G srv
    class H,I,J gen
```
*For firmware the short path is 10 → 11 → 16 → 20 → 25; containers and streams matter more for tools and tests on the PC.*

## In the Reference Package
The package is written in C99, so this topic is general knowledge. Part 2 of each note names how C or the code generators there solve the same problem.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
Self-written, small programs. Build command and expected output are in the comment at the top of each file.

| Note | Files | Checked |
|---|---|---|
| 01 | [crc8.c](02_example/01_program_structure_and_compilation/crc8.c) · [crc8.h](02_example/01_program_structure_and_compilation/crc8.h) · [main.cpp](02_example/01_program_structure_and_compilation/main.cpp) | compiled and run with GCC 13 |
| 02 | [namespaces.cpp](02_example/02_namespaces_and_linkage/namespaces.cpp) | compiled and run with GCC 13 |
| 03 | [initialization.cpp](02_example/03_types_variables_and_initialization/initialization.cpp) | compiled and run with GCC 13 |
| 04 | [conversions.cpp](02_example/04_expressions_and_conversions/conversions.cpp) | compiled and run with GCC 13 |
| 05 | [control_flow.cpp](02_example/05_control_flow/control_flow.cpp) | compiled and run with GCC 13 |
| 06 | [containers_and_views.cpp](02_example/06_arrays_vectors_and_strings/containers_and_views.cpp) | compiled and run with GCC 13 |
| 07 | [overloads.cpp](02_example/07_functions_and_overloading/overloads.cpp) | compiled and run with GCC 13 |
| 08 | [object_pool.cpp](02_example/08_pointers_and_dynamic_memory/object_pool.cpp) | compiled and run with GCC 13 |
| 09 | [value_categories.cpp](02_example/09_references_and_value_categories/value_categories.cpp) | compiled and run with GCC 13 |
| 10 | [hysteresis.cpp](02_example/10_classes_and_encapsulation/hysteresis.cpp) | compiled and run with GCC 13 |
| 11 | [lifetime.cpp](02_example/11_constructors_and_destructors/lifetime.cpp) | compiled and run with GCC 13 |
| 12 | [copy_and_move.cpp](02_example/12_copy_and_move/copy_and_move.cpp) | compiled and run with GCC 13 |
| 13 | [units.cpp](02_example/13_operator_overloading/units.cpp) | compiled and run with GCC 13 |
| 14 | [inheritance.cpp](02_example/14_inheritance_and_composition/inheritance.cpp) | compiled and run with GCC 13 |
| 15 | [sensor_interface.cpp](02_example/15_virtual_functions_and_interfaces/sensor_interface.cpp) | compiled and run with GCC 13 |
| 16 | [ownership.cpp](02_example/16_raii_and_smart_pointers/ownership.cpp) | compiled and run with GCC 13 |
| 17 | [errors.cpp](02_example/17_exceptions_and_error_handling/errors.cpp) | compiled and run with GCC 13 |
| 18 | [settings.cpp](02_example/18_streams_and_files/settings.cpp) | compiled and run with GCC 13 |
| 19 | [ring_buffer.cpp](02_example/19_templates/ring_buffer.cpp) | compiled and run with GCC 13 |
| 20 | [crc_table.cpp](02_example/20_constexpr_and_compile_time/crc_table.cpp) | compiled and run with GCC 13 |
| 21 | [growth.cpp](02_example/21_sequence_containers/growth.cpp) | compiled and run with GCC 13 |
| 22 | [dtc_table.cpp](02_example/22_associative_containers_and_adaptors/dtc_table.cpp) | compiled and run with GCC 13 |
| 23 | [samples.cpp](02_example/23_iterators_and_algorithms/samples.cpp) | compiled and run with GCC 13 |
| 24 | [callbacks.cpp](02_example/24_lambdas_and_function_objects/callbacks.cpp) | compiled and run with GCC 13 |
| 25 | [pins.cpp](02_example/25_cpp_on_microcontrollers/pins.cpp) | compiled and run with GCC 13 |
