/* trip.c: the one definition of trip_total_m, and two kinds of static. */
#include "trip.h"

uint32_t trip_total_m = 0u;              /* definition, external linkage     */
static uint32_t turn_length_m = 2u;      /* internal linkage: this file only */

void Trip_AddWheelTurn(void)
{
    static uint32_t turns;               /* no linkage, but static lifetime  */

    turns++;
    if ((turns % 5u) == 0u) {            /* update the total every 5 turns   */
        trip_total_m += 5u * turn_length_m;
    }
}
