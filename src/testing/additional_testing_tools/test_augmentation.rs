//! # Test Augmentation
//!
//! > Let’s say you have a magnificent test suite all set up, and your code
//! > passes all the tests. It’s glorious. But then, one day, one of the
//! > normally reliable tests inexplicably fails or crashes with a segmentation
//! > fault. There are two common reasons for these kinds of nondeterministic
//! > test failures: race conditions, where your test might fail only if two
//! > operations occur on different threads in a particular order, and undefined
//! > behavior in unsafe code, such as if some unsafe code reads a particular
//! > value out of uninitialized memory.
//!
//! > The first of these is the amazing tool _Miri_ , an interpreter for Rust’s
//! > _midlevel intermediate representation (MIR)_ . ... Running your tests
//! > through Miri is as simple as running `cargo miri test` . Miri _interprets_
//! > your code rather than compiling and running it like a normal binary ...
//! > Miri can keep track of the entire program state as each line of your code
//! > executes. This allows Miri to detect and report if your program ever
//! > exhibits certain types of undefined behavior, such as uninitialized memory
//! > reads, uses of values after they’ve been dropped, or out-of-bounds pointer
//! > accesses.
//!
//! > Another tool worth looking at is _Loom_ , a clever library that tries to
//! > ensure your tests are run with every relevant interleaving of concurrent
//! > operations. At a high level, Loom keeps track of all cross-thread
//! > synchronization points and runs your tests over and over, adjusting the
//! > order in which threads proceed from those synchronization points each
//! > time. So, if thread A and thread B both take the same `Mutex` , Loom will
//! > ensure that the test runs once with A taking it first and once with B
//! > taking it first. ... If a test fails, Loom can give you an exact rundown
//! > of which threads executed in what order so you can determine how the crash
//! > happened.

/// Listing 6-8 creates two exclusive references to one value through a raw
/// pointer.
///
/// `rustc` accepts the program, so it is kept as a `no_run` doctest: it is
/// compiled but never executed here. Miri interprets it and reports the second
/// reborrow as undefined behavior, pointing at the exact line:
///
/// ```text
/// error: Undefined Behavior: trying to reborrow for Unique at alloc1383, but parent
/// tag <2772> does not have an appropriate item in the borrow stack
/// ```
///
/// ```no_run
/// let mut x = 42;
/// let x: *mut i32 = &mut x;
/// let (x1, x2) = unsafe { (&mut *x, &mut *x) };
/// println!("{} {}", x1, x2);
/// ```
///
/// Miri is not installed in this workspace (and the crate remains
/// dependency-free), so `cargo miri test` is not part of the verification loop.
pub fn listing_6_8_is_accepted_by_rustc() {}

/// One step a modeled thread can take on a shared counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Read the shared counter into the thread's private register.
    Load,
    /// Write the loaded value plus one back to the shared counter.
    Store,
    /// An indivisible increment, as when the read-modify-write is protected
    /// by a `Mutex`.
    LockedIncrement,
}

/// Enumerates every interleaving of two threads' steps, the way a Loom-style
/// scheduler explores all relevant orderings at synchronization points.
pub fn interleavings(a: &[Step], b: &[Step]) -> Vec<Vec<(u8, Step)>> {
    fn walk(a: &[Step], b: &[Step], current: &mut Vec<(u8, Step)>, all: &mut Vec<Vec<(u8, Step)>>) {
        if a.is_empty() && b.is_empty() {
            all.push(current.clone());
            return;
        }
        if let Some((step, rest)) = a.split_first() {
            current.push((0, *step));
            walk(rest, b, current, all);
            current.pop();
        }
        if let Some((step, rest)) = b.split_first() {
            current.push((1, *step));
            walk(a, rest, current, all);
            current.pop();
        }
    }

    let mut all = Vec::new();
    walk(a, b, &mut Vec::new(), &mut all);
    all
}

/// Runs one schedule of the shared-counter model and returns the final value.
fn run_counter_schedule(schedule: &[(u8, Step)]) -> u32 {
    let mut shared = 0u32;
    let mut loaded = [0u32; 2];
    for &(thread, step) in schedule {
        let thread = usize::from(thread);
        match step {
            Step::Load => loaded[thread] = shared,
            Step::Store => shared = loaded[thread] + 1,
            Step::LockedIncrement => shared += 1,
        }
    }
    shared
}

/// Enumerating schedules exposes the lost update in an unsynchronized
/// read-modify-write and shows no schedule can lose one under a mutex.
pub fn loom_style_schedule_enumeration_finds_the_lost_update() {
    let racy = interleavings(&[Step::Load, Step::Store], &[Step::Load, Step::Store]);
    assert_eq!(racy.len(), 6);
    // Four of the six interleavings read the shared 0 before either stores,
    // so both threads write 1 and one update is lost.
    let lost_updates = racy
        .iter()
        .filter(|schedule| run_counter_schedule(schedule) == 1)
        .count();
    assert_eq!(lost_updates, 4);

    let locked = interleavings(&[Step::LockedIncrement], &[Step::LockedIncrement]);
    assert_eq!(locked.len(), 2);
    assert!(
        locked
            .iter()
            .all(|schedule| run_counter_schedule(schedule) == 2)
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn loom_style_schedule_enumeration_finds_the_lost_update_runs() {
        loom_style_schedule_enumeration_finds_the_lost_update();
    }
}
