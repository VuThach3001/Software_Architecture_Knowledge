---
id: atlas-workspace-folders-n-08-generator-classes-and-accessors
title: ".bin and .accessors — Java classes around the generators"
kind: package
packages: [generator_classes_and_accessors, ide_settings, NeoConf]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "3.5.2.9, 3.6.3.2" }
  code:
    - { package: generator_classes_and_accessors, path: ".bin" }
    - { package: generator_classes_and_accessors, path: ".accessors/ecucvalues" }
    - { package: ide_settings, path: ".classpath" }
status: reviewed
---

# Cornell Notes

## Topic: .bin and .accessors — Java classes around the generators

### Cue Column
- Is `.bin` a folder with files for the ECU?
- I want to change a generator. Which file do I open?
- A generator does not find a parameter. What can the accessor class tell me?
- Who writes the two folders, and what must run after I delete them?

### Notes Section

#### 1. Essence
A generator of a BSW module is a program that runs on the computer (TR_Methodology 3.5.2.9). In the reference package many generators are written in Java. Java
code is compiled into class files. It also needs a way to read configuration values. **Accessors** are generated classes for this: one method per parameter, so that
the compiler finds a wrong name. General topic: [ECU Configuration](../../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/README.md).

#### 2. In the Reference Package

##### Purpose
The two folders support the Java generators. Nothing in them goes into the ECU.

| Question | Answer |
|---|---|
| Who writes it? | The workbench: its Java builder writes `.bin`, and the session that runs phase 1 writes `.accessors` |
| In which stage? | `.accessors` before the first action of phase 1. `.bin` each time the workbench compiles the project, so it can be newer than the build. |
| Who reads it? | The generators use the accessor classes. `.bin` belongs to the Java builder of the workbench. If phase 1 loads generators from it is open (to verify). |
| May I edit it? | No. Both folders are generated. |
| May I delete it? | `.accessors`: yes, the next run of phase 1 writes it before the first action. `.bin`: the workbench can compile it again. Let it do so before you run phase 1, because the build logs do not show if phase 1 needs the folder. |

##### Position
Cluster *Workspace Folders*. It stands beside phase 1.

```mermaid
flowchart LR
  D["Parameter<br/>definitions"] --> A[".accessors<br/>Java sources"]
  J["Java sources of<br/>the generators"] --> W["Java builder of<br/>the workbench"]
  W --> B[".bin<br/>class files"]
  A --> X["Generators<br/>in phase 1"]
  J --> X
  B --> E["Workbench"]
  classDef out fill:#d9f2d9,color:#17351a
  classDef inp fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class D,J inp
  class A,B out
  class W,X,E oth
```
*The definitions lead to `.accessors`, the sources of the generators to `.bin`. The people work only on the two boxes on the left.*

##### Folder tree
| Folder | Content |
|---|---|
| `.accessors/ecucvalues` | One Java **source** file per module definition and one root class, `EcucValues.java` |
| `.bin/<generator package>` | Compiled **classes** of the generators, one folder per generator package |
| `.bin`, directly | Compiled checks of the system model, for example of names and mappings |

The name `.bin` is close to [_bin](04_binaries.md), but the two have nothing in common: `.bin` is Java for the computer, `_bin` holds the program for the ECU.

##### Files by role
| Problem | Open first |
|---|---|
| What does the generator of a module do? | The `.java` file in the folder of the module, not the class file |
| How is a parameter called in Java? | `.accessors/ecucvalues/<Module>.java` |
| May a container exist more than once? | The same file: a method that returns a list means yes |
| My new parameter is unknown in Java | The parameter definition of the module; then run phase 1 |
| The editor marks accessor classes as unknown | Look if `.accessors` exists. If not, run phase 1. |

Accessor classes offer three views of the same values: this product, all variants, or one post-build variant. A wrong view can be the reason why a generator
"does not see" a container.

##### Configuration and generated output
The accessors follow the **parameter definitions**, not the values. If you change a value in `NeoConf`, the classes stay the same. If you add a parameter
to a definition, the class of this module changes.

The plan of phase 1 names the Java source files of a generator as its input, not the class files in `.bin`. So change the source in the package folder. How the framework
loads the program during the run is open (to verify).

> [!NOTE]
> The list of source folders for the Java builder is in `.classpath` in the root folder. The same file names `.bin` as the output folder.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Package folders | Parameter definitions, Java sources |
| In | `.classpath` | Source folders and output folder of the Java builder |
| Out | Generators and forwarders | Methods to read and to add values |
| Out | Workbench | Compiled classes |

The software build, phase 2, reads neither of the two folders. They are not in its list of files.

##### Scheduling
Does not apply. The Java code runs on the build computer and never in the ECU.

##### AUTOSAR mapping
| AUTOSAR | Here |
|---|---|
| BSW module generator (TR_Methodology 3.5.2.9) | Source in the package folder, class files in `.bin` |
| BSW generator framework (TR_Methodology 3.6.3.2) | The framework that calls the generators of the modules |
| — | Accessor classes are a feature of the tool. AUTOSAR does not define them. |

##### Related topics
- [Configuration Process](../../../03_Configuration-Process/README.md): generators, templates and typed accessors
- [Tool Inventory](../../../16_Tool-Inventory/README.md): the workbench and the configuration framework
- Input of the generators: [Software and Tool Configuration](../../18_Software-and-Tool-Configuration/README.md)
- Project files of the workbench: [IDE settings](09_ide_settings.md)

#### 4. Elsewhere
Tools for data exchange work in the same way: a compiler reads the definition of a message and generates a class with methods for each field. An open platform can use
this idea for its configuration too.

### Summary Section
<!-- Written by me, from memory, after practising. -->
