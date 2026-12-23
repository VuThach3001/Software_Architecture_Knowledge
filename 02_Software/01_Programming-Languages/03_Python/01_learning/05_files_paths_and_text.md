---
id: python-n-05-files-paths-and-text
title: Files, paths and text
kind: concept
packages: [root_files, logs]
sources:
  ref:
    - { title: "Python 3.14 library reference", section: "pathlib: Concrete paths; Reading and writing files; Reading directories", url: "https://docs.python.org/3.14/library/pathlib.html" }
    - { title: "Python 3.14 library reference", section: "Built-in Functions: open", url: "https://docs.python.org/3.14/library/functions.html" }
    - { title: "Python 3.14 documentation, Unicode guide", section: "Reading and Writing Unicode Data; Files in an Unknown Encoding", url: "https://docs.python.org/3.14/howto/unicode.html" }
    - { title: "Python 3.14 library reference", section: "re: Regular Expression Syntax; Module contents", url: "https://docs.python.org/3.14/library/re.html" }
    - { title: "What's New in Python 3.15", section: "PEP 686: UTF-8 as the default encoding", url: "https://docs.python.org/3/whatsnew/3.15.html" }
  code:
    - { package: root_files, path: "build.log" }
    - { package: logs, path: "_neolog/neobuild" }
status: draft
---

# Cornell Notes

## Topic: Files, paths and text

### Cue Column
- What is the difference between `str` and `bytes`?
- Why do you always write `encoding="utf-8"`?
- What does a wrong encoding look like, and when does it give an error?
- Why does a file written on Windows have more bytes than the text has characters?
- `read_text` or a loop over lines: what decides?
- What is the difference between `re.match`, `re.search` and `re.fullmatch`?
- Why sort the result of `glob`?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    D["File on disk<br/>bytes 32 35 20 C2 B0 43"] -->|"decode with UTF-8"| S["str in the program<br/>25 °C"]
    S -->|"encode with UTF-8"| D
    D -->|"decode with Latin-1"| W["wrong text, no error<br/>25 Â°C"]
    classDef bad fill:#ffd6d6,stroke:#b34d4d
    class W bad
```
*A file holds bytes. Text exists only after decoding, and the file does not say which encoding is right.*

**Paths.** `pathlib.Path` replaces work with text and slashes:

| Wanted | Code |
|---|---|
| Join | `root / "build" / "app.hex"` |
| Name, stem, ending | `p.name`, `p.stem`, `p.suffix` |
| Other ending | `p.with_suffix(".bin")` |
| Folder of this script | `Path(__file__).parent` |
| Create folders | `p.mkdir(parents=True, exist_ok=True)` |
| Find files below | `sorted(root.rglob("*.c"))` |
| Always `/` in the output | `p.as_posix()` |

- A relative path starts at the *current* folder, not at the folder of the script. For files that belong to the script use `Path(__file__).parent`.
- `glob` and `rglob` give the names in the order of the file system. Without `sorted` two PCs can produce two different reports.
- If the right side of `/` is an absolute path, the left side is dropped. Take care with names from outside.

**Reading.** For small files `text = p.read_text(encoding="utf-8")` is enough. For logs of many megabytes go line by line:

```python
with p.open(encoding="utf-8", errors="replace") as file:
    for line in file:
        handle(line.rstrip("\n"))
