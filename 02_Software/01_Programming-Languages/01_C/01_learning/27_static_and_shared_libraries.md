---
id: c-n-27-static-and-shared-libraries
title: Static and shared libraries
kind: concept
packages: [generated_intermediates, NeoOs]
sources:
  ref:
    - { title: "GCC manual", section: "Options for Linking", url: "https://gcc.gnu.org/onlinedocs/gcc/Link-Options.html" }
    - { title: "GCC manual", section: "Options for Code Generation Conventions", url: "https://gcc.gnu.org/onlinedocs/gcc/Code-Gen-Options.html" }
    - { title: "POSIX.1-2017", section: "dlopen, dlsym, dlerror, dlclose", url: "https://pubs.opengroup.org/onlinepubs/9699919799/functions/dlopen.html" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/linker/libs" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/obj_linker_cmd.lcf" }
status: reviewed
---

# Cornell Notes

## Topic: Static and shared libraries

### Cue Column
- What is inside a `.a` file, and which part of it enters the program?
- Why does `gcc -lfilter main.o` fail when `gcc main.o -lfilter` works?
- What are the real name, the soname and the linker name of a shared library?
- What does `-fPIC` change, and why does a shared library need it?
- Where does the Linux loader search for a library?
- When do you use `dlopen` instead of normal linking?
- Why does an ECU normally have only static libraries?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    O["mean.o, clip.o"] -->|"ar rcs"| A["libfilter.a"]
    O2["mean.o, clip.o<br/>built with -fPIC"] -->|"gcc -shared"| S["libfilter.so.1.0"]
    A -->|"link: needed members are copied"| E1["program<br/>complete"]
    S -->|"link: only the name is stored"| E2["program<br/>needs libfilter.so.1"]
    E2 -->|"program start: loader"| R["library mapped<br/>into memory"]
    S -->|"at run time: dlopen"| R
