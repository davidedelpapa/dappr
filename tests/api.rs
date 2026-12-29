//! The public API, written down: every public function used once, with its
//! exact types. Nothing here runs; it only has to compile.
//!
//! An app written for 0.1.0 has to build with every 0.1.x, so a line in this
//! file may be added, for something new, but not changed or removed: a line
//! that stops compiling is a breaking change, and waits for 0.2.0. A function
//! that takes more than before (`&str`, then anything that is text) still
//! compiles here, as it does in an app.
//!
//! `scripts/api-check.sh` looks at the rest: what is gone from the prelude,
//! a trait a type no longer has, a new variant in an enum apps match on. It
//! does not see types that change, which is why this file is here.
#![cfg(all(feature = "all", not(target_arch = "wasm32")))]
#![allow(
    dead_code,
    unused_macros,
    clippy::let_unit_value,
    clippy::too_many_arguments
)]
use std::borrow::Cow;
use std::cmp::Ordering;
use std::error::Error;
use std::fmt::{Debug, Display};
use std::ops::Deref;
use std::rc::Rc;
use std::str::FromStr;
use std::sync::Arc;

use dappr::app::MainReturn;
use dappr::app::layout::{FOOTER_ID, SIDEBAR_ID};
use dappr::components::markdown::{MathDisplay, latex_to_mathml, markdown_to_html};
use dappr::components::table::DEFAULT_MAX_ROWS;
use dappr::data::join::JoinOn;
use dappr::data::table::{IntoColumns, IntoRow};
use dappr::prelude::*;
use dappr::web_sys::{self, CanvasRenderingContext2d, HtmlCanvasElement, HtmlElement};
use ndarray::Array2;
use serde::Serialize;

/// A value of any type, to call a function with.
fn any<T>() -> T {
    unreachable!("nothing here runs")
}

// ---- Functions, type by type --------------------------------------------------

fn container() {
    let _: Container = Container::middle(any::<Container>());
}

fn tab() {
    let _: () = Tab::select(any::<&Tab>());
    let _: Signal<bool> = Tab::shown(any::<&Tab>());
}

fn dapp<
    Data: IntoSignal<DTable>,
    Cols: IntoColumns,
    Label: IntoSignal<String>,
    Float: Into<f64>,
    Int: Into<i64>,
    Look: IntoSignal<Theme>,
>() {
    let _: Signal<String> = Dapp::query_param(any::<&Dapp>(), any::<&str>());
    let _: Table = Dapp::table(any::<&Dapp>(), any::<Data>());
    let _: Chart = Dapp::line_chart(any::<&Dapp>(), any::<Data>(), any::<&str>(), any::<Cols>());
    let _: Chart = Dapp::area_chart(any::<&Dapp>(), any::<Data>(), any::<&str>(), any::<Cols>());
    let _: Chart = Dapp::histogram(any::<&Dapp>(), any::<Data>(), any::<&str>());
    let _: Chart = Dapp::bar_chart(any::<&Dapp>(), any::<Data>(), any::<&str>(), any::<Cols>());
    let _: Chart = Dapp::scatter_chart(any::<&Dapp>(), any::<Data>(), any::<&str>(), any::<Cols>());
    let _: Metric = Dapp::metric(any::<&Dapp>(), any::<&str>(), any::<Label>());
    let _: Svg = Dapp::svg(any::<&Dapp>(), any::<Label>());
    let _: Canvas = Dapp::canvas(any::<&Dapp>(), any::<u32>(), any::<u32>());
    let _: Field<String> = Dapp::text_input(any::<&Dapp>(), any::<&str>());
    let _: Field<String> = Dapp::textarea(any::<&Dapp>(), any::<&str>());
    let _: Field<f64> = Dapp::number(any::<&Dapp>(), any::<&str>(), any::<Float>());
    let _: Field<f64> = Dapp::slider(
        any::<&Dapp>(),
        any::<&str>(),
        any::<Float>(),
        any::<Float>(),
        any::<Float>(),
    );
    let _: Field<i64> = Dapp::integer(any::<&Dapp>(), any::<&str>(), any::<Int>());
    let _: Field<i64> = Dapp::integer_slider(
        any::<&Dapp>(),
        any::<&str>(),
        any::<Int>(),
        any::<Int>(),
        any::<Int>(),
    );
    let _: Field<bool> = Dapp::checkbox(any::<&Dapp>(), any::<&str>(), any::<bool>());
    let _: Field<bool> = Dapp::switch(any::<&Dapp>(), any::<&str>(), any::<bool>());
    let _: Field<Option<UploadedFile>> = Dapp::file_upload(any::<&Dapp>(), any::<&str>());
    let _: Button = Dapp::button(any::<&Dapp>(), any::<Label>());
    let _: Button = Dapp::copy_button(any::<&Dapp>(), any::<Label>(), any::<Label>());
    let _: () = Dapp::clear(any::<&Dapp>());
    let _: Container = Dapp::container(any::<&Dapp>());
    let _: Container = Dapp::section(any::<&Dapp>());
    let _: Vec<Container> = Dapp::columns_n(any::<&Dapp>(), any::<usize>());
    let _: Container = Dapp::card(any::<&Dapp>());
    let _: Container = Dapp::card_titled(any::<&Dapp>(), any::<Label>());
    let _: Container = Dapp::expander(any::<&Dapp>(), any::<Label>());
    let _: Container = Dapp::expander_open(any::<&Dapp>(), any::<Label>());
    let _: Nav = Dapp::nav(any::<&Dapp>());
    let _: () = Dapp::page_width(any::<&Dapp>(), any::<PageWidth>());
    let _: Container = Dapp::sidebar(any::<&Dapp>());
    let _: Container = Dapp::footer(any::<&Dapp>());
    let _: Notice = Dapp::error(any::<&Dapp>(), any::<Label>());
    let _: Notice = Dapp::warning(any::<&Dapp>(), any::<Label>());
    let _: Notice = Dapp::info(any::<&Dapp>(), any::<Label>());
    let _: Notice = Dapp::success(any::<&Dapp>(), any::<Label>());
    let _: Markdown = Dapp::markdown(any::<&Dapp>(), any::<Label>());
    let _: Markdown = Dapp::markdown_with_html(any::<&Dapp>(), any::<Label>());
    let _: Latex = Dapp::latex(any::<&Dapp>(), any::<Label>());
    let _: Text = Dapp::title(any::<&Dapp>(), any::<Label>());
    let _: Text = Dapp::subtitle(any::<&Dapp>(), any::<Label>());
    let _: Text = Dapp::header(any::<&Dapp>(), any::<Label>());
    let _: Text = Dapp::subheader(any::<&Dapp>(), any::<Label>());
    let _: Text = Dapp::text(any::<&Dapp>(), any::<Label>());
    let _: Text = Dapp::caption(any::<&Dapp>(), any::<Label>());
    let _: Link = Dapp::link(any::<&Dapp>(), any::<Label>(), any::<Label>());
    let _: RawHtml = Dapp::html(any::<&Dapp>(), any::<Label>());
    let _: RawHtml = Dapp::sanitized_html(any::<&Dapp>(), any::<Label>(), any::<Sanitize>());
    let _: () = Dapp::set_theme(any::<&Dapp>(), any::<Look>());
    let _: Signal<bool> = Dapp::dark_mode(any::<&Dapp>());
    let _: Field<bool> = Dapp::theme_switch(any::<&Dapp>(), any::<&str>());
    let _: Dapp = Dapp::new();
    let _: () = Dapp::style(any::<&Dapp>(), any::<&str>());
}

