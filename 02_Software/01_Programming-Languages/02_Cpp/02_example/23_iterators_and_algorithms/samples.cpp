/*
 * Purpose : evaluate ADC samples with library algorithms instead of hand-written loops.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic samples.cpp -o samples
 * Expected output:
 *   samples : 50 52 49 51 50 900 48 51 50 52 49 50
 *   min 48, max 900, mean 121
 *   median 50
 *   without values above 100: 11 left, mean 50
 *   first above 51: index 1
 */
#include <algorithm>
#include <iostream>
#include <iterator>
#include <numeric>
#include <vector>

static int mean(const std::vector<int> &v)
{
    return v.empty() ? 0 : std::accumulate(v.begin(), v.end(), 0) / static_cast<int>(v.size());
}

static int median(std::vector<int> v)         // by value: the order of the caller's data stays
{
    if (v.empty()) {
        return 0;
    }
    const auto middle = v.begin() + static_cast<std::ptrdiff_t>(v.size() / 2);
    std::nth_element(v.begin(), middle, v.end());
    return *middle;
}

int main()
{
    std::vector<int> v{50, 52, 49, 51, 50, 900, 48, 51, 50, 52, 49, 50};

    std::cout << "samples : ";
    std::copy(v.begin(), std::prev(v.end()), std::ostream_iterator<int>{std::cout, " "});
    std::cout << v.back() << '\n';

    const auto [low, high] = std::minmax_element(v.begin(), v.end());
    std::cout << "min " << *low << ", max " << *high << ", mean " << mean(v) << '\n';
    std::cout << "median " << median(v) << '\n';

    const auto is_spike = [](int x) { return x > 100; };
    v.erase(std::remove_if(v.begin(), v.end(), is_spike), v.end());
    std::cout << "without values above 100: " << v.size() << " left, mean " << mean(v) << '\n';

    const auto it = std::find_if(v.begin(), v.end(), [](int x) { return x > 51; });
    if (it != v.end()) {
        std::cout << "first above 51: index " << it - v.begin() << '\n';
    }
}
