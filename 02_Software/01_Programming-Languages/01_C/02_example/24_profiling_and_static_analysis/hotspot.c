/*
 * Purpose : a small program with one hot spot, to try gprof and gcov on.
 *
 * gprof   : gcc -std=c11 -Wall -Wextra -O1 -fno-inline -pg hotspot.c -o hotspot
 *           ./hotspot && gprof -b hotspot gmon.out
 *           MinGW needs a fixed load address, else the profile stays empty:
 *           -Wl,--disable-dynamicbase,--disable-high-entropy-va,--image-base,0x400000
 * gcov    : gcc -std=c11 -O0 --coverage hotspot.c -o hotspot
 *           ./hotspot && gcov -b *.gcda        (counts per line and branch)
 *
 * Expected output:
 *   equal pairs: 7980000
 *   checksum: 0x0000
 *
 * The functions are not static, because gprof on MinGW does not count the calls
 * of static functions.
 */
#include <stdint.h>
#include <stdio.h>

#define N 40000u

static uint16_t sample[N];

/* Called N times, but each call is cheap. */
uint16_t add_checksum(uint16_t sum, uint16_t value)
{
    return (uint16_t)((sum << 1 | sum >> 15) ^ value);
}

/* Called once, but compares every pair: N * (N - 1) / 2 steps. */
uint32_t count_pairs(const uint16_t *a, uint32_t n)
{
    uint32_t pairs = 0u;
    for (uint32_t i = 0u; i < n; i++) {
        for (uint32_t k = i + 1u; k < n; k++) {
            if (a[i] == a[k]) {
                pairs++;
            }
        }
    }
    return pairs;
}

/* This program never takes the error branch: gcov shows it. */
int fill(uint16_t *a, uint32_t n)
{
    if (a == NULL) {
        return -1;
    }
    for (uint32_t i = 0u; i < n; i++) {
        a[i] = (uint16_t)(i % 100u);
    }
    return 0;
}

int main(void)
{
    uint16_t sum = 0u;

    if (fill(sample, N) != 0) {
        return 1;
    }
    for (uint32_t i = 0u; i < N; i++) {
        sum = add_checksum(sum, sample[i]);
    }
    printf("equal pairs: %lu\n", (unsigned long)count_pairs(sample, N));
    printf("checksum: 0x%04X\n", (unsigned)sum);
    return 0;
}
