#ifndef IO_MINI_H
#define IO_MINI_H
#include "Std_Mini.h"
/* The hardware boundary. A target port replaces only the file behind this header. */
uint64_t Io_RxFrame(void);                        /* last CAN frame, byte 0 in bits 0..7 */
void     Io_SetLamp(boolean on);
void     Io_Alive(void);
#endif
