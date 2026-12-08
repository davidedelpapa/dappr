//! Notices: a coloured box with an icon that tells the user something went
//! wrong, needs care, is worth knowing, or went well.
//!
//! | Method | Use it for |
//! |---|---|
//! | [`error`](Dapp::error) | something failed: the data did not load, an input cannot be used |
//! | [`warning`](Dapp::warning) | the result may not be what the user expects |
//! | [`info`](Dapp::info) | a note on how to read the page |
//! | [`success`](Dapp::success) | an action worked |
//!
//! Each takes fixed text or a Signal to follow, and returns a
//! [`Notice`], which [`visible`](crate::framework::traits::Component::visible)
//! shows only while a condition holds. An app whose
//! [`#[dappr::main]`](crate::main) function returns `Err` gets an error
//! notice with the error's message.
//!
//! Notices have no macros: `error!` and `info!` are the logging crates'
//! names. In a callback, call the method on the container to write to.
use crate::app::Dapp;
use crate::communication::IntoSignal;
use crate::components::notice::{Notice, NoticeKind};
use crate::framework::traits::Component;

/// Notices
impl Dapp {
    fn add_notice(&self, kind: NoticeKind, text: impl IntoSignal<String>) -> Notice {
        let notice = Notice::new(kind, text);
        self.append(notice.get_element());
        notice
    }

    /// A red notice: something failed. Screen readers announce it at once.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// match DTable::from_csv("region,units\nNorth,3") {
    ///     Ok(orders) => {
    ///         dapp.table(orders);
    ///     }
    ///     Err(error) => {
    ///         dapp.error(format!("Could not read the orders: {error}"));
    ///     }
    /// }
    /// ```
    pub fn error(&self, text: impl IntoSignal<String>) -> Notice {
        self.add_notice(NoticeKind::Error, text)
    }

    /// An amber notice: the result may not be what the user expects.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let units = dapp.slider("At least this many units", 1.0, 20.0, 1.0).value();
    /// dapp.warning("No order has that many units: lower the minimum.")
    ///     .visible(units.map(|u| *u > 12.0));
    /// ```
    pub fn warning(&self, text: impl IntoSignal<String>) -> Notice {
        self.add_notice(NoticeKind::Warning, text)
    }

    /// A blue notice: a note on how to read the page.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.info("Figures are in euros, before tax.");
    /// ```
    pub fn info(&self, text: impl IntoSignal<String>) -> Notice {
        self.add_notice(NoticeKind::Info, text)
    }

    /// A green notice: an action worked.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let saved = Signal::new(false);
    /// let save = dapp.button("Save");
    /// let saved_for_button = saved.clone();
    /// save.pressed(move || saved_for_button.set(true));
    /// dapp.success("Saved.").visible(&saved);
    /// ```
    pub fn success(&self, text: impl IntoSignal<String>) -> Notice {
        self.add_notice(NoticeKind::Success, text)
    }
}
