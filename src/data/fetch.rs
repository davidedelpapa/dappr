//! Loading data from a URL.
//!
//! ```ignore
//! use dappr::prelude::*;
//!
//! // Fetched once, when the app starts.
//! let prices = fetch_table("prices.csv");
//! dapp.load_status(&prices);
//! dapp.table(&prices);
//! ```
//!
//! The URL can also be a `Signal<String>`: the data is fetched again every
//! time it changes, which is how an app queries an API with parameters taken
//! from its inputs.
//!
//! In place of a URL, each function takes a [`Request`], or a Signal of one,
//! for an API that wants another method, headers or a body:
//!
//! ```ignore
//! let sales = fetch_table(
//!     Request::post("/api/sales")
//!         .header("Authorization", "Bearer demo-token")
//!         .json(&serde_json::json!({ "year": 2026 })),
//! );
//! ```
//!
//! For one request per item of a list that changes, such as the crates
//! picked to compare, there are [`fetch_tables`] and [`fetch_texts`].
//!
//! The browser decides what a page may fetch. Files served next to the app
//! always work; another site must allow it (CORS), or the request fails.
use super::DataError;
use super::load::{Loadable, parse_table};
use super::request::Request;
use super::table::DTable;
use crate::communication::IntoSignal;
use crate::communication::signals::Signal;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Headers, RequestInit, Response};

/// The body of a successful response, with its `Content-Type`.
struct Fetched {
    text: String,
    content_type: String,
}

fn js_message(error: wasm_bindgen::JsValue) -> String {
    error
        .dyn_ref::<js_sys::Error>()
        .map(|e| String::from(e.message()))
        .or_else(|| error.as_string())
        .unwrap_or_else(|| "request failed".to_string())
}

async fn send_request(request: &Request) -> Result<Fetched, String> {
    let label = request.label();
    if let Some(problem) = request.problem() {
        return Err(format!("{label}: {problem}"));
    }
    let window = web_sys::window().ok_or("no browser window")?;
    let init = RequestInit::new();
    init.set_method(request.method());
    let headers = Headers::new().map_err(js_message)?;
    for (name, value) in request.headers() {
        headers
            .append(name, value)
            .map_err(|e| format!("{label}: the header {name:?} {}", js_message(e)))?;
    }
    init.set_headers(&headers);
    if let Some(body) = request.body_text() {
        init.set_body(&body.into());
    }
    let response: Response = JsFuture::from(window.fetch_with_str_and_init(request.url(), &init))
        .await
        .map_err(|e| format!("could not reach {label}: {}", js_message(e)))?
        .unchecked_into();
    if !response.ok() {
        return Err(format!(
            "{label} answered {} {}",
            response.status(),
            response.status_text()
        ));
    }
    let content_type = response
        .headers()
        .get("content-type")
        .ok()
        .flatten()
        .unwrap_or_default();
    let text = JsFuture::from(response.text().map_err(js_message)?)
        .await
        .map_err(js_message)?
        .as_string()
        .unwrap_or_default();
    Ok(Fetched { text, content_type })
}

impl Request {
    /// Sends the request and returns the text of the answer, for your own
    /// `async` code: a button that saves something, say. Most apps want
    /// [`fetch_text`] or [`fetch_table`] instead, which keep the answer in a
    /// Signal and fetch again when the request changes.
    ///
    /// An answer with an error status (400 or above), a network failure, or
    /// a request the browser refuses gives [`DataError::Fetch`], whose text
    /// says what happened.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # async fn demo() -> Result<(), DataError> {
    /// let notes = Request::get("notes.txt").send().await?;
    /// let reply = Request::post("/api/echo").body("hello").send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn send(&self) -> Result<String, DataError> {
        send_request(self)
            .await
            .map(|fetched| fetched.text)
            .map_err(DataError::Fetch)
    }
}

