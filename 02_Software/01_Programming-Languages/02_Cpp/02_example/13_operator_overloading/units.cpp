/*
 * Purpose : strong types for physical units: wrong combinations do not compile, right ones cost nothing.
 * Build   : g++ -std=c++20 -Wall -Wextra -Wpedantic units.cpp -o units
 * Expected output:
 *   sum   : 5.1 V
 *   power : 10.2 W
 *   3.3 V < 5 V : true
 *   sizeof(Volt) == sizeof(double) : true
 */
#include <compare>
#include <iostream>

class Watt {
public:
    constexpr explicit Watt(double v) : v_{v} {}
    friend std::ostream &operator<<(std::ostream &os, Watt x) { return os << x.v_ << " W"; }
private:
    double v_;
};

class Ampere {
public:
    constexpr explicit Ampere(double v) : v_{v} {}
    constexpr double value() const { return v_; }
private:
    double v_;
};

class Volt {
public:
    constexpr explicit Volt(double v) : v_{v} {}

    constexpr Volt &operator+=(Volt o) { v_ += o.v_; return *this; }
    friend constexpr Volt operator+(Volt a, Volt b) { return a += b; }   // built on +=
    friend constexpr Watt operator*(Volt u, Ampere i) { return Watt{u.v_ * i.value()}; }
    friend constexpr auto operator<=>(const Volt &, const Volt &) = default;
    friend std::ostream &operator<<(std::ostream &os, Volt x) { return os << x.v_ << " V"; }
private:
    double v_;
};

constexpr Volt operator""_V(long double v) { return Volt{static_cast<double>(v)}; }
constexpr Ampere operator""_A(long double v) { return Ampere{static_cast<double>(v)}; }

static_assert(3.3_V < 5.0_V);                // evaluated while compiling

int main()
{
    constexpr Volt sum = 3.3_V + 1.8_V;
    std::cout << "sum   : " << sum << '\n';
    std::cout << "power : " << sum * 2.0_A << '\n';
    // 3.3_V + 2.0_A        does not compile: there is no such operator
    // Volt v = 3.3;        does not compile: the constructor is explicit

    std::cout << std::boolalpha;
    std::cout << 3.3_V << " < " << 5.0_V << " : " << (3.3_V < 5.0_V) << '\n';
    std::cout << "sizeof(Volt) == sizeof(double) : " << (sizeof(Volt) == sizeof(double)) << '\n';
}
