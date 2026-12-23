//! # `#[cfg(test)]`
//!
//! > When Rust builds code for testing, it sets the compiler configuration flag
//! > `test`, which you can then use with conditional compilation to have code
//! > that is compiled out unless it is specifically being tested. ...
//!
//! > Mocking in Rust generally happens through generics—as long as your
//! > program, data structure, framework, or tool is generic over anything you
//! > might want to mock (or takes a trait object), you can use a mocking
//! > library to generate conforming types that will instantiate those generic
//! > parameters. ...
//!
//! > The solution is to use `#[cfg(test)]`. We can add a method to `RawTable`
//! > that allows access to `buckets` only while testing, as shown in Listing
//! > 6-3, and thereby avoid adding footguns for the rest of the code.
//!
//! > The second benefit of having code that exists only during testing is that
//! > you can augment the program to perform additional runtime bookkeeping
//! > that can then be inspected by tests. ...
//!
//! > Keep in mind that `test` is set only for the crate that is being compiled
//! > as a test. For unit tests, this is the crate being tested, as you would
//! > expect. For integration tests, however, it is the integration test binary
//! > being compiled as a test—the crate you are testing is just compiled as a
//! > library and so will not have `test` set.

use std::io::{self, Write};

/// A source of bytes the client is generic over, so a test can substitute a
/// mock (the book's "network" example).
pub trait ByteSource {
    /// Emits the next chunk, or `None` when the source is exhausted.
    fn next_chunk(&mut self) -> Option<Vec<u8>>;
}

/// Reads every chunk a [`ByteSource`] emits.
///
/// The client is generic over the source rather than hard-coding a real one,
/// which is how mocking through generics works: the test instantiates the
/// generic function with a mock source.
pub fn drain(source: &mut impl ByteSource) -> Vec<u8> {
    let mut out = Vec::new();
    while let Some(chunk) = source.next_chunk() {
        out.extend_from_slice(&chunk);
    }
    out
}

// Listing 6-2's RawTable: `buckets` is private to the `raw` module, so the
// enclosing `HashMap`-style type cannot reach it directly.
pub mod raw {
    /// One bucket in a [`RawTable`].
    #[derive(Debug)]
    pub struct Bucket {
        full: bool,
    }

    impl Bucket {
        /// Is this bucket occupied?
        pub fn is_full(&self) -> bool {
            self.full
        }
    }

    /// The low-level table. Its `buckets` field is private to this module.
    ///
    /// Listing 6-2 shows a unit test trying to read the private `buckets`
    /// field from another module. From outside this crate that is rejected;
    /// the same field privacy is what blocks the `HashMap` wrapper below.
    ///
    /// ```compile_fail,E0616
    /// use rust_for_rustaceans::testing::rust_testing_mechanisms::cfg_test::raw::RawTable;
    /// let table = RawTable::with_capacity(1);
    /// let _ = table.buckets;
    /// ```
    #[derive(Debug, Default)]
    pub struct RawTable {
        buckets: Vec<Bucket>,
    }

    impl RawTable {
        /// Creates a table with `capacity` empty buckets.
        pub fn with_capacity(capacity: usize) -> Self {
            Self {
                buckets: (0..capacity).map(|_| Bucket { full: false }).collect(),
            }
        }

        /// Marks the next empty bucket full.
        pub fn insert(&mut self) {
            for bucket in &mut self.buckets {
                if !bucket.full {
                    bucket.full = true;
                    return;
                }
            }
            self.buckets.push(Bucket { full: true });
        }

        /// Listing 6-3: make internal state visible only while testing.
        ///
        /// > We can add a method to `RawTable` that allows access to `buckets`
        /// > only while testing ... and thereby avoid adding footguns for the
        /// > rest of the code.
        #[cfg(test)]
        pub(crate) fn buckets(&self) -> &[Bucket] {
            &self.buckets
        }
    }
}

/// The `HashMap`-style wrapper around [`raw::RawTable`].
///
/// `table` is private to this module, so the unit test can reach it (tests in
/// the same module can see private fields), while `RawTable::buckets` is only
/// reachable through the `#[cfg(test)]`-gated `buckets()` accessor.
#[derive(Debug, Default)]
pub struct SimpleHashMap {
    table: raw::RawTable,
}

