//! # async/await
//!
//! > Rust 1.39 gave us the `async` keyword and the closely related `await`
//! > postfix operator ... Together, they provide a much more convenient
//! > mechanism for writing asynchronous state machines ...
//!
//! > If you don’t have much experience with `async` and `await`, the difference
//! > between Listing 8-4 and Listing 8-5 might give you an idea of why the Rust
//! > community was so excited to see them land.
//!
//! > One subtle but important difference between the manual `forward`
//! > implementation and the `async` / `await` version is that the latter can
//! > hold references across yield points.
//!
//! The `async`/`await` demos use the real [`std::future::Future`] trait,
//! polled with a no-op waker. The manual state machine uses the simplified
//! `Future` trait from [`standardized_polling`](crate::asynchronous_programming::whats_the_deal_with_asynchrony::standardized_polling).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::Future as StdFuture;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use crate::asynchronous_programming::whats_the_deal_with_asynchrony::standardized_polling::Future as SimpleFuture;

/// Drives a real standard-library future to completion with a no-op waker,
/// returning its output and the number of polls it took.
pub fn drive<F: StdFuture>(future: F) -> (F::Output, usize) {
    let mut future = Box::pin(future);
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return (output, polls);
        }
    }
}

/// Drives one of the simplified futures from the first section to completion.
fn drive_simple<F: SimpleFuture>(future: &mut F) -> (F::Output, usize) {
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(output) = future.poll() {
            return (output, polls);
        }
    }
}

/// A standard-library future that returns [`Poll::Pending`] `polls_remaining`
/// times before resolving to `()`.
///
/// It is `Unpin` (it contains only a `usize`), so `Pin::get_mut` is available
/// without unsafe code.
#[derive(Debug)]
pub struct Delay {
    polls_remaining: usize,
}

impl Delay {
    /// Creates a future that is pending for `polls_remaining` polls.
    pub fn new(polls_remaining: usize) -> Self {
        Self { polls_remaining }
    }
}

impl StdFuture for Delay {
    type Output = ();

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        let this = self.get_mut();
        if this.polls_remaining == 0 {
            Poll::Ready(())
        } else {
            this.polls_remaining -= 1;
            Poll::Pending
        }
    }
}

/// The shared sent-message log behind [`Sender`] and [`AsyncSender`].
pub struct SentLog<T> {
    entries: Rc<RefCell<Vec<T>>>,
}

impl<T> SentLog<T> {
    /// Returns a snapshot of the messages sent so far.
    pub fn snapshot(&self) -> Vec<T>
    where
        T: Clone,
    {
        self.entries.borrow().clone()
    }
}

/// The receiver used by the `async`/`await` forwarding future of Listings
/// 8-3/8-5.
///
/// `next` takes `&self` (using interior mutability after the await), so the
/// book's `rx.next().await` works without declaring `mut rx`.
pub struct AsyncReceiver<T> {
    items: RefCell<VecDeque<T>>,
    polls_per_item: usize,
}

impl<T> AsyncReceiver<T> {
    /// Creates a receiver over `items` whose `next` is pending for
    /// `polls_per_item` polls before producing each item.
    pub fn new(items: impl IntoIterator<Item = T>, polls_per_item: usize) -> Self {
        Self {
            items: RefCell::new(items.into_iter().collect()),
            polls_per_item,
        }
    }

    /// Asynchronously receives the next item, or `None` when the input ends.
    pub async fn next(&self) -> Option<T> {
        Delay::new(self.polls_per_item).await;
        self.items.borrow_mut().pop_front()
    }
}

/// The sender used by the `async`/`await` forwarding future of Listings
/// 8-3/8-5.
pub struct AsyncSender<T> {
    entries: Rc<RefCell<Vec<T>>>,
    polls_per_send: usize,
}

