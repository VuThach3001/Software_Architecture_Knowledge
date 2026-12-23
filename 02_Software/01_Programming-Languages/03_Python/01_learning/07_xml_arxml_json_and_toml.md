---
id: python-n-07-xml-arxml-json-and-toml
title: XML, ARXML, JSON and TOML
kind: concept
packages: [root_files, NeoConf]
sources:
  ref:
    - { title: "Python 3.14 library reference", section: "xml.etree.ElementTree: Tutorial; Parsing XML with Namespaces; XPath support; Functions", url: "https://docs.python.org/3.14/library/xml.etree.elementtree.html" }
    - { title: "Python 3.14 library reference", section: "XML Processing Modules: XML security", url: "https://docs.python.org/3.14/library/xml.html" }
    - { title: "Python 3.14 library reference", section: "json: Basic Usage; Standard Compliance and Interoperability", url: "https://docs.python.org/3.14/library/json.html" }
    - { title: "Python 3.14 library reference", section: "tomllib", url: "https://docs.python.org/3.14/library/tomllib.html" }
  code:
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_extr.arxml" }
    - { package: root_files, path: "ProjectComponents.json" }
status: draft
---

# Cornell Notes

## Topic: XML, ARXML, JSON and TOML

### Cue Column
- Why does `root.findall(".//SHORT-NAME")` find nothing in an ARXML file?
- What do `tag`, `attrib` and `text` of an element hold?
- How do you build the path `/Pkg/Sub/Name` of an ARXML element?
- How do you read an XML file that is larger than your memory?
- What is lost when you read an XML file and write it again?
- Which format fits settings, which fits data between two programs?
- Why `sort_keys=True` in a generated JSON file?

### Notes Section

#### 1. Essence

| Format | Strength | Weakness | In Python |
|---|---|---|---|
| XML, ARXML | Nested descriptions, schemas for checking, references | Long; namespaces | `xml.etree.ElementTree` |
| JSON | Data between programs, simple | No comments | `json` |
| TOML | Settings written by people, with comments | Awkward for deep nesting | `tomllib` (read only, Python 3.11) |
| CSV | Tables for a spreadsheet | No types, several dialects | `csv` |

**XML is a tree of elements.** Each element has a `tag`, a dict `attrib`, a `text` and children. You loop over the children directly:

```python
import xml.etree.ElementTree as ET

root = ET.parse("limits.xml").getroot()
for item in root.findall("item"):
    print(item.get("name"), item.findtext("max", default="-"))
```

| Call | Finds |
|---|---|
| `find("a/b")` | The first match by path, or `None` |
| `findall("a")` | All *direct* children `a` |
| `findall(".//a")` | All `a` at any depth |
| `iter("a")` | The same as a generator |
| `findtext("a")` | The text of the first `a`, or `None` |

Test the result with `is not None`. `if element:` asks today whether the element has *children*, and Python warns about it.

**Namespaces.** An ARXML file starts with `<AUTOSAR xmlns="http://autosar.org/schema/r4.0">`. This puts *every* element into that namespace, and the parser writes it into the tag:
`{http://autosar.org/schema/r4.0}SHORT-NAME`. A search for the bare name finds nothing, and there is no error. Give the search a short form:

```python
NS = {"ar": "http://autosar.org/schema/r4.0"}
names = root.findall(".//ar:SHORT-NAME", NS)
```

**Paths in ARXML.** Other elements refer to an element by its path, made of the short names on the way down:

```mermaid
flowchart TB
    A["AUTOSAR"] --> P["AR-PACKAGE<br/>SHORT-NAME Demo"]
    P --> Q["AR-PACKAGE<br/>SHORT-NAME Signals"]
    Q --> E["element<br/>SHORT-NAME OilTemp"]
    E -.->|"path"| R["/Demo/Signals/OilTemp"]
```
*Only elements with a `SHORT-NAME` add a part to the path. The containers between them, such as `ELEMENTS`, do not.*

