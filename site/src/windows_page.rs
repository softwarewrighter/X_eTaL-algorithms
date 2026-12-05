//! The Windows page: the reader's numbers, window length and target;
//! the deque's sliding maximum step by step (the window shaded, the
//! deque's positions marked), the moving sums, Kadane's best run, and
//! the two pointers' probes over the sorted numbers.

use crate::app::{footer, header, panel, slider, source};
use algorithms_site::bisect::query;
use algorithms_site::prefix::vector;
use algorithms_site::windows::{run, Windows};
use web_sys::HtmlInputElement;
use yew::prelude::*;

/// One deque step: the cells with the window shaded and the deque's
/// positions marked, and the window's largest once it is full.
fn deque_row(w: &Windows, (i, deque): &(usize, Vec<usize>)) -> Html {
    let lo = (i + 1).saturating_sub(w.k).max(1);
    html! {
        <div class="cells-row">
            <span class="cells-label">{ format!("item {i}") }</span>
            { for w.v.iter().enumerate().map(|(p, x)| {
                let pos = p + 1;
                let class = classes!("cell", (pos < lo || pos > *i).then_some("out"), deque.contains(&pos).then_some("changed"));
                html! { <span {class}>{ x }</span> }
            }) }
            <span class="cells-note">{ match *i >= w.k {
                true => format!("largest: {}", w.v[deque[0] - 1]),
                false => "window not yet full".to_string(),
            } }</span>
        </div>
    }
}

/// One pointer probe over the sorted numbers: i and j marked.
fn probe_row(w: &Windows, k: usize, (i, j): (usize, usize)) -> Html {
    let sum = w.sorted.get(i.wrapping_sub(1)).zip(w.sorted.get(j.wrapping_sub(1))).map(|(a, b)| a + b);
    html! {
        <div class="cells-row">
            <span class="cells-label">{ format!("step {}", k + 1) }</span>
            { for w.sorted.iter().enumerate().map(|(p, x)| {
                let pos = p + 1;
                let class = classes!("cell", (pos < i || pos > j).then_some("out"), (pos == i || pos == j).then_some("changed"));
                html! { <span {class}>{ x }</span> }
            }) }
            <span class="cells-note">{ match sum {
                Some(s) if i >= j => format!("pointers met: no pair ({s})"),
                Some(s) if s == w.t => format!("{s} = {}: found", w.t),
                Some(s) if s < w.t => format!("{s} < {}: left moves right", w.t),
                Some(s) => format!("{s} > {}: right moves left", w.t),
                None => "pointers met: no pair".to_string(),
            } }</span>
        </div>
    }
}