/// The engine behind `fetch_text` and `fetch_table`: sends the request
/// whenever it changes and publishes each state. `finish` turns a response
/// into the final value.
fn fetch_with<T: Clone + 'static>(
    request: impl IntoSignal<Request>,
    finish: impl Fn(&str, Fetched) -> Loadable<T> + 'static,
) -> Signal<Loadable<T>> {
    let request = request.into_signal();
    let output = Signal::new(Loadable::Idle);
    // Each request gets a number; a response is used only if no newer
    // request has started since, so a slow old answer cannot overwrite a
    // fast new one.
    let latest = Rc::new(Cell::new(0u64));
    let finish = Rc::new(finish);

    // The request signal reaches the output through a weak handle: the
    // output keeps the request alive, not the other way round, so an output
    // nobody uses any more stops fetching and is freed.
    let start = {
        let target = output.downgrade();
        move |request: &Request| {
            let Some(output) = target.upgrade() else {
                return;
            };
            let number = latest.get() + 1;
            latest.set(number);
            if request.url().trim().is_empty() {
                output.set(Loadable::Idle);
                return;
            }
            output.set(Loadable::Loading);
            let (target, latest, finish) = (target.clone(), Rc::clone(&latest), Rc::clone(&finish));
            let request = request.clone();
            spawn_local(async move {
                let result = send_request(&request).await;
                // A newer request has started, or nobody is waiting any more.
                let Some(output) = target.upgrade().filter(|_| latest.get() == number) else {
                    return;
                };
                output.set(match result {
                    Ok(fetched) => finish(request.url().trim(), fetched),
                    Err(message) => Loadable::Failed(message),
                });
            });
        }
    };

    start(&request.get());
    output.keep(request.subscribe(start));
    output
}

/// The engine behind `fetch_texts` and `fetch_tables`: sends each request
/// that is new to the list and publishes the state of every one, in the
/// list's order. `finish` turns a response into the final value.
fn fetch_each<R, T>(
    requests: impl IntoSignal<Vec<R>>,
    finish: impl Fn(&str, Fetched) -> Loadable<T> + 'static,
) -> Signal<Vec<Loadable<T>>>
where
    R: Into<Request> + Clone + 'static,
    T: Clone + 'static,
{
    let requests = requests.into_signal();
    let output: Signal<Vec<Loadable<T>>> = Signal::new(Vec::new());
    // The requests in the list, each with the number of the fetch that
    // answers it: the same number for a request listed twice. An answer is
    // used only if its number is still here.
    let listed: Rc<RefCell<Vec<(Request, u64)>>> = Rc::default();
    let next = Cell::new(0u64);
    let finish = Rc::new(finish);

    // As in `fetch_with`, the output is reached through a weak handle.
    let start = {
        let target = output.downgrade();
        move |wanted: &Vec<R>| {
            let Some(output) = target.upgrade() else {
                return;
            };
            let wanted: Vec<Request> = wanted.iter().cloned().map(Into::into).collect();
            if wanted.iter().eq(listed.borrow().iter().map(|(old, _)| old)) {
                return;
            }

            let mut now: Vec<(Request, u64)> = Vec::with_capacity(wanted.len());
            let mut states: Vec<Loadable<T>> = Vec::with_capacity(wanted.len());
            let mut to_send = Vec::new();
            output.with(|old_states| {
                let before = listed.borrow();
                for request in wanted {
                    // Already in the new list, or in the old one.
                    let known = now
                        .iter()
                        .zip(&states)
                        .chain(before.iter().zip(old_states))
                        .find(|((known, _), _)| *known == request)
                        .map(|((_, number), state)| (*number, state.clone()));
                    let (number, state) = known.unwrap_or_else(|| {
                        let number = next.get();
                        next.set(number + 1);
                        if request.url().trim().is_empty() {
                            return (number, Loadable::Idle);
                        }
                        to_send.push((request.clone(), number));
                        (number, Loadable::Loading)
                    });
                    now.push((request, number));
                    states.push(state);
                }
            });
            *listed.borrow_mut() = now;
            output.set(states);

            for (request, number) in to_send {
                let (target, listed, finish) =
                    (target.clone(), Rc::clone(&listed), Rc::clone(&finish));
                spawn_local(async move {
                    let result = send_request(&request).await;
                    let Some(output) = target.upgrade() else {
                        return; // Nobody is waiting any more.
                    };
                    let places: Vec<usize> = listed
                        .borrow()
                        .iter()
                        .enumerate()
                        .filter(|(_, (_, listed))| *listed == number)
                        .map(|(place, _)| place)
                        .collect();
                    if places.is_empty() {
                        return; // Taken out of the list meanwhile.
                    }
                    let state = match result {
                        Ok(fetched) => finish(request.url().trim(), fetched),
                        Err(message) => Loadable::Failed(message),
                    };
                    output.update(|states| {
                        for place in places {
                            if let Some(old) = states.get_mut(place) {
                                *old = state.clone();
                            }
                        }
                    });
                });
            }
        }
    };

    start(&requests.get());
    output.keep(requests.subscribe(start));
    output
}

