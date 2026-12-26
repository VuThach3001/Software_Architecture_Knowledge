/*
 * Purpose: two ways to leave on an error: goto to a cleanup chain inside one
 *          function, and longjmp out of nested calls.
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic -O2 error_paths.c -o error_paths
 * Expected output:
 *   fail at step 0: open clock, open pins, open dma, result 0
 *   fail at step 1: result -1
 *   fail at step 2: open clock, close clock, result -1
 *   fail at step 3: open clock, open pins, close pins, close clock, result -1
 *   parse "((1))": ok, 3 tries
 *   parse "((1)": error, 3 tries
 */
#include <setjmp.h>
#include <stdbool.h>
#include <stdio.h>

static int fail_at;     /* number of the step that fails, 0: none */

static bool open_step(int step, const char *name)
{
    if (step == fail_at) { return false; }
    printf("open %s, ", name);
    return true;
}

static void close_step(const char *name) { printf("close %s, ", name); }

/* One exit; every label undoes what was done before the failing step. */
static int driver_init(void)
{
    if (!open_step(1, "clock")) { goto fail; }
    if (!open_step(2, "pins"))  { goto close_clock; }
    if (!open_step(3, "dma"))   { goto close_pins; }
    return 0;

close_pins:
    close_step("pins");
close_clock:
    close_step("clock");
fail:
    return -1;
}

static jmp_buf on_error;

static const char *parse(const char *s)   /* '(' parse ')' or one digit */
{
    if (*s == '(') {
        s = parse(s + 1);
        if (*s != ')') { longjmp(on_error, 1); }
        return s + 1;
    }
    if ((*s < '0') || (*s > '9')) { longjmp(on_error, 1); }
    return s + 1;
}

static void try_parse(const char *text)
{
    volatile int tries = 0;   /* changed after setjmp, read after longjmp */

    if (setjmp(on_error) == 0) {
        tries = 3;
        (void)parse(text);
        printf("parse \"%s\": ok, %d tries\n", text, tries);
    } else {              /* back here through longjmp */
        printf("parse \"%s\": error, %d tries\n", text, tries);
    }
}

int main(void)
{
    for (fail_at = 0; fail_at <= 3; fail_at++) {
        printf("fail at step %d: ", fail_at);
        int result = driver_init();
        printf("result %d\n", result);
    }
    try_parse("((1))");
    try_parse("((1)");
    return 0;
}
