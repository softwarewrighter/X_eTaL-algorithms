//! The Prefix page: a vector the reader types, its scans, and the two
//! parallel scans level by level, every value computed by X_eTaL.

use crate::app::{footer, header, panel, source};
use algorithms_site::prefix::{run, vector, Prefix};
use web_sys::HtmlInputElement;
use yew::prelude::*;

/// A row of cells, one per item, with a label before it.
fn cells(label: &str, v: &[i64], mark: &[bool]) -> Html {
    html! {
        <div class="cells-row">
            <span class="cells-label">{ label }</span>
            { for v.iter().enumerate().map(|(i, x)| html! {
                <span class={classes!("cell", mark.get(i).copied().unwrap_or(false).then_some("changed"))}>{ x }</span>
            }) }
        </div>
    }
}

/// States as rows of cells, each item that changed since the row
/// before marked, with labels for the rows.
fn levels(states: &[Vec<i64>], label: impl Fn(usize) -> String) -> Html {
    html! {
        <div class="cells">
            { for states.iter().enumerate().map(|(k, row)| {
                let mark: Vec<bool> = match k {
                    0 => vec![],
                    _ => row.iter().zip(&states[k - 1]).map(|(a, b)| a != b).collect(),
                };
                cells(&label(k), row, &mark)
            }) }
        </div>
    }
}

fn blelloch_label(k: usize, total: usize) -> String {
    let up = (total - 2) / 2;
    match k {
        0 => "input".into(),
        k if k <= up => format!("up {k}"),
        k if k == up + 1 => "clear".into(),
        k => format!("down {}", k - up - 1),
    }
}

fn view(src: &str, p: &Prefix) -> Html {
    let n = p.input.len();
    let total = p.bl_states.len();
    html! { <>
        { panel("The scan and its relatives", "The textbook loop carries a running total along the vector; X_eTaL's scan ('+ s_\\) gives the same numbers in one step. Exclusive: the sum before each item. Suffix: each item and all after it.", html! {
            <div class="cells">
                { cells("input", &p.input, &[]) }
                { cells("inclusive", &p.inclusive, &[]) }
                { cells("exclusive", &p.exclusive, &[]) }
                { cells("suffix", &p.suffix, &[]) }
            </div>
        }) }
        <div class="grid2">
            { panel(&format!("Hillis-Steele: {} additions in {} levels", p.hs_counts.0, p.hs_counts.1), "At level k every item adds the one 2^(k-1) places before it, all at once (highlighted: what changed). Simple and log n levels deep, but n log n additions in all.", levels(&p.hs_states, |k| if k == 0 { "input".into() } else { format!("d = {}", 1 << (k - 1)) })) }
            { panel(&format!("Blelloch: {} additions in {} levels", p.bl_counts.0, p.bl_counts.1), &format!("Padded to {} items. The up-sweep builds partial sums in a tree, the root is cleared, the down-sweep hands sums back down: the exclusive scan in about 2n additions, twice as many levels.", p.bl_states.first().map_or(n, Vec::len)), levels(&p.bl_states, |k| blelloch_label(k, total))) }
        </div>
        { panel("The program X_eTaL ran", "Exactly this program, with the Prefix library of this repository.", source(src)) }
    </> }
}

#[function_component(PrefixPage)]
pub fn prefix_page() -> Html {
    let installed = use_memo((), |_| algorithms_site::install());
    let text = use_state(|| "3 1 4 1 5 9 2 6".to_string());
    let last = use_state(|| None::<(String, Prefix)>);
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
    let oninput = {
        let text = text.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            text.set(input.value());
        })
    };
    html! { <>
        { header("Prefix", "The running total, written out: the textbook loop, the exclusive and suffix forms, and the two classic parallel scans, Hillis-Steele and Blelloch, level by level with their work counted. Type your own numbers; every value here was computed by X_eTaL, running in your browser.") }
        <main>
            <div class="controls">
                <label>{ "numbers" }
                    <input class="vector" type="text" value={(*text).clone()} {oninput} size="40" />
                </label>
            </div>
            { for notice.iter().map(|t| html! { <p class="notice" role="status">{ t }</p> }) }
            { for last.as_ref().map(|(src, p)| view(src, p)) }
        </main>
        { footer() }
    </> }
}