/// Fetches text from a URL, or sends a [`Request`].
///
/// Returns at once with a Signal that goes [`Loading`](Loadable::Loading),
/// then [`Ready`](Loadable::Ready) with the text or
/// [`Failed`](Loadable::Failed) with the reason. An empty URL is
/// [`Idle`](Loadable::Idle). Given a Signal, it fetches again each time the
/// Signal changes.
pub fn fetch_text(request: impl IntoSignal<Request>) -> Signal<Loadable<String>> {
    fetch_with(request, |_, fetched| Loadable::Ready(fetched.text))
}

/// Fetches a table from a URL, or the answer to a [`Request`]: JSON if the
/// server says so or the URL ends in `.json`, tab-separated for `.tsv`,
/// otherwise CSV (see [`parse_table`]).
///
/// A web page instead of data fails with "sent a web page, not data". That
/// is what a wrong address usually gets from a static host or a development
/// server: the site's own page, which would otherwise read as a one-column
/// table.
///
/// ```ignore
/// // Refetched each time the user picks another year.
/// let year = dapp.select("Year", &[2024, 2025, 2026]).value();
/// let url = year.map(|year| format!("/api/sales?year={year}"));
/// let sales = fetch_table(url);
/// dapp.load_status(&sales);
/// dapp.table(&sales);
///
/// // An API that takes the question as JSON, sent again for each year.
/// let request = year.map(|year| {
///     Request::post("/api/sales").json(&serde_json::json!({ "year": year }))
/// });
/// let sales = fetch_table(request);
/// ```
pub fn fetch_table(request: impl IntoSignal<Request>) -> Signal<Loadable<DTable>> {
    fetch_with(request, read_table)
}

/// Fetches a list of tables, one per URL or [`Request`], and gives one
/// [`Loadable`] for each, in the list's order: `answers[2]` is the answer to
/// `urls[2]`.
///
/// Made for a list that changes, such as the crates picked to compare. When
/// it does, only what is new to the list is fetched; what stays keeps its
/// answer, wherever it is in the list now. Each answer shows as soon as it
/// arrives. An empty URL is [`Idle`](Loadable::Idle).
///
/// To wait for all of them, or to show one spinner and one error, turn the
/// answers into a single `Loadable` with [`Loadable::all`].
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// let picked = dapp.multiselect("Compare", &["serde", "tokio", "rand"]).value();
/// let urls = picked.map(|names| {
///     names.iter().map(|name| format!("downloads/{name}.csv")).collect::<Vec<_>>()
/// });
/// let answers = fetch_tables(&urls); // a Signal<Vec<Loadable<DTable>>>
/// dapp.load_status(&answers.map(|answers| Loadable::all(answers)));
///
/// // One long table, from the answers that are there.
/// let downloads = picked.zip(&answers).map(|(names, answers)| {
///     let mut all = DTable::new();
///     for (name, answer) in names.iter().zip(answers) {
///         if let Some(table) = answer.ready() {
///             all = all.append(&table.with_column("crate", |_| *name));
///         }
///     }
///     all
/// });
/// dapp.line_chart(&downloads, "date", "downloads")
///     .series_by("crate")
///     .series_order(&picked);
/// ```
///
/// A request that failed is not sent again while it stays in the list. Take
/// it out and put it back to try again.
pub fn fetch_tables<R>(requests: impl IntoSignal<Vec<R>>) -> Signal<Vec<Loadable<DTable>>>
where
    R: Into<Request> + Clone + 'static,
{
    fetch_each(requests, read_table)
}