impl<T> AsyncSender<T> {
    /// Creates a sender that is pending for `polls_per_send` polls before each
    /// message is recorded, plus a log handle for inspecting what it sent.
    pub fn new(polls_per_send: usize) -> (Self, SentLog<T>) {
        let entries = Rc::new(RefCell::new(Vec::new()));
        (
            Self {
                entries: Rc::clone(&entries),
                polls_per_send,
            },
            SentLog { entries },
        )
    }

    /// Asynchronously sends `item`.
    pub async fn send(&self, item: T) {
        Delay::new(self.polls_per_send).await;
        self.entries.borrow_mut().push(item);
    }
}

/// Listings 8-3 and 8-5: implement channel forwarding with `async` and `await`.
///
/// This looks almost like synchronous code; every `await` is a place where the
/// forwarder may return `Pending` and resume later.
pub async fn forward<T>(rx: AsyncReceiver<T>, tx: AsyncSender<T>) {
    while let Some(t) = rx.next().await {
        tx.send(t).await;
    }
}

/// Listings 8-3 and 8-5 in action: the async forwarder moves every message
/// from input to output across multiple `Pending` polls.
pub fn listing_8_3_and_8_5_async_forward_is_ergonomic() {
    let (tx, sent) = AsyncSender::new(1);
    let rx = AsyncReceiver::new([10_u32, 20, 30], 1);

    let ((), polls) = drive(forward(rx, tx));

    assert_eq!(sent.snapshot(), [10, 20, 30]);
    // Each receive and send awaited a future that returned Pending at least
    // once, so the async function had to suspend and be polled many times.
    assert!(
        polls > 6,
        "expected multiple Pending awaits, polled {polls} times"
    );
}

/// The receiver model behind Listing 8-4's hand-written state machine.
#[derive(Debug)]
pub struct Receiver<T> {
    items: VecDeque<T>,
    polls_per_item: usize,
}

impl<T> Receiver<T> {
    /// Creates a receiver over `items` that is pending for `polls_per_item`
    /// polls per receive.
    pub fn new(items: impl IntoIterator<Item = T>, polls_per_item: usize) -> Self {
        Self {
            items: items.into_iter().collect(),
            polls_per_item,
        }
    }

    /// Starts a receive operation that takes ownership of this receiver.
    pub fn receive(self) -> ReceiveFuture<T> {
        let polls_remaining = self.polls_per_item;
        ReceiveFuture {
            receiver: Some(self),
            polls_remaining,
        }
    }
}

/// The future returned by [`Receiver::receive`].
///
/// It owns the receiver and, when it resolves, hands `(receiver, item)` back to
/// the state machine so the receiver can be moved into the next state.
#[derive(Debug)]
pub struct ReceiveFuture<T> {
    receiver: Option<Receiver<T>>,
    polls_remaining: usize,
}

impl<T> SimpleFuture for ReceiveFuture<T> {
    type Output = (Receiver<T>, Option<T>);

    fn poll(&mut self) -> Poll<Self::Output> {
        if self.polls_remaining > 0 {
            self.polls_remaining -= 1;
            return Poll::Pending;
        }
        let mut receiver = self.receiver.take().expect("polled after Ready");
        let item = receiver.items.pop_front();
        Poll::Ready((receiver, item))
    }
}

/// The sender model behind Listing 8-4's hand-written state machine.
#[derive(Debug)]
pub struct Sender<T> {
    entries: Rc<RefCell<Vec<T>>>,
    polls_per_send: usize,
}

impl<T> Sender<T> {
    /// Creates a sender that is pending for `polls_per_send` polls per send,
    /// plus a log handle for inspecting the messages it sent.
    pub fn new(polls_per_send: usize) -> (Self, SentLog<T>) {
        let entries = Rc::new(RefCell::new(Vec::new()));
        (
            Self {
                entries: Rc::clone(&entries),
                polls_per_send,
            },
            SentLog { entries },
        )
    }

    /// Starts a send operation that takes ownership of this sender.
    pub fn send(self, item: T) -> SendFuture<T> {
        let polls_remaining = self.polls_per_send;
        SendFuture {
            sender: Some(self),
            item: Some(item),
            polls_remaining,
        }
    }
}