impl SimpleHashMap {
    /// Creates a map with room for four buckets.
    pub fn new() -> Self {
        Self {
            table: raw::RawTable::with_capacity(4),
        }
    }

    /// Inserts a key (the key itself is irrelevant to the bucket count).
    pub fn insert(&mut self, key: u32) {
        let _ = key;
        self.table.insert();
    }
}

/// Listing 6-4: a tiny buffered writer with test-only bookkeeping.
///
/// The `write_through` counter is compiled only under `#[cfg(test)]`, so
/// production builds carry no memory or performance cost for it.
pub struct BufWriter<W: Write> {
    inner: W,
    buffer: Vec<u8>,
    #[cfg(test)]
    write_through: usize,
}

const BUF_CAPACITY: usize = 4;

impl<W: Write> BufWriter<W> {
    /// Wraps `inner` in a four-byte buffer.
    pub fn new(inner: W) -> Self {
        Self {
            inner,
            buffer: Vec::with_capacity(BUF_CAPACITY),
            #[cfg(test)]
            write_through: 0,
        }
    }

    /// Returns how many times this writer has written through to `inner`.
    ///
    /// This method exists only in test builds, just like the field it reads.
    #[cfg(test)]
    pub fn write_through_count(&self) -> usize {
        self.write_through
    }

    /// Flushes the buffer and returns the wrapped writer.
    ///
    /// # Errors
    ///
    /// Returns any error produced by flushing to the inner writer.
    pub fn into_inner(mut self) -> io::Result<W> {
        self.flush()?;
        Ok(self.inner)
    }
}

impl<W: Write> Write for BufWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.buffer.len() + buf.len() > self.buffer.capacity() {
            self.flush()?;
        }
        self.buffer.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if !self.buffer.is_empty() {
            #[cfg(test)]
            {
                self.write_through += 1;
            }
            self.inner.write_all(&self.buffer)?;
            self.buffer.clear();
        }
        self.inner.flush()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    /// A mock source that emits a fixed script and counts how often it was
    /// asked — the kind of control a real network client would not give a test.
    struct MockSource {
        chunks: Vec<Vec<u8>>,
        calls: usize,
    }

    impl ByteSource for MockSource {
        fn next_chunk(&mut self) -> Option<Vec<u8>> {
            self.calls += 1;
            if self.chunks.is_empty() {
                None
            } else {
                Some(self.chunks.remove(0))
            }
        }
    }

    #[test]
    fn mocking_through_generics_controls_the_source() {
        let mut mock = MockSource {
            chunks: vec![b"hello ".to_vec(), b"world".to_vec()],
            calls: 0,
        };
        assert_eq!(drain(&mut mock), b"hello world");
        // Two chunks plus the final probe that returned None.
        assert_eq!(mock.calls, 3);
    }

    #[test]
    fn test_only_api_sees_one_full_bucket() {
        let mut map = SimpleHashMap::new();
        map.insert(42);
        let full = map
            .table
            .buckets()
            .iter()
            .filter(|bucket| bucket.is_full())
            .count();
        assert_eq!(full, 1);
    }

    /// A mock inner writer that records how many write calls reached it.
    struct CountingSink {
        writes: usize,
        bytes: Vec<u8>,
    }

    impl Write for CountingSink {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.writes += 1;
            self.bytes.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn test_only_bookkeeping_counts_write_throughs() {
        let mut writer = BufWriter::new(CountingSink {
            writes: 0,
            bytes: Vec::new(),
        });

        writer.write_all(b"abc").unwrap();
        assert_eq!(writer.write_through_count(), 0);

        // `abcde` exceeds the four-byte buffer, forcing one write-through.
        writer.write_all(b"de").unwrap();
        assert_eq!(writer.write_through_count(), 1);

        writer.flush().unwrap();
        assert_eq!(writer.write_through_count(), 2);

        let sink = writer.into_inner().unwrap();
        assert_eq!(sink.bytes, b"abcde");
        assert_eq!(sink.writes, 2);
    }
}
