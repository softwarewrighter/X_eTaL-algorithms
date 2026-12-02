//! The Sorting page: the reader's numbers sorted eight ways; one step
//! slider moves every sort's bars through its states at once (the bars
//! that moved since the step before are marked), the counts beside the
//! textbook formulas, and stability shown by the items' original
//! positions.

use crate::app::{footer, header, panel, slider, source};
use algorithms_site::prefix::vector;
use algorithms_site::sorting::{run, Sorting, Trace};
use web_sys::HtmlInputElement;
use yew::prelude::*;

/// One sort's state at `step` (its last, once it is done) as bars.
fn bars(t: &Trace, step: usize, lo: i64, hi: i64) -> Html {
    let k = step.min(t.states.len() - 1);
    let now = &t.states[k];
    let before = &t.states[k.saturating_sub(1)];
    let span = (hi - lo + 1) as f64;
    let note = match (k, k + 1 == t.states.len()) {
        (0, true) => "the input, already sorted".to_string(),
        (0, false) => "the input".to_string(),
        (_, true) => format!("state {k} of {}: sorted", t.states.len() - 1),
        (_, false) => format!("state {k} of {}", t.states.len() - 1),
    };
    html! {
        <div>
            <div class="sortbars">
                { for now.iter().zip(before).map(|(x, y)| html! {
                    <div class={classes!("fill", (x != y).then_some("moved"))}
                         style={format!("height: {:.0}%", 6.0 + 94.0 * (x - lo + 1) as f64 / span)}
                         title={x.to_string()}></div>
                }) }
            </div>
            <div class="sortvalues">{ for now.iter().map(|x| html! { <span>{ x }</span> }) }</div>
            <p class="answers">{ note }{ format!(" \u{00b7} {} comparisons, {} {} in all", t.comparisons, t.swaps, t.unit) }</p>
        </div>
    }
}

const NOTES: [&str; 8] = [
    "A state per pass: neighbors out of order are exchanged, so the largest of the rest sinks to the end; it stops after a pass that exchanges nothing.",
    "A state per place: the least of the rest is found (comparing it with every item left) and exchanged into place.",
    "A state per item: each item in turn sinks into the sorted items before it, one exchange at a time.",
    "A state per item sunk: insertion sort among items a gap apart, the gap halving each round down to 1; long moves first, then a short tidy-up.",
    "A state per pass: runs of 1 are merged into sorted runs of 2, those into runs of 4, and so on; each merge takes the smaller front item. Every item is written once per pass.",
    "A state per partition: the last item of a range is the pivot; the items below it are exchanged to its left, then each side is sorted the same way.",
    "The input, then the heap (each item at least its two children at 2i and 2i + 1, the largest first), then a state per extraction: the largest goes to the end and the heap shrinks.",
    "A state per digit: a stable counting pass by the ones digit, then the tens, and so on. No item is ever compared with another.",
];

