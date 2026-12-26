/*
 * Purpose : order of construction and destruction for members and local objects.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic lifetime.cpp -o lifetime
 * Expected output:
 *   +clock +port +driver ready
 *   +local
 *   -local
 *   -driver -port -clock
 */
#include <iostream>
#include <string>
#include <utility>

class Trace {
public:
    explicit Trace(std::string name, char end = ' ') : name_{std::move(name)}, end_{end}
    {
        std::cout << '+' << name_ << end_;
    }
    ~Trace() { std::cout << '-' << name_ << end_; }
    Trace(const Trace &) = delete;           // each name appears once
    Trace &operator=(const Trace &) = delete;
private:
    std::string name_;
    char end_;
};

class Driver {
public:
    Driver() : clock_{"clock"}, port_{"port"}
    {
        std::cout << "+driver ready\n";      // all members exist here
    }
    ~Driver() { std::cout << "-driver "; }   // the members follow, in reverse order
private:
    Trace clock_;                            // declared first: built first, removed last
    Trace port_;
};

int main()
{
    {
        const Driver driver;
        {
            const Trace local{"local", '\n'};
        }                                    // local ends here
    }                                        // driver ends here
    std::cout << '\n';
}
