/*
 * Purpose: read lines of any length into a fixed buffer, without overflow and
 *          without letting the rest of a long line look like a new line.
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic -O2 read_line.c -o read_line
 * Run:     printf 'start\nstatus of motor\n\nstop' | ./read_line
 * Expected output (the buffer holds 7 characters and the '\0'):
 *   [start] ok
 *   [status ] cut
 *   [] ok
 *   [stop] ok
 */
#include <stdio.h>
#include <string.h>

typedef enum { LINE_OK, LINE_CUT, LINE_END, LINE_ERROR } LineResult;

/* Stores one line without its '\n'. The rest of a long line is thrown away. */
static LineResult read_line(char *buf, int size, FILE *in)
{
    if (fgets(buf, size, in) == NULL) {
        return ferror(in) ? LINE_ERROR : LINE_END;
    }

    size_t len = strcspn(buf, "\n");
    if (buf[len] == '\n') {
        buf[len] = '\0';
        return LINE_OK;
    }

    /* No newline: the line was too long, or the input ended without one. */
    LineResult result = LINE_OK;
    int c;                               /* int, because of EOF */
    while (((c = getc(in)) != EOF) && (c != '\n')) {
        result = LINE_CUT;
    }
    return result;
}

int main(void)
{
    char line[8];
    LineResult r;

    while (((r = read_line(line, (int)sizeof line, stdin)) == LINE_OK) || (r == LINE_CUT)) {
        printf("[%s] %s\n", line, (r == LINE_OK) ? "ok" : "cut");
    }
    if (r == LINE_ERROR) {
        fputs("read error\n", stderr);
        return 1;
    }
    return 0;
}
