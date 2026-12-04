//! Every SimWorld test in one binary (#116).
//!
//! `transport` covers `SimTransport` through the public `Transport` API,
//! `l2cap` the NET-26 GATT/CoC measurement and `scenarios` the NET-20 seeded
//! topology suite. They were three binaries with their own copies of the
//! polling helpers and transport decorators; [`common`] now holds one copy.
//! Seeds, cases and assertions are unchanged. Run one module with
//! `cargo test --test sim <module>::`, for example `--test sim scenarios::`.
#![cfg(feature = "sim")]

mod common;
mod l2cap;
// Each scenario simulates minutes of up to 50 nodes, which under Miri takes
// hours; the code they drive is checked under Miri by the unit and
// integration tests.
#[cfg(not(miri))]
mod scenarios;
mod transport;
