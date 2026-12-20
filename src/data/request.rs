//! A request to send: an address, plus the method, headers and body an API
//! may need. [`fetch_table`](super::fetch::fetch_table) and
//! [`fetch_text`](super::fetch::fetch_text) take one wherever they take a
//! URL, or a Signal of one to send again each time it changes.
//!
//! ```ignore
//! use dappr::prelude::*;
//!
//! let region = dapp.select("Region", &["North", "South"]).value();
//! let request = region.map(|region| {
//!     Request::post("/api/sales")
//!         .header("Authorization", "Bearer demo-token")
//!         .json(&serde_json::json!({ "region": region, "year": 2026 }))
//! });
//! let sales = fetch_table(request);
//! dapp.load_status(&sales);
//! dapp.table(&sales);
//! ```
use crate::communication::IntoSignal;
use crate::communication::signals::Signal;
use std::fmt;

/// An HTTP request: a method, an address, headers and an optional body.
/// Make one with [`get`](Request::get), [`post`](Request::post),
/// [`put`](Request::put), [`patch`](Request::patch) or
/// [`delete`](Request::delete), then chain the rest.
///
/// A plain URL is a `GET` with nothing else, so `fetch_table("data.csv")`
/// and `fetch_table(Request::get("data.csv"))` do the same.
///
/// Its `Debug` output names the headers but leaves out their values and the
/// body, which may hold a token.
#[derive(Clone, PartialEq, Eq)]
#[must_use = "a Request does nothing until it is sent or fetched"]
pub struct Request {
    method: &'static str,
    url: String,
    headers: Vec<(String, String)>,
    body: Option<String>,
    /// Why the request cannot be sent, found while building it (a body that
    /// would not encode as JSON). Sending it fails with this message.
    problem: Option<String>,
}

impl Request {
    fn new(method: &'static str, url: impl Into<String>) -> Self {
        Request {
            method,
            url: url.into(),
            headers: Vec::new(),
            body: None,
            problem: None,
        }
    }

    /// A `GET` request: what a plain URL sends.
    pub fn get(url: impl Into<String>) -> Self {
        Request::new("GET", url)
    }

    /// A `POST` request, usually with a body: [`body`](Request::body), or
    /// `json` (with the `json` feature, on by default).
    pub fn post(url: impl Into<String>) -> Self {
        Request::new("POST", url)
    }

    /// A `PUT` request.
    pub fn put(url: impl Into<String>) -> Self {
        Request::new("PUT", url)
    }

    /// A `PATCH` request.
    pub fn patch(url: impl Into<String>) -> Self {
        Request::new("PATCH", url)
    }

    /// A `DELETE` request.
    pub fn delete(url: impl Into<String>) -> Self {
        Request::new("DELETE", url)
    }

    /// Adds a header, after those already there. Chainable.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let request = Request::get("/api/orders")
    ///     .header("Authorization", "Bearer demo-token")
    ///     .header("Accept", "text/csv");
    /// ```
    ///
    /// A header the browser does not send by itself (most do not) makes it
    /// ask another site's permission first, so that site must allow the
    /// header as well as the request (CORS).
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// Sets the body to `text`, as it is. Add a `Content-Type` header to say
    /// what it is, unless the server knows. Chainable.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let request = Request::post("/api/query")
    ///     .header("Content-Type", "text/plain")
    ///     .body("SELECT region, sum(units) FROM sales GROUP BY region");
    /// ```
    pub fn body(mut self, text: impl Into<String>) -> Self {
        self.body = Some(text.into());
        self
    }

    /// Sets the body to `value` as JSON, and the `Content-Type` header to
    /// `application/json` unless one is set already. `value` is anything
    /// [`serde`](https://serde.rs) can serialize: your own type with
    /// `#[derive(Serialize)]`, a map, or `serde_json::json!({ .. })`.
    /// Chainable.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// use std::collections::BTreeMap;
    ///
    /// let filters = BTreeMap::from([("region", "North"), ("product", "Kettle")]);
    /// let request = Request::post("/api/sales").json(&filters);
    /// ```
    ///
    /// A value that does not encode (a map whose keys are not strings) makes
    /// the request fail when sent, with the reason.
    #[cfg(feature = "json")]
    pub fn json<T: serde::Serialize + ?Sized>(mut self, value: &T) -> Self {
        match serde_json::to_string(value) {
            Ok(json) => self.body = Some(json),
            Err(error) => self.problem = Some(format!("could not write the body as JSON: {error}")),
        }
        if self.header_value("content-type").is_none() {
            self = self.header("Content-Type", "application/json");
        }
        self
    }

    /// The method: `"GET"`, `"POST"`, `"PUT"`, `"PATCH"` or `"DELETE"`.
    pub fn method(&self) -> &str {
        self.method
    }

