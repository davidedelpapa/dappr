//! Signals, dispatchers and subscriptions: how values change and who is
//! told.

/// The Dispatcher struct is used to dispatch events to the components.
pub mod dispatcher;

/// The Signal struct is used to send signals (reactive values) to the components.
pub mod signals;

pub mod subscription;

mod into_signal;
pub use into_signal::IntoSignal;
