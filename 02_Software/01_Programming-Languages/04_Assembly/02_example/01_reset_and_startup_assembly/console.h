#ifndef CONSOLE_H
#define CONSOLE_H

#include <stdint.h>

void put_text(const char *text);                    /* startup.s */
void show(const char *name, uint32_t value);        /* prints "name = 0x0000002a" */

#endif
