// Purpose : a future written by hand, async tasks, and a small executor for a fixed
//           number of tasks. Time is a simulated tick counter.
// Checked : edition 2024; clippy with Rust 1.97.1, run with 1.100.1.
// Run     : rustc --edition 2024 executor.rs && ./executor
// Expected output:
//
//     tick  0: led on
//     tick  0: sensor starts
//     tick  3: led off
//     tick  5: sensor 85
//     tick  6: led on
//     tick  9: led off
//     tick 10: sensor 86
//     done at tick 12 after 8 polls

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Wake, Waker};

/// The simulated timer: the time and the tasks that wait for a later tick.
#[derive(Default)]
struct Timer {
    now: Cell<u32>,
    alarms: RefCell<Vec<(u32, Waker)>>,
}

impl Timer {
    fn after(&self, ticks: u32) -> Delay<'_> {
        Delay {
            timer: self,
            until: self.now.get() + ticks,
        }
    }

    /// Stands for the timer interrupt: jumps to the next alarm and wakes its tasks.
    fn next_interrupt(&self) {
        let mut alarms = self.alarms.borrow_mut();
        let next = alarms.iter().map(|alarm| alarm.0).min();
        self.now.set(next.expect("nobody waits: deadlock"));
        for (_, waker) in alarms.extract_if(.., |alarm| alarm.0 <= self.now.get()) {
            waker.wake();
        }
    }
}

struct Delay<'a> {
    timer: &'a Timer,
    until: u32,
}

impl Future for Delay<'_> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<()> {
        if self.timer.now.get() >= self.until {
            return Poll::Ready(());
        }
        let alarm = (self.until, cx.waker().clone());
        self.timer.alarms.borrow_mut().push(alarm);
        Poll::Pending // the waker is stored, so the executor may forget this task
    }
}

/// One flag per task: "poll me again".
struct Ready(AtomicBool);

impl Wake for Ready {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::Release);
    }
}

/// Polls only tasks that were woken; "sleeps" when there is none.
fn run<const N: usize>(mut tasks: [Pin<&mut dyn Future<Output = ()>>; N], timer: &Timer) -> u32 {
    let ready: [Arc<Ready>; N] = std::array::from_fn(|_| Arc::new(Ready(AtomicBool::new(true))));
    let mut open = [true; N];
    let mut polls = 0;
    while open.contains(&true) {
        let mut idle = true;
        for i in 0..N {
            if open[i] && ready[i].0.swap(false, Ordering::Acquire) {
                idle = false;
                polls += 1;
                let waker = Waker::from(ready[i].clone());
                let result = tasks[i].as_mut().poll(&mut Context::from_waker(&waker));
                open[i] = result.is_pending();
            }
        }
        if idle {
            timer.next_interrupt(); // on a chip: wait for interrupt
        }
    }
    polls
}

async fn blink(timer: &Timer) {
    for _ in 0..2 {
        println!("tick {:2}: led on", timer.now.get());
        timer.after(3).await;
        println!("tick {:2}: led off", timer.now.get());
        timer.after(3).await;
    }
}

async fn sensor(timer: &Timer) {
    println!("tick {:2}: sensor starts", timer.now.get());
    for value in [85, 86] {
        timer.after(5).await;
        println!("tick {:2}: sensor {value}", timer.now.get());
    }
}

fn main() {
    let timer = Timer::default();
    let led = pin!(blink(&timer)); // nothing runs yet
    let sensor = pin!(sensor(&timer));
    let polls = run([led, sensor], &timer);
    println!("done at tick {} after {polls} polls", timer.now.get());
}
