//! Macros for Signals and callbacks: values computed from Signals with
//! [`computed!`](crate::computed) and [`live!`](crate::live), from several
//! loads with [`when_ready!`](crate::when_ready), and closures with handles
//! of their own with [`clone!`](crate::clone).
use crate::communication::signals::Signal;

/// A Signal computed from other Signals, recomputed whenever any of them
/// changes.
///
/// List the source signals, then `=>` and an expression. Inside the
/// expression each name is that signal's *current value*.
///
/// ```no_run
/// use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// let price = dapp.number("Price", 10.0).value();
/// let quantity = dapp.slider("Quantity", 1.0, 10.0, 2.0).value();
/// let gift = dapp.checkbox("Gift wrap", false).value();
///
/// let total = computed!(price, quantity, gift => {
///     price * quantity + if gift { 2.0 } else { 0.0 }
/// });
/// dapp.text(live!("Total: {}", total));
/// ```
///
/// A Signal that is not in a variable of its own, such as an input's
/// `.value()` or a `map`, takes a name in the list: `name = expression`.
/// The expression is run once, for the Signal; in the body, `name` is the
/// Signal's current value. Plain names and named expressions mix freely:
///
/// ```no_run
/// use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// let price = dapp.number("Price", 10.0).value();
/// let quantity = dapp.integer("Quantity", 2);
/// let discount = dapp.slider("Discount (%)", 0.0, 50.0, 0.0);
///
/// let total = computed!(
///     price,
///     units = quantity.value(),
///     off = discount.value().map(|percent| percent / 100.0)
///     => price * units as f64 * (1.0 - off)
/// );
/// # let _ = total;
/// ```
///
/// It does the same job as chaining [`Signal::zip`](crate::prelude::Signal::zip)
/// and [`Signal::map`](crate::prelude::Signal::map), without the nested
/// tuples. Like them, the result listens to its sources only while it is in
/// use. Anything else the expression uses (a table to filter, say) is
/// moved into it.
#[macro_export]
macro_rules! computed {
    // Only names: the Signals are variables already.
    ($($signal:ident),+ $(,)? => $body:expr) => {{
        let compute = {
            $(let $signal = $signal.clone();)+
            $crate::prelude::Rc::new(move || {
                $(let $signal = $signal.get();)+
                $body
            })
        };
        let output = $crate::prelude::Signal::new(compute());
        // The output keeps its sources; they reach it through a weak
        // handle, so an output nobody uses any more is freed.
        $({
            let (target, compute) = (output.downgrade(), $crate::prelude::Rc::clone(&compute));
            output.keep($signal.subscribe(move |_| {
                if let Some(output) = target.upgrade() {
                    output.set(compute());
                }
            }));
        })+
        output
    }};

    // Some `name = expression`: gather the list one item at a time, then
    // give each expression its name and go on as above. A plain name is
    // not bound again, so the variable is not moved.
    (@items [$($done:tt)*] => $body:expr) => {
        $crate::computed!(@bind [$($done)*] $body)
    };
    (@items [$($done:tt)*] $name:ident = $source:expr, $($rest:tt)*) => {
        $crate::computed!(@items [$($done)* ($name = $source)] $($rest)*)
    };
    (@items [$($done:tt)*] $name:ident = $source:expr => $body:expr) => {
        $crate::computed!(@bind [$($done)* ($name = $source)] $body)
    };
    (@items [$($done:tt)*] $name:ident, $($rest:tt)*) => {
        $crate::computed!(@items [$($done)* ($name)] $($rest)*)
    };
    (@items [$($done:tt)*] $name:ident => $body:expr) => {
        $crate::computed!(@bind [$($done)* ($name)] $body)
    };
    (@items [$($done:tt)*] $($rest:tt)*) => {
        ::std::compile_error!(
            "computed! lists Signals by name, or as `name = expression`, then `=>` and the \
             value: `computed!(price, units = quantity.value() => price * units as f64)`"
        )
    };
    (@bind [$(($signal:ident $(= $source:expr)?))+] $body:expr) => {{
        $($(let $signal = $source;)?)+
        $crate::computed!($($signal),+ => $body)
    }};

    ($($items:tt)+) => {
        $crate::computed!(@items [] $($items)+)
    };
}

