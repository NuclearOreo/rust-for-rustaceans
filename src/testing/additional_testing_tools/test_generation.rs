//! # Test Generation
//!
//! > Writing a good test suite is a lot of work. And even when you do that
//! > work, the tests you write test only the particular set of behaviors you
//! > were considering at the time you wrote them. Luckily, you can take
//! > advantage of a number of test generation techniques to develop better and
//! > more thorough tests. These generate input for you to use to check your
//! > application’s correctness. Many such tools exist, each with their own
//! > strengths and weaknesses, so here I’ll cover only the main strategies used
//! > by these tools: fuzzing and property testing.
//!
//! ## Fuzzing
//!
//! > Entire books have been written about fuzzing, but at a high level the idea
//! > is simple: generate random inputs to your program and see if it crashes.
//! > If the program crashes, that’s a bug. ... In practice, modern fuzzers use
//! > code coverage metrics to explore different paths in your code ...
//!
//! Listing 6-7: fuzzing a URL parser with `libfuzzer` (needs the `libfuzzer_sys`
//! and `url` crates, so it stays a text listing here)
//!
//! ```text
//! libfuzzer_sys::fuzz_target!(|data: &[u8]| {
//!   if let Ok(s) = std::str::from_utf8(data) {
//!       let _ = url::Url::parse(s);
//!   }
//! });
//! ```
//!
//! > Notice that the code here doesn’t check whether the parsing succeeds or
//! > fails—instead, it’s looking for cases where the parser panics or otherwise
//! > crashes due to internal invariants that are violated.
//!
//! > ... you can usually use a crate like `arbitrary` to turn the byte string
//! > that the fuzzer generates into a more complex Rust type. ... The crate
//! > defines an `Arbitrary` trait with a single method, `arbitrary`, that
//! > constructs the implementing type from a source of random bytes. Primitive
//! > types like `u32` or `bool` read the necessary number of bytes from that
//! > input to construct a valid instance of themselves, whereas more complex
//! > types like `HashMap` or `BTreeSet` produce one number from the input to
//! > dictate their length and then call `Arbitrary` that number of times on
//! > their inner types.
//!
//! ## Property-Based Testing
//!
//! > Sometimes you want to check not only that your program doesn’t crash but
//! > also that it does what it’s expected to do. ... This is where _property-based
//! > testing_ comes into play; you describe a number of properties your code
//! > should uphold, and then the property testing framework generates inputs
//! > and checks that those properties indeed hold.
//!
//! > A common way to use property-based testing is to first write a simple but
//! > naive version of the code you want to test that you are confident is
//! > correct. Then, for a given input, you give that input to both the code you
//! > want to test and the simplified but naive version. If the result or output
//! > of the two implementations is the same, your code is good—that is the
//! > correctness property you’re looking for ...
//!
//! ## Testing Sequences of Operations
//!
//! > Since fuzzers and property testers allow you to generate arbitrary Rust
//! > types, you aren’t limited to testing a single function call in your crate.
//! > For example, say you want to test that some type `Foo` behaves correctly
//! > if you perform a particular sequence of operations on it. You could
//! > define an `enum Operation` that lists operations, and make your test
//! > function take a `Vec<Operation>` . Then you could instantiate a `Foo` and
//! > perform each operation on that `Foo` , one after the other. Most testers
//! > have support for minimizing inputs, so they will even search for the
//! > smallest sequence of operations that still violates a property if a
//! > property-violating input is found!

use std::panic;

/// The `arbitrary` crate's trait, modeled: construct a value from raw bytes.
pub trait Arbitrary: Sized {
    /// Consumes the bytes needed to construct a value, or `None` if the input
    /// runs out.
    fn arbitrary(input: &mut &[u8]) -> Option<Self>;
}

impl Arbitrary for bool {
    fn arbitrary(input: &mut &[u8]) -> Option<Self> {
        let (first, rest) = input.split_first()?;
        *input = rest;
        Some(first & 1 == 1)
    }
}

impl Arbitrary for u32 {
    fn arbitrary(input: &mut &[u8]) -> Option<Self> {
        let bytes: [u8; 4] = input.get(..4)?.try_into().ok()?;
        *input = &input[4..];
        Some(u32::from_le_bytes(bytes))
    }
}

impl<T: Arbitrary> Arbitrary for Vec<T> {
    fn arbitrary(input: &mut &[u8]) -> Option<Self> {
        let (len, rest) = input.split_first()?;
        let len = usize::from(*len);
        *input = rest;
        let mut out = Vec::new();
        for _ in 0..len {
            out.push(T::arbitrary(input)?);
        }
        Some(out)
    }
}

/// Decodes a `bool`, a `u32`, and a length-prefixed `Vec<u32>` from one buffer.
pub fn arbitrary_turns_bytes_into_values() {
    let bytes = [
        1u8, // bool: low bit 1 => true
        42, 0, 0, 0, // u32: 42 in little-endian
        2, // Vec length
        1, 0, 0, 0, // first u32
        0, 0, 0, 0, // second u32
    ];
    let mut input: &[u8] = &bytes;
    assert_eq!(bool::arbitrary(&mut input), Some(true));
    assert_eq!(u32::arbitrary(&mut input), Some(42));
    assert_eq!(Vec::<u32>::arbitrary(&mut input), Some(vec![1, 0]));
    assert!(input.is_empty());
}