An element of ElementTree does not know its parent. So collect the path on the way down, in a recursive function, and store the result in a dict `path → element`. After that every reference is one look-up.

**Large files.** `ET.parse` builds the whole tree, which needs several times the size of the file. `iterparse` gives each element when its end tag is read:

```python
for _event, element in ET.iterparse(path, events=("end",)):
    if element.tag == WANTED:
        use(element)
        element.clear()
```

`clear()` frees the content. The empty element stays in its parent, so a very long list still grows slowly.

**Writing XML back** changes more than you want. The parser drops comments, and the namespace gets the prefix `ns0:` unless you call `ET.register_namespace("", uri)` first. The data
is the same, the file is not. For a small change in a file under version control, a text replacement with a check is often better.

**Security.** An XML file from an unknown source can be built to use up all memory. The Python documentation has its own section on this, with the version of the Expat parser that is protected.

**JSON**

```python
data = json.loads(path.read_text(encoding="utf-8"))
text = json.dumps(data, indent=2, sort_keys=True, ensure_ascii=False) + "\n"
```

- Keys are always text: the dict key `1` comes back as `"1"`. Tuples come back as lists.
- `NaN` is written by default, but it is not valid JSON; other programs refuse it. `allow_nan=False` makes it an error.
- `sort_keys` and `indent` give one line per value in a fixed order. Then a comparison of two versions shows only real changes.

**TOML.** `tomllib.load` wants the file opened in *binary* mode: `with open("tool.toml", "rb") as f`. A key that is given twice is an error, which catches copy mistakes in settings.
The standard library cannot write TOML.

**Check after parsing.** All three parsers check only the form. Whether `max` exists and is a number is your job. Name the file and the key in the message.

#### 2. In the Reference Package
Both kinds occur there. Configuration, component descriptions and the ECU extract are ARXML ([ARXML kinds in the package](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/01_arxml_kinds_in_the_package.md)).
The component list is a JSON file, `ProjectComponents.json`: nested objects with an `id` and a list `items`. The note
[Component list and versions](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/06_component_list_and_versions.md) has a short Python script that compares two of them.

#### 3. Worked Example
[read_arxml.py](../02_example/07_xml_arxml_json_and_toml/read_arxml.py) reads a tiny ARXML text with invented elements, joins it with limits from TOML and writes JSON. Part of its output:

```text
without the namespace: 0 found
with the namespace   : 2 found
/Demo/Types/uint8 uint8
/Demo/Signals/EngineSpeed uint16
/Demo/Signals/OilTemp uint8
streamed: ['EngineSpeed', 'OilTemp']
not XML: mismatched tag: line 1, column 8
```

1. The first two lines use the same data and nearly the same call. Only the namespace is different.
2. `walk` calls itself for each child and carries the path so far.
3. `iterparse` finds the same signals without keeping their content.
4. A broken file raises `ET.ParseError` with line and column.
5. The parser gets *bytes*, not text. It reads the encoding from the first line of the file itself.

#### 4. Elsewhere

| Need | Tool |
|---|---|
| Full XPath, schema validation, comments kept | Package `lxml` |
| Check against an XSD on the command line | `xmllint --schema` |
| A quick question to a JSON file | `jq`; `python -m json` (since 3.14) formats and checks |
| Rules for JSON data | JSON Schema, package `pydantic` |
| Generate files from the data | Jinja2 ([Generators and templates](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/06_generators_and_templates.md)) |

**Related**
- [05 Files and text](05_files_paths_and_text.md) · [08 Data classes for the result](08_classes_dataclasses_and_type_hints.md) · [01 Helper scripts](01_build_and_sil_helper_scripts.md)
- [ARXML and the meta-model](../../../19_AUTOSAR/02_Methodology-and-Templates/01_learning/02_arxml_and_meta_model.md)
- [C: trees](../../01_C/01_learning/32_trees_hash_maps_and_sliding_window.md) · [C: recursion](../../01_C/01_learning/21_recursion.md)

### Summary Section
(I write this part myself, from memory, after practising.)