```
*Three times to connect code: at link time, at program start, or on request.*

| | Static `.a` | Shared `.so` |
|---|---|---|
| Code is | Copied into each program | Loaded once, code pages shared by all processes |
| Library bug fix | Link every program again | Replace the file, if the interface stays compatible |
| Can fail at start | No | Yes: file missing or wrong version |
| Call | Direct | Often through a table; slightly slower |

**Static library.** An archive is a container of object files with an index of their symbols:

```sh
gcc -c mean.c clip.c
ar rcs libfilter.a mean.o clip.o     # r insert, c create, s index
gcc main.o -L. -lfilter -o demo      # -lfilter means libfilter.so or .a
```

The linker takes a *member* (one whole `.o`) only if it defines a symbol that is still undefined. **Order therefore matters**: the linker
reads from left to right, and a library named before the object that needs it contributes nothing. For libraries that need each other, GNU ld
has `--start-group … --end-group`. An archive does not store which other libraries it needs. Details are in
[Object, archive, ELF, map, hex](../../../05_Build-System/01_Compilers-GCC/01_learning/04_object_archive_elf_map_hex.md).

![A static library is copied into every program at link time. A shared library is loaded once and used by both programs.](assets/27_static_and_shared_libraries-copy-or-share.svg)
*A static library is copied into each program, a shared library exists once. That also decides how a bug fix reaches the user.*

**Shared library.** The program stores only the *name* of the library. The loader finds the file at start and connects the symbols. The library
must work at any address, so it is compiled as **position-independent code** (`-fPIC`): jumps are relative, and external
symbols go through a table that the loader fills. The code itself stays unchanged and can be shared between processes; each process gets its own
copy of the *data*.

```sh
gcc -fPIC -shared -Wl,-soname,libfilter.so.1 mean.c clip.c -o libfilter.so.1.0
ln -s libfilter.so.1.0 libfilter.so.1
ln -s libfilter.so.1 libfilter.so
```

| Name | Example | Used by |
|---|---|---|
| Real name | `libfilter.so.1.0` | The file itself |
| Soname | `libfilter.so.1` | The loader; stored in the program |
| Linker name | `libfilter.so` | `-lfilter` at link time |

**The soname is a promise.** Everything under `libfilter.so.1` has a compatible *binary* interface (ABI). A removed
function, another parameter type or a new member in a public `struct` breaks it: old programs still start and then compute with wrong
offsets. Such a change needs `libfilter.so.2`.

**Search path.** `-L` helps only at link time. At start the Linux loader looks in `LD_LIBRARY_PATH`, in the path stored with
`-Wl,-rpath,<dir>`, in its cache (`ldconfig`) and in the system folders. `ldd program` shows the result. `$ORIGIN` in an rpath means "folder
of the program". Keep `LD_LIBRARY_PATH` for tests.

**Loading on request.** `dlopen` loads a library while the program runs, `dlsym` returns the address of a symbol, `dlerror` the error text
and `dlclose` gives the library back. This suits plug-ins: the program starts without the file. Libraries it depends on are loaded
automatically. POSIX guarantees that the `void *` from `dlsym` can be converted to a function pointer; ISO C does not, so `-Wpedantic` warns.

**Common mistakes**
- Both `.so` and `.a` exist, and `-lfilter` silently takes the `.so`. Name the archive file directly, or use `-static`.
- Every function is visible by default. `-fvisibility=hidden` plus an export list keeps the interface small.
- Mixing objects built with different ABI options (floating-point registers, `-fshort-enums`).

**On an ECU** there is no loader and no file system: the image is linked once to fixed addresses. Libraries are static. Suppliers deliver
archives to protect their source code or to keep a tested binary unchanged.

#### 2. In the Reference Package
- The build makes three archives. The largest holds the objects of the main C group and the reset vectors. The link takes
  only the members that resolve a needed symbol.
- The link input is one `GROUP( … )` of archives, some of them prebuilt, so their order does not matter.
- The OS kernel comes as a static library. The build removes a few members before the link
  ([Assemble, compile, archive](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/05_assemble_compile_archive.md)).

The link inputs in these notes are objects and archives only; no shared library is among them.

#### 3. Worked Example
**What the linker takes.** [main.c](../02_example/27_static_and_shared_libraries/main.c) calls `filter_mean`, but not `filter_clip`. Each function has its own
source file. Results with GCC 13 (MinGW):

| Link command | Result |
|---|---|
| `gcc main.o -L. -lfilter -o demo` | Works; `nm demo` shows only `filter_mean` |
| `gcc main.o mean.o clip.o -o demo` | Works; both functions are in the program |
| `gcc -L. -lfilter main.o -o demo` | ``undefined reference to `filter_mean'`` |

1. In the first line `main.o` leaves `filter_mean` open. The archive index points to `mean.o`; `clip.o` is not needed.
2. Objects named directly are always linked, needed or not.
3. In the third line nothing is open yet when the linker reads the archive, so it takes nothing.

One function per file makes a library fine-grained. `-ffunction-sections` with `-Wl,--gc-sections` gives the same effect without splitting
files. The folder also has a [Makefile](../02_example/27_static_and_shared_libraries/Makefile) for both kinds and a
[dlopen example](../02_example/27_static_and_shared_libraries/plugin_host.c) (Linux only, not run yet).

#### 4. Elsewhere

| | Linux | Windows | macOS |
|---|---|---|---|
| Static | `.a` | `.lib`, MinGW `.a` | `.a` |
| Shared | `.so` + soname | `.dll` + import library | `.dylib` + install name |
| Load at run time | `dlopen` | `LoadLibrary`, `GetProcAddress` | `dlopen` |
| Show dependencies | `ldd`, `readelf -d` | `dumpbin /dependents` | `otool -L` |

**Related**
- [09 Multi-file programs and make](09_multi_file_programs_and_make.md) · [10 Storage classes and linkage](10_storage_classes_and_linkage.md) · [26 Function pointers and callbacks](26_function_pointers_and_callbacks.md)
- [Linker and linker scripts](../../../05_Build-System/01_Compilers-GCC/01_learning/03_linker_and_linker_scripts.md)

### Summary Section
(I write this part myself, from memory, after practising.)