/// Fetches a list of texts, one per URL or [`Request`], as [`fetch_tables`]
/// does tables: only what is new to the list is fetched, and the answers are
/// in the list's order.
pub fn fetch_texts<R>(requests: impl IntoSignal<Vec<R>>) -> Signal<Vec<Loadable<String>>>
where
    R: Into<Request> + Clone + 'static,
{
    fetch_each(requests, |_, fetched| Loadable::Ready(fetched.text))
}

/// The table in a response, unless it is a web page.
fn read_table(url: &str, fetched: Fetched) -> Loadable<DTable> {
    if is_web_page(&fetched.content_type, &fetched.text) {
        return Loadable::Failed(format!("{url} sent a web page, not data"));
    }
    parse_table(url, &fetched.content_type, &fetched.text).into()
}

/// Whether a response is a web page rather than data. It is if the body
/// starts like one (`<!doctype html` or an `<html>` tag, in any case, after
/// a byte-order mark and white space), or if the server calls it HTML and
/// the body starts with a tag. The tag check spares data that a server
/// labels as HTML by mistake, as PHP does unless told otherwise.
fn is_web_page(content_type: &str, body: &str) -> bool {
    let start = body.trim_start_matches('\u{feff}').trim_start();
    let after_html = start.as_bytes().get("<html".len()).copied();
    if starts_with_ignoring_case(start, "<!doctype html")
        || (starts_with_ignoring_case(start, "<html")
            && after_html.is_none_or(|next| next == b'>' || next.is_ascii_whitespace()))
    {
        return true;
    }
    let media_type = content_type.split(';').next().unwrap_or_default().trim();
    let labelled_html = media_type.eq_ignore_ascii_case("text/html")
        || media_type.eq_ignore_ascii_case("application/xhtml+xml");
    labelled_html && start.starts_with('<')
}

fn starts_with_ignoring_case(text: &str, prefix: &str) -> bool {
    text.as_bytes()
        .get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::is_web_page;

    #[test]
    fn web_pages_are_told_from_data() {
        // The server says so, and the body is markup.
        assert!(is_web_page("text/html; charset=utf-8", "<p>Not found</p>"));
        assert!(is_web_page("TEXT/HTML", "\n  <div>App</div>"));
        assert!(is_web_page(
            "application/xhtml+xml",
            r#"<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml"></html>"#
        ));
        // No useful Content-Type: the start of the body gives it away.
        assert!(is_web_page("", "<!DOCTYPE html><title>App</title>"));
        assert!(is_web_page("text/plain", "\u{feff} \r\n<!doctype HTML>"));
        assert!(is_web_page("text/csv", "<HTML lang=\"en\"><body></body>"));
        assert!(is_web_page("", "<html>"));
        assert!(is_web_page("", "<html"));

        // Data stays data, even when a server labels it HTML.
        assert!(!is_web_page("text/html", "city,pop\nRome,2.75"));
        assert!(!is_web_page("text/html", r#"[{"a": 1}]"#));
        assert!(!is_web_page("text/csv", "city,pop\nRome,2.75"));
        assert!(!is_web_page("", ""));
        // A column whose name merely starts with "<html".
        assert!(!is_web_page("text/csv", "<html_id>,name\n1,a"));
    }
}
