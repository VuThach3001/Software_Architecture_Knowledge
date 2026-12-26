#include <stddef.h>
#include <stdio.h>
#include "abi_msg.h"
extern Msg_t msg;
int main(void)
{
    printf("sizeof %u, mode at %u, val at %u: reads id=%u mode=%u val=%u\n",
           (unsigned)sizeof(Msg_t), (unsigned)offsetof(Msg_t, mode), (unsigned)offsetof(Msg_t, val),
           (unsigned)msg.id, (unsigned)msg.mode, (unsigned)msg.val);
    return 0;
}
