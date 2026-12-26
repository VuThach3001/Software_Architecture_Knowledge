"""Purpose : read a small ARXML text with namespaces, take limits from TOML, write sorted JSON.
Checked : Python 3.14 and 3.13; needs 3.11 or later. Standard library only.
Run     : python read_arxml.py
Expected output:

    without the namespace: 0 found
    with the namespace   : 2 found
    /Demo/Types/uint8 uint8
    /Demo/Signals/EngineSpeed uint16
    /Demo/Signals/OilTemp uint8
    streamed: ['EngineSpeed', 'OilTemp']
    not XML: mismatched tag: line 1, column 8
    {
      "EngineSpeed": {
        "max": 8000,
        "type": "uint16"
      },
      "OilTemp": {
        "max": 150,
        "type": "uint8"
      }
    }
"""

import io
import json
import tomllib
import xml.etree.ElementTree as ET
from collections.abc import Iterator

NS = {"ar": "http://autosar.org/schema/r4.0"}
# Invented and much smaller than a real file; BASE is not an AUTOSAR element.
ARXML = """<?xml version="1.0" encoding="UTF-8"?>
<AUTOSAR xmlns="http://autosar.org/schema/r4.0"><AR-PACKAGES><AR-PACKAGE>
  <SHORT-NAME>Demo</SHORT-NAME><AR-PACKAGES>
    <AR-PACKAGE><SHORT-NAME>Types</SHORT-NAME><ELEMENTS>
      <DEMO-TYPE><SHORT-NAME>uint8</SHORT-NAME><BASE>uint8</BASE></DEMO-TYPE>
    </ELEMENTS></AR-PACKAGE>
    <AR-PACKAGE><SHORT-NAME>Signals</SHORT-NAME><ELEMENTS>
      <DEMO-SIGNAL><SHORT-NAME>EngineSpeed</SHORT-NAME><BASE>uint16</BASE></DEMO-SIGNAL>
      <DEMO-SIGNAL><SHORT-NAME>OilTemp</SHORT-NAME><BASE>uint8</BASE></DEMO-SIGNAL>
    </ELEMENTS></AR-PACKAGE>
  </AR-PACKAGES></AR-PACKAGE></AR-PACKAGES></AUTOSAR>
"""
LIMITS = """
[limits]          # TOML has comments, JSON has none
EngineSpeed = 8000
OilTemp = 150
"""


def walk(node: ET.Element, path: str = "") -> Iterator[tuple[str, str]]:
    """Yield (path, base type). A path is made of the short names on the way down."""
    name = node.findtext("ar:SHORT-NAME", namespaces=NS)
    if name is not None:
        path = f"{path}/{name}"
    base = node.findtext("ar:BASE", namespaces=NS)
    if base is not None:
        yield path, base
    for child in node:
        yield from walk(child, path)


def stream(source: io.BytesIO) -> list[str]:
    """For large files: use each element when it is complete, then empty it."""
    names, tag = [], f"{{{NS['ar']}}}DEMO-SIGNAL"
    for _event, element in ET.iterparse(source, events=("end",)):
        if element.tag == tag:
            names.append(element.findtext("ar:SHORT-NAME", namespaces=NS))
            element.clear()
    return names


def main() -> None:
    data = ARXML.encode("utf-8")  # bytes: the parser reads the encoding from the first line
    root = ET.fromstring(data)
    print("without the namespace:", len(root.findall(".//DEMO-SIGNAL")), "found")
    print("with the namespace   :", len(root.findall(".//ar:DEMO-SIGNAL", NS)), "found")
    for path, base in walk(root):
        print(path, base)
    print("streamed:", stream(io.BytesIO(data)))

    try:
        ET.fromstring("<A><B></A>")
    except ET.ParseError as err:
        print("not XML:", err)

    limits = tomllib.loads(LIMITS)["limits"]
    signals = {path.rsplit("/", 1)[1]: base for path, base in walk(root) if "/Signals/" in path}
    result = {name: {"type": base, "max": limits[name]} for name, base in signals.items()}
    print(json.dumps(result, indent=2, sort_keys=True))  # sorted: a diff shows real changes


if __name__ == "__main__":
    main()
