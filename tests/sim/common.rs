//! Scaffolding shared by every SimWorld test module (#116).
//!
//! Only deterministic test helpers live here: no seeds, no topology and no
//! scenario logic, so each module still owns the cases it asserts.

use std::task::{Context, Poll, Waker};
use std::time::Duration;

use ao_network::{
    AdvProfile, LinkId, LinkRole, LinkTransport, Network, NetworkEvent, PeerKey, ScanProfile,
    Transport, TransportCaps, TransportEvent,
};

/// A polling context whose waker does nothing: the simulator schedules
/// every event itself, so no test needs a wake-up.
pub fn noop_cx() -> Context<'static> {
    Context::from_waker(Waker::noop())
}

/// Every event `transport` has ready now, in order.
pub fn drain<T: Transport>(transport: &mut T) -> Vec<TransportEvent> {
    let mut cx = noop_cx();
    let mut events = Vec::new();
    while let Poll::Ready(event) = transport.poll_event(&mut cx) {
        events.push(event);
    }
    events
}

/// Appends every event `net` has ready at `now` to `events`, in order.
pub fn drain_network<T: Transport>(
    net: &mut Network<T>,
    now: Duration,
    events: &mut Vec<NetworkEvent>,
) {
    let mut cx = noop_cx();
    while let Poll::Ready(event) = net.poll_event(&mut cx, now) {
        events.push(event);
    }
}

/// A transport decorator that records what crossed the seam without
/// changing it: every call and event is forwarded unchanged.
#[derive(Debug)]
pub struct Tap<T> {
    /// The wrapped transport.
    pub inner: T,
    /// Chunks written.
    pub writes: usize,
    /// Inbound connections offered (`Connected` as responder).
    pub inbound: usize,
    /// The beacon last advertised, if advertising.
    pub advert: Option<[u8; 16]>,
}

impl<T> Tap<T> {
    /// Wraps `inner` with every counter at zero.
    pub fn new(inner: T) -> Self {
        Self {
            inner,
            writes: 0,
            inbound: 0,
            advert: None,
        }
    }
}

impl<T: Transport> Transport for Tap<T> {
    fn caps(&self) -> TransportCaps {
        self.inner.caps()
    }

    fn link_transport(&self) -> LinkTransport {
        self.inner.link_transport()
    }

    fn start(&mut self) {
        self.inner.start();
    }

    fn stop(&mut self) {
        self.inner.stop();
    }

    fn set_advertising(&mut self, profile: Option<AdvProfile>) {
        self.advert = profile.map(|p| p.beacon);
        self.inner.set_advertising(profile);
    }

    fn set_scanning(&mut self, profile: Option<ScanProfile>) {
        self.inner.set_scanning(profile);
    }

    fn connect(&mut self, peer: PeerKey) -> LinkId {
        self.inner.connect(peer)
    }

    fn disconnect(&mut self, link: LinkId) {
        self.inner.disconnect(link);
    }

    fn write(&mut self, link: LinkId, chunk: Vec<u8>) {
        self.writes += 1;
        self.inner.write(link, chunk);
    }

    fn poll_event(&mut self, cx: &mut Context<'_>) -> Poll<TransportEvent> {
        let event = self.inner.poll_event(cx);
        if let Poll::Ready(TransportEvent::Connected {
            role: LinkRole::Responder,
            ..
        }) = &event
        {
            self.inbound += 1;
        }
        event
    }
}
