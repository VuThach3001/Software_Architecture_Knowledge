/* trip.h: one declaration for every user, and for trip.c itself. */
#ifndef TRIP_H
#define TRIP_H

#include <stdint.h>

extern uint32_t trip_total_m;      /* declaration: no memory is reserved here */

void Trip_AddWheelTurn(void);

#endif /* TRIP_H */
