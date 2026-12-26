/*
 * Purpose : capacity of a growing vector, cost of erasing, and iterators of a list.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic growth.cpp -o growth
 *           (the capacities are those of libstdc++; other libraries grow differently)
 * Expected output:
 *   capacity after each push_back: 1 2 4 4 8 8 8 8 16
 *   with reserve(9): 9, data moved: no
 *   erase in a loop: 6 moves, erase-remove: 2 moves
 *   list: iterator still valid, value 20
 */
#include <algorithm>
#include <iostream>
#include <iterator>
#include <list>
#include <vector>

struct Item {
    static inline int moves{0};
    int value;
    Item(int v) : value{v} {}
    Item(const Item &) = default;
    Item &operator=(const Item &) = default;
    Item(Item &&other) noexcept : value{other.value} { ++moves; }
    Item &operator=(Item &&other) noexcept { value = other.value; ++moves; return *this; }
    ~Item() = default;
};

static bool even(const Item &i) { return i.value % 2 == 0; }

int main()
{
    std::vector<int> v;
    std::cout << "capacity after each push_back:";
    for (int i = 0; i < 9; ++i) {
        v.push_back(i);
        std::cout << ' ' << v.capacity();
    }

    std::vector<int> r;
    r.reserve(9);
    const int *before = r.data();
    for (int i = 0; i < 9; ++i) {
        r.push_back(i);
    }
    std::cout << "\nwith reserve(9): " << r.capacity()
              << ", data moved: " << (r.data() == before ? "no" : "yes") << '\n';

    std::vector<Item> a{1, 2, 3, 4, 5, 6};
    Item::moves = 0;
    for (auto it = a.begin(); it != a.end();) {
        it = even(*it) ? a.erase(it) : std::next(it);        // erase returns the next element
    }
    std::cout << "erase in a loop: " << Item::moves << " moves";

    std::vector<Item> b{1, 2, 3, 4, 5, 6};
    Item::moves = 0;
    b.erase(std::remove_if(b.begin(), b.end(), even), b.end());
    std::cout << ", erase-remove: " << Item::moves << " moves\n";

    std::list<int> l{10, 20, 30};
    const auto it = std::next(l.begin());
    l.push_front(5);
    l.insert(it, 15);
    l.push_back(40);
    std::cout << "list: iterator still valid, value " << *it << '\n';
}
