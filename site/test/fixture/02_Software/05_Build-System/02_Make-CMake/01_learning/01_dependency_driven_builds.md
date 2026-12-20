---
id: make-cmake-n-01-dependency-driven-builds
title: Dependency-driven builds
kind: concept
packages: [NeoOs]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "7.1" }
  code:
    - { package: NeoOs, path: "NeoOs/Os" }
status: reviewed
---

# Cornell Notes

## Topic: Dependency-driven builds

### Cue Column
- What decides whether a target is rebuilt?
- Why does a generated dependency file save time?

### Notes Section

#### 1. Essence
A target is rebuilt when one of its prerequisites is newer than the target.
Make keeps no state of its own: it compares modification times, so a build
that touches only one source recompiles one object and links again. The cost
of a build grows with what changed, $T \approx n_{changed} \cdot t_{compile}$,
not with the size of the project. See the [manual](https://www.gnu.org/software/make/manual/)
and the [vendor slides](../03_resources/vendor-slides.pdf).

```mermaid
flowchart LR
  H[util.h] --> A[a.o]
  H --> B[b.o]
  H --> C[c.o]
  A & B & C --> E[image.elf]
```

> [!TIP]
> Ask make why it rebuilds: `make --debug=b` prints each target it finds out of date.

#### 2. In the Reference Package
The build framework keeps file groups and option files instead of hand-written
makefiles.

##### Where the lists live
Generated lists of sources, includes and objects, one per group.

#### 3. Worked Example
A header included by three sources changes: the three objects are compiled
again, and the image is linked again.

![A changed header makes three objects stale](assets/01_dependency_driven_builds-rebuild.svg)

*The header changes; its three objects and the image are built again.*

<details>
<summary>Why the image is linked again</summary>

The image depends on every object: one newer object is enough.

</details>

#### 4. Elsewhere
Ninja reads the same kind of dependency files and is faster to start.

### Summary Section
Rebuild what changed and what depends on it; dependency files tell what that is.