/// A value worked out from several things being loaded, once all of them
/// have arrived: `when_ready!(crates, downloads => ..)`.
///
/// It is [`computed!`](crate::computed) for Signals of
/// [`Loadable`](crate::prelude::Loadable)s, such as what
/// [`fetch_table`](crate::prelude::fetch_table) gives. In the body, each name
/// is that load's value. The result is itself a `Signal<Loadable<_>>`:
///
/// - ready, with the body's value, once every source is ready;
/// - failed as soon as any source fails, with the first one's reason;
/// - loading while any source is loading, and idle while any has not been
///   asked for.
///
/// So one [`load_status`](crate::prelude::Dapp::load_status) covers them all,
/// and the result loads again whenever any source does:
///
/// ```no_run
/// use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// let name = dapp.text_input("Crate").with_value("serde".to_string()).value();
/// let crates = fetch_table("data/crates.csv");
/// let downloads = fetch_table(name.map(|name| format!("data/downloads/{name}.csv")));
///
/// let joined = when_ready!(crates, downloads => {
///     downloads.left_join(&crates, "crate")
/// });
/// dapp.load_status(&joined); // one spinner, one error
/// dapp.table(&joined);
/// ```
///
/// As in `computed!`, a source that is not in a variable of its own takes a
/// name in the list, `name = expression`, and anything else the body uses
/// is moved into it. The body runs only when every source is ready, and
/// gets its own copy of each value.
///
/// To combine two `Loadable` values rather than Signals, use
/// [`Loadable::zip`](crate::prelude::Loadable::zip).
#[macro_export]
macro_rules! when_ready {
    // Only names: the Signals are variables already.
    ($($signal:ident),+ $(,)? => $body:expr) => {
        $crate::computed!($($signal),+ => {
            match $crate::data::load::__not_ready(&[$($signal.map(|_| ())),+]) {
                ::std::option::Option::Some(waiting) => waiting,
                ::std::option::Option::None => {
                    $(
                        let $crate::prelude::Loadable::Ready($signal) = $signal else {
                            ::std::unreachable!()
                        };
                    )+
                    $crate::prelude::Loadable::Ready($body)
                }
            }
        })
    };

    // Some `name = expression`: gather the list one item at a time, then
    // give each expression its name and go on as above.
    (@items [$($done:tt)*] => $body:expr) => {
        $crate::when_ready!(@bind [$($done)*] $body)
    };
    (@items [$($done:tt)*] $name:ident = $source:expr, $($rest:tt)*) => {
        $crate::when_ready!(@items [$($done)* ($name = $source)] $($rest)*)
    };
    (@items [$($done:tt)*] $name:ident = $source:expr => $body:expr) => {
        $crate::when_ready!(@bind [$($done)* ($name = $source)] $body)
    };
    (@items [$($done:tt)*] $name:ident, $($rest:tt)*) => {
        $crate::when_ready!(@items [$($done)* ($name)] $($rest)*)
    };
    (@items [$($done:tt)*] $name:ident => $body:expr) => {
        $crate::when_ready!(@bind [$($done)* ($name)] $body)
    };
    (@items [$($done:tt)*] $($rest:tt)*) => {
        ::std::compile_error!(
            "when_ready! lists Signals of Loadables by name, or as `name = expression`, then \
             `=>` and the value: `when_ready!(crates, downloads => downloads.join(&crates, \"crate\"))`"
        )
    };
    (@bind [$(($signal:ident $(= $source:expr)?))+] $body:expr) => {{
        $($(let $signal = $source;)?)+
        $crate::when_ready!($($signal),+ => $body)
    }};

    ($($items:tt)+) => {
        $crate::when_ready!(@items [] $($items)+)
    };
}

