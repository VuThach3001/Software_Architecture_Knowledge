/*
 * Purpose: parse "set <name> <value>" with sscanf and build an answer with
 *          snprintf, with every return value checked.
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic -O2 command_line.c -o command_line
 * Expected output:
 *   "set speed 1500" -> speed=1500 (0x05DC)
 *   "set speed" -> error: 1 of 2 fields
 *   "set speed 12x" -> error: text after the value
 *   "stop" -> error: 0 of 2 fields
 *   "set acceleration 7" -> error: 1 of 2 fields
 *   buffer of 8: "speed=1", needed 10 characters
 */
#include <stdio.h>

typedef struct {
    char name[9];         /* 8 characters and '\0' */
    int  value;
} Setting;

/* Writes the answer to out; returns 0 when the line was correct. */
static int handle(const char *line, char *out, size_t size)
{
    Setting s;
    char extra;
    /* %8s stops after 8 characters; %c only matches when text is left over. */
    int n = sscanf(line, "set %8s %d %c", s.name, &s.value, &extra);

    if (n == 2) {
        int len = snprintf(out, size, "%s=%d (0x%04X)", s.name, s.value,
                           (unsigned)s.value);
        return ((len >= 0) && ((size_t)len < size)) ? 0 : -1;
    }
    if (n == 3) {
        (void)snprintf(out, size, "error: text after the value");
    } else {
        (void)snprintf(out, size, "error: %d of 2 fields", (n < 0) ? 0 : n);
    }
    return -1;
}

int main(void)
{
    static const char *const lines[] = {
        "set speed 1500", "set speed", "set speed 12x", "stop", "set acceleration 7"
    };
    char answer[40];

    for (size_t i = 0; i < sizeof lines / sizeof lines[0]; i++) {
        (void)handle(lines[i], answer, sizeof answer);
        printf("\"%s\" -> %s\n", lines[i], answer);
    }

    char small[8];
    int needed = snprintf(small, sizeof small, "speed=%d", 1500);
    printf("buffer of %d: \"%s\", needed %d characters\n",
           (int)sizeof small, small, needed);
    return 0;
}
