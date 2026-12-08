//! Values computed from Signals: the [`computed!`](crate::computed) and
//! [`live!`](crate::live) macros.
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
}
