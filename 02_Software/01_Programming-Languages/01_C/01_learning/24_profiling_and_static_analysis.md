---
id: c-n-24-profiling-and-static-analysis
title: Profiling and static analysis
kind: concept
packages: [NeoOs, generated_intermediates]
sources:
  ref:
    - { title: "GCC manual", section: "Program Instrumentation Options", url: "https://gcc.gnu.org/onlinedocs/gcc/Instrumentation-Options.html" }
    - { title: "GCC manual", section: "Options That Control Static Analysis", url: "https://gcc.gnu.org/onlinedocs/gcc/Static-Analyzer-Options.html" }
    - { title: "MISRA C:2012", section: "Rule 21.3" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsMeasmt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: Profiling and static analysis

### Cue Column
- Which questions need a running program, and which can be answered from the source alone?
- How does gprof get its call counts, and how does it get its times?
- What does gcov tell you that gprof does not?
- Why can a static analyser report an error that is none, and miss one that is real?
- Which part of the program is worth optimising, and how large can the gain be?
- Why does a profile made on the PC say little about cache and flash effects on the ECU?

### Notes Section

#### 1. Essence

| Question | Tool | Program runs? |
|---|---|---|
| Where does the time go? | Profiler: gprof, perf, Callgrind | Yes |
| Which lines and branches were executed? | Coverage: gcov | Yes |
| Did this run break a rule of the language? | Sanitizers, Valgrind Memcheck | Yes |
| Can some run break it? | Static analyser: `-fanalyzer`, clang-tidy, Cppcheck, commercial tools | No |
| How much stack does a function need? | `-fstack-usage` | No |

*Dynamic tools see one run exactly. Static tools see many runs, but only approximately.*

**Two ways to profile.** *Instrumentation* adds code that counts. The counts are exact, but the extra code
slows the program and disturbs short functions most. *Sampling* interrupts the program at a fixed rate and notes where it
is. That costs little, but the times are statistical: a function with only a few samples is noise.

![Every 10 milliseconds the profiler notes the running function. Ten samples estimate the share of each function.](assets/24_profiling_and_static_analysis-sampling.svg)
*Ten samples in 100 ms (invented numbers). Six hits show the hot spot; a single hit proves little.*

**gprof mixes both.** With `-pg` every function reports its call to a counter, and a sampler looks at the program counter,
typically every 10 ms. The data goes to `gmon.out` when the program *exits normally*. Keep the limits in mind:
inlined functions disappear from the profile, code in shared libraries is not covered, and threads are poorly supported. On
Linux, `perf` needs no special build and is usually the better choice. Callgrind (part of Valgrind) simulates
the CPU and counts instructions: repeatable, but tens of times slower.

**gcov counts lines and branches.** `--coverage` gives an execution count for each line. It measures no time. It finds loops that
run more often than you thought, and code that no test reaches. Full line coverage does not prove correctness: it
says that a line ran, not that its result was checked.

**Optimise in this order.** Measure, change the largest item, measure again. If a part takes the fraction $p$ of the run time and becomes $s$
times faster, the whole program gains

$$\text{speed-up} = \frac{1}{(1-p) + p/s}$$

For $p = 0.2$ even an infinitely fast version gives only a factor of 1.25. Profile the optimised build: at `-O0`
other functions are hot.

**Static analysis reads code without running it.** Compiler warnings are the simplest form; `-Wall -Wextra` costs nothing. A
*path-sensitive* analyser goes further: it follows branches with symbolic values and reports the path to the error. No tool
can decide every such question, so each makes a compromise:

- **False positive:** a report about a path that can never happen. Too many, and people stop reading.
- **False negative:** a real defect without a report. "No findings" is not a proof.
- Some tools (Polyspace Code Prover, Astrée) aim to miss no error of a given class, and pay with more false alarms.

An analyser does not know what a function *should* do. A wrong formula without undefined behaviour passes.

**Common mistakes**
- Guessing the hot spot instead of measuring it.
- Silencing a warning with a cast instead of understanding it.
- Starting static analysis late: thousands of findings on old code hide the ten that matter. Compare with a baseline
  and accept no *new* finding.

**On an embedded target** gprof does not fit: there is no file system and no process exit. There one uses a cycle counter around
a function, a trace tool, or a debug probe. A PC profile still shows a bad algorithm, but not flash wait states, cache misses
or interrupts. A measured maximum is also not the worst case. Static analysis does not depend on the hardware.

#### 2. In the Reference Package
- `NeoOs/neo_OsMeasmt` measures on the running ECU: response time per task, load per core and stack use, each as current value
  and maximum. Stack use is found with watermarks. OS callbacks also feed a timing tracer
  ([Runtime and stack measurement](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/14_runtime_and_stack_measurement.md)).
- The compiler does a first static check: four diagnostics are raised to errors, among them a missing `return` and
  returning a pointer to a local variable
  ([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).
- Which separate static analyser or MISRA checker is used is not in these notes (to verify).

#### 3. Worked Example
**A hot spot.** [hotspot.c](../02_example/24_profiling_and_static_analysis/hotspot.c) computes a checksum over 40,000 values and counts the pairs of equal
values. gprof (GCC 13, PC, shortened):

```text
  %      self
 time   seconds    calls  name
 99.10     1.10        1  count_pairs
  0.00     0.00    40000  add_checksum
```

The function with 40,000 calls costs nothing measurable; the one with a single call takes everything. gcov explains it: the comparison
in the inner loop ran 799,980,000 times, which is 40,000 × 39,999 / 2. The values are only 0 to 99, so one pass is enough:

```c
static uint32_t seen[100];
for (uint32_t i = 0u; i < n; i++) {
    pairs += seen[v[i]];     /* pairs with all earlier equal values */
    seen[v[i]]++;
}
```

It returns the same 7,980,000 with 40,000 steps. gcov also marks the error branch of `fill` with `#####`: never executed.

**A leak on the error path.** `gcc -Wall -Wextra` accepts these lines in silence:

```c
unsigned char *tmp = malloc(n);
FILE *f = fopen(name, "rb");
if (f == NULL) { return -1; }
```

`gcc -fanalyzer` reports "leak of 'tmp'" with the path: allocated here, branch taken when `f` is NULL, lost at `return`. In the full
function it also found that `tmp` is used without a check for NULL.

#### 4. Elsewhere

| Need | GCC / Linux | LLVM / Clang | Embedded target |
|---|---|---|---|
| Time per function | `perf`, gprof | `perf`, XRay | Cycle counter, trace tool |
| Coverage | gcov, lcov | `llvm-cov` | Instrumented unit tests, trace |
| Path analysis | `-fanalyzer` (made for C) | `scan-build`, clang-tidy | Same tools on the PC |
| Memory errors at run time | `-fsanitize=address,undefined` | The same | MPU, traps |

MISRA C needs such tools: most rules can only be enforced on a large project by an automatic checker. The leak above cannot
happen under Rule 21.3, which bans `malloc`.

**Related**
- [08 C99 subset and coding rules](08_c99_subset_and_coding_rules.md) · [21 Recursion](21_recursion.md) · [23 Debugging with GCC and GDB](23_debugging_with_gcc_and_gdb.md) · [28 Assert and stdlib](28_assert_and_stdlib.md)
- [Compiler flags that matter](../../../05_Build-System/01_Compilers-GCC/01_learning/02_compiler_flags_that_matter.md)

### Summary Section
(I write this part myself, from memory, after practising.)
