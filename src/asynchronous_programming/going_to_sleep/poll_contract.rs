//! # Fulfilling the Poll Contract
//!
//! > The idea is fairly simple: if `Future::poll` returns `Poll::Pending`, it
//! > is the future’s responsibility to ensure that _something_ calls `wake` on
//! > the provided `Waker` when the future is next able to make progress. Most
//! > futures uphold this property by returning `Poll::Pending` only if some
//! > other future also returned `Poll::Pending`; in this way, it trivially
//! > fulfills the contract of `poll` since the inner future must follow that
//! > same contract. But there can’t be turtles all the way down.
//!
//! > At some point, you reach a future that does not poll other futures but
//! > instead does something like write to a network socket or attempt to
//! > receive on a channel. These are commonly referred to as _leaf futures_
//! > since they have no children.
//!
//! > Leaf futures typically come in one of two shapes: those that wait for
//! > events that originate within the same process (like a channel receiver),
//! > and those that wait for events external to the process (like a TCP packet
//! > read).
//!
//! > Those that wait for internal events all tend to follow the same pattern:
//! > store the `Waker` where the code that will wake you up can find it, and
//! > have that code call `wake` on the `Waker` when it generates the relevant
//! > event.
//!
//! > When the executor can no longer make progress, it gathers all of the
//! > event sources the various pending leaf futures are waiting for and does a
//! > big blocking call to the operating system ... When that call returns, the
//! > executor calls `wake` on all the wakers associated with event sources that
//! > the operating system reported events for, and thus the poll contract is
//! > fulfilled.
//!
//! > A _reactor_ is the part of an executor that leaf futures register event
//! > sources with and that the executor waits on when it has no more useful
//! > work to do.
//!
//! The channel and reactor here are deterministic models: no OS calls happen,
//! but the wakes flow through the same contract. [`Passthrough`] shows the
//! “inner future owes the wake” half of the contract.

use std::collections::VecDeque;
use std::future::Future as StdFuture;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use super::waking_up::{WakeCounter, poll_with};

/// The shared queue behind [`channel`]'s [`Sender`] and [`Receiver`].
struct ChannelState<T> {
    items: VecDeque<T>,
    waker: Option<Waker>,
}

/// The sending half of the modeled in-memory channel.
pub struct Sender<T> {
    state: Arc<Mutex<ChannelState<T>>>,
}

impl<T> Sender<T> {
    /// Sends `item`; if a receiver left a waker, wakes it.
    pub fn send(&self, item: T) {
        let waker = {
            let mut state = self.state.lock().expect("channel lock poisoned");
            state.items.push_back(item);
            state.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

/// The receiving half of the modeled in-memory channel.
pub struct Receiver<T> {
    state: Arc<Mutex<ChannelState<T>>>,
}

impl<T> Receiver<T> {
    /// Starts a leaf receive future for the next item.
    pub fn recv(&self) -> RecvFuture<T> {
        RecvFuture {
            state: Arc::clone(&self.state),
        }
    }
}

/// The leaf future returned by [`Receiver::recv`].
///
/// When the queue is empty it stores the waker in the channel state and
/// returns `Pending`; [`Sender::send`] later takes that waker and calls `wake`.
pub struct RecvFuture<T> {
    state: Arc<Mutex<ChannelState<T>>>,
}

impl<T> StdFuture for RecvFuture<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        let mut state = self.state.lock().expect("channel lock poisoned");
        if let Some(item) = state.items.pop_front() {
            Poll::Ready(item)
        } else {
            state.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

/// Creates an in-memory channel model.
pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let state = Arc::new(Mutex::new(ChannelState {
        items: VecDeque::new(),
        waker: None,
    }));
    (
        Sender {
            state: Arc::clone(&state),
        },
        Receiver { state },
    )
}

/// A deterministic model of an executor reactor for external events.
///
/// Leaf futures register `(source, waker)` pairs. An external event source
/// becomes ready (`mark_event_ready`), and the executor's blocking wait
/// (`wake_ready`) wakes the waiters for the ready sources. The leaf future
/// observes and consumes the readiness in its next `poll`.
#[derive(Debug, Clone)]
pub struct Reactor {
    state: Arc<Mutex<ReactorState>>,
}

#[derive(Debug)]
struct ReactorState {
    ready_sources: Vec<usize>,
    waiters: Vec<(usize, Waker)>,
}

impl Default for Reactor {
    fn default() -> Self {
        Self::new()
    }
}

impl Reactor {
    /// Creates an empty reactor model.
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(ReactorState {
                ready_sources: Vec::new(),
                waiters: Vec::new(),
            })),
        }
    }

