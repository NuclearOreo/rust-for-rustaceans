//! Listing 6-1: opting out of the standard test harness.
//!
//! `Cargo.toml` declares:
//!
//! ```toml
//! [[test]]
//! name = "harnessless"
//! path = "tests/harnessless.rs"
//! harness = false
//! ```
//!
//! Without the harness there is no generated `main` and no `#[test]` magic:
//! this file's `main` is the test runner, and it must report its own result.
//!
//! ```sh
//! cargo test --test harnessless
//! ```

fn main() {
    // The custom runner does the assertion and the reporting itself.
    let sum: u32 = (1..=4).sum();
    assert_eq!(sum, 10);
    println!("harnessless test passed: 1 + 2 + 3 + 4 = {sum}");
}
