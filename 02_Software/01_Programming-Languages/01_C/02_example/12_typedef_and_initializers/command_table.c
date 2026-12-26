/*
 * Purpose : typedefs for a function pointer and a table row, designated initialisers
 *           that tie each row to its enum value, and a compound literal as argument.
 * Build   : gcc -std=c11 -Wall -Wextra -Wpedantic command_table.c -o command_table
 * Expected: START -> 1
 *           STOP -> 0
 *           RESET -> not implemented
 *           limits: min 0, max 80, step 1
 */
#include <stddef.h>
#include <stdio.h>

typedef enum { CMD_STOP, CMD_START, CMD_RESET, CMD_COUNT } Command;
typedef int (*CommandHandler)(void);          /* pointer to a handler */

typedef struct {
    const char    *name;
    CommandHandler run;
} CommandRow;

typedef struct { int min, max, step; } Limits;

static int Motor_Start(void) { return 1; }
static int Motor_Stop(void)  { return 0; }

static const CommandRow table[CMD_COUNT] = {
    [CMD_START] = { .name = "START", .run = Motor_Start },
    [CMD_STOP]  = { .name = "STOP",  .run = Motor_Stop },
    [CMD_RESET] = { .name = "RESET" },        /* .run is NULL: not named */
};

static void Execute(Command c)
{
    if (table[c].run != NULL) {
        printf("%s -> %d\n", table[c].name, table[c].run());
    } else {
        printf("%s -> not implemented\n", table[c].name);
    }
}

static void PrintLimits(const Limits *l)
{
    printf("limits: min %d, max %d, step %d\n", l->min, l->max, l->step);
}

int main(void)
{
    Execute(CMD_START);
    Execute(CMD_STOP);
    Execute(CMD_RESET);
    PrintLimits(&(Limits){ .max = 80, .step = 1 });   /* min becomes 0 */
    return 0;
}