fn dapp_load_status<T: Clone + 'static>() {
    let _: LoadStatus = Dapp::load_status(any::<&Dapp>(), any::<&Signal<Loadable<T>>>());
}

fn dapp_select<T: Display + Clone + PartialEq + 'static>() {
    let _: Field<T> = Dapp::select(any::<&Dapp>(), any::<&str>(), any::<&[T]>());
}

fn dapp_radio<T: Display + Clone + PartialEq + 'static>() {
    let _: Field<T> = Dapp::radio(any::<&Dapp>(), any::<&str>(), any::<&[T]>());
}

fn dapp_multiselect<T: Display + Clone + PartialEq + 'static, Many: IntoSignal<Vec<T>>>() {
    let _: MultiSelect<T> = Dapp::multiselect(any::<&Dapp>(), any::<&str>(), any::<Many>());
}

fn dapp_columns<const N: usize>() {
    let _: [Container; N] = Dapp::columns(any::<&Dapp>());
}

fn dapp_columns_weighted<const N: usize>() {
    let _: [Container; N] = Dapp::columns_weighted(any::<&Dapp>(), any::<[u32; N]>());
}

fn dapp_tabs<const N: usize>() {
    let _: [Tab; N] = Dapp::tabs(any::<&Dapp>(), any::<[&str; N]>());
}

fn dapp_tabs_in_address<const N: usize>() {
    let _: [Tab; N] = Dapp::tabs_in_address(any::<&Dapp>(), any::<&str>(), any::<[&str; N]>());
}

fn dapp_with<R, Call: FnOnce(&Dapp) -> R>() {
    let _: R = Dapp::with(any::<&Dapp>(), any::<Call>());
}

fn trait_main_return<This: MainReturn>() {
    let _: () = This::show_on(any::<This>(), any::<&Dapp>());
}

fn fn_parse_date() {
    let _: Option<f64> = parse_date(any::<&str>());
}

fn fn_parse_date_with() {
    let _: Option<f64> = parse_date_with(any::<&str>(), any::<&str>());
}

fn fn_format_compact() {
    let _: String = format_compact(any::<f64>());
}

fn fn_format_value() {
    let _: String = format_value(any::<f64>());
}

fn dispatcher<Call: FnMut() + 'static>() {
    let _: Dispatcher = Dispatcher::new();
    let _: () = Dispatcher::dispatch(any::<&Dispatcher>());
    let _: Subscription = Dispatcher::subscribe(any::<&Dispatcher>(), any::<Call>());
}

fn signal<T: Clone + 'static, Call: FnOnce(&mut T)>() {
    let _: Signal<T> = Signal::<T>::new(any::<T>());
    let _: () = Signal::<T>::set(any::<&Signal<T>>(), any::<T>());
    let _: () = Signal::<T>::update(any::<&Signal<T>>(), any::<Call>());
    let _: T = Signal::<T>::get(any::<&Signal<T>>());
    let _: WeakSignal<T> = Signal::<T>::downgrade(any::<&Signal<T>>());
    let _: () = Signal::<T>::keep(any::<&Signal<T>>(), any::<Subscription>());
    let _: Signal<T> = Signal::<T>::debounced(any::<&Signal<T>>(), any::<u32>());
    let _: usize = Signal::<T>::subscriber_count(any::<&Signal<T>>());
    let _: () = Signal::<T>::set_after_delay(any::<&Signal<T>>(), any::<T>(), any::<u32>());
}

fn signal_subscribe<T: Clone + 'static, F: FnMut(&T) + 'static>() {
    let _: Subscription = Signal::<T>::subscribe(any::<&Signal<T>>(), any::<F>());
}

fn signal_map<T: Clone + 'static, U: Clone + 'static, F: Fn(&T) -> U + 'static>() {
    let _: Signal<U> = Signal::<T>::map(any::<&Signal<T>>(), any::<F>());
}

fn signal_zip<T: Clone + 'static, U: Clone + 'static>() {
    let _: Signal<(T, U)> = Signal::<T>::zip(any::<&Signal<T>>(), any::<&Signal<U>>());
}

fn signal_distinct<T: Clone + 'static + PartialEq>() {
    let _: Signal<T> = Signal::<T>::distinct(any::<&Signal<T>>());
}

