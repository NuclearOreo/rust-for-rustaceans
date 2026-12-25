//! # Synchronous Interfaces
//!
//! > Synchronous interfaces allow your program (or rather, a single thread in
//! > your program) to execute only a single operation at a time; each operation
//! > has to wait for the previous synchronous operation to finish before it
//! > gets to run.
//!
//! > An interface that performs operations sequentially in this way is also
//! > often referred to as _blocking_, since the operation in the interface
//! > that has to wait for some external event to happen in order for it to
//! > make progress _blocks_ further execution until that event happens.

/// A synchronous operation that cannot return until its work is complete.
///
/// This models the blocking interface: `write` spins through all its waiting
/// steps before returning, so the caller cannot run anything else in between.
#[derive(Debug)]
pub struct BlockingWrite {
    label: &'static str,
    steps_remaining: usize,
}

impl BlockingWrite {
    /// Creates a write operation that needs `steps_remaining` units of waiting
    /// before it can finish.
    pub fn new(label: &'static str, steps_remaining: usize) -> Self {
        Self {
            label,
            steps_remaining,
        }
    }

    /// The blocking interface: it does not return until the operation has
    /// completed, leaving the caller no opportunity to do other work.
    pub fn write(&mut self) -> &'static str {
        while self.steps_remaining > 0 {
            self.steps_remaining -= 1;
        }
        self.label
    }
}

/// A synchronous interface runs one operation at a time and does not return
/// until that operation finishes.
///
/// The log shows that "next operation" cannot run until `write` has finished
/// its waiting and returned.
pub fn synchronous_interface_blocks_until_the_operation_completes() {
    let mut log = Vec::new();
    let mut disk = BlockingWrite::new("disk write", 3);

    log.push("start write");
    let finished = disk.write(); // blocks until all three waiting steps are done
    log.push(finished);
    log.push("next operation");

    assert_eq!(log, ["start write", "disk write", "next operation"]);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn synchronous_interface_blocks_until_the_operation_completes_runs() {
        synchronous_interface_blocks_until_the_operation_completes();
    }

}
