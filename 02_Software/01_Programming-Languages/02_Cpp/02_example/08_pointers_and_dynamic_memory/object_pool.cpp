/*
 * Purpose : objects without a heap: a pool with a fixed number of slots and placement new.
 * Build   : g++ -std=c++17 -Wall -Wextra -Wpedantic object_pool.cpp -o object_pool
 * Expected output:
 *   create 10: ok, used 1
 *   create 11: ok, used 2
 *   create 12: full, used 2
 *   destroyed 10
 *   create 13: ok, used 2, same slot as 10: yes
 *   destroyed 13
 *   destroyed 11
 */
#include <array>
#include <cstddef>
#include <iostream>
#include <new>

struct Message {
    explicit Message(int i) : id{i} {}
    ~Message() { std::cout << "destroyed " << id << '\n'; }
    int id;
};

class MessagePool {
public:
    MessagePool() = default;
    MessagePool(const MessagePool &) = delete;             // the pool owns its slots
    MessagePool &operator=(const MessagePool &) = delete;
    ~MessagePool() { for (Slot &s : slots_) { release(s); } }

    Message *create(int id)
    {
        for (Slot &s : slots_) {
            if (s.object == nullptr) {
                s.object = new (s.raw) Message{id};        // constructor only, no allocation
                return s.object;
            }
        }
        return nullptr;                                    // full: the caller must react
    }

    void destroy(const Message *m)
    {
        for (Slot &s : slots_) {
            if (m != nullptr && s.object == m) { release(s); }
        }
    }

    int used() const
    {
        int n{0};
        for (const Slot &s : slots_) { n += (s.object != nullptr) ? 1 : 0; }
        return n;
    }

private:
    struct Slot {
        alignas(Message) std::byte raw[sizeof(Message)];
        Message *object{nullptr};
    };
    static void release(Slot &s)
    {
        if (s.object != nullptr) {
            s.object->~Message();                          // placement new needs this call
            s.object = nullptr;
        }
    }
    std::array<Slot, 2> slots_{};
};

int main()
{
    MessagePool pool;
    const Message *first = pool.create(10);
    std::cout << "create 10: " << (first ? "ok" : "full") << ", used " << pool.used() << '\n';
    std::cout << "create 11: " << (pool.create(11) ? "ok" : "full") << ", used " << pool.used() << '\n';
    std::cout << "create 12: " << (pool.create(12) ? "ok" : "full") << ", used " << pool.used() << '\n';

    const void *old_place = first;
    pool.destroy(first);                                   // first dangles from here on
    const Message *again = pool.create(13);
    std::cout << "create 13: " << (again ? "ok" : "full") << ", used " << pool.used()
              << ", same slot as 10: " << (again == old_place ? "yes" : "no") << '\n';
}