/// A closure with clones of its own: `clone!(score, log => move || ..)`.
///
/// A callback runs long after the code that set it up, so it cannot borrow
/// that code's variables: it needs handles of its own. List them, then `=>`
/// and the closure, which must be `move`:
///
/// ```no_run
/// use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// let score = Signal::new(0);
/// let log = dapp.container();
///
/// dapp.button("+1").pressed(clone!(score, log => move || {
///     score.update(|score| *score += 1);
///     log.text(live!("Pressed: the score was {}", score));
/// }));
///
/// // `score` and `log` are still here: the closure took clones.
/// dapp.text(live!("Score: {}", score));
/// # let _ = log;
/// ```
///
/// Each name is cloned, and the closure moves the clone. Cloning a Signal,
/// a component or a container gives another handle to the *same* thing,
/// so the closure changes what the rest of the app sees. Anything else the
/// closure uses is moved into it, as with any `move` closure.
///
/// `name = expression` clones the expression's value and names it, for
/// something that is not in a variable of its own; plain names and named
/// expressions mix freely:
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// let add = dapp.button("Add");
/// let board = dapp.container();
/// add.pressed(clone!(board, presses = add.clicks() => move || {
///     board.text(format!("Press {}", presses.get()));
/// }));
/// ```
///
/// It is what you would write by hand, without the new names:
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// # let score = Signal::new(0);
/// let score_for_button = score.clone();
/// dapp.button("+1").pressed(move || score_for_button.update(|s| *s += 1));
/// ```
#[macro_export]
macro_rules! clone {
    // Gather the list one item at a time, then clone each and give it its
    // name, in a block that ends with the closure. The closure is kept as
    // tokens, so that one without `move` can be pointed out.
    (@items [$($done:tt)*] => $($body:tt)+) => {
        $crate::clone!(@bind [$($done)*] $($body)+)
    };
    (@items [$($done:tt)*] $name:ident = $source:expr, $($rest:tt)*) => {
        $crate::clone!(@items [$($done)* ($name = $source)] $($rest)*)
    };
    (@items [$($done:tt)*] $name:ident = $source:expr => $($body:tt)+) => {
        $crate::clone!(@bind [$($done)* ($name = $source)] $($body)+)
    };
    (@items [$($done:tt)*] $name:ident, $($rest:tt)*) => {
        $crate::clone!(@items [$($done)* ($name)] $($rest)*)
    };
    (@items [$($done:tt)*] $name:ident => $($body:tt)+) => {
        $crate::clone!(@bind [$($done)* ($name)] $($body)+)
    };
    (@items [$($done:tt)*] $($rest:tt)*) => {
        ::std::compile_error!(
            "clone! lists what to clone, by name or as `name = expression`, then `=>` and a \
             `move` closure: `clone!(score, clicks = button.clicks() => move || ..)`"
        )
    };
    (@bind [] $($body:tt)+) => {
        ::std::compile_error!(
            "clone! needs something to clone before `=>`: `clone!(score => move || ..)`"
        )
    };
    (@bind [$($done:tt)+] || $($body:tt)*) => {
        ::std::compile_error!(
            "the closure in clone! must be `move || ..`: it keeps the clones, which would \
             otherwise end with the clone! block"
        )
    };
    (@bind [$($done:tt)+] | $($body:tt)*) => {
        ::std::compile_error!(
            "the closure in clone! must be `move |..| ..`: it keeps the clones, which would \
             otherwise end with the clone! block"
        )
    };
    (@bind [$(($name:ident $(= $source:expr)?))+] $($body:tt)+) => {{
        $(let $name = ::std::clone::Clone::clone(&$crate::clone!(@pick $($source)? ; $name));)+
        $($body)+
    }};
    // What to clone: the expression if there is one, or else the variable.
    (@pick ; $name:ident) => {
        $name
    };
    (@pick $source:expr ; $name:ident) => {
        $source
    };

    ($($items:tt)*) => {
        $crate::clone!(@items [] $($items)*)
    };
}

