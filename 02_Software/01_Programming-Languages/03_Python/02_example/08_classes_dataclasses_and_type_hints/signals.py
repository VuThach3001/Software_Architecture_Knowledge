"""Purpose : a checked data class, an enum, and a Protocol with two independent classes.
Checked : Python 3.14 and 3.13; needs 3.11 or later. Standard library only.
Run     : python signals.py
Expected output:

    Signal(name='OilTemp', factor=0.5, offset=-40.0, unit=<Unit.CELSIUS: 'degC'>)
    equal: True, usable as a dict key: True
    raw 170 -> 45.0 degC
    changed: FrozenInstanceError
    checked: factor must not be 0
    copy   : 0.1
    hints are not checked at run time: factor='x'
    OilTemp;45.0;degC
    memory: ['OilTemp=45.0']
    shared list: [1, 2], own lists: [1] [2]
"""

from dataclasses import FrozenInstanceError, dataclass, field, replace
from enum import Enum
from typing import Protocol


class Unit(Enum):
    NONE = ""
    CELSIUS = "degC"


@dataclass(frozen=True, slots=True)
class Signal:
    name: str
    factor: float = 1.0
    offset: float = 0.0
    unit: Unit = Unit.NONE

    def __post_init__(self) -> None:
        if self.factor == 0:
            raise ValueError("factor must not be 0")

    def physical(self, raw: int) -> float:
        return raw * self.factor + self.offset


class Sink(Protocol):
    """Everything with this method fits; a class does not have to name Sink."""

    def write(self, signal: Signal, value: float) -> None: ...


class CsvSink:
    def write(self, signal: Signal, value: float) -> None:
        print(signal.name, value, signal.unit.value, sep=";")


@dataclass
class MemorySink:
    lines: list[str] = field(default_factory=list)  # a new list for each object

    def write(self, signal: Signal, value: float) -> None:
        self.lines.append(f"{signal.name}={value}")


def report(signal: Signal, raw: int, sink: Sink) -> None:
    sink.write(signal, signal.physical(raw))


class Shared:
    values = []  # wrong on purpose: belongs to the class, so all objects share it


class Own:
    def __init__(self) -> None:
        self.values = []


def main() -> None:
    oil = Signal("OilTemp", factor=0.5, offset=-40.0, unit=Unit.CELSIUS)
    print(oil)
    twin = replace(oil)
    print(f"equal: {oil == twin}, usable as a dict key: {twin in {oil: 1}}")
    print(f"raw 170 -> {oil.physical(170)} {oil.unit.value}")
    try:
        oil.factor = 2.0
    except FrozenInstanceError as err:
        print("changed:", type(err).__name__)
    try:
        replace(oil, factor=0)
    except ValueError as err:
        print("checked:", err)
    print("copy   :", replace(oil, factor=0.1).factor)
    print(f"hints are not checked at run time: factor={Signal('Bad', factor='x').factor!r}")

    report(oil, 170, CsvSink())
    memory = MemorySink()
    report(oil, 170, memory)
    print("memory:", memory.lines)

    a, b, c, d = Shared(), Shared(), Own(), Own()
    for value, target in ((1, a), (2, b), (1, c), (2, d)):
        target.values.append(value)
    print(f"shared list: {a.values}, own lists: {c.values} {d.values}")


if __name__ == "__main__":
    main()