fn signal_display<T: Clone + 'static + Display>() {
    let _: Signal<String> = Signal::<T>::display(any::<&Signal<T>>());
}

fn weak_signal<T>() {
    let _: Option<Signal<T>> = WeakSignal::<T>::upgrade(any::<&WeakSignal<T>>());
}

fn subscription() {
    let _: () = Subscription::detach(any::<Subscription>());
}

fn button<Flag: IntoSignal<bool>, Call: Fn() + 'static>() {
    let _: Button = Button::disabled(any::<Button>(), any::<Flag>());
    let _: () = Button::set_disabled(any::<&Button>(), any::<Flag>());
    let _: () = Button::pressed(any::<&Button>(), any::<Call>());
    let _: Signal<u32> = Button::clicks(any::<&Button>());
}

fn chart<Label: IntoSignal<String>>() {
    let _: Chart = Chart::title(any::<Chart>(), any::<Label>());
    let _: Chart = Chart::x_label(any::<Chart>(), any::<Label>());
    let _: Chart = Chart::y_label(any::<Chart>(), any::<Label>());
    let _: Chart = Chart::height(any::<Chart>(), any::<u32>());
    let _: Chart = Chart::stacked(any::<Chart>());
    let _: Chart = Chart::horizontal(any::<Chart>());
    let _: Chart = Chart::date_format(any::<Chart>(), any::<&str>());
    let _: Chart = Chart::time_in_utc(any::<Chart>());
    let _: Chart = Chart::time_offset(any::<Chart>(), any::<&str>());
    let _: Chart = Chart::bins(any::<Chart>(), any::<usize>());
    let _: Chart = Chart::log_y(any::<Chart>());
    let _: Chart = Chart::log_x(any::<Chart>());
    let _: Chart = Chart::series_by(any::<Chart>(), any::<&str>());
    let _: Chart = Chart::format(any::<Chart>(), any::<Format>());
    let _: Chart = Chart::show_data(any::<Chart>(), any::<bool>());
    let _: Signal<DTable> = Chart::data(any::<&Chart>());
}

fn chart_series_order<S: Display + Clone + 'static, Many: IntoSignal<Vec<S>>>() {
    let _: Chart = Chart::series_order(any::<Chart>(), any::<Many>());
}

fn svg() {
    let _: Signal<String> = Svg::source(any::<&Svg>());
}

fn canvas<Call: FnOnce(&Canvas)>() {
    let _: &HtmlCanvasElement = Canvas::canvas(any::<&Canvas>());
    let _: String = Canvas::id(any::<&Canvas>());
    let _: CanvasRenderingContext2d = Canvas::context_2d(any::<&Canvas>());
    let _: () = Canvas::clear(any::<&Canvas>());
    let _: () = Canvas::draw(any::<&Canvas>(), any::<Call>());
}

fn canvas_draw_on<T: Clone + 'static, Call: Fn(&Canvas, &T) + 'static>() {
    let _: () = Canvas::draw_on(any::<&Canvas>(), any::<&Signal<T>>(), any::<Call>());
}

fn field<T: Clone + 'static, V: Into<T>, Call: FnOnce(&mut T), Flag: IntoSignal<bool>>() {
    let _: Signal<T> = Field::<T>::value(any::<&Field<T>>());
    let _: T = Field::<T>::get(any::<&Field<T>>());
    let _: () = Field::<T>::set(any::<&Field<T>>(), any::<V>());
    let _: () = Field::<T>::update(any::<&Field<T>>(), any::<Call>());
    let _: Field<T> = Field::<T>::with_value(any::<Field<T>>(), any::<V>());
    let _: Field<T> = Field::<T>::disabled(any::<Field<T>>(), any::<Flag>());
    let _: () = Field::<T>::set_disabled(any::<&Field<T>>(), any::<Flag>());
    let _: &HtmlElement = Field::<T>::control(any::<&Field<T>>());
}

fn field_string<Call: Fn(&str) -> String + 'static>() {
    let _: Field<String> = Field::<String>::placeholder(any::<Field<String>>(), any::<&str>());
    let _: Field<String> = Field::<String>::match_as(any::<Field<String>>(), any::<Call>());
    let _: Field<String> = Field::<String>::rows(any::<Field<String>>(), any::<u32>());
}

fn field_suggest<S: Display + Clone + 'static, Many: IntoSignal<Vec<S>>>() {
    let _: Field<String> = Field::<String>::suggest(any::<Field<String>>(), any::<Many>());
}

fn field_f64<Float: Into<f64>>() {
    let _: Field<f64> = Field::<f64>::min(any::<Field<f64>>(), any::<Float>());
    let _: Field<f64> = Field::<f64>::max(any::<Field<f64>>(), any::<Float>());
    let _: Field<f64> = Field::<f64>::step(any::<Field<f64>>(), any::<Float>());
}

fn field_i64<Int: Into<i64>>() {
    let _: Field<i64> = Field::<i64>::min(any::<Field<i64>>(), any::<Int>());
    let _: Field<i64> = Field::<i64>::max(any::<Field<i64>>(), any::<Int>());
    let _: Field<i64> = Field::<i64>::step(any::<Field<i64>>(), any::<Int>());
}

fn field_option_uploadedfile() {
    let _: Field<Option<UploadedFile>> =
        Field::<Option<UploadedFile>>::accept(any::<Field<Option<UploadedFile>>>(), any::<&str>());
    let _: Signal<Loadable<DTable>> =
        Field::<Option<UploadedFile>>::table(any::<&Field<Option<UploadedFile>>>());
}

fn field_2<T: Clone + PartialEq + Display + FromStr + 'static>() {
    let _: Field<T> = Field::<T>::in_address(any::<Field<T>>(), any::<&str>());
}

