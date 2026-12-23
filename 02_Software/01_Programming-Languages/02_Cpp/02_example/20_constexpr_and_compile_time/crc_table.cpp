/*
 * Purpose : a CRC-8 table that the compiler calculates and checks.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic crc_table.cpp -o crc_table
 * Expected output:
 *   table: 00 07 0E 09 ...
 *   crc8("123456789") = F4
 *   crc8("sensor=42") = 5F
 */
#include <array>
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <string_view>

constexpr std::array<std::uint8_t, 256> make_table()     // polynomial 0x07
{
    std::array<std::uint8_t, 256> table{};
    for (unsigned i = 0; i < 256u; ++i) {
        unsigned crc = i;
        for (int bit = 0; bit < 8; ++bit) {
            crc = (crc & 0x80u) ? ((crc << 1) ^ 0x07u) : (crc << 1);
        }
        table[i] = static_cast<std::uint8_t>(crc);
    }
    return table;
}

inline constexpr auto crc_table = make_table();          // constant data, no start-up code

constexpr std::uint8_t crc8(std::string_view data)
{
    std::uint8_t crc{0};
    for (const char c : data) {
        crc = crc_table[crc ^ static_cast<std::uint8_t>(c)];
    }
    return crc;
}

static_assert(crc_table[1] == 0x07);
static_assert(crc8("123456789") == 0xF4, "check value of CRC-8, polynomial 0x07");

int main(int argc, char *argv[])
{
    std::cout << std::hex << std::uppercase << std::setfill('0') << "table:";
    for (unsigned i = 0; i < 4u; ++i) {
        std::cout << ' ' << std::setw(2) << static_cast<int>(crc_table[i]);
    }
    std::cout << " ...\n";

    const std::string_view text = (argc > 1) ? argv[1] : "sensor=42";
    std::cout << "crc8(\"123456789\") = " << std::setw(2) << static_cast<int>(crc8("123456789")) << '\n';
    std::cout << "crc8(\"" << text << "\") = " << std::setw(2)
              << static_cast<int>(crc8(text)) << '\n';   // the same function at run time
}
