/*
 * Purpose : capture by copy and by reference, a lambda with state, and callbacks with and without std::function.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic callbacks.cpp -o callbacks
 * Expected output:
 *   copy sees 10, reference sees 20
 *   counter: 1 2 3, original n: 0
 *   event 1: led on
 *   event 1: total 5
 *   event 1: total 12
 *   context pointer: blinker toggled 2 times
 */
#include <functional>
#include <iostream>
#include <vector>

class Event {                                        // several handlers for one event
public:
    void connect(std::function<void(int)> h) { handlers_.push_back(std::move(h)); }
    void fire(int value) const
    {
        for (const auto &h : handlers_) {
            h(value);
        }
    }
private:
    std::vector<std::function<void(int)>> handlers_;
};

using Callback = void (*)(void *);                   // the C pattern: function plus context
struct Timer {
    Callback callback;
    void *context;
    void tick() const { callback(context); }
};

class Blinker {
public:
    Timer timer() { return {[](void *self) { ++static_cast<Blinker *>(self)->toggles_; }, this}; }
    int toggles() const { return toggles_; }
private:
    int toggles_{0};
};

int main()
{
    int x = 10;
    const auto copy = [x] { return x; };
    const auto reference = [&x] { return x; };
    x = 20;
    std::cout << "copy sees " << copy() << ", reference sees " << reference() << '\n';

    int n = 0;
    auto counter = [n]() mutable { return ++n; };    // changes its own copy
    std::cout << "counter:";
    for (int i = 0; i < 3; ++i) {
        std::cout << ' ' << counter();
    }
    std::cout << ", original n: " << n << '\n';

    int total = 0;
    Event event;
    bool led = false;
    event.connect([&led](int) {
        if (!led) {
            led = true;
            std::cout << "event 1: led on\n";
        }
    });
    event.connect([&total](int value) {              // total lives longer than event is used
        total += value;
        std::cout << "event 1: total " << total << '\n';
    });
    event.fire(5);
    event.fire(7);

    Blinker blinker;
    const Timer timer = blinker.timer();             // two pointers, no heap
    timer.tick();
    timer.tick();
    std::cout << "context pointer: blinker toggled " << blinker.toggles() << " times\n";
}
