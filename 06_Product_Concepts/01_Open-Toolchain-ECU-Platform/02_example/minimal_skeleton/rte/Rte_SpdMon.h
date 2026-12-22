#ifndef RTE_SPDMON_H
#define RTE_SPDMON_H
/* Application header of SpdMon, written by hand. A generator would write it. */
#include "Std_Mini.h"
#define RTE_E_OK E_OK

extern uint16       Rte_Buf_Speed_raw;
extern boolean      Rte_Buf_Lamp_on;
extern const uint16 Rte_Cal_Limit_value;

static inline Std_ReturnType Rte_Read_Speed_raw(uint16 *d)  { *d = Rte_Buf_Speed_raw; return RTE_E_OK; }
static inline Std_ReturnType Rte_Write_Lamp_on(boolean d)   { Rte_Buf_Lamp_on = d;    return RTE_E_OK; }
static inline uint16         Rte_Prm_Limit_value(void)      { return Rte_Cal_Limit_value; }

void SpdMon_Run_10ms(void);
#endif
