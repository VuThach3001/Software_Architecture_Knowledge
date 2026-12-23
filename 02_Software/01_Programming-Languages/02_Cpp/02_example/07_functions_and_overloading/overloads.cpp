/*
 * Purpose : which overload wins, and a checked result returned as a small struct.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic overloads.cpp -o overloads
 * Expected output:
 *   show(42)     -> int 42
 *   show('A')    -> int 65
 *   show(2.5f)   -> double 2.5
 *   show("text") -> string text
 *   log("text")  -> bool on
 *   channel 3: 300
 *   channel 9: no such channel
 */
#include <iostream>
#include <string>

static void show(int v)                { std::cout << "int " << v << '\n'; }
static void show(double v)             { std::cout << "double " << v << '\n'; }
static void show(const std::string &v) { std::cout << "string " << v << '\n'; }

static void log(bool on)                 { std::cout << "bool " << (on ? "on" : "off") << '\n'; }
[[maybe_unused]]
static void log(const std::string &text) { std::cout << "string " << text << '\n'; }

struct Reading { bool ok; int value; };

[[nodiscard]] static Reading read(int channel)
{
    if (channel < 0 || channel > 7) {
        return {false, 0};
    }
    return {true, channel * 100};
}

int main()
{
    std::cout << "show(42)     -> "; show(42);
    std::cout << "show('A')    -> "; show('A');        // promotion to int
    std::cout << "show(2.5f)   -> "; show(2.5f);       // promotion to double
    std::cout << "show(\"text\") -> "; show("text");   // conversion through a constructor
    std::cout << "log(\"text\")  -> "; log("text");    // surprise: pointer to bool wins

    for (const int channel : {3, 9}) {
        const auto [ok, value] = read(channel);
        std::cout << "channel " << channel << ": ";
        if (ok) {
            std::cout << value << '\n';
        } else {
            std::cout << "no such channel\n";
        }
    }
}
