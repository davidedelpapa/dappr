#![allow(dead_code)]
use dappr::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{DataTransfer, Event, File, HtmlInputElement};

wasm_bindgen_test_configure!(run_in_browser);

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

/// Waits (up to ~3s) until `signal` is no longer loading, and returns it.
async fn settled<T: Clone + 'static>(signal: &Signal<Loadable<T>>) -> Loadable<T> {
    for _ in 0..150 {
        if !signal.get().is_loading() {
            break;
        }
        sleep(20).await;
    }
    signal.get()
}

/// What the browser does when a user picks a file in a file input.
fn user_picks(field: &Field<Option<UploadedFile>>, name: &str, content: &str) {
    let parts = js_sys::Array::of1(&content.into());
    let file = File::new_with_str_sequence(&parts, name).unwrap();
    let transfer = DataTransfer::new().unwrap();
    transfer.items().add_with_file(&file).unwrap();
    let input: &HtmlInputElement = field.control().unchecked_ref();
    input.set_files(Some(&transfer.files().unwrap()));
    input
        .dispatch_event(&Event::new("change").unwrap())
        .unwrap();
}

async fn until_file(field: &Field<Option<UploadedFile>>, name: &str) {
    for _ in 0..150 {
        if field.get().is_some_and(|file| file.name() == name) {
            return;
        }
        sleep(20).await;
    }
    panic!("the file {name} never arrived");
}

fn data_url(content_type: &str, body: &str) -> String {
    format!(
        "data:{content_type},{}",
        String::from(js_sys::encode_uri_component(body))
    )
}

fn csv_url(csv: &str) -> String {
    data_url("text/csv", csv)
}

// ---- File upload ------------------------------------------------------------

#[cfg(feature = "csv")]
#[wasm_bindgen_test]
async fn test_upload_reads_the_picked_file() {
    let dapp = Dapp::new();
    let upload = dapp.file_upload("Your data").accept(".csv,.json");
    assert_eq!(
        upload.element().inner_html(),
        "<span>Your data</span><input type=\"file\" accept=\".csv,.json\">"
    );
    assert!(upload.get().is_none());

    user_picks(&upload, "people.csv", "name,age\nAda,36\nAlan,41");
    until_file(&upload, "people.csv").await;

    let file = upload.get().unwrap();
    assert_eq!(file.name(), "people.csv");
    assert_eq!(file.size(), 23);
    assert_eq!(file.text(), "name,age\nAda,36\nAlan,41");
    assert_eq!(file.table().unwrap().column("age").unwrap().sum(), 77.0);
}

#[cfg(all(feature = "csv", feature = "json"))]
#[wasm_bindgen_test]
async fn test_upload_table_picks_the_parser_and_reports_bad_files() {
    let dapp = Dapp::new();
    let upload = dapp.file_upload("Data");
    let data = upload.table();
    let status = dapp.load_status(&data);
    let view = dapp.table(&data);
    let rows = || {
        view.element()
            .query_selector_all("tbody tr")
            .unwrap()
            .length()
    };

    assert_eq!(data.get(), Loadable::Idle);
    assert!(status.element().hidden());
    assert_eq!(rows(), 0);

    user_picks(
        &upload,
        "cities.json",
        r#"[{"city": "Rome"}, {"city": "Milan"}]"#,
    );
    until_file(&upload, "cities.json").await;
    assert_eq!(data.get().ready().unwrap().headers(), vec!["city"]);
    assert_eq!(rows(), 2);
    assert!(status.element().hidden());

    user_picks(&upload, "broken.json", "{ not json");
    until_file(&upload, "broken.json").await;
    assert!(data.get().error().unwrap().contains("invalid JSON"));
    assert_eq!(rows(), 0);
    assert!(!status.element().hidden());
    assert!(
        status
            .element()
            .text_content()
            .unwrap()
            .starts_with("Could not load the data: invalid JSON")
    );
    // A failure is an error notice, announced at once.
    assert!(is_error_notice(&status));
    assert_eq!(status.element().get_attribute("role").unwrap(), "alert");

    // Clearing from code empties the picker and goes back to idle.
    upload.set(None);
    assert_eq!(data.get(), Loadable::Idle);
    assert_eq!(
        upload.control().unchecked_ref::<HtmlInputElement>().value(),
        ""
    );
    assert!(status.element().hidden());
    assert!(!is_error_notice(&status));
    assert_eq!(status.element().get_attribute("role").unwrap(), "status");
}

