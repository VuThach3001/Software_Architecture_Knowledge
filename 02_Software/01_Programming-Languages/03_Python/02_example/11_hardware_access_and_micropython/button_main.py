"""Purpose : MicroPython on a board: an interrupt counts, the main loop does the slow work.
Checked : NOT RUN. Only the syntax was compiled, because no board is connected.
Run     : mpremote run button_main.py
Pins    : examples; take the numbers from the pin plan of your board.
"""

import micropython
import time
from machine import Pin

micropython.alloc_emergency_exception_buf(100)  # shows errors that happen inside an interrupt

led = Pin(25, Pin.OUT)
button = Pin(14, Pin.IN, Pin.PULL_UP)
presses = 0


def on_press(pin):
    """Short, and without new objects: no print, no list.append, no float."""
    global presses
    presses += 1


button.irq(handler=on_press, trigger=Pin.IRQ_FALLING)

seen = 0
while True:
    now = presses  # one read, so that the value cannot change between compare and print
    if now != seen:
        seen = now
        led.value(seen & 1)
        print("pressed", seen)  # a bouncing contact counts more than once
    time.sleep_ms(20)
