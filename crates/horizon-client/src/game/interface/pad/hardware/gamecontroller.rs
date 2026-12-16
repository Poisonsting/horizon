//! A fallback for macOS: when gilrs lists a pad but sends no events for it, Apple's
//! GameController framework still reports that pad's buttons, sticks and triggers. Some
//! Bluetooth gamepads (a Switch-mode pad in particular) arrive through an HID path gilrs'
//! macOS IOHID reader never sees, while GameController reads the same pad fine. So when a
//! connected pad has been silent, this adopts the first attached controller and polls it
//! once per frame; its input plays exactly like gilrs' own.
//!
//! The GameController read itself (the poll, the mapping to a [`PadState`] and its tests)
//! lives in `horizon-gamecontroller`, because this crate forbids unsafe code and every
//! GameController call is unsafe. What stays here is the policy: how long a pad may stay
//! silent, and the re-exports the hardware backend wires against.
use std::time::Duration;

pub(super) use horizon_gamecontroller::{log_adopted, poll, read_state};

/// How long a connected pad may stay silent before its GameController twin takes over.
pub(super) const SILENCE: Duration = Duration::from_secs(2);