/// Whether the status line has the error notice's classes.
#[cfg(all(feature = "csv", feature = "json"))]
fn is_error_notice(status: &LoadStatus) -> bool {
    let classes = status.element().class_list();
    classes.contains("dappr-load-status")
        && classes.contains("dappr-notice")
        && classes.contains("dappr-notice-error")
}

// ---- Fetch ------------------------------------------------------------------

#[wasm_bindgen_test]
async fn test_fetch_text_goes_from_loading_to_ready() {
    let text = fetch_text("data:text/plain,hello%20dappr");
    assert_eq!(text.get(), Loadable::Loading);
    assert_eq!(
        settled(&text).await,
        Loadable::Ready("hello dappr".to_string())
    );
}

#[cfg(all(feature = "csv", feature = "json"))]
#[wasm_bindgen_test]
async fn test_fetch_table_reads_csv_and_json() {
    let csv = fetch_table(csv_url("city,pop\nRome,2.75\nMilan,1.37"));
    let table = settled(&csv).await;
    let table = table.ready().expect("csv should load");
    assert_eq!(table.headers(), vec!["city", "pop"]);
    assert_eq!(table.column("pop").unwrap().max(), Some(2.75));

    // No file name to go by: the Content-Type says it is JSON.
    let json = fetch_table("data:application/json,%5B%7B%22a%22%3A1%7D%2C%7B%22a%22%3A2%7D%5D");
    let table = settled(&json).await;
    assert_eq!(table.ready().expect("json should load").n_rows(), 2);
}

#[cfg(feature = "json")]
#[wasm_bindgen_test]
async fn test_fetch_reports_missing_files_and_bad_content() {
    let missing = fetch_table("/definitely-not-here-dappr.csv");
    let state = settled(&missing).await;
    let message = state.error().expect("a 404 should fail").to_string();
    assert!(message.contains("404"), "unexpected message: {message}");

    let bad = fetch_table("data:application/json,%7Boops");
    assert!(
        settled(&bad)
            .await
            .error()
            .expect("bad JSON should fail")
            .contains("invalid JSON")
    );
}

#[wasm_bindgen_test]
async fn test_send_gives_the_text_or_a_fetch_error() {
    let text = Request::get(csv_url("a\n1")).send().await;
    assert_eq!(text, Ok("a\n1".to_string()));

    let missing = Request::get("/definitely-not-here-dappr.csv").send().await;
    match missing {
        Err(DataError::Fetch(message)) => {
            assert!(message.contains("404"), "unexpected message: {message}")
        }
        other => panic!("a 404 should be a DataError::Fetch, not {other:?}"),
    }
}

#[cfg(all(feature = "csv", feature = "json"))]
#[wasm_bindgen_test]
async fn test_when_ready_joins_two_fetches_and_reports_either_failure() {
    let dapp = Dapp::new();
    let crates = fetch_table(csv_url("crate,owner\nserde,dtolnay\ntokio,carllerche"));
    let url = Signal::new(csv_url("crate,downloads\nserde,300\ntokio,200"));
    let downloads = fetch_table(&url);
    let joined = when_ready!(crates, downloads => downloads.left_join(&crates, "crate"));
    let status = dapp.load_status(&joined);
    let table = dapp.table(&joined);
    assert_eq!(joined.get(), Loadable::Loading);

    let ready = settled(&joined).await;
    let ready = ready.ready().expect("both should load");
    assert_eq!(ready.headers(), ["crate", "downloads", "owner"]);
    assert_eq!(ready.get(1, "owner"), Some(&Cell::from("carllerche")));
    assert!(status.element().hidden());
    assert_eq!(
        table
            .element()
            .query_selector_all("tbody tr")
            .unwrap()
            .length(),
        2
    );

    // One source failing fails the whole, with its reason on the page.
    url.set("/definitely-not-here-dappr.csv".to_string());
    let failed = settled(&joined).await;
    assert!(failed.error().is_some_and(|reason| reason.contains("404")));
    assert!(is_error_notice(&status));

    // And it recovers when that source loads again.
    url.set(csv_url("crate,downloads\nserde,320"));
    assert_eq!(settled(&joined).await.ready().map(DTable::n_rows), Some(1));
}

// ---- Requests -----------------------------------------------------------------

