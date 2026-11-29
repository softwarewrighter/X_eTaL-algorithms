//! The Bisect page: the reader's numbers (sorted by X_eTaL) and a
//! query; binary search's probes drawn on the cells, the bounds, the
//! whole-array count, and every search's probe count side by side.

use crate::app::{footer, header, panel, source};
use algorithms_site::bisect::{query, run, Bisect};
use algorithms_site::prefix::vector;
use web_sys::HtmlInputElement;
use yew::prelude::*;

/// One probe's row: the cells, the range lo..hi shaded, mid marked.
fn probe_row(k: usize, v: &[i64], (lo, hi, mid): (usize, usize, usize), x: i64) -> Html {
    html! {
        <div class="cells-row">
            <span class="cells-label">{ format!("probe {}", k + 1) }</span>
            { for v.iter().enumerate().map(|(i, item)| {
                let pos = i + 1;
                let class = classes!(
                    "cell",
                    (pos < lo || pos > hi).then_some("out"),
                    (pos == mid).then_some("changed"),
                );
                html! { <span {class}>{ item }</span> }
            }) }
            <span class="cells-note">{ match v.get(mid - 1) {
                Some(y) if *y == x => format!("item {mid} is {y}: found"),
                Some(y) if *y < x => format!("item {mid} is {y} < {x}: go right"),
                Some(y) => format!("item {mid} is {y} > {x}: go left"),
                None => String::new(),
            } }</span>
        </div>
    }
}

fn view(src: &str, b: &Bisect) -> Html {
    let n = b.v.len();
    let pos = |p: usize| if p == 0 { "absent".to_string() } else { format!("item {p}") };
    html! { <>
        { panel(&format!("Binary search for {}: {} probes", b.x, b.probes.len()), &format!("Each probe looks at the middle of the range still open (shaded) and keeps the half that can hold {}. At most floor(log2 n) + 1 probes for n items. Result: {}.", b.x, pos(b.found)), html! {
            <div class="cells">
                <div class="cells-row">
                    <span class="cells-label">{ "position" }</span>
                    { for (1..=n).map(|i| html! { <span class="cell index">{ i }</span> }) }
                </div>
                { for b.probes.iter().enumerate().map(|(k, p)| probe_row(k, &b.v, *p, b.x)) }
            </div>
        }) }
        <div class="grid2">
            { panel("Where it goes: the bounds", &format!("The lower bound is where {x} goes before its equals, the upper bound after them. The array way needs no bisection: compare every item at once and count the items below {x}: the lower bound is one more than that count.", x = b.x), html! {
                <div class="cells">
                    <div class="cells-row">
                        <span class="cells-label">{ format!("v < {}", b.x) }</span>
                        { for b.below.iter().map(|m| html! { <span class={classes!("cell", (*m == 1).then_some("changed"))}>{ m }</span> }) }
                    </div>
                    <p class="answers">{ "lower bound " }<b>{ b.lower }</b>{ "   upper bound " }<b>{ b.upper }</b>
                        { format!("   ({} equal to {})", b.upper - b.lower, b.x) }</p>
                </div>
            }) }
            { panel("Probes, search by search", "The same question asked four ways. Linear search compares item by item; binary search halves; exponential search gallops 1, 2, 4, ... then bisects; interpolation search guesses from the values at the ends.", html! {
                <table class="states">
                    <tr><th style="text-align:left">{ "search" }</th><th>{ "answer" }</th><th>{ "probes" }</th></tr>
                    <tr><td style="text-align:left">{ "linear" }</td><td>{ pos(if b.found == 0 { 0 } else { b.lower }) }</td><td>{ b.linear }</td></tr>
                    <tr><td style="text-align:left">{ "binary" }</td><td>{ pos(b.found) }</td><td>{ b.probes.len() }</td></tr>
                    <tr><td style="text-align:left">{ "exponential (lower bound)" }</td><td>{ format!("position {}", b.exponential.0) }</td><td>{ b.exponential.1 }</td></tr>
                    <tr><td style="text-align:left">{ "interpolation" }</td><td>{ pos(b.interpolation.0) }</td><td>{ b.interpolation.1 }</td></tr>
                </table>
            }) }
        </div>
        { panel("The program X_eTaL ran", "Exactly this program, with the Bisect library of this repository.", source(src)) }
    </> }
}

fn text_input(label: &str, state: &UseStateHandle<String>, size: &str) -> Html {
    let oninput = {
        let state = state.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            state.set(input.value());
        })
    };
    html! {
        <label>{ label }
            <input class="vector" type="text" value={(**state).clone()} {oninput} size={size.to_string()} />
        </label>
    }
}

#[function_component(BisectPage)]
pub fn bisect_page() -> Html {
    let installed = use_memo((), |_| algorithms_site::install());
    let text = use_state(|| "70 10 20 60 20 30 50 40 90 80 100 110 120 130 140 150".to_string());
    let x = use_state(|| "110".to_string());
    let last = use_state(|| None::<(String, Bisect)>);
    let notice = match ((*installed).clone(), vector(&text), query(&x)) {
        (Err(e), _, _) => Some(e),
        (_, None, _) => Some("Type 1 to 32 whole numbers, separated by spaces.".into()),
        (_, _, None) => Some("Type a whole number to search for.".into()),
        (Ok(()), Some(v), Some(q)) => match run(&v, &q) {
            Ok(r) => {
                if last.as_ref() != Some(&r) {
                    last.set(Some(r));
                }
                None
            }
            Err(e) => Some(e),
        },
    };
    html! { <>
        { header("Bisect", "Searching, written out: linear search, binary search with every probe it makes, the lower and upper bounds (and the same bound as one whole-array count), exponential and interpolation search. Type your numbers (X_eTaL sorts them) and what to search for; every value here was computed by X_eTaL, running in your browser.") }
        <main>
            <div class="controls">
                { text_input("numbers", &text, "50") }
                { text_input("search for", &x, "6") }
            </div>
            { for notice.iter().map(|t| html! { <p class="notice" role="status">{ t }</p> }) }
            { for last.as_ref().map(|(src, b)| view(src, b)) }
        </main>
        { footer() }
    </> }
}
