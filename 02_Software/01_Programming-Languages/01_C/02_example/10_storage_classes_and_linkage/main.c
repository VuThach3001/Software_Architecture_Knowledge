/*
 * Purpose : scope, linkage and lifetime in a program of two files.
 * Build   : gcc -std=c11 -Wall -Wextra -Wpedantic main.c trip.c -o trip
 * Look    : gcc -std=c11 -c trip.c && nm trip.o   (upper case: visible to the linker)
 * Expected: after 12 turns: total 20 m, own counter 12
 */
#include <stdio.h>
#include "trip.h"

static uint32_t turns;       /* not the "turns" inside Trip_AddWheelTurn */

int main(void)
{
    for (turns = 0u; turns < 12u; turns++) {
        Trip_AddWheelTurn();
    }
    printf("after 12 turns: total %u m, own counter %u\n",
           (unsigned)trip_total_m, (unsigned)turns);
    return 0;
}