/// Puts a stand-in for the browser's `fetch` in place for `test`: it records
/// what each call sends, as JSON in `window.dapprSent`, and answers with a
/// two-row CSV. The real `fetch` is back afterwards.
async fn with_recorded_fetch<F: std::future::Future<Output = ()>>(test: impl FnOnce() -> F) {
    js_sys::Function::new_no_args(
        r#"
        window.dapprRealFetch = window.fetch;
        window.dapprSent = [];
        window.fetch = (url, init) => {
            init = init || {};
            window.dapprSent.push({
                url: String(url),
                method: init.method || "GET",
                headers: [...new Headers(init.headers || {})],
                body: init.body === undefined ? null : init.body,
            });
            return Promise.resolve(new Response("a,b\n1,2\n3,4", {
                headers: { "content-type": "text/csv" },
            }));
        };
        "#,
    )
    .call0(&wasm_bindgen::JsValue::NULL)
    .unwrap();
    test().await;
    js_sys::Function::new_no_args("window.fetch = window.dapprRealFetch;")
        .call0(&wasm_bindgen::JsValue::NULL)
        .unwrap();
}

/// What the stand-in `fetch` recorded, as JSON text.
fn sent() -> String {
    js_sys::Function::new_no_args("return JSON.stringify(window.dapprSent);")
        .call0(&wasm_bindgen::JsValue::NULL)
        .unwrap()
        .as_string()
        .unwrap()
}

#[cfg(feature = "csv")]
#[wasm_bindgen_test]
async fn test_a_plain_url_sends_a_get_with_nothing_else() {
    with_recorded_fetch(|| async {
        let table = fetch_table("/api/orders.csv");
        assert_eq!(settled(&table).await.ready().unwrap().n_rows(), 2);
        assert_eq!(
            sent(),
            r#"[{"url":"/api/orders.csv","method":"GET","headers":[],"body":null}]"#
        );
    })
    .await;
}

#[cfg(all(feature = "csv", feature = "json"))]
#[wasm_bindgen_test]
async fn test_a_request_sends_its_method_headers_and_body() {
    with_recorded_fetch(|| async {
        let table = fetch_table(
            Request::post("/api/sales")
                .header("Authorization", "Bearer demo-token")
                .json(&std::collections::BTreeMap::from([("year", 2026)])),
        );
        assert_eq!(settled(&table).await.ready().unwrap().headers(), vec!["a", "b"]);
        // Headers come back from the browser in lower case, sorted.
        assert_eq!(
            sent(),
            r#"[{"url":"/api/sales","method":"POST","headers":[["authorization","Bearer demo-token"],["content-type","application/json"]],"body":"{\"year\":2026}"}]"#
        );

        let reply = Request::put("/api/note").body("hello").send().await.unwrap();
        assert_eq!(reply, "a,b\n1,2\n3,4");
        assert!(sent().ends_with(
            r#"{"url":"/api/note","method":"PUT","headers":[],"body":"hello"}]"#
        ));
    })
    .await;
}

