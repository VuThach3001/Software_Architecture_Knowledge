// Purpose : Vec, maps, lazy iterator chains, closures that capture, a map without heap.
// Checked : edition 2024; clippy with Rust 1.97.1, run with 1.100.1.
// Run     : rustc --edition 2024 iterate.rs && ./iterate
// Expected output:
//
//     len 3, capacity at least 8: true
//     frames per id: {16: 2, 98: 1}
//     values above 20: [21, 25], sum of all 64
//     largest step: 7
//     lazy: nothing yet
//     lazy: called 2 times
//     counter: 3
//     sent: [2, 98, 1]
//     lookup 98: Some("coolant"), 99: None

use std::collections::BTreeMap;

/// Takes any closure that can be called repeatedly and may change its captures.
fn repeat(times: usize, mut action: impl FnMut()) {
    for _ in 0..times {
        action();
    }
}

/// A sorted table in read-only memory instead of a hash map.
static NAMES: [(u16, &str); 3] = [(16, "speed"), (98, "coolant"), (300, "battery")];

fn name_of(id: u16) -> Option<&'static str> {
    let index = NAMES.binary_search_by_key(&id, |entry| entry.0).ok()?;
    Some(NAMES[index].1)
}

fn main() {
    let mut buffer = Vec::with_capacity(8);
    buffer.extend([1, 2, 3]);
    println!(
        "len {}, capacity at least 8: {}",
        buffer.len(),
        buffer.capacity() >= 8
    );

    let mut frames = BTreeMap::new();
    for id in [16, 98, 16] {
        *frames.entry(id).or_insert(0) += 1;
    }
    println!("frames per id: {frames:?}");

    let values = [18, 25, 21];
    let mut above: Vec<i32> = values.iter().copied().filter(|&v| v > 20).collect();
    above.sort_unstable();
    println!(
        "values above 20: {above:?}, sum of all {}",
        values.iter().sum::<i32>()
    );

    let step = values
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .max();
    println!("largest step: {}", step.unwrap_or(0));

    let calls = std::cell::Cell::new(0);
    let chain = values
        .iter()
        .inspect(|_| calls.set(calls.get() + 1))
        .take(2);
    println!(
        "lazy: {}",
        if calls.get() == 0 {
            "nothing yet"
        } else {
            "already called"
        }
    );
    chain.for_each(drop);
    println!("lazy: called {} times", calls.get());

    let mut counter = 0;
    repeat(3, || counter += 1); // borrows `counter` exclusively until here
    println!("counter: {counter}");

    let frame = vec![2, 98, 1];
    let send = move || frame; // FnOnce: gives the vector away, so only one call
    println!("sent: {:?}", send());

    println!("lookup 98: {:?}, 99: {:?}", name_of(98), name_of(99));
}
