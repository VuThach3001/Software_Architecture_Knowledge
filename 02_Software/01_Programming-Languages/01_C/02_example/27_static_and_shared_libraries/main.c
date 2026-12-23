/*
 * Purpose : uses one function of a two-function library, to see what the linker takes.
 * Build   : see Makefile (make static, or make shared on Linux). By hand:
 *             gcc -std=c11 -Wall -Wextra -Wpedantic -c mean.c clip.c main.c
 *             ar rcs libfilter.a mean.o clip.o
 *             gcc main.o -L. -lfilter -o demo
 *             nm demo | grep filter_       (only filter_mean is there)
 * Expected output:
 *   mean of 10 and 20 is 15
 */
#include <stdio.h>
#include "filter.h"

int main(void)
{
    printf("mean of 10 and 20 is %ld\n", (long)filter_mean(10, 20));
    return 0;
}
