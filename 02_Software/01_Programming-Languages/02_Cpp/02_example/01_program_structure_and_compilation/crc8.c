/* Plain C, compiled as C: its symbol is `crc8`, without mangling. */
#include "crc8.h"

uint8_t crc8(const uint8_t *data, size_t len)
{
    uint8_t crc = 0u;
    for (size_t i = 0u; i < len; i++) {
        crc ^= data[i];
        for (int bit = 0; bit < 8; bit++) {
            const unsigned shifted = (unsigned)crc << 1;
            crc = (uint8_t)((crc & 0x80u) ? (shifted ^ 0x07u) : shifted);
        }
    }
    return crc;
}
