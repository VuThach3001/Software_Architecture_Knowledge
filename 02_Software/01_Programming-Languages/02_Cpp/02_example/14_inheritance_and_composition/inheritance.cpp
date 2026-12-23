/*
 * Purpose : slicing, hidden base functions, and composition as the alternative.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic inheritance.cpp -o inheritance
 * Expected output:
 *   size base 4, derived 16
 *   sliced copy: channel 3
 *   port.write(65) -> text "A"
 *   raw.write(65)  -> number 65
 *   controller: 21.5 C
 */
#include <iostream>

class Sensor {
public:
    explicit Sensor(int channel) : channel_{channel} {}
    int channel() const { return channel_; }
private:
    int channel_;
};

class TempSensor : public Sensor {
public:
    TempSensor(int channel, double offset) : Sensor{channel}, offset_{offset} {}
    double celsius(double raw) const { return raw / 10.0 + offset_; }
private:
    double offset_;
};

class Port {
public:
    void write(int v) const { std::cout << "number " << v << '\n'; }
};

class TextPort : public Port {               // write(char) hides Port::write(int)
public:
    void write(char c) const { std::cout << "text \"" << c << "\"\n"; }
};

class RawPort : public Port {
public:
    using Port::write;                       // both versions take part in the choice
    void write(char c) const { std::cout << "text \"" << c << "\"\n"; }
};

class Controller {                           // has a sensor, is not a sensor
public:
    double temperature() const { return sensor_.celsius(230.0); }
private:
    TempSensor sensor_{3, -1.5};
};

int main()
{
    std::cout << "size base " << sizeof(Sensor) << ", derived " << sizeof(TempSensor) << '\n';

    const TempSensor t{3, -1.5};
    const Sensor s = t;                      // slicing: only the base part is copied
    std::cout << "sliced copy: channel " << s.channel() << '\n';

    std::cout << "port.write(65) -> ";
    TextPort{}.write(65);
    std::cout << "raw.write(65)  -> ";
    RawPort{}.write(65);

    std::cout << "controller: " << Controller{}.temperature() << " C\n";
}
