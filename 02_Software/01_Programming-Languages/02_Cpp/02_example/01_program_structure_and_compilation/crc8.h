/* C interface that C and C++ files can both include. */
#ifndef CRC8_H
#define CRC8_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

uint8_t crc8(const uint8_t *data, size_t len);   /* polynomial 0x07, start value 0 */

#ifdef __cplusplus
}
#endif

#endif /* CRC8_H */