    /// Registers `waker` to be woken when `source` has an event.
    pub fn register(&self, source: usize, waker: Waker) {
        let mut state = self.state.lock().expect("reactor lock poisoned");
        if let Some((_, existing)) = state.waiters.iter_mut().find(|(id, _)| *id == source) {
            *existing = waker;
        } else {
            state.waiters.push((source, waker));
        }
    }

    /// Models the OS reporting that `source` has an event available.
    pub fn mark_event_ready(&self, source: usize) {
        self.state
            .lock()
            .expect("reactor lock poisoned")
            .ready_sources
            .push(source);
    }

    /// Models the executor's blocking wait returning: wakes the wakers for all
    /// currently ready event sources and returns the sources that were ready.
    ///
    /// Readiness stays recorded until the corresponding leaf future consumes
    /// it with `take_ready`.
    pub fn wake_ready(&self) -> Vec<usize> {
        let (sources, wakers) = {
            let mut state = self.state.lock().expect("reactor lock poisoned");
            let sources = state.ready_sources.clone();
            let mut wakers = Vec::new();
            for source in &sources {
                if let Some(pos) = state.waiters.iter().position(|(id, _)| id == source) {
                    let (_, waker) = state.waiters.remove(pos);
                    wakers.push(waker);
                }
            }
            (sources, wakers)
        };
        for waker in wakers {
            waker.wake();
        }
        sources
    }

    fn take_ready(&self, source: usize) -> bool {
        let mut state = self.state.lock().expect("reactor lock poisoned");
        if let Some(pos) = state.ready_sources.iter().position(|id| *id == source) {
            state.ready_sources.remove(pos);
            true
        } else {
            false
        }
    }
}

/// A leaf future that waits for an external event source registered with a
/// [`Reactor`].
pub struct ExternalRead {
    source: usize,
    reactor: Reactor,
    output: &'static str,
}

impl ExternalRead {
    /// Creates a future for `source`, resolving to `output` when the reactor
    /// reports that source ready.
    pub fn new(source: usize, reactor: Reactor, output: &'static str) -> Self {
        Self {
            source,
            reactor,
            output,
        }
    }
}

impl StdFuture for ExternalRead {
    type Output = &'static str;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<&'static str> {
        if self.reactor.take_ready(self.source) {
            Poll::Ready(self.output)
        } else {
            self.reactor.register(self.source, cx.waker().clone());
            Poll::Pending
        }
    }
}

/// A wrapper future that delegates `poll` to its inner future.
///
/// It stores no waker of its own: if the inner future returns `Pending`, the
/// inner future is responsible for waking the `Context`'s waker, which upholds
/// the contract for the wrapper too.
pub struct Passthrough<F> {
    inner: F,
}

impl<F> Passthrough<F> {
    /// Wraps `inner`.
    pub fn new(inner: F) -> Self {
        Self { inner }
    }
}

impl<F: StdFuture + Unpin> StdFuture for Passthrough<F> {
    type Output = F::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        let this = self.get_mut();
        Pin::new(&mut this.inner).poll(cx)
    }
}

