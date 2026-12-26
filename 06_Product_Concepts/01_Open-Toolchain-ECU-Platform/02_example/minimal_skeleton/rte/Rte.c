/* The "RTE" of the skeleton: buffers, one calibration value and the task bodies. */
#include "Rte_SpdMon.h"
#include "Signals_Cfg.h"
#include "Io_Mini.h"

uint16  Rte_Buf_Speed_raw;
boolean Rte_Buf_Lamp_on;
__attribute__((section(".caldata"))) const uint16 Rte_Cal_Limit_value = 800u;  /* 80.0 km/h, invented */

void Task_10ms(void)                              /* copy in, then the runnable */
{
    Rte_Buf_Speed_raw = (uint16)SIG_GET(Io_RxFrame(), SpeedRaw);
    SpdMon_Run_10ms();
}
void Task_20ms(void)  { Io_SetLamp(Rte_Buf_Lamp_on); }   /* copy out */
void Task_100ms(void) { Io_Alive(); }
