// Copyright (c) Amesio <support@amesio.com>

//! Amesio Rust SDK.
//!
//! The crate root is the latest API version, the same as `amesio_sdk::v1`
//! today: `amesio_sdk::Client` is `amesio_sdk::v1::Client`. Use
//! `amesio_sdk::v1` to stay on that version when a later one ships.

pub mod v1;

pub use crate::v1::*;
