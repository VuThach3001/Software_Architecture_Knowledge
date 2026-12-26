/*
 * Purpose : a vector moves its elements only if the move is noexcept; a returned temporary is not copied.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic copy_and_move.cpp -o copy_and_move
 * Expected output:
 *   noexcept move : copies 0, moves 3
 *   throwing move : copies 3, moves 0
 *   returned value: copies 0, moves 0
 */
#include <iostream>
#include <vector>

template <bool Safe>                         // Safe: is the move constructor noexcept?
struct Counted {
    Counted() = default;
    Counted(const Counted &) { ++copies; }
    Counted(Counted &&) noexcept(Safe) { ++moves; }
    Counted &operator=(const Counted &) = delete;
    Counted &operator=(Counted &&) = delete;
    ~Counted() = default;

    inline static int copies{0};
    inline static int moves{0};
};

template <bool Safe>
static void grow(const char *label)
{
    std::vector<Counted<Safe>> v;
    for (int i = 0; i < 4; ++i) {
        v.emplace_back();                    // builds the new element in place
    }
    std::cout << label << "copies " << Counted<Safe>::copies
              << ", moves " << Counted<Safe>::moves << '\n';
}

static Counted<true> make() { return Counted<true>{}; }   // no copy, no move: guaranteed in C++17

int main()
{
    grow<true>("noexcept move : ");
    grow<false>("throwing move : ");

    Counted<true>::copies = 0;
    Counted<true>::moves = 0;
    [[maybe_unused]] const Counted<true> c = make();
    std::cout << "returned value: copies " << Counted<true>::copies
              << ", moves " << Counted<true>::moves << '\n';
}