/// A `Signal<String>` written from a template, kept up to date: `format!`
/// for values that change.
///
/// The arguments after the template are Signals (up to four). Each `{}` is
/// filled in with the current value of the next one, and the text is
/// written again whenever any of them changes. Everything `format!`
/// understands works: `{:.2}`, `{:>8}`, `{0}`, and `{name}` to fill in a
/// plain variable (once; it is moved into the Signal).
///
/// ```
/// use dappr::prelude::*;
/// let total = Signal::new(28.5);
/// let region = "North";
/// let label = live!("{region}: {:.2}", total);
/// assert_eq!(label.get(), "North: 28.50");
/// total.set(31.0);
/// assert_eq!(label.get(), "North: 31.00");
/// ```
///
/// Text methods take its result: `dapp.text(live!("Total: {}", total))`.
/// The text macros ([`text!`](crate::text), [`header!`](crate::header) and
/// the others) call it for you: `text!("Total: {}", total)`.
///
/// Why not `format!`? `format!("{}", total.get())` reads the value once:
/// the text it makes never changes. `live!` keeps following.
///
/// The Signals are borrowed, as `format!` borrows its arguments: pass
/// `total` or `&total`, and keep using it afterwards. For more than four,
/// or for a value computed from them, use [`computed!`](crate::computed).
#[macro_export]
macro_rules! live {
    ($fmt:literal $(,)?) => {
        $crate::prelude::Signal::new(::std::format!($fmt))
    };
    ($fmt:literal, $a:expr $(,)?) => {{
        let __a = $crate::reactive::live_source(&$a);
        __a.map(move |__a| ::std::format!($fmt, __a))
    }};
    ($fmt:literal, $a:expr, $b:expr $(,)?) => {{
        let (__a, __b) = (
            $crate::reactive::live_source(&$a),
            $crate::reactive::live_source(&$b),
        );
        $crate::computed!(__a, __b => ::std::format!($fmt, __a, __b))
    }};
    ($fmt:literal, $a:expr, $b:expr, $c:expr $(,)?) => {{
        let (__a, __b, __c) = (
            $crate::reactive::live_source(&$a),
            $crate::reactive::live_source(&$b),
            $crate::reactive::live_source(&$c),
        );
        $crate::computed!(__a, __b, __c => ::std::format!($fmt, __a, __b, __c))
    }};
    ($fmt:literal, $a:expr, $b:expr, $c:expr, $d:expr $(,)?) => {{
        let (__a, __b, __c, __d) = (
            $crate::reactive::live_source(&$a),
            $crate::reactive::live_source(&$b),
            $crate::reactive::live_source(&$c),
            $crate::reactive::live_source(&$d),
        );
        $crate::computed!(__a, __b, __c, __d => ::std::format!($fmt, __a, __b, __c, __d))
    }};
    ($fmt:literal, $($more:expr),+ $(,)?) => {
        ::std::compile_error!(
            "live! follows up to four Signals; for more, compute the text with computed!"
        )
    };
}

/// What `live!` takes after its template: a Signal, or a reference to one.
#[doc(hidden)]
#[diagnostic::on_unimplemented(
    message = "`live!` follows Signals, and `{Self}` is not one",
    label = "expected a Signal",
    note = "to fill in a plain value, name it in the template: `live!(\"{{name}}: {{}}\", total)`"
)]
pub trait LiveSource {
    /// The type of the Signal's value.
    type Value: Clone + 'static;
    /// Another handle to the Signal.
    fn live_source(&self) -> Signal<Self::Value>;
}

impl<T: Clone + 'static> LiveSource for Signal<T> {
    type Value = T;
    fn live_source(&self) -> Signal<T> {
        self.clone()
    }
}

impl<S: LiveSource + ?Sized> LiveSource for &S {
    type Value = S::Value;
    fn live_source(&self) -> Signal<S::Value> {
        (**self).live_source()
    }
}

/// Used by `live!`: another handle to the Signal behind `source`.
#[doc(hidden)]
pub fn live_source<S: LiveSource + ?Sized>(source: &S) -> Signal<S::Value> {
    source.live_source()
}

#[cfg(test)]
mod tests {
    use crate::prelude::Loadable;