fn uploaded_file() {
    let _: UploadedFile = UploadedFile::new(any::<&str>(), any::<&str>(), any::<Vec<u8>>());
    let _: &str = UploadedFile::name(any::<&UploadedFile>());
    let _: &str = UploadedFile::mime(any::<&UploadedFile>());
    let _: &[u8] = UploadedFile::bytes(any::<&UploadedFile>());
    let _: usize = UploadedFile::size(any::<&UploadedFile>());
    let _: String = UploadedFile::text(any::<&UploadedFile>());
    let _: Result<DTable, DataError> = UploadedFile::table(any::<&UploadedFile>());
}

fn fn_latex_to_mathml() {
    let _: String = latex_to_mathml(any::<&str>(), any::<MathDisplay>());
}

fn latex() {
    let _: Signal<String> = Latex::source(any::<&Latex>());
}

fn fn_markdown_to_html() {
    let _: String = markdown_to_html(any::<&str>(), any::<bool>());
}

fn markdown() {
    let _: Signal<String> = Markdown::source(any::<&Markdown>());
}

fn metric<Num: IntoSignal<f64>>() {
    let _: Metric = Metric::delta(any::<Metric>(), any::<Num>(), any::<&str>());
    let _: Metric = Metric::lower_is_better(any::<Metric>());
}

fn multi_select<
    T: Display + Clone + PartialEq + 'static,
    Call: Fn(&str) -> String + 'static,
    Flag: IntoSignal<bool>,
>() {
    let _: MultiSelect<T> = MultiSelect::<T>::match_as(any::<MultiSelect<T>>(), any::<Call>());
    let _: MultiSelect<T> = MultiSelect::<T>::disabled(any::<MultiSelect<T>>(), any::<Flag>());
    let _: MultiSelect<T> = MultiSelect::<T>::placeholder(any::<MultiSelect<T>>(), any::<&str>());
}

fn multi_select_with_value<
    T: Display + Clone + PartialEq + 'static,
    V: Into<T>,
    Items: IntoIterator<Item = V>,
>() {
    let _: MultiSelect<T> = MultiSelect::<T>::with_value(any::<MultiSelect<T>>(), any::<Items>());
}

fn multi_select_2<T: Display + Clone + PartialEq + FromStr + 'static>() {
    let _: MultiSelect<T> = MultiSelect::<T>::in_address(any::<MultiSelect<T>>(), any::<&str>());
}

fn nav<Label: IntoSignal<String>>() {
    let _: Nav = Nav::title(any::<Nav>(), any::<Label>());
    let _: Nav = Nav::link(any::<Nav>(), any::<&str>(), any::<&str>());
    let _: NavDropdown = Nav::dropdown(any::<&Nav>(), any::<&str>());
    let _: Button = Nav::theme_button(any::<&Nav>());
}

fn nav_dropdown() {
    let _: NavDropdown = NavDropdown::link(any::<NavDropdown>(), any::<&str>(), any::<&str>());
}

fn format<Call: Fn(f64) -> String + 'static>() {
    let _: Format = Format::with(any::<Call>());
    let _: String = Format::apply(any::<&Format>(), any::<f64>());
}

fn table<
    Rows: IntoSignal<usize>,
    Call: Fn(&Row<'_>) -> Option<String> + 'static,
    Call2: Fn(&Row<'_>) + 'static,
>() {
    let _: Signal<DTable> = Table::data(any::<&Table>());
    let _: () = Table::set(any::<&Table>(), any::<DTable>());
    let _: Table = Table::max_rows(any::<Table>(), any::<usize>());
    let _: Table = Table::page_size(any::<Table>(), any::<Rows>());
    let _: Table = Table::sort_by(any::<Table>(), any::<&str>(), any::<bool>());
    let _: Table = Table::search(any::<Table>());
    let _: Table = Table::label(any::<Table>(), any::<&str>(), any::<&str>());
    let _: Table = Table::format(any::<Table>(), any::<&str>(), any::<Format>());
    let _: Table = Table::format_numbers(any::<Table>(), any::<Format>());
    let _: Table = Table::link(any::<Table>(), any::<&str>(), any::<Call>());
    let _: () = Table::row_clicked(any::<&Table>(), any::<Call2>());
    let _: Signal<Option<usize>> = Table::selected(any::<&Table>());
}

fn csv_options() {
    let _: CsvOptions = CsvOptions::new();
    let _: CsvOptions = CsvOptions::delimiter(any::<CsvOptions>(), any::<u8>());
    let _: CsvOptions = CsvOptions::headers(any::<CsvOptions>(), any::<bool>());
    let _: CsvOptions = CsvOptions::flexible(any::<CsvOptions>(), any::<bool>());
    let _: CsvOptions = CsvOptions::trim(any::<CsvOptions>(), any::<bool>());
    let _: CsvOptions = CsvOptions::infer_types(any::<CsvOptions>(), any::<bool>());
    let _: Result<DTable, DataError> = CsvOptions::parse(any::<&CsvOptions>(), any::<&str>());
}

fn fn_fetch_text<Req: IntoSignal<Request>>() {
    let _: Signal<Loadable<String>> = fetch_text(any::<Req>());
}

fn fn_fetch_table<Req: IntoSignal<Request>>() {
    let _: Signal<Loadable<DTable>> = fetch_table(any::<Req>());
}

fn fn_fetch_tables<R: Into<Request> + Clone + 'static, Many: IntoSignal<Vec<R>>>() {
    let _: Signal<Vec<Loadable<DTable>>> = fetch_tables(any::<Many>());
}

fn fn_fetch_texts<R: Into<Request> + Clone + 'static, Many: IntoSignal<Vec<R>>>() {
    let _: Signal<Vec<Loadable<String>>> = fetch_texts(any::<Many>());
}

fn agg() {
    let _: Agg = Agg::count();
    let _: Agg = Agg::sum(any::<&str>());
    let _: Agg = Agg::mean(any::<&str>());
    let _: Agg = Agg::median(any::<&str>());
    let _: Agg = Agg::min(any::<&str>());
    let _: Agg = Agg::max(any::<&str>());
    let _: Agg = Agg::first(any::<&str>());
    let _: Agg = Agg::last(any::<&str>());
    let _: Agg = Agg::n_unique(any::<&str>());
    let _: Agg = Agg::std(any::<&str>());
    let _: Agg = Agg::quantile(any::<&str>(), any::<f64>());
    let _: Agg = Agg::named(any::<Agg>(), any::<&str>());
}

