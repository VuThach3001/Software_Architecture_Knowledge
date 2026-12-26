/*
 * Purpose : call a C function from C++, and show that a global constructor runs before main.
 * Build   : g++ -Wall -Wextra -Wpedantic main.cpp -x c crc8.c -o main
 *           (-x c: without it g++ would compile crc8.c as C++)
 * Expected output:
 *   crc8("123456789") = 0xF4
 *   static object ready before main: yes
 */
#include <cstdint>
#include <iomanip>
#include <iostream>

#include "crc8.h"

namespace {

class StartFlag {
public:
    StartFlag() : ready_{true} {}
    bool ready() const { return ready_; }
private:
    bool ready_;
};

StartFlag flag;                              // constructed before main starts

} // namespace

int main()
{
    const std::uint8_t text[] = {'1', '2', '3', '4', '5', '6', '7', '8', '9'};

    std::cout << "crc8(\"123456789\") = 0x" << std::hex << std::uppercase
              << std::setw(2) << std::setfill('0')
              << static_cast<int>(crc8(text, sizeof text)) << '\n';
    std::cout << "static object ready before main: " << (flag.ready() ? "yes" : "no") << '\n';
}
