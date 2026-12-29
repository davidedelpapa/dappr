//! The [`Component`](traits::Component) trait every component implements,
//! and the [`Event`](event::Event) a listener receives.

// DOM helpers: creating elements, adding styles, listening to events, and
// tying subscriptions to an element's time on the page. Public for Dappr's
// own tests, not part of the API.
#[doc(hidden)]
pub mod dom;
/// The event a listener receives
pub mod event;
pub(crate) mod timer;
/// The useful traits (Component)
pub mod traits;