    #[test]
    fn when_ready_waits_for_every_source() {
        let names: Signal<Loadable<Vec<&str>>> = Signal::new(Loadable::Loading);
        let counts: Signal<Loadable<Vec<i32>>> = Signal::new(Loadable::Idle);
        let runs = std::rc::Rc::new(std::cell::Cell::new(0));
        let seen = runs.clone();
        let rows = when_ready!(names, counts => {
            seen.set(seen.get() + 1);
            names.into_iter().zip(counts).map(|(n, c)| format!("{n}={c}")).collect::<Vec<_>>()
        });
        // Loading beats idle; the body has not run.
        assert_eq!(rows.get(), Loadable::Loading);
        names.set(Loadable::Ready(vec!["a", "b"]));
        assert_eq!(rows.get(), Loadable::Idle);
        counts.set(Loadable::Loading);
        assert_eq!(rows.get(), Loadable::Loading);
        assert_eq!(runs.get(), 0);
        counts.set(Loadable::Ready(vec![1, 2]));
        assert_eq!(
            rows.get(),
            Loadable::Ready(vec!["a=1".to_string(), "b=2".to_string()])
        );
        assert_eq!(runs.get(), 1);
        // A failure shows at once, even while the other loads again.
        names.set(Loadable::Loading);
        counts.set(Loadable::Failed("404".into()));
        assert_eq!(rows.get(), Loadable::Failed("404".into()));
        names.set(Loadable::Failed("timeout".into()));
        assert_eq!(rows.get(), Loadable::Failed("timeout".into()));
        // The sources are still here: they were cloned, not moved.
        assert!(names.get().error().is_some());
    }

    #[test]
    fn when_ready_takes_named_expressions() {
        let text: Signal<Loadable<String>> = Signal::new(Loadable::Ready("12".into()));
        let factor = Signal::new(Loadable::Ready(2));
        let product = when_ready!(
            number = text.map(|t| t.map(|t| t.parse::<i32>().unwrap_or(0))),
            factor
            => number * factor
        );
        assert_eq!(product.get(), Loadable::Ready(24));
        text.set(Loadable::Ready("5".into()));
        assert_eq!(product.get(), Loadable::Ready(10));
        let one = when_ready!(factor => factor + 1);
        assert_eq!(one.get(), Loadable::Ready(3));
    }

    #[test]
    fn zip_follows_the_same_order() {
        let ready = Loadable::Ready(1);
        assert_eq!(ready.zip(&Loadable::Ready("a")), Loadable::Ready((1, "a")));
        assert_eq!(ready.zip(&Loadable::<i32>::Idle), Loadable::Idle);
        assert_eq!(
            Loadable::<i32>::Idle.zip(&Loadable::<i32>::Loading),
            Loadable::Loading
        );
        assert_eq!(
            Loadable::<i32>::Loading.zip(&Loadable::<i32>::Failed("x".into())),
            Loadable::Failed("x".into())
        );
        assert_eq!(
            Loadable::<i32>::Failed("first".into()).zip(&Loadable::<i32>::Failed("second".into())),
            Loadable::Failed("first".into())
        );
    }

    #[test]
    fn live_fills_in_and_follows_its_signals() {
        let count = Signal::new(3);
        let region = Signal::new("North".to_string());
        let unit = "orders";
        let one = live!("{} {unit}", count);
        let two = live!("{} {unit} in the {}", count, &region);
        assert_eq!(one.get(), "3 orders");
        assert_eq!(two.get(), "3 orders in the North");
        count.set(4);
        region.set("South".to_string());
        assert_eq!(one.get(), "4 orders");
        assert_eq!(two.get(), "4 orders in the South");
        // The Signals were borrowed, not moved.
        assert_eq!(count.get(), 4);
    }

    #[test]
    fn live_takes_format_specs_and_up_to_four_signals() {
        let (a, b, c, d) = (
            Signal::new(1.0),
            Signal::new(2),
            Signal::new('x'),
            Signal::new(true),
        );
        let text = live!("{:.2}|{:>3}|{}|{}", a, b, c, d);
        assert_eq!(text.get(), "1.00|  2|x|true");
        d.set(false);
        assert_eq!(text.get(), "1.00|  2|x|false");
        assert_eq!(live!("no {}", a.map(|a| a * 10.0)).get(), "no 10");
        assert_eq!(live!("plain").get(), "plain");
    }

    #[test]
    fn live_releases_its_signals_when_dropped() {
        let count = Signal::new(1);
        let text = live!("{}", count);
        assert_eq!(count.subscriber_count(), 1);
        drop(text);
        assert_eq!(count.subscriber_count(), 0);
    }
    use crate::prelude::*;

    #[test]
    fn computed_follows_every_source() {
        let price = Signal::new(10.0);
        let quantity = Signal::new(2.0);
        let gift = Signal::new(false);
        let label = String::from("Total");

        let total = computed!(price, quantity, gift => {
            format!("{label}: {}", price * quantity + if gift { 2.0 } else { 0.0 })
        });
        assert_eq!(total.get(), "Total: 20");
        quantity.set(3.0);
        assert_eq!(total.get(), "Total: 30");
        gift.set(true);
        assert_eq!(total.get(), "Total: 32");
        price.set(1.0);
        assert_eq!(total.get(), "Total: 5");
    }

