/*
 * Purpose : narrowing, uint8_t as text, auto with references, () against {}, static local.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic initialization.cpp -o initialization
 * Expected output:
 *   narrowed 300 -> 44
 *   as stream output: 'A', as number: 65
 *   auto copy 1, reference 2
 *   vector(3, 7): 3 elements, vector{3, 7}: 2 elements
 *   calls: 1 2 3
 */
#include <cstdint>
#include <iostream>
#include <vector>

static int next_id()
{
    static int id{0};                        // initialised once, keeps its value
    return ++id;
}

int main()
{
    const int raw{300};
    const auto low = static_cast<std::uint8_t>(raw);   // {raw} alone would not compile
    std::cout << "narrowed " << raw << " -> " << static_cast<int>(low) << '\n';

    const std::uint8_t byte{65};
    std::cout << "as stream output: '" << byte << "', as number: " << +byte << '\n';

    int original{1};
    int &r = original;
    auto copy = r;                           // a new int
    auto &ref = r;                           // another name for original
    original = 2;
    std::cout << "auto copy " << copy << ", reference " << ref << '\n';

    const std::vector<int> filled(3, 7);     // three elements with the value 7
    const std::vector<int> listed{3, 7};     // the elements 3 and 7
    std::cout << "vector(3, 7): " << filled.size() << " elements, vector{3, 7}: "
              << listed.size() << " elements\n";

    std::cout << "calls:";
    for (int i{0}; i < 3; ++i) {
        std::cout << ' ' << next_id();
    }
    std::cout << '\n';
}
