/* Host build: runs 100 ms of the schedule and prints what happens. */
#include <stdio.h>
#include "Os_Mini.h"
#include "Io_Mini.h"
#include "Rte_SpdMon.h"

static const uint8 frame[8] = { 0xE8u, 0x03u, 0x15u, 0u, 0u, 0u, 0u, 0u };
static uint32  now;
static boolean lamp;

uint64_t Io_RxFrame(void)
{
    uint64_t v = 0u;
    for (int i = 7; i >= 0; i--) { v = (v << 8) | frame[i]; }
    return v;
}
void Io_SetLamp(boolean on) { if (on != lamp) { lamp = on; printf("t=%3u ms lamp pin -> %u\n", (unsigned)now, on); } }
void Io_Alive(void)         { printf("t=%3u ms alive\n", (unsigned)now); }

int main(void)
{
    boolean seen = 0u;
    for (now = 0u; now < 100u; now++) {
        Os_Tick(now);
        if (Rte_Buf_Lamp_on != seen) { seen = Rte_Buf_Lamp_on; printf("t=%3u ms Lamp_on in the RTE buffer -> %u\n", (unsigned)now, seen); }
    }
    for (uint8 i = 0u; i < Os_TaskCount; i++) {
        printf("task %u: %u activations\n", i, (unsigned)Os_Activations[i]);
    }
    printf("task table: %u bytes on this host\n", (unsigned)(Os_TaskCount * sizeof(Os_TaskCfg)));
    return 0;
}
