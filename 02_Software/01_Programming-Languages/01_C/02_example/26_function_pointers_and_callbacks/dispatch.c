/*
 * Purpose : a const command table (dispatch) and a callback with a context pointer.
 * Build   : gcc -std=c11 -Wall -Wextra -Wpedantic dispatch.c -o dispatch
 * Expected output:
 *   cmd 0x10 -> 0
 *   cmd 0x11 -> 0
 *   cmd 0x55 -> -1
 *   level 30, limit 25: alarm A=1 B=0
 *   level 60, limit 25: alarm A=2 B=1
 */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

/* --- 1. Dispatch table: which function handles which command ------------- */
typedef int (*CmdHandler)(uint8_t arg);

static int level;
static int cmd_reset(uint8_t arg) { (void)arg; level = 0; return 0; }
static int cmd_set(uint8_t arg)   { level = arg; return 0; }

static const struct { uint8_t id; CmdHandler run; } command[] = {
    { 0x10u, cmd_reset },
    { 0x11u, cmd_set   },
};

static int dispatch(uint8_t id, uint8_t arg)
{
    for (size_t i = 0u; i < sizeof command / sizeof command[0]; i++) {
        if (command[i].id == id) {
            return command[i].run(arg);
        }
    }
    return -1;                                       /* unknown command */
}

/* --- 2. Callback: the monitor does not know who listens ------------------ */
typedef void (*AlarmFn)(int value, void *ctx);

typedef struct { int limit; AlarmFn notify; void *ctx; } Monitor;

static void monitor_check(const Monitor *m, int value)
{
    if ((value > m->limit) && (m->notify != NULL)) { /* listener is optional */
        m->notify(value, m->ctx);
    }
}

static void count_alarm(int value, void *ctx)        /* one listener, two users */
{
    int *counter = ctx;
    (void)value;
    (*counter)++;
}

int main(void)
{
    printf("cmd 0x10 -> %d\n", dispatch(0x10u, 0u));
    printf("cmd 0x11 -> %d\n", dispatch(0x11u, 30u));
    printf("cmd 0x55 -> %d\n", dispatch(0x55u, 0u));

    int alarms_a = 0, alarms_b = 0;
    const Monitor a = { 25, count_alarm, &alarms_a };
    const Monitor b = { 50, count_alarm, &alarms_b };
    const Monitor c = { 25, NULL, NULL };            /* nobody listens: allowed */

    for (int i = 0; i < 2; i++) {
        monitor_check(&a, level);
        monitor_check(&b, level);
        monitor_check(&c, level);
        printf("level %d, limit %d: alarm A=%d B=%d\n", level, a.limit, alarms_a, alarms_b);
        level = 60;
    }
    return 0;
}
