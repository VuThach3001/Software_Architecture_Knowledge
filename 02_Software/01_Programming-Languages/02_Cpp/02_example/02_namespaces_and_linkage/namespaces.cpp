/*
 * Purpose : same names in two namespaces, a local using declaration, argument-dependent lookup.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic namespaces.cpp -o namespaces
 * Expected output:
 *   adc::init -> 8 channels
 *   can::init -> 500 kbit/s
 *   local using: 8
 *   ADL: speed 500 kbit/s
 */
#include <iostream>

namespace adc {
int init() { return 8; }                     // number of channels
}

namespace can {
struct BitRate { int kbit; };
BitRate init() { return BitRate{500}; }

void print(const BitRate &rate)              // same namespace as its type
{
    std::cout << "speed " << rate.kbit << " kbit/s\n";
}
}

namespace {                                  // visible in this file only
void line(const char *what, int value, const char *unit)
{
    std::cout << what << value << unit << '\n';
}
}

int main()
{
    line("adc::init -> ", adc::init(), " channels");

    const can::BitRate rate = can::init();
    line("can::init -> ", rate.kbit, " kbit/s");

    {
        using adc::init;                     // one name, until the end of this block
        line("local using: ", init(), "");
    }

    std::cout << "ADL: ";
    print(rate);                             // finds can::print through the argument type
}
