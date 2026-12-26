/*
 * Purpose : uses the event log without knowing how it is stored.
 * Build   : gcc -std=c11 -Wall -Wextra -Wpedantic evtlog.c main.c -o evtlog
 * Expected output:
 *   add 30: ok, add 10: ok, add 20: ok, add 40: ok, add 50: pool empty
 *   4 events: 30 10 20 40
 *   remove 30: yes, remove 20: yes, remove 99: no
 *   2 events: 10 40
 *   add 50: ok
 *   3 events: 10 40 50
 */
#include <stdio.h>
#include "evtlog.h"

static void print_id(uint16_t id, void *ctx)
{
    fprintf(ctx, " %u", (unsigned)id);
}

static void show(const EvtLog *log)
{
    printf("%u events:", (unsigned)EvtLog_Count(log));
    EvtLog_ForEach(log, print_id, stdout);
    putchar('\n');
}

int main(void)
{
    static const uint16_t ids[] = { 30u, 10u, 20u, 40u, 50u };
    EvtLog *log = EvtLog_Open();
    if (log == NULL) { return 1; }

    for (size_t i = 0u; i < sizeof ids / sizeof ids[0]; i++) {
        printf("%sadd %u: %s", (i == 0u) ? "" : ", ", (unsigned)ids[i],
               EvtLog_Add(log, ids[i]) ? "ok" : "pool empty");
    }
    putchar('\n');
    show(log);

    printf("remove 30: %s, ", EvtLog_Remove(log, 30u) ? "yes" : "no");
    printf("remove 20: %s, ", EvtLog_Remove(log, 20u) ? "yes" : "no");
    printf("remove 99: %s\n", EvtLog_Remove(log, 99u) ? "yes" : "no");
    show(log);

    printf("add 50: %s\n", EvtLog_Add(log, 50u) ? "ok" : "pool empty");
    show(log);
    EvtLog_Close(log);
    return 0;
}
