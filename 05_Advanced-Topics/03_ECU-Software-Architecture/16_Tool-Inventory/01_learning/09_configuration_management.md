---
id: ecu-tool-inventory-n-09-configuration-management
title: Configuration management
kind: tool
packages: [root_files, logs]
sources:
  spec:
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "4.4" }
  code:
    - { package: root_files, path: "neoworkunit.db3" }
    - { package: root_files, path: ".neocm/neosnapshot.db3" }
    - { package: root_files, path: "ProjectComponents.json" }
    - { package: root_files, path: "proj_properties.txt" }
    - { package: root_files, path: "rev.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Configuration management

### Cue Column
- What does configuration management add to a file history?
- What is a baseline?
- Which two databases describe the state of the workspace?
- How does the tool know that a delivered file was changed?
- What does a submodule or a manifest do in a Git project?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    CM[("Configuration<br/>management<br/>server")] -->|"check out<br/>a baseline"| W["Workspace"]
    W --> B["Build"]
    B --> G["Generated files"]
    G --> W
    W -->|"changed files"| CM
    B --> D["Deliverables and<br/>component list"]
    D -->|"new baseline"| CM
```
*The server hands out a fixed set of versions. The build adds files to the workspace, and the tool must keep the two kinds apart.*

**Configuration management** (CM) answers one question at any time: which version of which part
belongs to this product? A version control tool keeps the history of files. A CM system also
manages components with their own versions, their structure and their release state.

A **baseline** is a fixed list of component versions. If you check it out again next year, you
get the same files.

| Question | Answer |
|---|---|
| Why does the build need it? | A build can only be repeated when all inputs have a fixed version |
| What goes in? | Changed components, version numbers, release states |
| What comes out? | A workspace with exactly the files of a baseline |
| When does it run? | Before the build for the checkout, after it for the release |

Do not mix this up with *BSW configuration* in [note 03](03_bsw_configuration_framework.md).
That one sets parameters. This one manages versions. AUTOSAR leaves the CM system open, but ARXML
elements can carry administrative data, such as a revision label
(TPS_GenericStructureTemplate 4.4).

#### 2. In the Reference Package

The package comes from a component-based CM system with a server, not from Git. This note
describes only what it leaves in the workspace.

##### Two databases
Both files are SQLite databases, so a standard viewer can open them.

| Database | Artifacts | Content |
|---|---:|---|
| `.neocm/neosnapshot.db3` | 28,662 | The state at checkout |
| `neoworkunit.db3` | 48,710 | The state now: checked out and generated |

*Counted with SQL queries.*

An **artifact** is a node in a tree: a package, a module, a file or a document. It has a class, a
name, a version and a revision. The larger database marks each artifact as read-only or
read-write.

| Kind | Artifacts | With a file | With a checksum |
|---|---:|---:|---:|
| Read-only: delivered by the CM system | 28,662 | 22,700 | 22,700 |
| Read-write: made by the build | 20,048 | 18,671 | 2 |

The read-only part is the same set as in the snapshot. 5,962 delivered artifacts have no file.
They are structure nodes, or specifications that this checkout leaves out.

##### What the split is good for
- **What did I change?** Each delivered file has a checksum in the database. The column is
  called CRC, but the value is 128 bits long: it is the MD5 hash of the file. If the hash of the
  file on disk differs, somebody changed it.
- **What may I delete?** What is marked read-write came from the build, so a build can make it
  again.
- **Who made this file?** 12,922 generated files have an attribute that names the build tool
  and the target.

So the build tool and the CM tool work together: the build registers its output in the
database. The largest generated groups are 7,321 headers and 6,574 object files.

##### Lists for people and other tools
| File | Content |
|---|---|
| `ProjectComponents.json` | The component tree with versions, see [Component list and versions](../../02_Workspace-and-Build-Pipeline/01_learning/06_component_list_and_versions.md) |
| `proj_properties.txt` | The tool versions, see [Project tool pinning](../../02_Workspace-and-Build-Pipeline/01_learning/07_project_tool_pinning.md) |
| `rev.txt` | One line with a revision |

##### How to recognise the output
A CM tool leaves few marks inside the files. Look for a hidden folder with a database, for
read-only files, and for version blocks in the comment headers of source files. Such a block
was filled in by the tool at check-in and is not maintained by hand.

> [!NOTE]
> Tools are part of the configuration too. The same source with another compiler version is
> another product, so the pin file belongs to the baseline.

#### 3. Worked Example
**Find changed files with a checksum list.** This is the idea of the snapshot database in a few
lines of Python.

```python
import hashlib, json, pathlib, sys

def scan(root):
    return {p.relative_to(root).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in pathlib.Path(root).rglob("*") if p.is_file()}

mode, root = sys.argv[1:3]
if mode == "save":
    json.dump(scan(root), open("snapshot.json", "w"))
else:
    old, new = json.load(open("snapshot.json")), scan(root)
    print("changed:", [f for f in old if f in new and old[f] != new[f]])
    print("missing:", [f for f in old if f not in new])
    print("added:  ", [f for f in new if f not in old])
```

1. A demo folder `src` has `a.c`, `b.c` and `cfg.h`. Run `python snap.py save src`.
2. Edit `b.c`, delete `cfg.h` and let a generator write `gen.h`.
3. Run `python snap.py check src`. It reports `b.c` as changed, `cfg.h` as missing and `gen.h`
   as added.

*Added* is what the build produced or what somebody forgot to check in. The reference package
solves this question with the read-write mark. In Git, `.gitignore` does the same job.

The kind of checksum matters. A CRC or an MD5 hash finds accidental changes. Neither protects
against a person who wants to hide a change, because one can build another file with the same
value. The script therefore uses SHA-256. The list itself also needs protection, for example a
signature. Otherwise somebody changes the file and the list.

#### 4. Elsewhere
| Need | Open alternative | What is missing |
|---|---|---|
| History, branches, review | Git with a server such as GitLab or Gitea | Release states for each component |
| Baseline over many components | Git submodules, or a `west` manifest with fixed revisions | A tree with attributes and classes |
| Large binary files | Git LFS | File locks work only if the server supports them |
| Who made this file? | A log or a provenance file from the build | Must be written by your own build |
| Commercial | PTC RV&S, IBM Engineering Workflow Management, Perforce P4 | — |

For a Git project, `west manifest --freeze` prints a manifest in which every project has a fixed
commit. Commit this output together with the tool versions, and you have a baseline.

**Related**
- [Build framework](04_build_framework.md) · [Artifact classes in the component list](../../01_Architecture-Overview/01_learning/11_artifact_classes_in_the_component_list.md)
- General: [Git](../../../../02_Software/07_Version-Control/01_Git/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
