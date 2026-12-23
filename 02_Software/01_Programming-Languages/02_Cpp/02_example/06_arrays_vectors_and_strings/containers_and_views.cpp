/*
 * Purpose : growth of a vector, one function for array and vector (std::span), splitting a text.
 * Build   : g++ -std=c++20 -Wall -Wextra -Wpedantic containers_and_views.cpp -o containers_and_views
 * Expected output:
 *   capacity: 1 2 4 8 16
 *   with reserve(9): 9
 *   sum: array 6, vector 45
 *   key 'speed', value 42
 *   at(9): out_of_range
 */
#include <array>
#include <cstddef>
#include <iostream>
#include <span>
#include <stdexcept>
#include <string>
#include <string_view>
#include <vector>

static int sum(std::span<const int> data)    // a view: no copy, knows its size
{
    int total{0};
    for (const int x : data) {
        total += x;
    }
    return total;
}

static std::string key_of(std::string_view line)   // reads only, returns an owning string
{
    return std::string{line.substr(0, line.find('='))};
}

int main()
{
    std::vector<int> v;
    std::size_t last{0};
    std::cout << "capacity:";                // the growth factor is the library's choice
    for (int i = 1; i <= 9; ++i) {
        v.push_back(i);
        if (v.capacity() != last) {
            last = v.capacity();
            std::cout << ' ' << last;
        }
    }
    std::cout << '\n';

    std::vector<int> planned;
    planned.reserve(9);
    std::cout << "with reserve(9): " << planned.capacity() << '\n';

    const std::array<int, 3> fixed{1, 2, 3};
    std::cout << "sum: array " << sum(fixed) << ", vector " << sum(v) << '\n';

    const std::string line{"speed=42"};
    const int value{std::stoi(line.substr(line.find('=') + 1))};
    std::cout << "key '" << key_of(line) << "', value " << value << '\n';

    try {
        std::cout << v.at(9) << '\n';        // valid: 0 to 8
    } catch (const std::out_of_range &) {
        std::cout << "at(9): out_of_range\n";
    }
}
