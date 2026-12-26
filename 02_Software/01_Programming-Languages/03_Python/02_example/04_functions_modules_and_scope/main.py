"""Purpose : keyword-only arguments, the default-value trap, closures, and a module that runs once.
Checked : Python 3.14 and 3.13; needs 3.11 or later. Standard library only.
Run     : python main.py
Expected output:

    scaling: top level runs
    temperature: 45.0
    positional factor: TypeError
    shared default: ['a', 'b']
    fresh default : ['a'] ['b']
    loop variable, late : [2, 2, 2]
    loop variable, bound: [0, 1, 2]
    counter: 1 2 3
    add(1): UnboundLocalError
    calls counted in the module: 1
"""

import importlib

import scaling
from scaling import to_physical

importlib.import_module("scaling")  # already loaded: the top level does not run again


def shared(name, names=[]):  # wrong on purpose: one list for all calls
    names.append(name)
    return names


def fresh(name, names=None):
    names = [] if names is None else names
    names.append(name)
    return names


def make_counter():
    count = 0

    def step():
        nonlocal count
        count += 1
        return count

    return step


total = 0


def add(value):
    total += value  # an assignment makes `total` local to this function
    return total


def main() -> None:
    print("temperature:", to_physical(170, factor=0.5, offset=-40))
    try:
        to_physical(170, 0.5)
    except TypeError as err:
        print("positional factor:", type(err).__name__)

    shared("a")
    print("shared default:", shared("b"))
    print("fresh default :", fresh("a"), fresh("b"))

    late = [lambda: i for i in range(3)]
    bound = [lambda i=i: i for i in range(3)]
    print("loop variable, late :", [f() for f in late])
    print("loop variable, bound:", [f() for f in bound])

    step = make_counter()
    print("counter:", step(), step(), step())

    try:
        add(1)
    except UnboundLocalError as err:
        print("add(1):", type(err).__name__)
    print("calls counted in the module:", scaling.calls())


if __name__ == "__main__":
    main()
