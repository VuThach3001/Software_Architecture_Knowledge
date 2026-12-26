/*
 * Purpose : release on every path (RAII), one owner, counted owners, and a cycle broken by weak_ptr.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic ownership.cpp -o ownership
 * Expected output:
 *   lock, early return, unlock
 *   unique: motor 1 stopped after move
 *   shared: count 2, then 1, then motor 2 stopped
 *   cycle with weak_ptr: parent gone, child gone
 *   weak_ptr after the end: empty
 */
#include <iostream>
#include <memory>
#include <utility>

class Lock {                                 // stands for an interrupt lock or a chip select
public:
    Lock() { std::cout << "lock, "; }
    ~Lock() { std::cout << "unlock\n"; }
    Lock(const Lock &) = delete;
    Lock &operator=(const Lock &) = delete;
};

static bool store(int value)
{
    const Lock lock;                         // the name keeps it alive until the end of the block
    if (value < 0) {
        std::cout << "early return, ";
        return false;                        // ~Lock runs here
    }
    return true;
}

struct Motor {
    explicit Motor(int i) : id{i} {}
    ~Motor() { std::cout << "motor " << id << " stopped"; }
    Motor(const Motor &) = delete;
    Motor &operator=(const Motor &) = delete;
    int id;
};

struct Child;
struct Parent {
    ~Parent() { std::cout << "parent gone, "; }
    std::shared_ptr<Child> child;
};
struct Child {
    ~Child() { std::cout << "child gone\n"; }
    std::weak_ptr<Parent> parent;            // shared_ptr here would keep both alive for ever
};

int main()
{
    store(-1);

    {
        std::cout << "unique: ";
        auto a = std::make_unique<Motor>(1);
        const auto b = std::move(a);         // a is empty now
    }
    std::cout << " after move\n";

    {
        auto a = std::make_shared<Motor>(2);
        {
            const auto b = a;
            std::cout << "shared: count " << a.use_count();
        }
        std::cout << ", then " << a.use_count() << ", then ";
    }
    std::cout << '\n';

    std::weak_ptr<Parent> observer;
    {
        std::cout << "cycle with weak_ptr: ";
        const auto parent = std::make_shared<Parent>();
        parent->child = std::make_shared<Child>();
        parent->child->parent = parent;
        observer = parent;
    }
    std::cout << "weak_ptr after the end: " << (observer.lock() ? "alive" : "empty") << '\n';
}
