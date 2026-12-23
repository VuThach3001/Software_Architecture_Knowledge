---
id: c-n-09-multi-file-programs-and-make
title: Multi-file programs and make
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "5.1.1.1, 5.1.1.2, 6.9", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GNU make manual", section: "An Introduction to Makefiles; Pattern Rules", url: "https://www.gnu.org/software/make/manual/" }
    - { title: "GCC manual", section: "Options Controlling the Preprocessor", url: "https://gcc.gnu.org/onlinedocs/gcc/Preprocessor-Options.html" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/objects" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/depends" }
status: draft
---

# Cornell Notes

## Topic: Multi-file programs and make

### Cue Column
- What is a translation unit, and what does the compiler know about the other files?
- How do you decide what goes into which `.c` file?
- Which errors come from the compiler and which from the linker?
- What do `-c` and `-o` do in a build with several files?
- When does make run a recipe again, and why must headers be in the rule?
- What is wrong with the rule `$(OBJS): $(SRCS)`?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    H["filter.h"] --> TU1
    H --> TU2
    M["main.c"] --> TU1["translation unit 1"]
    F["filter.c"] --> TU2["translation unit 2"]
    TU1 -->|"gcc -c"| O1["main.o<br/>needs Filter_Step"]
    TU2 -->|"gcc -c"| O2["filter.o<br/>defines Filter_Step"]
    O1 --> L["linker"]
    O2 --> L
    L --> P["program"]
```
*Each `.c` file is compiled alone. Only the linker sees all of them, and it knows names, not types.*

**Translation unit.** The compiler works on one `.c` file together with everything it includes (5.1.1.1). It
remembers nothing from the file before, even if both names stand on the same command line. What file A must
know about file B comes from a header. How to write that header is the subject of
[note 05](05_header_roles_and_include_hubs.md).

**Why split a program?**

- *Order:* one file per task of the program, for example filter, motor or protocol. A reader knows where to look.
- *Hiding:* data and helpers marked `static` cannot be used from outside, so they can be changed freely.
- *Speed:* after an edit, only the changed file is compiled again.
- *Teamwork and reuse:* two people edit two files, and a good module moves to the next project.
- *Testing:* a module without hardware access can be compiled and tested on a PC.

The size in lines is a poor criterion. Put things together that change for the same reason. A file that needs
half of another file's variables is cut at the wrong place.

**Compile and link are two steps.**

```text
gcc -c main.c                     # makes main.o
gcc -c filter.c                   # makes filter.o
gcc main.o filter.o -o demo       # links both
```

`-c` stops before linking. `gcc main.c filter.c -o demo` does all three steps, but compiles everything each time.

**Who reports what?**

| Message | From | Usual cause |
|---|---|---|
| `implicit declaration of function` | Compiler (GCC: a warning before version 14, now an error) | Header not included |
| `undefined reference to` | Linker | Declared and used, but the object or library is missing, or the name is spelled differently |
| `multiple definition of` | Linker | The same object or function is defined in two files, often because a definition stands in a header |

A program must have exactly one external definition of each name that it uses (6.9). Never repair a missing symbol with
`#include "filter.c"`: the code is then compiled twice as soon as `filter.c` is also in the build.

**Make** repeats only the steps that are necessary. A rule has a target, its prerequisites and a recipe. The recipe
runs when the target is missing or older than a prerequisite. This is a complete makefile for a small program:

```make
CFLAGS := -std=c11 -Wall -Wextra
OBJS   := main.o filter.o

demo: $(OBJS)
	$(CC) $(OBJS) -o $@

%.o: %.c
	$(CC) $(CFLAGS) -MMD -MP -c $< -o $@

-include $(OBJS:.o=.d)
```

`$@` is the target, `$<` the first prerequisite. `%.o: %.c` is one pattern for all objects.
`-MMD` lets the compiler write a file `filter.d` that lists the headers it read; the last line gives these
lists to make.

**Common mistakes**

- *Spaces instead of a tab* before the recipe: make stops with "missing separator".
- *Forgotten headers.* Without the `.d` files, a changed header does not cause a new compile. Old and new structure layouts are linked
  together, without any message.
- *All sources for all objects.* `$(OBJS): $(SRCS)` is found in many tutorials. It says that every object depends on *every* source, so
  one edit compiles everything. The pattern rule gives each object its own source.
- *Changed flags* do not count as a change. After an edit of `CFLAGS`, run `make clean`.

Embedded builds only add files: a cross-compiler as `CC`, start-up code, a linker script, and a step that turns
the ELF file into a hex file. The theory of the dependency graph is in
[Dependency driven builds](../../../05_Build-System/02_Make-CMake/01_learning/01_dependency_driven_builds.md).

#### 2. In the Reference Package
- The software build compiles 6,575 objects, each from its own translation unit. All objects land in one flat folder, so base names must be
  unique over all packages.
- Nobody writes a makefile. The build generates file lists and option files; the compiler still writes a
  dependency file in make format for each object.
- The two C groups run with 8 threads, about 18 minutes. The objects are then collected in archives
  ([Assemble, compile, archive](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/05_assemble_compile_archive.md)).
- One header can reach far: `NvM_Cfg.h` is in the dependency list of 4,965 objects
  ([Dependency driven builds](../../../05_Build-System/02_Make-CMake/01_learning/01_dependency_driven_builds.md)).

#### 3. Worked Example
The example [main.c](../02_example/09_multi_file_programs_and_make/main.c),
[filter.c](../02_example/09_multi_file_programs_and_make/filter.c) with
[Makefile](../02_example/09_multi_file_programs_and_make/Makefile) is a moving average in its own module. Run with GNU make:

| Action before `make` | Commands that make ran |
|---|---|
| First build | compile `main.c`, compile `filter.c`, link |
| Nothing changed | none ("is up to date") |
| `filter.c` saved | compile `filter.c`, link |
| `filter.h` saved | compile both, link |

The last line works because `filter.d` contains `filter.o: filter.c filter.h`. With the rule
`$(OBJS): main.c filter.c` and no `.d` files, the result was different: saving `filter.c` compiled both files, and saving
`filter.h` compiled *nothing*.

Linking `main.o` alone gives "undefined reference to `Filter_Step`". The compiler was content, since the header
promised the function.

#### 4. Elsewhere

| Tool or language | How several files become one program |
|---|---|
| CMake | You list targets and sources; it writes the makefile or Ninja file, header edges included |
| IDE projects | The project file holds the list; often no build outside the IDE |
| Rust, Go | The compiler finds the files of a package itself; no headers |
| C with link-time optimisation (`-flto`) | Files are still separate, but the optimiser sees them together at link time |

**Related**
- [05 Header roles and include hubs](05_header_roles_and_include_hubs.md) · [10 Storage classes and linkage](10_storage_classes_and_linkage.md) · [27 Static and shared libraries](27_static_and_shared_libraries.md)
- [The compile pipeline](../../../05_Build-System/01_Compilers-GCC/01_learning/01_compile_pipeline_preprocess_to_object.md) · [Generated file lists and option files](../../../05_Build-System/02_Make-CMake/01_learning/02_generated_file_lists_and_option_files.md)

### Summary Section
(I write this part myself, from memory, after practising.)
