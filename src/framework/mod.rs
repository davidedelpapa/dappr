//! The DOM helpers, and the `Component` trait every component implements.

/// DOM helpers: creating elements, adding styles, listening to events,
/// and tying subscriptions to an element's time on the page
pub mod dom;
/// The event a listener receives
pub mod event;
/// The useful traits (Component)
pub mod traits;