fn group_by<Items: IntoIterator<Item = Agg>, Cols: IntoColumns, Call: FnMut(DTable) -> DTable>() {
    let _: usize = GroupBy::<'_>::n_groups(any::<&GroupBy<'_>>());
    let _: DTable = GroupBy::<'_>::agg(any::<&GroupBy<'_>>(), any::<Items>());
    let _: DTable = GroupBy::<'_>::count(any::<&GroupBy<'_>>());
    let _: DTable = GroupBy::<'_>::sum(any::<&GroupBy<'_>>(), any::<Cols>());
    let _: DTable = GroupBy::<'_>::mean(any::<&GroupBy<'_>>(), any::<Cols>());
    let _: DTable = GroupBy::<'_>::median(any::<&GroupBy<'_>>(), any::<Cols>());
    let _: DTable = GroupBy::<'_>::min(any::<&GroupBy<'_>>(), any::<Cols>());
    let _: DTable = GroupBy::<'_>::max(any::<&GroupBy<'_>>(), any::<Cols>());
    let _: DTable = GroupBy::<'_>::head(any::<&GroupBy<'_>>(), any::<usize>());
    let _: Vec<DTable> = GroupBy::<'_>::tables(any::<&GroupBy<'_>>());
    let _: DTable = GroupBy::<'_>::apply(any::<&GroupBy<'_>>(), any::<Call>());
    let _: DTable =
        GroupBy::<'_>::fill_dates(any::<&GroupBy<'_>>(), any::<&str>(), any::<Period>());
    let _: DTable =
        GroupBy::<'_>::with_window(any::<&GroupBy<'_>>(), any::<&str>(), any::<Window>());
}

fn group_by_fill_dates_between<'a, Date: Into<Option<&'a str>>>() {
    let _: DTable = GroupBy::<'_>::fill_dates_between(
        any::<&GroupBy<'_>>(),
        any::<&str>(),
        any::<Period>(),
        any::<Date>(),
        any::<Date>(),
    );
}

fn trait_join_on<This: JoinOn>() {
    let _: Vec<(String, String)> = This::join_on(any::<This>());
}

fn loadable<T>() {
    let _: Option<&T> = Loadable::<T>::ready(any::<&Loadable<T>>());
    let _: bool = Loadable::<T>::is_loading(any::<&Loadable<T>>());
    let _: Option<&str> = Loadable::<T>::error(any::<&Loadable<T>>());
}

fn loadable_map<T, U, Call: FnOnce(&T) -> U>() {
    let _: Loadable<U> = Loadable::<T>::map(any::<&Loadable<T>>(), any::<Call>());
}

fn loadable_and_then<T, U, E: Display, Call: FnOnce(&T) -> Result<U, E>>() {
    let _: Loadable<U> = Loadable::<T>::and_then(any::<&Loadable<T>>(), any::<Call>());
}

fn loadable_2<T: Clone>() {
    let _: Loadable<Vec<T>> = Loadable::<T>::all(any::<&[Loadable<T>]>());
}

fn loadable_zip<T: Clone, U: Clone>() {
    let _: Loadable<(T, U)> = Loadable::<T>::zip(any::<&Loadable<T>>(), any::<&Loadable<U>>());
}

fn loadable_3<T: Clone + Default>() {
    let _: T = Loadable::<T>::ready_or_default(any::<&Loadable<T>>());
}

fn fn_parse_table() {
    let _: Result<DTable, DataError> = parse_table(any::<&str>(), any::<&str>(), any::<&str>());
}

fn request<Str: Into<String>>() {
    let _: Request = Request::get(any::<Str>());
    let _: Request = Request::post(any::<Str>());
    let _: Request = Request::put(any::<Str>());
    let _: Request = Request::patch(any::<Str>());
    let _: Request = Request::delete(any::<Str>());
    let _: Request = Request::header(any::<Request>(), any::<Str>(), any::<Str>());
    let _: Request = Request::body(any::<Request>(), any::<Str>());
    let _: &str = Request::method(any::<&Request>());
    let _: &str = Request::url(any::<&Request>());
    let _: &[(String, String)] = Request::headers(any::<&Request>());
    let _: Option<&str> = Request::body_text(any::<&Request>());
}

async fn request_send() {
    let _: Result<String, DataError> = Request::send(any::<&Request>()).await;
}

fn request_json<T: Serialize + ?Sized>() {
    let _: Request = Request::json(any::<Request>(), any::<&T>());
}

fn cell() {
    let _: Cell = Cell::parse(any::<&str>());
    let _: Option<f64> = Cell::as_f64(any::<&Cell>());
    let _: Option<&str> = Cell::as_str(any::<&Cell>());
    let _: Option<bool> = Cell::as_bool(any::<&Cell>());
    let _: bool = Cell::is_null(any::<&Cell>());
    let _: Ordering = Cell::compare(any::<&Cell>(), any::<&Cell>());
}

fn trait_into_row<This: IntoRow>() {
    let _: Vec<Cell> = This::into_row(any::<This>());
}

