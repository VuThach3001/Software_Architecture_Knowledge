/*
 * Purpose : count codes with a map, look texts up in a sorted array, serve by priority.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic dtc_table.cpp -o dtc_table
 * Expected output:
 *   count : 0x0101 x1, 0x0300 x3, 0x0420 x1
 *   lookup: 0x0300 = misfire, 0x9999 = unknown
 *   order : sensor (prio 9), misfire (prio 5), catalyst (prio 2)
 */
#include <algorithm>
#include <array>
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <map>
#include <queue>
#include <string_view>

struct Text { std::uint16_t code; std::string_view text; };

constexpr std::array<Text, 3> texts{{         // sorted by code, can stay in flash
    {0x0101, "sensor"}, {0x0300, "misfire"}, {0x0420, "catalyst"},
}};

static std::string_view text_of(std::uint16_t code)
{
    const auto it = std::lower_bound(texts.begin(), texts.end(), code,
                                     [](const Text &t, std::uint16_t c) { return t.code < c; });
    return (it != texts.end() && it->code == code) ? it->text : "unknown";
}

struct Job { std::uint16_t code; int prio; };
static bool operator<(const Job &a, const Job &b) { return a.prio < b.prio; }

struct Hex { std::uint16_t v; };
static std::ostream &operator<<(std::ostream &os, Hex h)
{
    return os << "0x" << std::hex << std::setfill('0') << std::setw(4) << h.v << std::dec;
}

int main()
{
    std::map<std::uint16_t, int> count;
    for (const std::uint16_t code : {0x0300, 0x0420, 0x0300, 0x0101, 0x0300}) {
        ++count[code];                        // a missing key starts at 0
    }
    std::cout << "count : ";
    const char *separator = "";
    for (const auto &[code, n] : count) {     // sorted by key
        std::cout << separator << Hex{code} << " x" << n;
        separator = ", ";
    }

    std::cout << "\nlookup: " << Hex{0x0300} << " = " << text_of(0x0300)
              << ", " << Hex{0x9999} << " = " << text_of(0x9999) << '\n';

    std::priority_queue<Job> jobs;            // largest first
    jobs.push({0x0420, 2});
    jobs.push({0x0101, 9});
    jobs.push({0x0300, 5});
    std::cout << "order : ";
    for (separator = ""; !jobs.empty(); jobs.pop(), separator = ", ") {
        std::cout << separator << text_of(jobs.top().code) << " (prio " << jobs.top().prio << ')';
    }
    std::cout << '\n';
}