#[cfg(feature = "csv")]
#[wasm_bindgen_test]
async fn test_a_signal_of_requests_sends_each_one() {
    with_recorded_fetch(|| async {
        let year = Signal::new(2025);
        let request = year.map(|year| Request::delete(format!("/api/cache/{year}")));
        let table = fetch_table(&request);
        settled(&table).await;
        year.set(2026);
        settled(&table).await;
        let sent = sent();
        assert!(
            sent.contains(r#""url":"/api/cache/2025","method":"DELETE""#),
            "{sent}"
        );
        assert!(
            sent.contains(r#""url":"/api/cache/2026","method":"DELETE""#),
            "{sent}"
        );
    })
    .await;
}

#[cfg(feature = "json")]
#[wasm_bindgen_test]
async fn test_a_body_that_does_not_encode_fails_without_sending() {
    with_recorded_fetch(|| async {
        let bad = std::collections::BTreeMap::from([((1, 2), "a")]);
        let text = fetch_text(Request::post("/api/sales").json(&bad));
        let state = settled(&text).await;
        let message = state.error().expect("the request should fail");
        assert!(
            message.starts_with("POST /api/sales: could not write the body as JSON"),
            "{message}"
        );
        assert_eq!(sent(), "[]");
    })
    .await;
}

#[cfg(feature = "csv")]
#[wasm_bindgen_test]
async fn test_fetch_table_refuses_a_web_page() {
    // What a wrong address usually gets back: the site's own page.
    let page = fetch_table(data_url("text/html", "<!DOCTYPE html><title>App</title>"));
    let state = settled(&page).await;
    let message = state.error().expect("a web page should fail");
    assert!(
        message.ends_with("sent a web page, not data"),
        "unexpected message: {message}"
    );

    // Labelled as plain text, but the body starts like a page.
    let sniffed = fetch_table(data_url("text/plain", "\n  <html><body>hi</body></html>"));
    assert!(
        settled(&sniffed)
            .await
            .error()
            .is_some_and(|message| message.ends_with("sent a web page, not data"))
    );

    // Data that a server labels as HTML by mistake still loads.
    let mislabelled = fetch_table(data_url("text/html", "city,pop\nRome,2.75"));
    let table = settled(&mislabelled).await;
    assert_eq!(table.ready().expect("csv should load").n_rows(), 1);

    // fetch_text takes any text, pages included.
    let text = fetch_text(data_url("text/html", "<p>hi</p>"));
    assert_eq!(
        settled(&text).await,
        Loadable::Ready("<p>hi</p>".to_string())
    );
}

#[cfg(feature = "csv")]
#[wasm_bindgen_test]
async fn test_fetch_follows_a_url_signal_and_drives_the_page() {
    let dapp = Dapp::new();
    let url = Signal::new(String::new());
    let data = fetch_table(&url);
    let status = dapp.load_status(&data);
    let view = dapp.table(&data);
    let cells = || -> Vec<String> {
        let nodes = view.element().query_selector_all("td").unwrap();
        (0..nodes.length())
            .map(|i| nodes.item(i).unwrap().text_content().unwrap())
            .collect()
    };

    // An empty URL asks for nothing.
    assert_eq!(data.get(), Loadable::Idle);
    assert!(status.element().hidden());

    url.set(csv_url("n\n1\n2"));
    assert!(data.get().is_loading());
    assert!(!status.element().hidden());
    assert_eq!(status.element().get_attribute("aria-busy").unwrap(), "true");
    // Loading is not a notice; a screen reader hears it when idle.
    assert!(!status.element().class_list().contains("dappr-notice"));
    assert_eq!(status.element().get_attribute("role").unwrap(), "status");
    settled(&data).await;
    assert_eq!(cells(), vec!["1", "2"]);
    assert!(status.element().hidden());
    assert_eq!(
        status.element().get_attribute("aria-busy").unwrap(),
        "false"
    );

    // Two changes in a row: only the last one's answer is kept.
    url.set(csv_url("n\n10"));
    url.set(csv_url("n\n99"));
    settled(&data).await;
    sleep(100).await;
    assert_eq!(cells(), vec!["99"]);

    url.set("  ".to_string());
    assert_eq!(data.get(), Loadable::Idle);
    assert_eq!(cells(), Vec::<String>::new());
}

/// Setting the same URL again fetches again, unless `distinct` is in between.
#[cfg(feature = "csv")]
#[wasm_bindgen_test]
async fn test_distinct_fetches_each_url_once() {
    with_recorded_fetch(|| async {
        let picked = Signal::new(vec!["serde"]);
        let url = picked.map(|names| format!("/api/{}.csv", names[0]));
        let requests = || sent().matches("/api/serde.csv").count();

        let table = fetch_table(url.distinct());
        settled(&table).await.ready().unwrap();
        picked.update(|names| names.push("tokio"));
        settled(&table).await.ready().unwrap();
        assert_eq!(requests(), 1);
        picked.set(vec!["tokio"]);
        settled(&table).await.ready().unwrap();
        assert!(sent().contains("/api/tokio.csv"), "{}", sent());
        drop(table);

        let every_time = fetch_table(&url);
        settled(&every_time).await.ready().unwrap();
        picked.set(vec!["serde"]);
        picked.set(vec!["serde"]);
        settled(&every_time).await.ready().unwrap();
        assert_eq!(requests(), 3);
    })
    .await;
}

// ---- Lists of requests ----------------------------------------------------------

/// Waits (up to ~3s) until no answer in `list` is loading, and returns them.
async fn all_settled<T: Clone + 'static>(list: &Signal<Vec<Loadable<T>>>) -> Vec<Loadable<T>> {
    for _ in 0..150 {
        if !list.get().iter().any(Loadable::is_loading) {
            break;
        }
        sleep(20).await;
    }
    list.get()
}

/// What each answer holds: the first cell of its table, or its state.
fn first_cells(answers: &[Loadable<DTable>]) -> Vec<String> {
    let first = |answer: &Loadable<DTable>| match answer {
        Loadable::Ready(table) => table.columns()[0].cells()[0].to_string(),
        Loadable::Failed(_) => "failed".to_string(),
        Loadable::Loading => "loading".to_string(),
        Loadable::Idle => "idle".to_string(),
    };
    answers.iter().map(first).collect()
}

/// Only what is new to the list is fetched. What stays keeps its answer, also
/// in another place.
#[cfg(feature = "csv")]
#[wasm_bindgen_test]
async fn test_fetch_tables_fetches_only_what_is_new() {
    with_recorded_fetch(|| async {
        let picked = Signal::new(vec!["serde", "tokio"]);
        let urls = picked.map(|names| {
            let url = |name: &&str| format!("/api/{name}.csv");
            names.iter().map(url).collect::<Vec<String>>()
        });
        let requests = |name: &str| sent().matches(&format!("/api/{name}.csv")).count();
        let tables = fetch_tables(&urls);
        let states = || first_cells(&tables.get());
        let published = Signal::new(0);
        let _counting = tables.subscribe(clone!(published => move |_| {
            published.set(published.get() + 1);
        }));

        assert_eq!(states(), ["loading", "loading"]);
        all_settled(&tables).await;
        assert_eq!(states(), ["1", "1"]);

        // One more: the others stay as they are.
        picked.set(vec!["serde", "tokio", "rand"]);
        assert_eq!(states(), ["1", "1", "loading"]);
        all_settled(&tables).await;
        // One less, another order, and one of them twice.
        picked.set(vec!["tokio", "rand"]);
        assert_eq!(states(), ["1", "1"]);
        picked.set(vec!["rand", "tokio", "rand"]);
        assert_eq!(states(), ["1", "1", "1"]);
        assert_eq!(
            [requests("serde"), requests("tokio"), requests("rand")],
            [1, 1, 1]
        );
        // The same list again: nothing to do, and nothing to draw again.
        let before = published.get();
        picked.set(vec!["rand", "tokio", "rand"]);
        assert_eq!(published.get(), before);

        // Taken out and put back: fetched again. Twice in the list: once.
        picked.set(vec!["serde", "rand", "serde"]);
        assert_eq!(states(), ["loading", "1", "loading"]);
        all_settled(&tables).await;
        assert_eq!(states(), ["1", "1", "1"]);
        assert_eq!(requests("serde"), 2);

        picked.set(vec![]);
        assert_eq!(tables.get(), vec![]);
        assert_eq!(sent().matches("url").count(), 4);
    })
    .await;
}

/// The answers are in the list's order, whichever comes first, and one that
/// comes after its request was taken out is not used. A failure is one
/// answer's own.
#[cfg(feature = "csv")]
#[wasm_bindgen_test]
async fn test_fetch_tables_answers_in_order_and_fails_one_by_one() {
    let url = |value: &str| csv_url(&format!("n\n{value}"));
    let urls = Signal::new(vec![url("one")]);
    let tables = fetch_tables(&urls);
    let together = tables.map(|tables| Loadable::all(tables));
    assert!(together.get().is_loading());
    // "one" is on its way when it is taken out, "two" when it moves.
    urls.set(vec![url("two")]);
    urls.set(vec![String::new(), url("three"), url("two")]);
    assert_eq!(first_cells(&tables.get()), ["idle", "loading", "loading"]);
    let settled = all_settled(&tables).await;
    assert_eq!(first_cells(&settled), ["idle", "three", "two"]);
    assert_eq!(together.get(), Loadable::Idle);
    sleep(50).await;
    assert_eq!(first_cells(&tables.get()), ["idle", "three", "two"]);

    let missing = "/definitely-not-here-dappr.csv".to_string();
    urls.set(vec![url("two"), missing, url("three")]);
    let settled = all_settled(&tables).await;
    assert_eq!(first_cells(&settled), ["two", "failed", "three"]);
    assert_eq!(together.get().error(), settled[1].error());
    urls.set(vec![url("two"), url("three")]);
    assert_eq!(together.get().ready().map(Vec::len), Some(2));

    // Nobody uses the answers any more: the list is no longer followed.
    assert_eq!(urls.subscriber_count(), 1);
    drop((tables, together));
    assert_eq!(urls.subscriber_count(), 0);
}

/// A fixed list, written as it comes: URLs or requests, for tables or text.
#[wasm_bindgen_test]
async fn test_fetch_texts_takes_urls_or_requests() {
    with_recorded_fetch(|| async {
        let texts = fetch_texts(&["/a.txt", "/b.txt"]);
        let texts = all_settled(&texts).await;
        assert_eq!(texts, vec![Loadable::Ready("a,b\n1,2\n3,4".to_string()); 2]);

        let ask = |year: i32| Request::post("/api").body(year.to_string());
        let asked = fetch_texts(vec![ask(2025), ask(2026), ask(2025)]);
        assert_eq!(all_settled(&asked).await.len(), 3);
        // The same address with another body is another request.
        assert_eq!(sent().matches("/api").count(), 2);
    })
    .await;
}
