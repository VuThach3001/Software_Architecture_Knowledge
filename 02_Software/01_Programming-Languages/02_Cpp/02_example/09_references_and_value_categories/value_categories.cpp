/*
 * Purpose : which reference type an expression binds to, and what std::move does.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic value_categories.cpp -o value_categories
 * Expected output:
 *   x            : int &
 *   c            : const int &
 *   x + 1        : int &&
 *   std::move(x) : int &&
 *   std::move(c) : const int &
 *   r (int &&)   : int &
 *   target "sensor", source reused "next"
 */
#include <iostream>
#include <string>
#include <utility>

static const char *kind(int &)       { return "int &"; }
static const char *kind(const int &) { return "const int &"; }
static const char *kind(int &&)      { return "int &&"; }

int main()
{
    int x{1};
    const int c{2};
    int &&r{5};                              // keeps the temporary 5 alive

    std::cout << "x            : " << kind(x) << '\n';
    std::cout << "c            : " << kind(c) << '\n';
    std::cout << "x + 1        : " << kind(x + 1) << '\n';
    std::cout << "std::move(x) : " << kind(std::move(x)) << '\n';   // only a cast: x keeps its value
    std::cout << "std::move(c) : " << kind(std::move(c)) << '\n';   // const: falls back to copying
    std::cout << "r (int &&)   : " << kind(r) << '\n';              // a name is an lvalue

    std::string source{"sensor"};
    const std::string target{std::move(source)};   // the constructor of target does the move
    source = "next";                               // a new value before the next read
    std::cout << "target \"" << target << "\", source reused \"" << source << "\"\n";
}
