/*
 * Purpose : a GPIO pin as a type; the port is a template parameter, so a PC test can pass a variable.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic pins.cpp -o pins
 *           (target: the class alone also builds with arm-none-eabi-g++ -mcpu=cortex-m4 -mthumb -Os)
 * Expected output:
 *   set  : bsrr = 0x00000020
 *   clear: bsrr = 0x00200000
 *   mode : moder = 0x00000400
 */
#include <cstddef>
#include <cstdint>
#include <iomanip>
#include <iostream>

struct GpioRegs {                             // register order as on STM32F4
    volatile std::uint32_t moder, otyper, ospeedr, pupdr, idr, odr, bsrr;
};
static_assert(offsetof(GpioRegs, bsrr) == 0x18, "register block does not match the hardware");

template <GpioRegs &Port, unsigned N>
struct Pin {
    static_assert(N < 16u, "a port has 16 pins");
    static void make_output()
    {
        const std::uint32_t old = Port.moder;           // one read, one write
        Port.moder = (old & ~(3u << (2u * N))) | (1u << (2u * N));
    }
    static void set() { Port.bsrr = 1u << N; }          // write only: no race with an interrupt
    static void clear() { Port.bsrr = 1u << (N + 16u); }
};

GpioRegs fake_port{};                         // on the target: extern, placed by the linker script
using Led = Pin<fake_port, 5>;

static void show(const char *what, const char *reg, std::uint32_t value)
{
    std::cout << what << ": " << reg << " = 0x" << std::hex << std::setw(8)
              << std::setfill('0') << value << '\n';
}

int main()
{
    Led::set();
    show("set  ", "bsrr", fake_port.bsrr);
    Led::clear();
    show("clear", "bsrr", fake_port.bsrr);
    Led::make_output();
    show("mode ", "moder", fake_port.moder);
}