    #[test]
    fn computed_works_with_a_single_source() {
        let celsius = Signal::new(100.0);
        let fahrenheit = computed!(celsius => celsius * 9.0 / 5.0 + 32.0);
        assert_eq!(fahrenheit.get(), 212.0);
    }

    /// A computed signal nobody uses any more leaves nothing on its sources.
    #[test]
    fn computed_releases_its_sources_when_dropped() {
        let (a, b) = (Signal::new(1), Signal::new(2));
        let sum = computed!(a, b => a + b);
        assert_eq!((a.subscriber_count(), b.subscriber_count()), (1, 1));
        b.set(10);
        assert_eq!(sum.get(), 11);
        drop(sum);
        assert_eq!((a.subscriber_count(), b.subscriber_count()), (0, 0));

        // Built over and over, as a callback rebuilding a page would.
        for _ in 0..50 {
            let _product = computed!(a, b => a * b);
        }
        assert_eq!((a.subscriber_count(), b.subscriber_count()), (0, 0));
    }

    /// Plain names and `name = expression` mix, in any order, with or
    /// without a trailing comma.
    #[test]
    fn computed_names_expressions_in_its_list() {
        let price = Signal::new(10.0);
        let quantity = Signal::new(2i64);
        let percent = Signal::new(0.0);

        let total = computed!(
            price,
            units = quantity.clone(),
            off = percent.map(|p| p / 100.0)
            => price * units as f64 * (1.0 - off)
        );
        assert_eq!(total.get(), 20.0);
        quantity.set(3);
        assert_eq!(total.get(), 30.0);
        percent.set(50.0);
        assert_eq!(total.get(), 15.0);
        price.set(2.0);
        assert_eq!(total.get(), 3.0);

        // Named first, a reference, a trailing comma.
        let first = computed!(n = &quantity, price, => n as f64 + price);
        assert_eq!(first.get(), 5.0);
        // Only named expressions.
        let doubled = computed!(twice = quantity.map(|q| q * 2) => twice + 1);
        assert_eq!(doubled.get(), 7);
        quantity.set(5);
        assert_eq!((first.get(), doubled.get()), (7.0, 11));

        // A plain name is not moved: still usable here.
        price.set(1.0);
        assert_eq!(total.get(), 2.5); // 1.0 * 5 * (1 - 0.5)
    }

    /// A Signal made by a named expression lives as long as the result,
    /// and is freed with it.
    #[test]
    fn computed_keeps_a_named_expression_while_in_use() {
        let source = Signal::new(1);
        let result = computed!(half = source.map(|n| n * 10) => half + 1);
        // The `map` is held by `result` alone, and still follows `source`.
        source.set(2);
        assert_eq!(result.get(), 21);
        assert_eq!(source.subscriber_count(), 1);
        drop(result);
        assert_eq!(source.subscriber_count(), 0);
    }

    #[test]
    fn clone_gives_the_closure_handles_of_its_own() {
        use crate::prelude::Signal;
        let score = Signal::new(0);
        let label = String::from("score");
        let pairs = Signal::new(vec![1]);
        let bump = clone!(score, label, total = pairs.map(|v| v.len()) => move || {
            score.update(|s| *s += 1);
            format!("{label}: {} of {}", score.get(), total.get())
        });
        assert_eq!(bump(), "score: 1 of 1");
        pairs.update(|v| v.push(2));
        assert_eq!(bump(), "score: 2 of 2");
        // The originals are still here, and the clones were the same Signal.
        assert_eq!(score.get(), 2);
        assert_eq!(label, "score");
    }

    #[test]
    fn clone_takes_a_trailing_comma_and_expressions_alone() {
        use crate::prelude::Signal;
        let a = Signal::new(1);
        let f = clone!(a, => move || a.get());
        let g = clone!(doubled = a.map(|a| a * 2) => move || doubled.get());
        a.set(5);
        assert_eq!((f(), g()), (5, 10));
    }
}