fn view(src: &str, w: &Windows) -> Html {
    let (best, lo, hi) = w.best;
    let n = w.v.len();
    html! { <>
        { panel(&format!("The sliding maximum, windows of {}: {} pushes, {} pops", w.k, w.pushes, w.pops), "A deque (X_eTaL-data-structures' Deque) holds positions whose items decrease from front to back (marked). A new item pops every smaller one from the back, since they can never be a window's largest again; the front leaves when it slides out of the window (shaded). The largest is always at the front. Each position is pushed once and popped at most once: at most 2n steps whatever the window.", html! {
            <div class="cells">
                <div class="cells-row">
                    <span class="cells-label">{ "position" }</span>
                    { for (1..=n).map(|i| html! { <span class="cell index">{ i }</span> }) }
                </div>
                { for w.states.iter().map(|s| deque_row(w, s)) }
                <p class="answers">{ "maxima " }<b>{ w.maxima.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ") }</b>
                    { if w.maxima == w.nwise { "   (the same by n_wise, comparing every window's items)" } else { "   (n_wise disagrees!)" } }</p>
            </div>
        }) }
        <div class="grid2">
            { panel(&format!("Kadane: the best run sums to {best}"), &format!("The best run ending at each item is the item alone, or the item added to the best run ending just before. Items {lo} to {hi} (marked). The scan form, two running totals and no loop, gives {}.", w.scan), html! {
                <div class="cells">
                    <div class="cells-row">
                        <span class="cells-label">{ "items" }</span>
                        { for w.v.iter().enumerate().map(|(p, x)| html! { <span class={classes!("cell", (lo..=hi).contains(&(p + 1)).then_some("changed"))}>{ x }</span> }) }
                    </div>
                    <div class="cells-row">
                        <span class="cells-label">{ "ending here" }</span>
                        { for w.kadane.iter().map(|(c, _)| html! { <span class="cell">{ c }</span> }) }
                    </div>
                    <div class="cells-row">
                        <span class="cells-label">{ "best so far" }</span>
                        { for w.kadane.iter().map(|(_, b)| html! { <span class="cell">{ b }</span> }) }
                    </div>
                </div>
            }) }
            { panel(&format!("Moving sums, windows of {}", w.k), "The sum of each window from a prefix table: the running total with a 0 in front, each sum a difference of two totals. The textbook loop adds the item entering and drops the one leaving.", html! {
                <div class="cells">
                    <div class="cells-row">
                        <span class="cells-label">{ "sums" }</span>
                        { for w.sums.iter().map(|x| html! { <span class="cell">{ x }</span> }) }
                    </div>
                </div>
            }) }
        </div>
        { panel(&format!("Two pointers: two of the sorted numbers summing to {}", w.t), &format!("A pointer at each end of the sorted numbers: too small a sum moves the left one right, too large the right one left, so at most n - 1 = {} steps instead of every pair.", n.saturating_sub(1)), html! {
            <div class="cells">
                { for w.probes.iter().enumerate().map(|(k, p)| probe_row(w, k, *p)) }
                <p class="answers">{ match w.pair { (0, _) => "no pair".to_string(), (i, j) => format!("positions {i} and {j}: {} + {} = {}", w.sorted[i - 1], w.sorted[j - 1], w.t) } }</p>
            </div>
        }) }
        { panel("The program X_eTaL ran", "Exactly this program, with the Windows library of this repository and the Deque of X_eTaL-data-structures.", source(src)) }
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

#[function_component(WindowsPage)]
pub fn windows_page() -> Html {
    let installed = use_memo((), |_| algorithms_site::install());
    let text = use_state(|| "4 -2 7 1 -6 3 8 -1 2 -5 6 0".to_string());
    let k = use_state(|| 3u32);
    let t = use_state(|| "10".to_string());
    let last = use_state(|| None::<(String, Windows)>);
    let v = vector(&text);
    let n = v.as_ref().map(|s| s.split(' ').count()).unwrap_or(1) as u32;
    let kk = (*k).clamp(1, n.max(1));
    let notice = match ((*installed).clone(), v, query(&t)) {
        (Err(e), _, _) => Some(e),
        (_, None, _) => Some("Type 1 to 32 whole numbers, separated by spaces.".into()),
        (_, _, None) => Some("Type a whole number as the target.".into()),
        (Ok(()), Some(v), Some(t)) => match run(&v, kk as usize, &t) {
            Ok(r) => {
                if last.as_ref() != Some(&r) {
                    last.set(Some(r));
                }
                None
            }
            Err(e) => Some(e),
        },
    };
    let set_k = { let k = k.clone(); Callback::from(move |x| k.set(x)) };
    html! { <>
        { header("Windows", "Windows and pointers over your numbers: the sliding maximum by a monotonic deque, step by step; the maximum subarray by Kadane's loop; moving sums; two pointers closing in on a pair. Every value here was computed by X_eTaL, running in your browser.") }
        <main>
            <div class="controls">
                { text_input("numbers", &text, "50") }
                { slider("window", kk, 1, n.max(1), set_k) }
                { text_input("pair sums to", &t, "6") }
            </div>
            { for notice.iter().map(|t| html! { <p class="notice" role="status">{ t }</p> }) }
            { for last.as_ref().map(|(src, w)| view(src, w)) }
        </main>
        { footer() }
    </> }
}
