/*
 * Purpose : a wait loop with a limit, a switch over an enum class, a countdown with an unsigned index.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic control_flow.cpp -o control_flow
 * Expected output:
 *   bit set: ready
 *   bit clear: timeout
 *   countdown: 3 2 1 0
 *   sum after doubling: 20
 */
#include <array>
#include <cstddef>
#include <cstdint>
#include <iostream>

enum class Wait { ready, timeout };

static Wait wait_ready(const volatile std::uint32_t &status, std::uint32_t mask, int tries)
{
    while (tries-- > 0) {
        if ((status & mask) != 0u) {         // volatile: a real read in every pass
            return Wait::ready;
        }
    }
    return Wait::timeout;
}

static const char *text(Wait w)
{
    switch (w) {                             // no default: -Wall reports a missing enumerator
    case Wait::ready:   return "ready";
    case Wait::timeout: return "timeout";
    }
    return "invalid";
}

int main()
{
    volatile std::uint32_t status{0x10u};    // stands for a hardware register
    std::cout << "bit set: " << text(wait_ready(status, 0x10u, 1000)) << '\n';
    status = 0u;
    std::cout << "bit clear: " << text(wait_ready(status, 0x10u, 1000)) << '\n';

    std::array<int, 4> value{1, 2, 3, 4};

    std::cout << "countdown:";
    for (std::size_t i = value.size(); i-- > 0;) {   // correct for an unsigned index
        std::cout << ' ' << i;
    }
    std::cout << '\n';

    for (auto &v : value) {                  // reference: changes the elements
        v *= 2;
    }
    int sum{0};
    for (const auto v : value) {             // copy: fine for int
        sum += v;
    }
    std::cout << "sum after doubling: " << sum << '\n';
}