```

`with` closes the file, also after an exception. Each line still has its `\n` at the end.

**Encoding.** Up to Python 3.14, `open()` without `encoding` uses the setting of the system, for example `cp1252` on a Western Windows PC and UTF-8 on Linux. Since 3.15 it is
UTF-8 everywhere. Always name the encoding, then the version does not matter.

| Situation | What happens |
|---|---|
| UTF-8 file read as Latin-1 | No error, but `°` becomes `Â°` |
| Latin-1 file read as UTF-8 | `UnicodeDecodeError`, if it has a character outside ASCII |
| UTF-8 file with a byte order mark | The text starts with `\ufeff`; read it with `utf-8-sig` |
| Broken bytes in a log | `errors="replace"` puts `\ufffd` there and goes on |

Use `errors="replace"` for reading logs only. In a file that you write back, it would destroy data.

**Line ends.** In text mode Python turns `\r\n` into `\n` when reading. When writing on Windows it turns `\n` into `\r\n`. So the same script gives different files on
two systems. For generated files fix it: `p.write_text(text, encoding="utf-8", newline="\n")` (Python 3.10 or later). Binary files need `read_bytes` and `write_bytes`: no
decoding, no change of line ends.

**Text methods first.** Many tasks need no regular expression:

```python
"a.c:12:warn".split(":")          # ['a.c', '12', 'warn']
"  a   b ".split()                # ['a', 'b'], any white space
"key=1=2".partition("=")          # ('key', '=', '1=2')
"file.c".endswith((".c", ".h"))   # True
"0x1F".removeprefix("0x")         # '1F'
```

**Regular expressions** describe a pattern. Write them as raw strings `r"..."`, so that `\d` reaches the `re` module unchanged:

```python
LINE = re.compile(r"(?P<file>[\w.]+):(?P<line>\d+): warning (?P<code>W\d+)")

if m := LINE.search(text):
    print(m["file"], int(m["line"]), m["code"])
```

| Function | Looks |
|---|---|
| `re.search` | Anywhere in the text |
| `re.match` | Only at the start; the end may be anything |
| `re.fullmatch` | The whole text must fit |
| `re.findall`, `re.finditer` | All places; `finditer` gives match objects |
| `re.sub` | Replaces; the new text can come from a function |

- All of the first three return `None` if nothing fits. Test it before you use the result.
- `.*` takes as much as possible, `.*?` as little as possible. `".*"` on a line with two quoted words matches from the first quote to the last one.
- Named groups `(?P<name>...)` keep the program readable when the pattern grows.
- Regular expressions are wrong for nested formats such as XML or C code. Use a parser.

> [!TIP]
> To replace a file safely, write a temporary file in the same folder and then call `tmp.replace(target)`. A reader sees the old or the new file, never half of one.

#### 2. In the Reference Package
The build there writes one main log, `build.log`, and further logs per step and per compiled file
([Build logs and failure triage](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/05_build_logs_and_failure_triage.md)).
A large project prints many warnings even when the build succeeds, so nobody reads such a log from top to bottom. A script that counts messages by code, and compares the counts with the last good build, shows what is new.

#### 3. Worked Example
[log_report.py](../02_example/05_files_paths_and_text/log_report.py) writes two small logs and reports on them:

```text
logs found: ['build/can.log', 'build/os.log']
3  W101  unused variable
1  W205  missing newline at end of file
first error: os.c:42: undefined name 'TickCount'
bytes on disk: b'one\ntwo\n'
utf-8 : 6 bytes, latin-1: 5 bytes
wrong encoding, no error: '25 Â°C'
wrong encoding, error   : UnicodeDecodeError
```

1. Lines that do not fit the pattern (`compile can.c`, `done`) are skipped by `fullmatch`.
2. `Counter.most_common()` puts the most frequent message first. That is useful for warnings; for errors the *first* one counts.
3. `newline="\n"` gives 8 bytes on every system. Without it, Windows writes 10.
4. The degree sign needs two bytes in UTF-8 and one in Latin-1. Read with the wrong encoding, one direction gives wrong text and the other an error.

#### 4. Elsewhere

| Need | Tool |
|---|---|
| Search quickly in many files | `grep`, `ripgrep` |
| Columns and sums in a shell | `awk` |
| Tables with quotes and separators | Python `csv`, not `split(",")` |
| Text files in C | `fgets` and `sscanf` ([C note 18](../../01_C/01_learning/18_character_and_string_io.md), [C note 19](../../01_C/01_learning/19_formatted_io.md)) |

**Related**
- [06 Bytes and hex files](06_bytes_struct_and_hex_files.md) · [07 XML, JSON, TOML](07_xml_arxml_json_and_toml.md) · [09 Errors and command-line tools](09_errors_logging_and_command_line_tools.md)

### Summary Section
(I write this part myself, from memory, after practising.)
