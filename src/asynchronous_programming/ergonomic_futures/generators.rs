//! # Generators
//!
//! > Briefly described, a generator is a chunk of code with some extra
//! > compilergenerated bits that enables it to stop, or _yield_, its execution
//! > midway through and then resume from where it last yielded later on.
//!
//! > This “return but allow me to resume later” operation is called _yielding_,
//! > which effectively means it returns while keeping some extra state on the
//! > side. ... every `await` or `yield` is really a return from the function.
//!
//! > The compiler transparently injects code to persist those variables into
//! > and read them from the generator’s associated data structure, rather than
//! > the stack, at the time of execution.
//!
//! > The data structure used to back a generator’s state must be able to hold
//! > the combined state at any one yield point. If your `async fn` contains,
//! > say, a `[u8; 8192]`, those 8KiB must be stored in the generator itself.
//! > Even if your `async fn` contains only smaller local variables, it must
//! > also contain any future that it awaits, since it needs to be able to poll
//! > such a future later, when `poll` is invoked.

use std::task::Poll;

use super::manual_and_async::Delay;
use crate::asynchronous_programming::whats_the_deal_with_asynchrony::standardized_polling::Future as SimpleFuture;

/// Generators exist only inside the compiler, so `yield` is still an unstable
/// expression on stable Rust (`E0658`):
///
/// ```compile_fail,E0658
/// fn main() {
///     let mut generator = || {
///         yield 1;
///     };
///     let _ = generator();
/// }
/// ```
///
/// What `async`/`await` desugars to (Listing 8-6) is a state machine that keeps
/// its locals in fields across every yield. This demo models that persistence
/// explicitly: the "locals" `counter` and `partial` are fields of the
/// generator-like future, restored on each poll until the final `Ready`.
pub fn generators_persist_locals_across_yields() {
    #[derive(Debug)]
    enum GeneratorState {
        Start,
        Suspended { counter: u32, partial: u32 },
        Done,
    }

    struct DesugaredCounter {
        state: GeneratorState,
    }

    impl SimpleFuture for DesugaredCounter {
        type Output = u32;

        fn poll(&mut self) -> Poll<u32> {
            match self.state {
                GeneratorState::Start => {
                    // First `yield`: save the locals and return to the caller.
                    self.state = GeneratorState::Suspended {
                        counter: 1,
                        partial: 0,
                    };
                    Poll::Pending
                }
                GeneratorState::Suspended { counter, partial } => {
                    let partial = partial + counter;
                    if counter < 3 {
                        // Another `yield`: update the saved locals.
                        self.state = GeneratorState::Suspended {
                            counter: counter + 1,
                            partial,
                        };
                        Poll::Pending
                    } else {
                        self.state = GeneratorState::Done;
                        Poll::Ready(partial)
                    }
                }
                GeneratorState::Done => panic!("polled after completion"),
            }
        }
    }

    let mut generator = DesugaredCounter {
        state: GeneratorState::Start,
    };
    // Locals survive across the yields: 1 + 2 + 3 = 6.
    assert_eq!(generator.poll(), Poll::Pending);
    assert_eq!(generator.poll(), Poll::Pending);
    assert_eq!(generator.poll(), Poll::Pending);
    assert_eq!(generator.poll(), Poll::Ready(6));
}

/// The size of an `async fn` future includes its locals and any future it
/// awaits, which is invisible at the call site; `Box::pin` moves the large
/// future to the heap so the value that gets moved is just a pointer.
///
/// The book warns that large generators may be copied across calls and through
/// data structures (showing up as `memcpy` time). The two fixes are reducing
/// local state or heap-pinning the future.
pub fn generator_size_includes_locals_and_awaited_futures() {
    async fn large_local() {
        let buffer = [0_u8; 8192];
        Delay::new(1).await;
        std::hint::black_box(&buffer);
    }

    async fn small_local() -> u64 {
        let value = 7_u8;
        Delay::new(1).await;
        u64::from(value)
    }

    async fn inner_big() {
        let buffer = [0_u8; 4096];
        Delay::new(1).await;
        std::hint::black_box(buffer);
    }

    async fn outer_big() {
        inner_big().await;
    }

    let large = large_local();
    let large_size = std::mem::size_of_val(&large);
    assert!(
        large_size >= 8192,
        "the 8KiB local must live inside the generator, got {large_size} bytes"
    );

    let small_size = std::mem::size_of_val(&small_local());
    assert!(
        small_size < large_size / 100,
        "reducing local state should shrink the future: {small_size} vs {large_size}"
    );

    let nested_size = std::mem::size_of_val(&outer_big());
    assert!(
        nested_size >= 4096,
        "the awaited inner future is stored inside the outer one, got {nested_size} bytes"
    );

    // Pinning to the heap leaves the future itself in one place; moving the
    // `Pin<Box<_>>` just moves the pointer.
    let boxed = Box::pin(large);
    assert_eq!(std::mem::size_of_val(&boxed), std::mem::size_of::<usize>());
    assert_eq!(std::mem::size_of_val(&*boxed), large_size);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn generators_persist_locals_across_yields_runs() {
        generators_persist_locals_across_yields();
    }

    #[test]
    fn generator_size_includes_locals_and_awaited_futures_runs() {
        generator_size_includes_locals_and_awaited_futures();
    }

}
