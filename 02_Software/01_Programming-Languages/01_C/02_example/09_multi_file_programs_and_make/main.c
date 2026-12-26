/*
 * Purpose : a program of two .c files and one header, built by a small Makefile.
 * Build   : make            (or: gcc -std=c11 -Wall -Wextra -Wpedantic main.c filter.c -o demo)
 * Run     : ./demo
 * Expected: 25 50 75 100 100
 */
#include <stdio.h>
#include "filter.h"

int main(void)
{
    for (int i = 0; i < 5; i++) {
        printf("%u%c", (unsigned)Filter_Step(100u), (i < 4) ? ' ' : '\n');
    }
    return 0;
}
