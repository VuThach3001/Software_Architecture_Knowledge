/*
 * Purpose: a program with a planted bug, to practise with gdb. A lookup that
 *          finds nothing returns NULL, and the caller does not check it.
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic -g -O0 lookup_crash.c -o lookup_crash
 * Debug:   gdb -batch -ex run -ex bt -ex "frame 1" -ex "info locals" ./lookup_crash
 * Expected output: "id 1: limit 100", "id 2: limit 250", then a crash
 *          (segmentation fault) for id 3. The fix is a NULL check in limit_of.
 */
#include <stddef.h>
#include <stdio.h>

typedef struct {
    int id;
    int limit;
} Entry;

static const Entry table[] = { { 1, 100 }, { 2, 250 }, { 4, 900 } };

static const Entry *lookup(int id)
{
    for (size_t i = 0; i < sizeof table / sizeof table[0]; i++) {
        if (table[i].id == id) {
            return &table[i];
        }
    }
    return NULL;
}

static int limit_of(int id)
{
    const Entry *e = lookup(id);
    return e->limit;                     /* planted bug: e may be NULL */
}

int main(void)
{
    for (int id = 1; id <= 4; id++) {
        int limit = limit_of(id);
        printf("id %d: limit %d\n", id, limit);
        fflush(stdout);
    }
    return 0;
}
