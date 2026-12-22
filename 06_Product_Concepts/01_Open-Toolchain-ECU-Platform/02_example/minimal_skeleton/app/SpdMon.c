/* SpdMon: one software component. It knows only its own RTE header. */
#include "Rte_SpdMon.h"

static uint16 SpdMon_filt;                    /* 0.1 km/h per bit */

void SpdMon_Run_10ms(void)
{
    uint16 raw;
    if (Rte_Read_Speed_raw(&raw) == RTE_E_OK) {
        SpdMon_filt = (uint16)((3u * SpdMon_filt + raw + 2u) / 4u);
    }
    (void)Rte_Write_Lamp_on((boolean)(SpdMon_filt > Rte_Prm_Limit_value()));
}
