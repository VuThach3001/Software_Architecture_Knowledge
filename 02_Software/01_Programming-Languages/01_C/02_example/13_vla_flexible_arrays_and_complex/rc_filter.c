/*
 * Purpose : complex numbers: gain and phase of an RC low-pass, H = 1 / (1 + j w R C).
 * Build   : gcc -std=c11 -Wall -Wextra -Wpedantic rc_filter.c -o rc_filter -lm
 * Expected: cut-off: 159.2 Hz
 *              15.9 Hz: gain 0.995, phase  -5.7 deg
 *             159.2 Hz: gain 0.707, phase -45.0 deg
 *            1591.5 Hz: gain 0.100, phase -84.3 deg
 */
#include <complex.h>
#include <stdio.h>

int main(void)
{
    const double pi = 3.14159265358979323846;
    const double R = 10e3;                      /* ohm   */
    const double C = 100e-9;                    /* farad */
    const double fc = 1.0 / (2.0 * pi * R * C);

    printf("cut-off: %.1f Hz\n", fc);
    for (double f = fc / 10.0; f < 20.0 * fc; f *= 10.0) {
        double complex h = 1.0 / (1.0 + I * (2.0 * pi * f * R * C));
        printf("%7.1f Hz: gain %.3f, phase %5.1f deg\n",
               f, cabs(h), carg(h) * 180.0 / pi);
    }
    return 0;
}