    /// The address.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The headers, in the order they were added.
    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }

    /// The body, if any.
    pub fn body_text(&self) -> Option<&str> {
        self.body.as_deref()
    }

    /// The value of the first header called `name`, in any case.
    #[cfg(feature = "json")]
    fn header_value(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// Why the request cannot be sent, if it cannot.
    pub(crate) fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    /// The request as error messages name it: the URL, after the method
    /// unless it is a `GET`.
    pub(crate) fn label(&self) -> String {
        if self.method == "GET" {
            self.url.clone()
        } else {
            format!("{} {}", self.method, self.url)
        }
    }
}

impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<&str> = self.headers.iter().map(|(name, _)| name.as_str()).collect();
        f.debug_struct("Request")
            .field("method", &self.method)
            .field("url", &self.url)
            .field("headers", &names)
            .field(
                "body",
                &self
                    .body
                    .as_ref()
                    .map(|body| format!("{} bytes", body.len())),
            )
            .finish()
    }
}

impl From<&str> for Request {
    fn from(url: &str) -> Self {
        Request::get(url)
    }
}

impl From<String> for Request {
    fn from(url: String) -> Self {
        Request::get(url)
    }
}

impl From<&String> for Request {
    fn from(url: &String) -> Self {
        Request::get(url.as_str())
    }
}

// A URL, or a Signal of one, is a GET request, so `fetch_table` keeps taking
// plain URLs.
impl IntoSignal<Request> for &str {
    fn into_signal(self) -> Signal<Request> {
        Signal::new(Request::get(self))
    }
}

impl IntoSignal<Request> for String {
    fn into_signal(self) -> Signal<Request> {
        Signal::new(Request::get(self))
    }
}

impl IntoSignal<Request> for &String {
    fn into_signal(self) -> Signal<Request> {
        Signal::new(Request::get(self.as_str()))
    }
}

impl IntoSignal<Request> for Signal<String> {
    fn into_signal(self) -> Signal<Request> {
        self.map(|url| Request::get(url.as_str()))
    }
}

impl IntoSignal<Request> for &Signal<String> {
    fn into_signal(self) -> Signal<Request> {
        self.map(|url| Request::get(url.as_str()))
    }
}

impl IntoSignal<Request> for Signal<&'static str> {
    fn into_signal(self) -> Signal<Request> {
        self.map(|url| Request::get(*url))
    }
}

impl IntoSignal<Request> for &Signal<&'static str> {
    fn into_signal(self) -> Signal<Request> {
        self.map(|url| Request::get(*url))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_built_in_order() {
        let request = Request::post("/api")
            .header("Authorization", "Bearer x")
            .header("Accept", "text/csv")
            .body("hello");
        assert_eq!(request.method(), "POST");
        assert_eq!(request.url(), "/api");
        assert_eq!(
            request.headers(),
            [
                ("Authorization".to_string(), "Bearer x".to_string()),
                ("Accept".to_string(), "text/csv".to_string())
            ]
        );
        assert_eq!(request.body_text(), Some("hello"));
        assert_eq!(request.label(), "POST /api");
        assert_eq!(Request::get("/a").label(), "/a");
        assert_eq!(Request::from("/a"), Request::get("/a"));
        for (request, method) in [
            (Request::put("/a"), "PUT"),
            (Request::patch("/a"), "PATCH"),
            (Request::delete("/a"), "DELETE"),
        ] {
            assert_eq!(request.method(), method);
        }
    }

    #[test]
    fn debug_hides_header_values_and_the_body() {
        let shown = format!(
            "{:?}",
            Request::post("/api")
                .header("Authorization", "Bearer secret")
                .body("secret too")
        );
        assert!(shown.contains("Authorization"), "{shown}");
        assert!(!shown.contains("secret"), "{shown}");
        assert!(shown.contains("10 bytes"), "{shown}");
    }

    #[cfg(feature = "json")]
    #[test]
    fn json_sets_the_body_and_the_content_type_once() {
        let request = Request::post("/api").json(&serde_json::json!({ "year": 2026 }));
        assert_eq!(request.body_text(), Some(r#"{"year":2026}"#));
        assert_eq!(
            request.header_value("content-type"),
            Some("application/json")
        );
        assert_eq!(request.problem(), None);

        // A Content-Type given first is kept.
        let request = Request::post("/api")
            .header("Content-Type", "application/vnd.api+json")
            .json(&[1, 2]);
        assert_eq!(request.headers().len(), 1);
        assert_eq!(
            request.header_value("Content-Type"),
            Some("application/vnd.api+json")
        );
    }

    #[cfg(feature = "json")]
    #[test]
    fn json_that_does_not_encode_fails_when_sent() {
        let map = std::collections::BTreeMap::from([((1, 2), "a")]);
        let request = Request::post("/api").json(&map);
        assert!(request.problem().is_some_and(|p| p.contains("JSON")));
    }
}
