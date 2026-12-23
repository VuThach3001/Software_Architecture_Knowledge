/*
 * Purpose: count calls and nesting depth of recursive functions and compare
 *          them with loops that give the same results.
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic -O0 recursion_cost.c -o recursion_cost
 *          (add -fstack-usage to get the frame sizes in recursion_cost.su)
 * Expected output:
 *   fib(20) = 6765: 21891 calls, depth 20
 *   fib_loop(20) = 6765: 1 call
 *   binary search in 1000 values: index 999, 9 calls, depth 9
 *   the loop finds index 999
 */
#include <stdint.h>
#include <stdio.h>

static unsigned calls, depth, max_depth;

static void enter(void) { calls++; if (++depth > max_depth) { max_depth = depth; } }
static void leave(void) { depth--; }
static void reset(void) { calls = 0u; depth = 0u; max_depth = 0u; }

static uint32_t fib(uint32_t n)
{
    enter();
    uint32_t r = (n < 2u) ? n : (fib(n - 1u) + fib(n - 2u));
    leave();
    return r;
}

static uint32_t fib_loop(uint32_t n)
{
    uint32_t a = 0u, b = 1u;
    while (n-- > 0u) { uint32_t next = a + b; a = b; b = next; }
    return a;
}

/* Index of key in the sorted range [lo, hi), or -1 */
static int find(const int *v, int lo, int hi, int key)
{
    enter();
    int r = -1;
    if (lo < hi) {
        int mid = lo + (hi - lo) / 2;
        if (v[mid] == key)     { r = mid; }
        else if (v[mid] < key) { r = find(v, mid + 1, hi, key); }
        else                   { r = find(v, lo, mid, key); }
    }
    leave();
    return r;
}

static int find_loop(const int *v, int lo, int hi, int key)
{
    while (lo < hi) {
        int mid = lo + (hi - lo) / 2;
        if (v[mid] == key) { return mid; }
        if (v[mid] < key)  { lo = mid + 1; } else { hi = mid; }
    }
    return -1;
}

int main(void)
{
    static int v[1000];
    for (int i = 0; i < 1000; i++) { v[i] = 2 * i; }

    reset();
    unsigned f = (unsigned)fib(20u);
    printf("fib(20) = %u: %u calls, depth %u\n", f, calls, max_depth);
    printf("fib_loop(20) = %u: 1 call\n", (unsigned)fib_loop(20u));

    reset();
    int at = find(v, 0, 1000, 1998);
    printf("binary search in 1000 values: index %d, %u calls, depth %u\n", at, calls, max_depth);
    printf("the loop finds index %d\n", find_loop(v, 0, 1000, 1998));
    return 0;
}
