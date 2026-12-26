/*
 * Purpose : date arithmetic with mktime, text with strftime, the 32-bit limit of
 *           time_t, and a tick difference that survives a counter overflow.
 * Build   : gcc -std=c11 -Wall -Wextra -Wpedantic dates.c -o dates
 * Expected output (the same in every time zone):
 *   2024-01-31 + 30 days = 2024-03-01, Friday, day 61 of the year
 *   last 32-bit second: 2038-01-19 03:14:07 UTC
 *   elapsed ticks: 32
 */
#include <stdint.h>
#include <stdio.h>
#include <time.h>

/* Unsigned subtraction is modulo 2^32, so one overflow does no harm. */
static uint32_t ticks_since(uint32_t now, uint32_t start)
{
    return now - start;
}

int main(void)
{
    char text[64];

    /* mktime puts out-of-range members in order and fills in the weekday. */
    struct tm day = { 0 };
    day.tm_year = 2024 - 1900;
    day.tm_mon = 0;                 /* January */
    day.tm_mday = 31 + 30;
    day.tm_hour = 12;               /* noon: a clock change cannot move the date */
    day.tm_isdst = -1;              /* let the library find out */
    if (mktime(&day) == (time_t)-1) {
        return 1;
    }
    if (strftime(text, sizeof text, "%Y-%m-%d, %A", &day) == 0u) {
        return 1;
    }
    printf("2024-01-31 + 30 days = %s, day %d of the year\n", text, day.tm_yday + 1);

    /* The largest value of a signed 32-bit time_t. */
    const time_t last = (time_t)INT32_MAX;
    const struct tm *utc = gmtime(&last);
    if (utc == NULL || strftime(text, sizeof text, "%Y-%m-%d %H:%M:%S", utc) == 0u) {
        return 1;
    }
    printf("last 32-bit second: %s UTC\n", text);

    printf("elapsed ticks: %lu\n",
           (unsigned long)ticks_since(0x00000010u, 0xFFFFFFF0u));
    return 0;
}
