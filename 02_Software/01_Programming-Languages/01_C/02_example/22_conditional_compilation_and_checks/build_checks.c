/*
 * Purpose: a configuration that is checked before the program can exist:
 *          #error for the preprocessor's facts, _Static_assert for types.
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic -Wundef -DBOARD=2 build_checks.c -o build_checks
 * Expected output with -DBOARD=2:
 *   board 2: 4 channels, trace off, frame 8 bytes
 * Try also (each one must stop the build):
 *   no -DBOARD           "BOARD is not set"
 *   -DBOARD=7            "unknown BOARD"
 *   -DBOARD=2 -DCHANNELS=9   "a frame must have 8 bytes"
 */
#include <stdint.h>
#include <stdio.h>

#define BOARD_SMALL 1
#define BOARD_LARGE 2

#if !defined(BOARD)
#  error "BOARD is not set: use -DBOARD=1 or -DBOARD=2"
#elif BOARD == BOARD_SMALL
#  define BOARD_CHANNELS 2
#elif BOARD == BOARD_LARGE
#  define BOARD_CHANNELS 4
#else
#  error "unknown BOARD"
#endif

#ifndef CHANNELS                 /* a default that the build may override */
#  define CHANNELS BOARD_CHANNELS
#endif

#ifndef TRACE_ENABLED            /* always defined, always 0 or 1 */
#  define TRACE_ENABLED 0
#endif

typedef struct {
    uint8_t channel[CHANNELS];
    uint8_t reserved[4];
} Frame;

/* The preprocessor knows no sizeof; the compiler does. */
_Static_assert(BOARD == BOARD_SMALL || sizeof(Frame) == 8u, "a frame must have 8 bytes");

int main(void)
{
#if TRACE_ENABLED == 1
    puts("trace: main entered");
#endif
    printf("board %d: %d channels, trace %s, frame %u bytes\n", BOARD, CHANNELS,
           (TRACE_ENABLED == 1) ? "on" : "off", (unsigned)sizeof(Frame));
    return 0;
}