fn dcolumn() {
    let _: DColumn = DColumn::new(any::<&str>());
    let _: &str = DColumn::name(any::<&DColumn>());
    let _: () = DColumn::set_name(any::<&mut DColumn>(), any::<&str>());
    let _: &[Cell] = DColumn::cells(any::<&DColumn>());
    let _: usize = DColumn::len(any::<&DColumn>());
    let _: bool = DColumn::is_empty(any::<&DColumn>());
    let _: Vec<f64> = DColumn::numbers(any::<&DColumn>());
    let _: bool = DColumn::is_numeric(any::<&DColumn>());
    let _: f64 = DColumn::sum(any::<&DColumn>());
    let _: Option<f64> = DColumn::mean(any::<&DColumn>());
    let _: Option<f64> = DColumn::min(any::<&DColumn>());
    let _: Option<f64> = DColumn::max(any::<&DColumn>());
    let _: Option<f64> = DColumn::median(any::<&DColumn>());
    let _: Option<f64> = DColumn::quantile(any::<&DColumn>(), any::<f64>());
    let _: Option<f64> = DColumn::std(any::<&DColumn>());
    let _: usize = DColumn::count(any::<&DColumn>());
    let _: usize = DColumn::n_unique(any::<&DColumn>());
    let _: Vec<Cell> = DColumn::unique(any::<&DColumn>());
    let _: DTable = DColumn::value_counts(any::<&DColumn>());
}

fn dcolumn_from_values<T: Into<Cell>, Items: IntoIterator<Item = T>>() {
    let _: DColumn = DColumn::from_values(any::<&str>(), any::<Items>());
}

fn dcolumn_push<T: Into<Cell>>() {
    let _: () = DColumn::push(any::<&mut DColumn>(), any::<T>());
}

fn trait_into_columns<This: IntoColumns>() {
    let _: Vec<String> = This::into_columns(any::<This>());
}

fn dtable<
    Cols: IntoColumns,
    Items: IntoIterator<Item = Agg>,
    Keys: JoinOn,
    Value: Into<Cell>,
    Values: IntoRow,
    Call: Fn(&Row<'_>) -> bool,
>() {
    let _: Result<DTable, DataError> = DTable::from_csv(any::<&str>());
    let _: Result<DTable, DataError> = DTable::from_tsv(any::<&str>());
    let _: GroupBy<'_> = DTable::group_by(any::<&DTable>(), any::<Cols>());
    let _: DTable = DTable::agg(any::<&DTable>(), any::<Items>());
    let _: DTable = DTable::join(any::<&DTable>(), any::<&DTable>(), any::<Keys>());
    let _: DTable = DTable::left_join(any::<&DTable>(), any::<&DTable>(), any::<Keys>());
    let _: DTable = DTable::outer_join(any::<&DTable>(), any::<&DTable>(), any::<Keys>());
    let _: Result<DTable, DataError> = DTable::from_json(any::<&str>());
    let _: Result<DTable, DataError> = DTable::from_json_at(any::<&str>(), any::<&str>());
    let _: DTable = DTable::rename(any::<&DTable>(), any::<&str>(), any::<&str>());
    let _: DTable = DTable::drop(any::<&DTable>(), any::<Cols>());
    let _: DTable = DTable::distinct(any::<&DTable>());
    let _: DTable = DTable::drop_missing(any::<&DTable>(), any::<Cols>());
    let _: DTable = DTable::fill_missing(any::<&DTable>(), any::<&str>(), any::<Value>());
    let _: DTable = DTable::fill_forward(any::<&DTable>(), any::<&str>());
    let _: DTable = DTable::tail(any::<&DTable>(), any::<usize>());
    let _: DTable = DTable::slice(any::<&DTable>(), any::<usize>(), any::<usize>());
    let _: DTable = DTable::append(any::<&DTable>(), any::<&DTable>());
    let _: DTable = DTable::describe(any::<&DTable>());
    let _: DTable = DTable::pivot(
        any::<&DTable>(),
        any::<Cols>(),
        any::<&str>(),
        any::<&str>(),
    );
    let _: DTable =
        DTable::pivot_with(any::<&DTable>(), any::<Cols>(), any::<&str>(), any::<Agg>());
    let _: DTable = DTable::unpivot(
        any::<&DTable>(),
        any::<Cols>(),
        any::<&str>(),
        any::<&str>(),
    );
    let _: DTable = DTable::new();
    let _: DTable = DTable::with_columns(any::<&[&str]>());
    let _: &str = DTable::title(any::<&DTable>());
    let _: () = DTable::set_title(any::<&mut DTable>(), any::<&str>());
    let _: DTable = DTable::titled(any::<DTable>(), any::<&str>());
    let _: usize = DTable::n_rows(any::<&DTable>());
    let _: usize = DTable::n_cols(any::<&DTable>());
    let _: bool = DTable::is_empty(any::<&DTable>());
    let _: Vec<String> = DTable::headers(any::<&DTable>());
    let _: () = DTable::set_headers(any::<&mut DTable>(), any::<&[&str]>());
    let _: &[DColumn] = DTable::columns(any::<&DTable>());
    let _: Option<&DColumn> = DTable::column(any::<&DTable>(), any::<&str>());
    let _: () = DTable::new_column(any::<&mut DTable>(), any::<&str>());
    let _: () = DTable::push_column(any::<&mut DTable>(), any::<DColumn>());
    let _: () = DTable::push_row(any::<&mut DTable>(), any::<Values>());
    let _: Option<&Cell> = DTable::get(any::<&DTable>(), any::<usize>(), any::<&str>());
    let _: Option<Row<'_>> = DTable::row(any::<&DTable>(), any::<usize>());
    let _: &mut dyn Iterator<Item = Row<'_>> = &mut DTable::rows(any::<&DTable>());
    let _: DTable = DTable::filter(any::<&DTable>(), any::<Call>());
    let _: DTable = DTable::sort_by(any::<&DTable>(), any::<Cols>(), any::<bool>());
    let _: DTable = DTable::head(any::<&DTable>(), any::<usize>());
    let _: DTable = DTable::select(any::<&DTable>(), any::<Cols>());
    let _: DTable = DTable::dates_to(any::<&DTable>(), any::<&str>(), any::<Period>());
    let _: DTable = DTable::read_dates(any::<&DTable>(), any::<&str>(), any::<&str>());
    let _: DTable = DTable::fill_dates(any::<&DTable>(), any::<&str>(), any::<Period>());
    let _: DTable = DTable::with_window(any::<&DTable>(), any::<&str>(), any::<Window>());
}

fn dtable_with_column<T: Into<Cell>, Call: Fn(&Row<'_>) -> T>() {
    let _: DTable = DTable::with_column(any::<&DTable>(), any::<&str>(), any::<Call>());
}

fn dtable_from_ndarray<T: Clone + Into<Cell>>() {
    let _: DTable = DTable::from_ndarray(any::<&Array2<T>>());
}

fn dtable_fill_dates_between<'a, Date: Into<Option<&'a str>>>() {
    let _: DTable = DTable::fill_dates_between(
        any::<&DTable>(),
        any::<&str>(),
        any::<Period>(),
        any::<Date>(),
        any::<Date>(),
    );
}

fn row() {
    let _: usize = Row::<'static>::index(any::<&Row<'static>>());
    let _: Option<&'static Cell> = Row::<'static>::get(any::<&Row<'static>>(), any::<&str>());
    let _: Option<f64> = Row::<'static>::number(any::<&Row<'static>>(), any::<&str>());
    let _: Option<&'static str> = Row::<'static>::text(any::<&Row<'static>>(), any::<&str>());
    let _: Option<bool> = Row::<'static>::bool(any::<&Row<'static>>(), any::<&str>());
    let _: Vec<&'static Cell> = Row::<'static>::cells(any::<&Row<'static>>());
}

fn window() {
    let _: Window = Window::cum_sum(any::<&str>());
    let _: Window = Window::diff(any::<&str>());
    let _: Window = Window::pct_change(any::<&str>());
    let _: Window = Window::rolling_mean(any::<&str>(), any::<usize>());
    let _: Window = Window::rolling_sum(any::<&str>(), any::<usize>());
    let _: Window = Window::lag(any::<&str>(), any::<usize>());
    let _: Window = Window::rank(any::<&str>(), any::<bool>());
    let _: Window = Window::share(any::<&str>());
}

fn event() {
    let _: Option<String> = Event::key(any::<&Event>());
    let _: Option<String> = Event::code(any::<&Event>());
    let _: bool = Event::ctrl(any::<&Event>());
    let _: bool = Event::shift(any::<&Event>());
    let _: bool = Event::alt(any::<&Event>());
    let _: bool = Event::meta(any::<&Event>());
    let _: Option<f64> = Event::x(any::<&Event>());
    let _: Option<f64> = Event::y(any::<&Event>());
    let _: Option<MouseButton> = Event::button(any::<&Event>());
    let _: Option<String> = Event::value(any::<&Event>());
    let _: () = Event::prevent_default(any::<&Event>());
    let _: () = Event::stop_propagation(any::<&Event>());
    let _: &web_sys::Event = Event::raw(any::<&Event>());
}

fn trait_component<
    This: Component,
    F: 'static + FnMut(Event),
    Flag: IntoSignal<bool>,
    Float: Into<f64>,
    Label: IntoSignal<String>,
>() {
    let _: &HtmlElement = This::element(any::<&This>());
    let _: () = This::set_id(any::<&This>(), any::<&str>());
    let _: () = This::add_class(any::<&This>(), any::<&str>());
    let _: () = This::remove_class(any::<&This>(), any::<&str>());
    let _: () = This::set_attribute(any::<&This>(), any::<&str>(), any::<&str>());
    let _: Option<String> = This::get_attribute(any::<&This>(), any::<&str>());
    let _: Subscription = This::add_event_listener(any::<&This>(), any::<&str>(), any::<F>());
    let _: This = This::visible(any::<This>(), any::<Flag>());
    let _: This = This::centered(any::<This>());
    let _: This = This::max_width(any::<This>(), any::<Float>());
    let _: () = This::unmount(any::<&This>());
    let _: () = This::bind_text(any::<&This>(), any::<Label>());
}

// ---- What the types are -------------------------------------------------------

fn component<T: Component + Clone + Debug>() {}

fn components<T: Clone + Debug + 'static>() {
    component::<Button>();
    component::<Canvas>();
    component::<Chart>();
    component::<Container>();
    component::<Field<T>>();
    component::<Latex>();
    component::<Link>();
    component::<LoadStatus>();
    component::<Markdown>();
    component::<Metric>();
    component::<MultiSelect<T>>();
    component::<Nav>();
    component::<NavDropdown>();
    component::<Notice>();
    component::<RawHtml>();
    component::<Svg>();
    component::<Table>();
    component::<Text>();
}