/// An internal-event leaf future stores its waker in the channel, returns
/// `Pending`, and the sender calls `wake` when a message arrives.
pub fn internal_channel_leaf_stores_its_waker_and_sender_wakes_it() {
    let (tx, rx) = channel::<u32>();
    let counter = WakeCounter::new();
    let waker = counter.waker();
    let mut recv = rx.recv();

    assert_eq!(poll_with(&mut recv, &waker), Poll::Pending);
    assert_eq!(counter.wakes(), 0);

    // Sending injects the item and wakes the waker left by the receiver.
    tx.send(42);
    assert_eq!(counter.wakes(), 1);
    assert_eq!(poll_with(&mut recv, &waker), Poll::Ready(42));
}

/// A nested future can simply pass `Context` through; the leaf is the one that
/// stores the waker, so the wrapper inherits the poll contract.
pub fn passthrough_future_inherits_the_poll_contract() {
    let (tx, rx) = channel::<u32>();
    let counter = WakeCounter::new();
    let waker = counter.waker();
    let mut mapped = Passthrough::new(rx.recv());

    assert_eq!(poll_with(&mut mapped, &waker), Poll::Pending);
    assert_eq!(counter.wakes(), 0);

    tx.send(7);
    assert_eq!(counter.wakes(), 1);
    assert_eq!(poll_with(&mut mapped, &waker), Poll::Ready(7));
}

/// An external-event leaf future registers its event source and waker with the
/// reactor; only the executor's reactor wake step calls `wake`.
pub fn external_leaf_registers_with_reactor_and_reactor_wakes_it() {
    let reactor = Reactor::new();
    let counter = WakeCounter::new();
    let waker = counter.waker();
    let mut read = ExternalRead::new(7, reactor.clone(), "packet arrived");

    assert_eq!(poll_with(&mut read, &waker), Poll::Pending);
    assert_eq!(counter.wakes(), 0);

    // The OS-level event arrives, but the future has not been woken yet.
    reactor.mark_event_ready(7);
    assert_eq!(counter.wakes(), 0);

    // The executor's blocking wait returns and wakes wakers for ready sources.
    assert_eq!(reactor.wake_ready(), [7]);
    assert_eq!(counter.wakes(), 1);

    assert_eq!(poll_with(&mut read, &waker), Poll::Ready("packet arrived"));
}

/// The reactor wakes only the wakers registered for event sources that the
/// operating system reported as ready.
pub fn reactor_wakes_only_ready_sources() {
    let reactor = Reactor::new();

    let counter_7 = WakeCounter::new();
    let counter_8 = WakeCounter::new();
    let mut read_7 = ExternalRead::new(7, reactor.clone(), "seven");
    let mut read_8 = ExternalRead::new(8, reactor.clone(), "eight");

    assert_eq!(poll_with(&mut read_7, &counter_7.waker()), Poll::Pending);
    assert_eq!(poll_with(&mut read_8, &counter_8.waker()), Poll::Pending);

    reactor.mark_event_ready(7);
    assert_eq!(reactor.wake_ready(), [7]);

    assert_eq!(counter_7.wakes(), 1);
    assert_eq!(counter_8.wakes(), 0);

    assert_eq!(
        poll_with(&mut read_7, &counter_7.waker()),
        Poll::Ready("seven")
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn internal_channel_leaf_stores_its_waker_and_sender_wakes_it_runs() {
        internal_channel_leaf_stores_its_waker_and_sender_wakes_it();
    }

    #[test]
    fn passthrough_future_inherits_the_poll_contract_runs() {
        passthrough_future_inherits_the_poll_contract();
    }

    #[test]
    fn external_leaf_registers_with_reactor_and_reactor_wakes_it_runs() {
        external_leaf_registers_with_reactor_and_reactor_wakes_it();
    }

    #[test]
    fn reactor_wakes_only_ready_sources_runs() {
        reactor_wakes_only_ready_sources();
    }
}