/// The future returned by [`Sender::send`].
#[derive(Debug)]
pub struct SendFuture<T> {
    sender: Option<Sender<T>>,
    item: Option<T>,
    polls_remaining: usize,
}

impl<T> SimpleFuture for SendFuture<T> {
    type Output = Sender<T>;

    fn poll(&mut self) -> Poll<Self::Output> {
        if self.polls_remaining > 0 {
            self.polls_remaining -= 1;
            return Poll::Pending;
        }
        let sender = self.sender.take().expect("polled after Ready");
        let item = self.item.take().expect("polled after Ready");
        sender.entries.borrow_mut().push(item);
        Poll::Ready(sender)
    }
}

/// Listing 8-4: a manually implemented channel-forwarding future.
///
/// The enum records which operation is in flight. The `Option`s around the
/// other half of the channel exist because `self` is behind `&mut self`: to
/// build the next variant we must move the stored receiver/sender out with
/// `Option::take`, even though the variant is about to be overwritten anyway.
///
/// After switching variants, `poll` recursively polls `self` so that the new
/// state gets a chance to make immediate progress. The book notes this is an
/// optimization in the simplified model but necessary for correctness with the
/// real `Future` trait.
pub enum Forward<T> {
    /// Waiting on the next item from a receive operation, holding the sender
    /// needed for the next state.
    WaitingForReceive(ReceiveFuture<T>, Option<Sender<T>>),
    /// Waiting for a send to complete, holding the receiver needed to receive
    /// the next item.
    WaitingForSend(SendFuture<T>, Option<Receiver<T>>),
}

impl<T> Forward<T> {
    /// Creates the forwarding state machine in its first state.
    pub fn new(rx: Receiver<T>, tx: Sender<T>) -> Self {
        Self::WaitingForReceive(rx.receive(), Some(tx))
    }
}

impl<T> SimpleFuture for Forward<T> {
    type Output = ();

    fn poll(&mut self) -> Poll<()> {
        match self {
            Forward::WaitingForReceive(recv, tx) => {
                if let Poll::Ready((rx, v)) = recv.poll() {
                    if let Some(v) = v {
                        let tx = tx.take().expect("sender already taken");
                        *self = Forward::WaitingForSend(tx.send(v), Some(rx));
                        // Try to make progress on sending immediately.
                        self.poll()
                    } else {
                        // No more items.
                        Poll::Ready(())
                    }
                } else {
                    Poll::Pending
                }
            }
            Forward::WaitingForSend(send, rx) => {
                if let Poll::Ready(tx) = send.poll() {
                    let rx = rx.take().expect("receiver already taken");
                    *self = Forward::WaitingForReceive(rx.receive(), Some(tx));
                    // Try to make progress on receiving immediately.
                    self.poll()
                } else {
                    Poll::Pending
                }
            }
        }
    }
}

/// Listing 8-4 in action: the hand-written state machine forwards the same
/// messages as the `async`/`await` version, suspending across `Pending` polls.
///
/// Unlike the `async` version, the methods `receive` and `send` take ownership
/// of the receiver and sender; a future borrowing `&mut self` could not be
/// stored inside the enum alongside that same `self`.
pub fn listing_8_4_manual_forward_state_machine() {
    let (tx, sent) = Sender::new(1);
    let rx = Receiver::new([10_u32, 20, 30], 1);
    let mut forwarder = Forward::new(rx, tx);

    let ((), polls) = drive_simple(&mut forwarder);

    assert_eq!(sent.snapshot(), [10, 20, 30]);
    assert!(
        polls > 6,
        "expected multiple Pending polls, polled {polls} times"
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn listing_8_3_and_8_5_async_forward_is_ergonomic_runs() {
        listing_8_3_and_8_5_async_forward_is_ergonomic();
    }

    #[test]
    fn listing_8_4_manual_forward_state_machine_runs() {
        listing_8_4_manual_forward_state_machine();
    }
}