/// A container is filled as the page is, a tab as a container, and a
/// multi-select is the field of the values picked.
fn stands_for<T: Clone + 'static>() {
    fn is<A: Deref<Target = B>, B>() {}
    is::<Container, Dapp>();
    is::<Tab, Container>();
    is::<MultiSelect<T>, Field<Vec<T>>>();
}

fn traits<T: Clone + Debug + PartialEq + 'static>() {
    fn value<A: Clone + Debug + PartialEq>() {}
    value::<Agg>();
    value::<Cell>();
    value::<DColumn>();
    value::<DTable>();
    value::<DataError>();
    value::<Loadable<T>>();
    value::<MathDisplay>();
    value::<MouseButton>();
    value::<PageWidth>();
    value::<Period>();
    value::<Request>();
    value::<Sanitize>();
    value::<Theme>();
    value::<UploadedFile>();
    value::<Window>();

    fn handle<A: Clone + Debug>() {}
    handle::<CsvOptions>();
    handle::<Dapp>();
    handle::<Dispatcher>();
    handle::<Event>();
    handle::<Format>();
    handle::<Row<'static>>();
    handle::<Signal<T>>();
    handle::<Tab>();
    handle::<WeakSignal<T>>();

    fn text<A: Display>() {}
    text::<Cell>();
    text::<DTable>();
    text::<DataError>();
    text::<Theme>();

    fn default<A: Default>() {}
    default::<CsvOptions>();
    default::<DTable>();
    default::<Dapp>();
    default::<Dispatcher>();
    default::<PageWidth>();
    default::<Theme>();

    fn error<A: Error>() {}
    error::<DataError>();
}

