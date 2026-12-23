/* Purpose: print one named 32-bit value without the C library. Used by all examples of this topic. */
#include "console.h"

void show(const char *name, uint32_t value)
{
    char text[12];

    for (int i = 0; i < 8; i++) {
        uint32_t digit = (value >> (28 - 4 * i)) & 0xFu;
        text[i] = (char)(digit < 10u ? '0' + digit : 'a' + digit - 10u);
    }
    text[8] = '\n';
    text[9] = '\0';
    put_text(name);
    put_text(" = 0x");
    put_text(text);
}
