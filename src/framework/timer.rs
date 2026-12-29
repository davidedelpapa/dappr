//! A wait that can be called off.
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

/// Runs something once, after a while. Dropping the Timer before then calls
/// it off, so keeping one per purpose and replacing it starts the wait over.
pub(crate) struct Timer {
    id: i32,
    /// Freed with the Timer. (Replacing the Timer from inside `run` is fine:
    /// the browser's side lets the call finish first.)
    _run: Closure<dyn FnMut()>,
}

impl Timer {
    /// Calls `run` once `delay_ms` milliseconds have passed.
    pub(crate) fn after(delay_ms: u32, run: impl FnOnce() + 'static) -> Timer {
        // The browser's timer takes an i32; longer than 24 days is capped.
        let delay_ms = i32::try_from(delay_ms).unwrap_or(i32::MAX);
        let run = Closure::once(run);
        let id = web_sys::window()
            .expect("Could not find the window")
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                run.as_ref().unchecked_ref(),
                delay_ms,
            )
            .expect("Failed to set timeout");
        Timer { id, _run: run }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        // Does nothing for a wait that is over.
        if let Some(window) = web_sys::window() {
            window.clear_timeout_with_handle(self.id);
        }
    }
}