fn constants() {
    let _: &str = FOOTER_ID;
    let _: &str = SIDEBAR_ID;
    let _: usize = DEFAULT_MAX_ROWS;
    let _: &str = dappr::PICO_STYLE::container;
}

/// The enums an app can match on without a `_ =>` arm, and what the
/// variants of the others hold.
fn variants(
    load: Loadable<u8>,
    button: MouseButton,
    math: MathDisplay,
    cell: Cell,
    error: DataError,
) {
    fn holds<T>(_: T) {}

    match load {
        Loadable::Idle | Loadable::Loading => (),
        Loadable::Ready(value) => holds::<u8>(value),
        Loadable::Failed(reason) => holds::<String>(reason),
    }
    match button {
        MouseButton::Main | MouseButton::Middle | MouseButton::Secondary => (),
        MouseButton::Back | MouseButton::Forward => (),
        MouseButton::Other(number) => holds::<i16>(number),
    }
    match math {
        MathDisplay::Block | MathDisplay::Inline => (),
    }
    match cell {
        Cell::Null => (),
        Cell::Bool(value) => holds::<bool>(value),
        Cell::Number(value) => holds::<f64>(value),
        Cell::Text(value) => holds::<Rc<str>>(value),
        _ => (),
    }
    match error {
        DataError::Csv(reason)
        | DataError::Json(reason)
        | DataError::Shape(reason)
        | DataError::Unsupported(reason)
        | DataError::Fetch(reason) => holds::<String>(reason),
        _ => (),
    }
    let _ = [
        Format::Compact,
        Format::Decimals(any::<usize>()),
        Format::Percent(any::<usize>()),
    ];
    let _ = [PageWidth::Narrow, PageWidth::Normal, PageWidth::Full];
    let _ = [
        Period::Day,
        Period::Week,
        Period::Month,
        Period::Quarter,
        Period::Year,
    ];
    let _ = [Sanitize::None, Sanitize::Basic, Sanitize::Relaxed];
    let _ = [
        Sanitize::Restricted,
        Sanitize::Untrusted,
        Sanitize::RemoveAll,
    ];
    let _ = [Theme::System, Theme::Light, Theme::Dark];
}

// ---- What an argument can be --------------------------------------------------

/// `$to`: each type `$from` can be given where it is asked for.
macro_rules! given {
    ($wanted:path: $($from:ty),* $(,)?) => {{
        fn accepts<A: $wanted>() {}
        $(accepts::<$from>();)*
    }};
}

/// Each `$t`, a Signal of it, and a reference to one.
macro_rules! given_or_signal {
    ($wanted:path: $($t:ty),* $(,)?) => {{
        given!($wanted: $($t, Signal<$t>, &Signal<$t>),*);
    }};
}

/// Anything that can follow a Signal takes the value, a reference to it, a
/// Signal or a reference to one.
fn a_value_or_a_signal<T: Clone + 'static, const N: usize>() {
    fn accepts<T, A: IntoSignal<T>>() {}
    accepts::<T, T>();
    accepts::<T, &T>();
    accepts::<T, Signal<T>>();
    accepts::<T, &Signal<T>>();
    accepts::<Vec<T>, &[T]>();
    accepts::<Vec<T>, &[T; N]>();
}

fn arguments() {
    given!(IntoSignal<String>: &str, &&str, String, &String, &Cow<'_, str>, &Rc<str>, &Arc<str>, &Box<str>);
    given!(IntoSignal<String>: Signal<&'static str>, &Signal<&'static str>);
    given_or_signal!(IntoSignal<String>:
        f64, f32, i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, bool, char);
    given_or_signal!(IntoSignal<f64>: f64, f32, i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
    given_or_signal!(IntoSignal<DTable>: DTable);
    given!(IntoSignal<DTable>: Signal<Loadable<DTable>>, &Signal<Loadable<DTable>>);
    given_or_signal!(IntoSignal<Request>: Request, String, &'static str);
    given!(IntoSignal<Request>: &str, &String);

    given!(Into<Request>: &str, String, &String);
    given!(Into<Cell>: f64, f32, i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
    given!(Into<Cell>: bool, &str, String, &String, Rc<str>, Option<f64>, Option<&str>);
    given!(Into<Loadable<u8>>: Result<u8, DataError>, Result<u8, String>);

    given!(IntoColumns: &str, String, &String, &[&str], &[&str; 2], &[String]);
    given!(IntoColumns: Vec<String>, &Vec<String>, Vec<&str>, &Vec<&str>);
    given!(JoinOn: &str, (&str, &str), &[&str], &[&str; 2], &[(&str, &str)], &[(&str, &str); 2]);
    given!(IntoRow: Vec<f64>, Vec<Cell>, [&str; 3], (&str, f64));
    given!(IntoRow: (i32,), (i32, i32, i32, i32, i32, i32, i32, i32));

    given!(MainReturn: (), Result<(), DataError>, Result<(), String>);
}

// ---- Macros -------------------------------------------------------------------

fn macros(count: Signal<i32>, name: Signal<String>, load: Signal<Loadable<DTable>>) {
    let _: Text = title!("Crates");
    let _: Text = subtitle!("{} crates", count);
    let _: Text = header!("{}: {}", name, count);
    let _: Text = subheader!(&name);
    let _: Text = text!("{:>4}", count);
    let _: Text = caption!("Crates");
    let _: Markdown = markdown!("*{}*", name);
    let _: Latex = latex!("x^2");
    let _: Signal<String> = live!("{} crates", count);
    let _: Signal<usize> = computed!(count, name => count as usize + name.len());
    let _: Signal<Loadable<usize>> = when_ready!(load => load.n_rows());
    let _: Subscription = count.subscribe(clone!(name => move |_: &i32| name.set(String::new())));
}

#[dappr::main]
fn an_app(dapp: &Dapp) -> Result<(), DataError> {
    dapp.title("The name of the page's element and the attribute do not change");
    Ok(())
}
