/*
 * Purpose: a small logger that forwards its arguments with vsnprintf, and a
 *          function that walks its arguments twice with va_copy.
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic -O2 log_line.c -o log_line
 * Expected output:
 *   [00001] motor: speed 1500 rpm
 *   [00002] motor: a long text that does no~
 *   mean 20.0, largest distance 10.0
 */
#include <math.h>
#include <stdarg.h>
#include <stdio.h>

#if defined(__GNUC__)
#  define PRINTF_LIKE(fmt, first) __attribute__((format(printf, fmt, first)))
#else
#  define PRINTF_LIKE(fmt, first)
#endif

/* The compiler checks the arguments against the format, as for printf. */
static void log_line(const char *module, const char *fmt, ...) PRINTF_LIKE(2, 3);

static void log_line(const char *module, const char *fmt, ...)
{
    static unsigned counter;
    char text[25];
    va_list ap;

    va_start(ap, fmt);
    int n = vsnprintf(text, sizeof text, fmt, ap);
    va_end(ap);

    if (n < 0) { return; }
    printf("[%05u] %s: %s%s\n", ++counter, module, text,
           ((size_t)n >= sizeof text) ? "~" : "");
}

/* count values of type double follow; count must be at least 1 */
static void mean_and_spread(int count, ...)
{
    va_list ap;
    va_list again;
    double sum = 0.0;
    double spread = 0.0;

    va_start(ap, count);
    va_copy(again, ap);                  /* before the first va_arg */
    for (int i = 0; i < count; i++) { sum += va_arg(ap, double); }
    va_end(ap);

    double mean = sum / count;
    for (int i = 0; i < count; i++) {
        spread = fmax(spread, fabs(va_arg(again, double) - mean));
    }
    va_end(again);
    printf("mean %.1f, largest distance %.1f\n", mean, spread);
}

int main(void)
{
    log_line("motor", "speed %d rpm", 1500);
    log_line("motor", "%s", "a long text that does not fit");
    mean_and_spread(3, 10.0, 20.0, 30.0);
    return 0;
}
