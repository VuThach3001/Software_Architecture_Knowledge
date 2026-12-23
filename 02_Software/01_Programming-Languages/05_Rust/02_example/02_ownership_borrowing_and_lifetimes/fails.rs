// Purpose : four programs that the compiler must reject, one per `--cfg`.
// Checked : edition 2024, Rust 1.97.1: each one stops with the error of its name.
// Run     : rustc --edition 2024 --cfg e0382 fails.rs       (or e0502, e0505, e0597)
// Expected: error[E0382]: borrow of moved value: `a`, and so on; without --cfg it compiles.

#[cfg(e0382)] // use after move
fn main() {
    let a = vec![1, 2, 3];
    let b = a;
    println!("{a:?} {b:?}");
}

#[cfg(e0502)] // change while somebody reads
fn main() {
    let mut a = vec![1, 2, 3];
    let first = &a[0];
    a.push(4); // may move the elements to a new place
    println!("{first}");
}

#[cfg(e0505)] // give away while borrowed
fn main() {
    let a = vec![1, 2, 3];
    let view = &a[..2];
    drop(a);
    println!("{view:?}");
}

#[cfg(e0597)] // reference that lives longer than its value
fn main() {
    let view: &[i32];
    {
        let a = vec![1, 2, 3];
        view = &a;
    }
    println!("{view:?}");
}

#[cfg(not(any(e0382, e0502, e0505, e0597)))]
fn main() {}
