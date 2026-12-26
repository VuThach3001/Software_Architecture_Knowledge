/*
 * Purpose : one ring buffer for every element type, with a fixed size and without a heap.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic ring_buffer.cpp -o ring_buffer
 *           (the sizes in the last line are those of a 64-bit PC)
 * Expected output:
 *   bytes : push 1 2 3, full: 1, pop 1 2 3, empty: 1
 *   texts : ERR
 *   size of RingBuffer<uint8_t, 4> is 24, of <uint32_t, 4> is 32
 */
#include <array>
#include <cstddef>
#include <cstdint>
#include <iostream>
#include <optional>
#include <string>

template <typename T, std::size_t N>
class RingBuffer {
    static_assert(N > 0, "a ring buffer needs at least one place");
public:
    bool push(const T &v)
    {
        if (count_ == N) {
            return false;                    // full: refuse, do not overwrite
        }
        data_[(head_ + count_) % N] = v;
        ++count_;
        return true;
    }

    std::optional<T> pop()
    {
        if (count_ == 0) {
            return std::nullopt;
        }
        const T v = data_[head_];
        head_ = (head_ + 1) % N;
        --count_;
        return v;
    }

private:
    std::array<T, N> data_{};
    std::size_t head_{0};                    // oldest element
    std::size_t count_{0};
};

int main()
{
    RingBuffer<std::uint8_t, 3> bytes;
    std::cout << "bytes : push";
    for (std::uint8_t b = 1; bytes.push(b); ++b) {
        std::cout << ' ' << +b;
    }
    std::cout << ", full: " << !bytes.push(9) << ", pop";
    while (const auto b = bytes.pop()) {
        std::cout << ' ' << +*b;
    }
    std::cout << ", empty: " << !bytes.pop() << '\n';

    RingBuffer<std::string, 2> texts;        // the same pattern, another type
    texts.push("ERR");
    std::cout << "texts : " << texts.pop().value_or("none") << '\n';

    std::cout << "size of RingBuffer<uint8_t, 4> is " << sizeof(RingBuffer<std::uint8_t, 4>)
              << ", of <uint32_t, 4> is " << sizeof(RingBuffer<std::uint32_t, 4>) << '\n';
}
