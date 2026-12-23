/*
 * Purpose : where the type of an intermediate result decides: ADC value 2048 of 4095 to millivolts.
 * Build   : g++ -std=c++20 -Wall -Wextra -Wpedantic conversions.cpp -o conversions
 * Expected output:
 *   divide first      : 0
 *   multiply first    : 1650
 *   16-bit in between : 2
 *   floating point    : 1650.4
 *   -1 < 1u           : false
 *   cmp_less(-1, 1u)  : true
 */
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <utility>

int main()
{
    const std::int32_t raw{2048};

    std::cout << "divide first      : " << raw / 4095 * 3300 << '\n';
    std::cout << "multiply first    : " << raw * 3300 / 4095 << '\n';

    const auto product16 = static_cast<std::uint16_t>(raw * 3300);   // upper bits are lost
    std::cout << "16-bit in between : " << product16 / 4095 << '\n';

    std::cout << "floating point    : " << std::fixed << std::setprecision(1)
              << static_cast<double>(raw) / 4095 * 3300 << '\n';

    const int minus_one{-1};
    const unsigned one{1u};
    std::cout << std::boolalpha;
    std::cout << "-1 < 1u           : " << (static_cast<unsigned>(minus_one) < one) << '\n';
    //                                      ^ what the compiler does silently for minus_one < one
    std::cout << "cmp_less(-1, 1u)  : " << std::cmp_less(minus_one, one) << '\n';
}
