/*
 * Purpose : an interface as a seam for tests, and a virtual call inside a constructor.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic sensor_interface.cpp -o sensor_interface
 * Expected output:
 *   real sensor: ok
 *   fake sensor at 130: alarm
 *   fake sensor at 90: ok
 *   constructor calls Base::id, later call gives Derived::id
 */
#include <iostream>

class Sensor {                               // interface: only pure virtual functions
public:
    virtual int read() = 0;
protected:
    ~Sensor() = default;                     // nobody can delete through Sensor *
};

class BoardSensor final : public Sensor {    // on a target this would read the ADC
public:
    int read() override { return 45; }
};

class FakeSensor final : public Sensor {     // for tests: returns what the test wants
public:
    explicit FakeSensor(int value) : value_{value} {}
    int read() override { return value_; }
private:
    int value_;
};

static bool too_hot(Sensor &s) { return s.read() > 120; }   // code under test

static const char *text(bool alarm) { return alarm ? "alarm" : "ok"; }

class Base {
public:
    Base() : seen_{id()} {}                  // calls Base::id: Derived does not exist yet
    virtual ~Base() = default;
    virtual const char *id() const { return "Base::id"; }
    const char *seen() const { return seen_; }
private:
    const char *seen_;
};

class Derived final : public Base {
public:
    const char *id() const override { return "Derived::id"; }
};

int main()
{
    BoardSensor board;
    std::cout << "real sensor: " << text(too_hot(board)) << '\n';

    for (const int t : {130, 90}) {
        FakeSensor fake{t};
        std::cout << "fake sensor at " << t << ": " << text(too_hot(fake)) << '\n';
    }

    const Derived d;
    const Base &b = d;
    std::cout << "constructor calls " << b.seen() << ", later call gives " << b.id() << '\n';
}
