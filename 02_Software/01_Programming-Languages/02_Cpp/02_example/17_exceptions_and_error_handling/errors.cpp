/*
 * Purpose : the same parser with exceptions and with std::optional.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic errors.cpp -o errors
 * Expected output:
 *   exceptions:
 *     85 -> 85
 *     abc -> [cleanup] limit: not a number
 *     300 -> [cleanup] limit: 300 is above 150
 *   optional:
 *     85 -> 85
 *     abc -> empty, use 100
 *     300 -> empty, use 100
 */
#include <charconv>
#include <iostream>
#include <optional>
#include <stdexcept>
#include <string>
#include <string_view>

static std::optional<int> parse_int(std::string_view text)   // no exception, no allocation
{
    int value{0};
    const char *end = text.data() + text.size();
    const auto [last, error] = std::from_chars(text.data(), end, value);
    if (error != std::errc{} || last != end) {
        return std::nullopt;
    }
    return value;
}

class LimitError : public std::runtime_error {
public:
    explicit LimitError(const std::string &why) : std::runtime_error{"limit: " + why} {}
};

struct Trace {
    bool failed{true};
    ~Trace() { if (failed) { std::cout << "[cleanup] "; } }
};

static int limit_or_throw(std::string_view text)
{
    Trace trace;                             // destroyed while the stack is unwound
    const auto value = parse_int(text);
    if (!value) {
        throw LimitError{"not a number"};
    }
    if (*value > 150) {
        throw LimitError{std::to_string(*value) + " is above 150"};
    }
    trace.failed = false;
    return *value;
}

static std::optional<int> limit_or_empty(std::string_view text)
{
    const auto value = parse_int(text);
    return (value && *value <= 150) ? value : std::nullopt;
}

int main()
{
    std::cout << "exceptions:\n";
    for (const char *text : {"85", "abc", "300"}) {
        std::cout << "  " << text << " -> ";
        try {
            const int limit = limit_or_throw(text);
            std::cout << limit << '\n';
        } catch (const std::exception &e) {  // const reference: no slicing
            std::cout << e.what() << '\n';
        }
    }

    std::cout << "optional:\n";
    for (const char *text : {"85", "abc", "300"}) {
        std::cout << "  " << text << " -> ";
        if (const auto limit = limit_or_empty(text)) {
            std::cout << *limit << '\n';
        } else {
            std::cout << "empty, use " << limit.value_or(100) << '\n';
        }
    }
}
