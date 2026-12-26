/*
 * Purpose : read "name value" lines from any std::istream, survive a bad line, format numbers.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic settings.cpp -o settings
 * Expected output:
 *   line 3: bad value
 *   baud = 115200
 *   retries = 3
 *   address 0x0000BEEF, voltage 3.30
 */
#include <iomanip>
#include <iostream>
#include <map>
#include <sstream>
#include <string>

using Settings = std::map<std::string, int>;

static Settings read_settings(std::istream &in, std::ostream &errors)
{
    Settings result;
    std::string line;
    for (int number = 1; std::getline(in, line); ++number) {
        if (line.empty() || line.front() == '#') {
            continue;
        }
        std::istringstream fields{line};     // a fresh stream: no old error state
        std::string name;
        int value{0};
        if (fields >> name >> value) {
            result[name] = value;
        } else {
            errors << "line " << number << ": bad value\n";
        }
    }
    return result;
}

int main()
{
    std::istringstream text{
        "baud 115200\n"
        "# comment\n"
        "timeout abc\n"
        "retries 3\n"};                      // a std::ifstream would work in the same way

    const Settings settings = read_settings(text, std::cout);
    for (const auto &[name, value] : settings) {
        std::cout << name << " = " << value << '\n';
    }

    std::ostringstream out;                  // own stream: std::cout keeps its settings
    out << "address 0x" << std::hex << std::uppercase << std::setfill('0')
        << std::setw(8) << 0xBEEF
        << ", voltage " << std::fixed << std::setprecision(2) << 3.3;
    std::cout << out.str() << '\n';
}
