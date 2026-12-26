# C

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package

## Overview
C99 as used in safety-related ECU software: fixed-width types, qualifiers, memory sections, macro layers and the coding rules that keep thousands of files portable, analysable and generator-friendly.

## Learning Resources
- 📘 Books:
  - [📘💎 The C Programming Language -  Brian W. Kernighan, Dennis M. Ritchie](https://www.amazon.com/dp/0131103628?ref_=cm_sw_r_cp_ud_dp_KRZ8M1WTXWVG0HMSRBXA)
- 🎞️ Videos:
  - [🎞️👶 Microchip University - Syntax And Structure of C - Simply C](https://mu.microchip.com/syntax-and-structure-of-c)
  - [🎞️💎 Microchip University - Advanced C Programming](https://mu.microchip.com/advanced-c-programming)
  - [🎞️💎 Microchip University - Advanced Embedded C Tips, Tricks, and Cautions](https://mu.microchip.com/advanced-embedded-c-tips-tricks-and-cautions)
  - [🎞️💎 Microchip University - C Programming: Linked List Data Structures](https://mu.microchip.com/c-programming-linked-list-data-structures)
  - [🎞️💎 Microchip University - C Programming Callbacks](https://mu.microchip.com/c-programming-callbacks)
  - [🎞️👶 C Programming for Beginners | Full Course](https://www.youtube.com/watch?v=ssJY5MDLjlo)
  - [🎞️ C Programming Tutorials (YouTube Playlist)](https://www.youtube.com/playlist?list=PLA1FTfKBAEX4hblYoH6mnq0zsie2w6Wif)
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_PlatformTypes.pdf` — BSWGeneral (R19-11)
  - `AUTOSAR_SWS_StandardTypes.pdf` — BSWGeneral (R19-11)
  - `AUTOSAR_SWS_CompilerAbstraction.pdf` — BSWGeneral (R19-11)
  - `AUTOSAR_SWS_MemoryMapping.pdf` — Memory (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- AUTOSAR platform and standard types (`uint8`, `sint16`, `boolean`, `Std_ReturnType`)
- `volatile` and `const` for registers, calibration data and shared data
- Memory sections through `<Module>_MemMap.h` and compiler pragmas
- Compiler-abstraction macros (`FUNC`, `P2VAR`, `P2CONST`, `CONST`)
- Header roles: public, interface, protected, private, configuration, types
- Fixed-point arithmetic and scaling of physical values
- `static inline` helpers and macros in generated code
- MISRA C subset and strict compiler diagnostics

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Notes 01–08 cover C as the reference package uses it; notes 09–37 cover the language, its tools and hosted (PC, Linux) programming in general.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Fixed-width and platform types](01_learning/01_fixed_width_and_platform_types.md) · [practice](04_practice/01_fixed_width_and_platform_types.toml) | `01_learning/01_fixed_width_and_platform_types.md` | reviewed |
| 02 | [volatile, const and the other qualifiers](01_learning/02_volatile_const_and_qualifiers.md) · [practice](04_practice/02_volatile_const_and_qualifiers.toml) | `01_learning/02_volatile_const_and_qualifiers.md` | reviewed |
| 03 | [Sections and pragmas](01_learning/03_sections_and_pragmas.md) · [practice](04_practice/03_sections_and_pragmas.toml) | `01_learning/03_sections_and_pragmas.md` | reviewed |
| 04 | [Macro layers and compiler abstraction](01_learning/04_macro_layers_and_compiler_abstraction.md) · [practice](04_practice/04_macro_layers_and_compiler_abstraction.toml) | `01_learning/04_macro_layers_and_compiler_abstraction.md` | reviewed |
| 05 | [Header roles and include hubs](01_learning/05_header_roles_and_include_hubs.md) · [practice](04_practice/05_header_roles_and_include_hubs.toml) | `01_learning/05_header_roles_and_include_hubs.md` | reviewed |
| 06 | [Fixed-point arithmetic](01_learning/06_fixed_point_arithmetic.md) · [practice](04_practice/06_fixed_point_arithmetic.toml) | `01_learning/06_fixed_point_arithmetic.md` | reviewed |
| 07 | [Inline and static functions](01_learning/07_inline_and_static_functions.md) · [practice](04_practice/07_inline_and_static_functions.toml) | `01_learning/07_inline_and_static_functions.md` | reviewed |
| 08 | [C standards, the C99 subset and coding rules](01_learning/08_c99_subset_and_coding_rules.md) · [practice](04_practice/08_c99_subset_and_coding_rules.toml) | `01_learning/08_c99_subset_and_coding_rules.md` | reviewed |
| 09 | [Multi-file programs and make](01_learning/09_multi_file_programs_and_make.md) · [practice](04_practice/09_multi_file_programs_and_make.toml) | `01_learning/09_multi_file_programs_and_make.md` | reviewed |
| 10 | [Storage classes and linkage](01_learning/10_storage_classes_and_linkage.md) · [practice](04_practice/10_storage_classes_and_linkage.toml) | `01_learning/10_storage_classes_and_linkage.md` | reviewed |
| 11 | [Stack, heap and lifetime](01_learning/11_stack_heap_and_lifetime.md) · [practice](04_practice/11_stack_heap_and_lifetime.toml) | `01_learning/11_stack_heap_and_lifetime.md` | reviewed |
| 12 | [typedef and initialisers](01_learning/12_typedef_and_initializers.md) · [practice](04_practice/12_typedef_and_initializers.toml) | `01_learning/12_typedef_and_initializers.md` | reviewed |
| 13 | [Variable-length arrays, flexible array members and complex numbers](01_learning/13_vla_flexible_arrays_and_complex.md) · [practice](04_practice/13_vla_flexible_arrays_and_complex.toml) | `01_learning/13_vla_flexible_arrays_and_complex.md` | reviewed |
| 14 | [Bitwise operators and masks](01_learning/14_bitwise_operators_and_masks.md) · [practice](04_practice/14_bitwise_operators_and_masks.toml) | `01_learning/14_bitwise_operators_and_masks.md` | reviewed |
| 15 | [Packing data and bit-fields](01_learning/15_packing_data_and_bit_fields.md) · [practice](04_practice/15_packing_data_and_bit_fields.toml) | `01_learning/15_packing_data_and_bit_fields.md` | reviewed |
| 16 | [Unions and type punning](01_learning/16_unions_and_type_punning.md) · [practice](04_practice/16_unions_and_type_punning.toml) | `01_learning/16_unions_and_type_punning.md` | reviewed |
| 17 | [Jumps: goto, setjmp and small statements](01_learning/17_jumps_goto_and_setjmp.md) · [practice](04_practice/17_jumps_goto_and_setjmp.toml) | `01_learning/17_jumps_goto_and_setjmp.md` | reviewed |
| 18 | [Character and string input and output](01_learning/18_character_and_string_io.md) · [practice](04_practice/18_character_and_string_io.toml) | `01_learning/18_character_and_string_io.md` | reviewed |
| 19 | [Formatted I/O: printf and scanf families](01_learning/19_formatted_io.md) · [practice](04_practice/19_formatted_io.toml) | `01_learning/19_formatted_io.md` | reviewed |
| 20 | [Variadic functions](01_learning/20_variadic_functions.md) · [practice](04_practice/20_variadic_functions.toml) | `01_learning/20_variadic_functions.md` | reviewed |
| 21 | [Recursion](01_learning/21_recursion.md) · [practice](04_practice/21_recursion.toml) | `01_learning/21_recursion.md` | reviewed |
| 22 | [Conditional compilation and compile-time checks](01_learning/22_conditional_compilation_and_checks.md) · [practice](04_practice/22_conditional_compilation_and_checks.toml) | `01_learning/22_conditional_compilation_and_checks.md` | reviewed |
| 23 | [Debugging with GCC and GDB](01_learning/23_debugging_with_gcc_and_gdb.md) · [practice](04_practice/23_debugging_with_gcc_and_gdb.toml) | `01_learning/23_debugging_with_gcc_and_gdb.md` | reviewed |
| 24 | [Profiling and static analysis](01_learning/24_profiling_and_static_analysis.md) · [practice](04_practice/24_profiling_and_static_analysis.toml) | `01_learning/24_profiling_and_static_analysis.md` | reviewed |
| 25 | [Double pointers and void pointers](01_learning/25_double_and_void_pointers.md) · [practice](04_practice/25_double_and_void_pointers.toml) | `01_learning/25_double_and_void_pointers.md` | reviewed |
| 26 | [Function pointers and callbacks](01_learning/26_function_pointers_and_callbacks.md) · [practice](04_practice/26_function_pointers_and_callbacks.toml) | `01_learning/26_function_pointers_and_callbacks.md` | reviewed |
| 27 | [Static and shared libraries](01_learning/27_static_and_shared_libraries.md) · [practice](04_practice/27_static_and_shared_libraries.toml) | `01_learning/27_static_and_shared_libraries.md` | reviewed |
| 28 | [Assertions and the general utilities of stdlib.h](01_learning/28_assert_and_stdlib.md) · [practice](04_practice/28_assert_and_stdlib.toml) | `01_learning/28_assert_and_stdlib.md` | reviewed |
| 29 | [Date and time](01_learning/29_date_and_time.md) · [practice](04_practice/29_date_and_time.toml) | `01_learning/29_date_and_time.md` | reviewed |
| 30 | [Abstract data types and linked lists](01_learning/30_abstract_data_types_and_linked_lists.md) · [practice](04_practice/30_abstract_data_types_and_linked_lists.toml) | `01_learning/30_abstract_data_types_and_linked_lists.md` | reviewed |
| 31 | [Stacks and queues](01_learning/31_stacks_and_queues.md) · [practice](04_practice/31_stacks_and_queues.toml) | `01_learning/31_stacks_and_queues.md` | reviewed |
| 32 | [Trees, hash maps and the sliding window](01_learning/32_trees_hash_maps_and_sliding_window.md) · [practice](04_practice/32_trees_hash_maps_and_sliding_window.toml) | `01_learning/32_trees_hash_maps_and_sliding_window.md` | reviewed |
| 33 | [Processes and interprocess communication](01_learning/33_processes_and_ipc.md) · [practice](04_practice/33_processes_and_ipc.toml) | `01_learning/33_processes_and_ipc.md` | reviewed |
| 34 | [Signals](01_learning/34_signals.md) · [practice](04_practice/34_signals.toml) | `01_learning/34_signals.md` | reviewed |
| 35 | [Threads](01_learning/35_threads.md) · [practice](04_practice/35_threads.toml) | `01_learning/35_threads.md` | reviewed |
| 36 | [Thread synchronisation](01_learning/36_thread_synchronization.md) · [practice](04_practice/36_thread_synchronization.toml) | `01_learning/36_thread_synchronization.md` | reviewed |
| 37 | [Sockets](01_learning/37_sockets.md) · [practice](04_practice/37_sockets.toml) | `01_learning/37_sockets.md` | reviewed |

## Map
```mermaid
flowchart LR
    A["Types and qualifiers<br/>01, 02, 06, 12"] --> B["Bits and memory layout<br/>03, 13–16"]
    A --> C["Files, headers, linkage<br/>05, 09, 10, 27"]
    C --> D["Preprocessor and rules<br/>04, 08, 22"]
    A --> E["Functions and control flow<br/>07, 17, 20, 21"]
    B --> F["Memory and pointers<br/>11, 25, 26"]
    E --> F
    F --> G["Data structures<br/>30–32"]
    E --> H["Standard library<br/>18, 19, 28, 29"]
    D --> I["Debug and analyse<br/>23, 24"]
    F --> J["Hosted systems: processes, signals, threads, sockets<br/>33–37"]
    H --> J
    classDef base fill:#e0e0e0,stroke:#666
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef gen fill:#fff3b0,stroke:#a89120
    class A,B,C,D,E base
    class F,G,H srv
    class I,J gen
```
*Start on the left: types, files and functions first, then memory and pointers, then the topics that build on them.*

## In the Reference Package
- Compiled as C99 (`-c99`) with strict warnings (`-Wundef`, `-Wshadow`) and unknown pragmas treated as errors.
- Base types, compiler abstraction and MemMap templates come from the `NeoCel` package.
- Application components use header suffix roles: `_pub.h` (process prototypes), `_inf.h` (include hub), `_prot.h` (protected constants), `_priv.h` (private data); generated `_msg.h` and `_dat.h` are added by the build.
- Model-generated C relies on runtime macros from `NeoCdGen` and math from `NeoSrvLibs`.
- Package pages: [NeoCel](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/), [NeoCdGen](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/18_Software-and-Tool-Configuration/), [NeoSrvLibs](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/17_AUTOSAR-Libraries/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
Self-written, small programs. Build command and expected output are in the comment at the top of each file.

| Note | Files | Checked |
|---|---|---|
| 09 | [Makefile](02_example/09_multi_file_programs_and_make/Makefile) · [filter.c](02_example/09_multi_file_programs_and_make/filter.c) · [filter.h](02_example/09_multi_file_programs_and_make/filter.h) · [main.c](02_example/09_multi_file_programs_and_make/main.c) | compiled and run with GCC 13 |
| 10 | [main.c](02_example/10_storage_classes_and_linkage/main.c) · [trip.c](02_example/10_storage_classes_and_linkage/trip.c) · [trip.h](02_example/10_storage_classes_and_linkage/trip.h) | compiled and run with GCC 13 |
| 11 | [block_pool.c](02_example/11_stack_heap_and_lifetime/block_pool.c) | compiled and run with GCC 13 |
| 12 | [command_table.c](02_example/12_typedef_and_initializers/command_table.c) | compiled and run with GCC 13 |
| 13 | [flexible_frame.c](02_example/13_vla_flexible_arrays_and_complex/flexible_frame.c) · [rc_filter.c](02_example/13_vla_flexible_arrays_and_complex/rc_filter.c) | compiled and run with GCC 13 |
| 14 | [register_bits.c](02_example/14_bitwise_operators_and_masks/register_bits.c) | compiled and run with GCC 13 |
| 15 | [pack_status.c](02_example/15_packing_data_and_bit_fields/pack_status.c) | compiled and run with GCC 13 |
| 16 | [float_bits.c](02_example/16_unions_and_type_punning/float_bits.c) | compiled and run with GCC 13 |
| 17 | [error_paths.c](02_example/17_jumps_goto_and_setjmp/error_paths.c) | compiled and run with GCC 13 |
| 18 | [read_line.c](02_example/18_character_and_string_io/read_line.c) | compiled and run with GCC 13 |
| 19 | [command_line.c](02_example/19_formatted_io/command_line.c) | compiled and run with GCC 13 |
| 20 | [log_line.c](02_example/20_variadic_functions/log_line.c) | compiled and run with GCC 13 |
| 21 | [recursion_cost.c](02_example/21_recursion/recursion_cost.c) | compiled and run with GCC 13 |
| 22 | [build_checks.c](02_example/22_conditional_compilation_and_checks/build_checks.c) | compiled and run with GCC 13 |
| 23 | [lookup_crash.c](02_example/23_debugging_with_gcc_and_gdb/lookup_crash.c) | compiled and run with GCC 13 |
| 24 | [hotspot.c](02_example/24_profiling_and_static_analysis/hotspot.c) | compiled and run with GCC 13 |
| 25 | [pointers.c](02_example/25_double_and_void_pointers/pointers.c) | compiled and run with GCC 13 |
| 26 | [dispatch.c](02_example/26_function_pointers_and_callbacks/dispatch.c) | compiled and run with GCC 13 |
| 27 | [Makefile](02_example/27_static_and_shared_libraries/Makefile) · [clip.c](02_example/27_static_and_shared_libraries/clip.c) · [filter.h](02_example/27_static_and_shared_libraries/filter.h) · [main.c](02_example/27_static_and_shared_libraries/main.c) · [mean.c](02_example/27_static_and_shared_libraries/mean.c) · [plugin_host.c](02_example/27_static_and_shared_libraries/plugin_host.c) | compiled and run with GCC 13, except plugin_host.c and the shared build (need Linux) |
| 28 | [parse_and_find.c](02_example/28_assert_and_stdlib/parse_and_find.c) | compiled and run with GCC 13 |
| 29 | [dates.c](02_example/29_date_and_time/dates.c) | compiled and run with GCC 13 |
| 30 | [evtlog.c](02_example/30_abstract_data_types_and_linked_lists/evtlog.c) · [evtlog.h](02_example/30_abstract_data_types_and_linked_lists/evtlog.h) · [main.c](02_example/30_abstract_data_types_and_linked_lists/main.c) | compiled and run with GCC 13 |
| 31 | [ring_buffer.c](02_example/31_stacks_and_queues/ring_buffer.c) | compiled and run with GCC 13 |
| 32 | [lookup.c](02_example/32_trees_hash_maps_and_sliding_window/lookup.c) | compiled and run with GCC 13 |
| 33 | [pipe_child.c](02_example/33_processes_and_ipc/pipe_child.c) | not compiled yet (needs Linux) |
| 34 | [clean_stop.c](02_example/34_signals/clean_stop.c) | not compiled yet (needs Linux) |
| 35 | [parallel_sum.c](02_example/35_threads/parallel_sum.c) | compiled and run with GCC 13 |
| 36 | [blocking_queue.c](02_example/36_thread_synchronization/blocking_queue.c) · [counter_race.c](02_example/36_thread_synchronization/counter_race.c) | compiled and run with GCC 13 |
| 37 | [echo_client.c](02_example/37_sockets/echo_client.c) · [echo_server.c](02_example/37_sockets/echo_server.c) | not compiled yet (needs Linux) |