/// A deliberately fragile URL-shaped parser standing in for the `url` crate in
/// Listing 6-7. It panics on the tricky input a fuzzer would find.
pub fn fragile_parse_url(s: &str) -> bool {
    let after_scheme = s.strip_prefix("http://").unwrap_or(s);
    if after_scheme.starts_with('[') {
        panic!("index out of bounds while parsing {s}");
    }
    !after_scheme.is_empty()
}

/// One fuzz step: pass valid UTF-8 to `target` and report whether it panicked.
///
/// The target's return value is ignored — like Listing 6-7, the only question
/// is "did it crash?".
pub fn fuzz_step(data: &[u8], target: fn(&str) -> bool) -> bool {
    let Ok(s) = std::str::from_utf8(data) else {
        return false;
    };
    panic::catch_unwind(|| {
        let _ = target(s);
    })
    .is_err()
}

/// Insertion sort is the implementation under test.
pub fn insertion_sort(values: &[i32]) -> Vec<i32> {
    let mut out = Vec::with_capacity(values.len());
    for &value in values {
        let pos = out.partition_point(|&existing| existing <= value);
        out.insert(pos, value);
    }
    out
}

/// The property: the implementation agrees with the naive standard-library
/// oracle on every input.
pub fn sorting_agrees_with_the_oracle(input: &[i32]) -> bool {
    let mut oracle = input.to_vec();
    oracle.sort_unstable();
    insertion_sort(input) == oracle
}

/// Operations of the sequence test: the book's `enum Operation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    /// Add an item to the queue.
    Push(u8),
    /// Remove the oldest item.
    Pop,
}

/// The correct FIFO oracle, backed by the standard library's `VecDeque`.
pub fn apply_to_model(ops: &[Operation]) -> Vec<u8> {
    use std::collections::VecDeque;
    let mut queue = VecDeque::new();
    let mut popped = Vec::new();
    for &op in ops {
        match op {
            Operation::Push(value) => queue.push_back(value),
            Operation::Pop => popped.extend(queue.pop_front()),
        }
    }
    popped
}

/// A queue with a bug: it pops from the back (a stack) instead of the front.
pub struct BuggyQueue {
    items: Vec<u8>,
}

impl BuggyQueue {
    /// Creates an empty buggy queue.
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Appends an item.
    pub fn push(&mut self, value: u8) {
        self.items.push(value);
    }

    /// Pops the most recently pushed item instead of the oldest.
    pub fn pop(&mut self) -> Option<u8> {
        self.items.pop()
    }
}

impl Default for BuggyQueue {
    fn default() -> Self {
        Self::new()
    }
}

/// Runs `ops` against both the oracle and the buggy queue; returns `true` if
/// the outputs differ.
pub fn sequence_fails(ops: &[Operation]) -> bool {
    let expected = apply_to_model(ops);
    let mut queue = BuggyQueue::new();
    let mut actual = Vec::new();
    for &op in ops {
        match op {
            Operation::Push(value) => queue.push(value),
            Operation::Pop => actual.extend(queue.pop()),
        }
    }
    actual != expected
}

/// Shrinks a failing sequence to a minimal one, as a property tester's
/// minimizer does: try deleting each operation and keep the shorter sequence
/// whenever it still violates the property.
pub fn shrink(mut ops: Vec<Operation>) -> Vec<Operation> {
    let mut index = 0;
    while index < ops.len() {
        let mut candidate = ops.clone();
        candidate.remove(index);
        if sequence_fails(&candidate) {
            ops = candidate;
        } else {
            index += 1;
        }
    }
    ops
}

#[cfg(test)]
mod test {
    use super::*;

    /// A tiny deterministic PRNG standing in for a property tester's input
    /// generator, so the test is repeatable without a dependency.
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (self.0 >> 32) as u32
        }
    }

    #[test]
    fn arbitrary_turns_bytes_into_values_runs() {
        arbitrary_turns_bytes_into_values();
    }

    #[test]
    fn fuzzing_finds_the_panicking_input() {
        assert!(!fuzz_step(b"http://example.com", fragile_parse_url));
        assert!(fuzz_step(b"http://[:]", fragile_parse_url));
        // Invalid UTF-8 is skipped, exactly like Listing 6-7's `if let Ok(s)`.
        assert!(!fuzz_step(&[0xff, 0xfe], fragile_parse_url));
    }

    #[test]
    fn property_holds_over_generated_inputs() {
        let mut rng = Lcg(0x5eed);
        for _ in 0..256 {
            let len = (rng.next() % 16) as usize;
            let input: Vec<i32> = (0..len).map(|_| rng.next() as i32 % 21 - 10).collect();
            assert!(
                sorting_agrees_with_the_oracle(&input),
                "sorting disagreed on {input:?}"
            );
        }
        // Edge cases the generator is unlikely to produce.
        assert!(sorting_agrees_with_the_oracle(&[]));
        assert!(sorting_agrees_with_the_oracle(&[i32::MIN, i32::MAX, 0]));
    }

    #[test]
    fn operation_sequences_and_shrinking_find_the_lifo_pop() {
        let failing = vec![Operation::Push(1), Operation::Push(2), Operation::Pop];
        assert!(sequence_fails(&failing));
        assert_eq!(apply_to_model(&failing), vec![1]);

        let minimal = shrink(failing);
        assert_eq!(
            minimal,
            vec![Operation::Push(1), Operation::Push(2), Operation::Pop]
        );
    }
}