fn view(src: &str, s: &Sorting, step: usize) -> Html {
    let lo = s.v.iter().copied().min().unwrap_or(0);
    let hi = s.v.iter().copied().max().unwrap_or(0);
    let n = s.v.len();
    let tri = n * n.saturating_sub(1) / 2;
    let agree = s.traces.iter().all(|t| t.states.last() == Some(&s.builtin)) && s.rank_sorted == s.builtin;
    let radix = s.traces.len() == NOTES.len();
    html! { <>
        <div class="grid-sorts">
            { for s.traces.iter().zip(NOTES).map(|(t, note)| panel(t.title, note, bars(t, step, lo, hi))) }
        </div>
        { for (!radix).then(|| html! { <p class="notice">{ "Radix sort is left out: it takes numbers of 0 or more." }</p> }) }
        <div class="grid2">
            { panel("What each sort did", &format!("{n} items with {} inversions (pairs out of order). Bubble and insertion sort make one swap per inversion; for n items reversed, n(n-1)/2 = {tri} comparisons; merge sort and heapsort stay near n log2 n on any input, radix sort compares nothing. Each write here copies the vector, so the counts, not the time, are the textbook cost.", s.inversions), html! {
                <table class="states">
                    <tr><th style="text-align:left">{ "sort" }</th><th>{ "states" }</th><th>{ "comparisons" }</th><th>{ "swaps or moves" }</th></tr>
                    { for s.traces.iter().map(|t| html! {
                        <tr><td style="text-align:left">{ t.title }</td><td>{ t.states.len() - 1 }</td><td>{ t.comparisons }</td><td>{ format!("{} {}", t.swaps, t.unit) }</td></tr>
                    }) }
                    <tr><td style="text-align:left">{ "rank sort (the array form)" }</td><td>{ 1 }</td><td>{ n * n }</td><td>{ "0 swaps" }</td></tr>
                </table>
            }) }
            { panel("Stable or not", "Each number carries its original position, sorted along with it (the rows show where each came from). A stable sort keeps equal numbers in their original order; selection sort's long exchanges can carry an item past its equals.", html! {
                <div class="cells">
                    <div class="cells-row">
                        <span class="cells-label">{ "number" }</span>
                        { for s.builtin.iter().map(|x| html! { <span class="cell index">{ x }</span> }) }
                    </div>
                    <div class="cells-row">
                        <span class="cells-label">{ "insertion" }</span>
                        { for s.stable.iter().map(|p| html! { <span class="cell">{ p }</span> }) }
                    </div>
                    <div class="cells-row">
                        <span class="cells-label">{ "selection" }</span>
                        { for s.stable.iter().zip(&s.unstable).map(|(p, q)| html! { <span class={classes!("cell", (p != q).then_some("changed"))}>{ q }</span> }) }
                    </div>
                    <p class="answers">{ if s.stable == s.unstable { "the same order here: no equal numbers were reordered".to_string() } else { "marked: where selection sort's order differs".to_string() } }</p>
                    <p class="answers">{ if agree { "every sort agrees with the built-in s_ort" } else { "a sort disagrees with s_ort" } }</p>
                </div>
            }) }
        </div>
        { panel("The program X_eTaL ran", "Exactly this program, with the Sorting library of this repository.", source(src)) }
    </> }
}

#[function_component(SortingPage)]
pub fn sorting_page() -> Html {
    let installed = use_memo((), |_| algorithms_site::install());
    let text = use_state(|| "3 8 3 1 9 5 2 7 4 6".to_string());
    let step = use_state(|| 1u32);
    let last = use_state(|| None::<(String, Sorting)>);
    let notice = match ((*installed).clone(), vector(&text)) {
        (Err(e), _) => Some(e),
        (_, None) => Some("Type 1 to 32 whole numbers, separated by spaces.".into()),
        (Ok(()), Some(v)) => match run(&v) {
            Ok(r) => {
                if last.as_ref() != Some(&r) {
                    last.set(Some(r));
                }
                None
            }
            Err(e) => Some(e),
        },
    };
    let most = last
        .as_ref()
        .map(|(_, s)| s.traces.iter().map(|t| t.states.len() - 1).max().unwrap_or(0))
        .unwrap_or(0) as u32;
    let oninput = {
        let text = text.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            text.set(input.value());
        })
    };
    let set_step = { let step = step.clone(); Callback::from(move |v| step.set(v)) };
    html! { <>
        { header("Sorting", "Sorting, written out: bubble, selection, insertion and Shell sort, merge sort, quicksort, heapsort and radix sort, each traced state by state with its comparisons and swaps or moves counted, and which sorts are stable. Type your numbers and move the step; every value here was computed by X_eTaL, running in your browser.") }
        <main>
            <div class="controls">
                <label>{ "numbers" }
                    <input class="vector" type="text" value={(*text).clone()} {oninput} size="50" />
                </label>
                { slider("step", (*step).min(most), 0, most, set_step) }
            </div>
            { for notice.iter().map(|t| html! { <p class="notice" role="status">{ t }</p> }) }
            { for last.as_ref().map(|(src, s)| view(src, s, (*step).min(most) as usize)) }
        </main>
        { footer() }
    </> }
}
