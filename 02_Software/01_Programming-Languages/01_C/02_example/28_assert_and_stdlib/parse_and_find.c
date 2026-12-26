/*
 * Purpose : a strict text-to-number function, qsort and bsearch with one safe
 *           comparison function, and assert for a condition of the program itself.
 * Build   : gcc -std=c11 -Wall -Wextra -Wpedantic parse_and_find.c -o parse_and_find
 *           add -DNDEBUG to compile the assert away
 * Expected output:
 *   "42" ok 42
 *   "-7" ok -7
 *   "12abc" rejected
 *   "" rejected
 *   "99999999999" rejected
 *   sorted: -2000000000 -7 42 2000000000
 *   42 is at index 2
 *   5 is not in the table
 *   bye
 */
#include <assert.h>
#include <errno.h>
#include <limits.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>

/* Bad text is expected at run time: report it, do not assert on it. */
static bool parse_int(const char *text, int *out)
{
    char *end;

    assert(text != NULL && out != NULL);     /* a caller that breaks this is a bug */
    errno = 0;
    long v = strtol(text, &end, 10);
    if (end == text || *end != '\0') { return false; }        /* no digits, or rest */
    if (errno == ERANGE || v < INT_MIN || v > INT_MAX) { return false; }
    *out = (int)v;
    return true;
}

/* a - b would overflow for -2000000000 and 2000000000. */
static int cmp_int(const void *pa, const void *pb)
{
    int a = *(const int *)pa;
    int b = *(const int *)pb;
    return (a > b) - (a < b);
}

static void say_bye(void) { puts("bye"); }

int main(void)
{
    const char *input[] = { "42", "-7", "12abc", "", "99999999999" };
    int table[] = { 2000000000, 42, -2000000000, -7 };
    const size_t n = sizeof table / sizeof table[0];
    int v;

    if (atexit(say_bye) != 0) { return EXIT_FAILURE; }

    for (size_t i = 0u; i < sizeof input / sizeof input[0]; i++) {
        if (parse_int(input[i], &v)) { printf("\"%s\" ok %d\n", input[i], v); }
        else                         { printf("\"%s\" rejected\n", input[i]); }
    }

    qsort(table, n, sizeof table[0], cmp_int);
    printf("sorted:");
    for (size_t i = 0u; i < n; i++) { printf(" %d", table[i]); }
    putchar('\n');

    const int key[] = { 42, 5 };
    for (size_t i = 0u; i < 2u; i++) {
        const int *hit = bsearch(&key[i], table, n, sizeof table[0], cmp_int);
        if (hit != NULL) { printf("%d is at index %d\n", key[i], (int)(hit - table)); }
        else             { printf("%d is not in the table\n", key[i]); }
    }
    return EXIT_SUCCESS;                     /* same as exit(EXIT_SUCCESS) */
}
