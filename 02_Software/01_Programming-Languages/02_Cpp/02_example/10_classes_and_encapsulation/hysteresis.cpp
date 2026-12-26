/*
 * Purpose : a class that guards an invariant (low < high) and remembers its state.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic hysteresis.cpp -o hysteresis
 * Expected output:
 *   65:off 75:off 82:on 75:on 69:off 75:off
 *   pump at 50: on, fan: off
 *   set_limits(90, 80): refused
 *   objects: 2, size 12
 */
#include <iostream>

class Hysteresis {
public:
    Hysteresis(int low, int high)
    {
        if (!set_limits(low, high)) {        // impossible limits: use a safe default
            set_limits(0, 1);
        }
        ++count_;
    }

    bool set_limits(int low, int high)       // both together, so the rule can be checked
    {
        if (low >= high) {
            return false;                    // the old limits stay
        }
        low_ = low;
        high_ = high;
        return true;
    }

    bool update(int value)
    {
        if (value >= high_) { on_ = true; }
        if (value <= low_)  { on_ = false; }
        return on_;
    }

    bool on() const { return on_; }
    static int count() { return count_; }    // no object needed

private:
    int low_{0};
    int high_{1};
    bool on_{false};
    inline static int count_{0};             // one for the whole class
};

static const char *text(bool on) { return on ? "on" : "off"; }

int main()
{
    Hysteresis fan{70, 80};
    Hysteresis pump{30, 40};

    const char *gap = "";
    for (const int t : {65, 75, 82, 75, 69, 75}) {
        std::cout << gap << t << ':' << text(fan.update(t));
        gap = " ";
    }
    std::cout << '\n';

    pump.update(50);                         // has its own state
    std::cout << "pump at 50: " << text(pump.on()) << ", fan: " << text(fan.on()) << '\n';

    std::cout << "set_limits(90, 80): " << (fan.set_limits(90, 80) ? "accepted" : "refused") << '\n';
    std::cout << "objects: " << Hysteresis::count() << ", size " << sizeof(Hysteresis) << '\n';
}
