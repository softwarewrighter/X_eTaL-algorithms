//! The pages: one app, which page it is chosen by the URL
//! (`.../processes/`, `.../prefix/`); each has the header, the
//! controls, the panels drawing what X_eTaL printed, the program it ran
//! (decorated), and the footer as the other X_eTaL live demos show it.

use algorithms_site::processes::{run, Processes};
use algorithms_site::{decorated, install};
use web_sys::HtmlInputElement;
use yew::prelude::*;

const REPO: &str = "https://github.com/softwarewrighter/X_eTaL-algorithms";

fn sep() -> Html {
    html! { <span class="sep">{ "\u{00b7}" }</span> }
}

/// The footer, as the X_eTaL live demos show it: copyright, license,
/// the repository, the way back to the catalog, the pinned X_eTaL, and
/// the build (host, short sha, timestamp).
pub fn footer() -> Html {
    html! {
        <footer>
            <span>{ "Copyright (c) 2026 Michael A Wright" }</span>{ sep() }
            <span>{ "MIT License" }</span>{ sep() }
            <a href={REPO} target="_blank">{ "Repository" }</a>{ sep() }
            <a href="../">{ "All libraries" }</a>{ sep() }
            <span>{ format!("X_eTaL {}", env!("XETAL_SHA")) }</span>{ sep() }
            <span>{ format!("X_eTaL-libraries {}", env!("LIBRARIES_SHA")) }</span>{ sep() }
            <span>{ format!("X_eTaL-data-structures {}", env!("DATA_STRUCTURES_SHA")) }</span>{ sep() }
            <span>{ format!("build (host {}, sha {}, {})", env!("BUILD_HOST"), env!("BUILD_SHA"), env!("BUILD_TIMESTAMP")) }</span>
        </footer>
    }
}

pub fn panel(title: &str, note: &str, body: Html) -> Html {
    html! {
        <section class="panel">
            <h2>{ title }</h2>
            <p class="note">{ note }</p>
            { body }
        </section>
    }
}

pub fn source(src: &str) -> Html {
    html! {
        <pre class="source">{ for decorated(src).into_iter().map(|(t, c)| html! { <span class={c}>{ t }</span> }) }</pre>
    }
}

fn recursive(p: &Processes) -> Html {
    let most = p.deferred.iter().copied().max().unwrap_or(0).max(1) as f64;
    html! {
        <div class="process">
            { for p.expansion.iter().zip(&p.deferred).map(|(line, d)| html! {
                <div class="row">
                    <span class="count">{ d }</span>
                    <span class="bar" style={format!("width: {:.0}px", 4.0 + 60.0 * *d as f64 / most)}></span>
                    <span>{ line }</span>
                </div>
            }) }
        </div>
    }
}

fn iterative(p: &Processes) -> Html {
    html! {
        <table class="states">
            <tr><th>{ "step" }</th><th>{ "counter" }</th><th>{ "product" }</th></tr>
            { for p.table.iter().enumerate().map(|(i, (c, x))| html! {
                <tr><td>{ i }</td><td>{ c }</td><td>{ x }</td></tr>
            }) }
        </table>
    }
}

fn tree(p: &Processes) -> Html {
    let most = p.times.iter().copied().max().unwrap_or(1).max(1) as f64;
    html! {
        <div class="bars">
            { for p.times.iter().enumerate().map(|(k, t)| html! {
                <div class="col" title={format!("F({k}) computed {t} times")}>
                    <span>{ t }</span>
                    <div class="fill" style={format!("height: {:.0}px", 2.0 + 100.0 * *t as f64 / most)}></div>
                    <span>{ format!("F({k})") }</span>
                </div>
            }) }
        </div>
    }
}

pub fn slider(label: &str, value: u32, min: u32, max: u32, set: Callback<u32>) -> Html {
    let oninput = Callback::from(move |e: InputEvent| {
        let input: HtmlInputElement = e.target_unchecked_into();
        if let Ok(v) = input.value().parse() {
            set.emit(v);
        }
    });
    html! {
        <label>{ label }
            <input type="range" min={min.to_string()} max={max.to_string()} value={value.to_string()} {oninput} />
            <b>{ value }</b>
        </label>
    }
}

/// The header every page has: the logo back to the catalog, the title, the lede.
pub fn header(title: &str, lede: &str) -> Html {
    html! {
        <header>
            <div class="brand">
                <a href="../" title="All libraries"><img class="logo" src="modern-xetal-logo.jpg" alt="X_eTaL" /></a>
                <h1>{ title }</h1>
            </div>
            <p class="lede">{ lede }</p>
        </header>
    }
}

/// The page the URL names.
#[function_component(App)]
pub fn app() -> Html {
    let path = web_sys::window().and_then(|w| w.location().pathname().ok()).unwrap_or_default();
    if path.contains("/prefix") {
        html! { <crate::prefix_page::PrefixPage /> }
    } else if path.contains("/fixed-point") {
        html! { <crate::fixed_point_page::FixedPointPage /> }
    } else if path.contains("/windows") {
        html! { <crate::windows_page::WindowsPage /> }
    } else if path.contains("/sorting") {
        html! { <crate::sorting_page::SortingPage /> }
    } else if path.contains("/bisect") {
        html! { <crate::bisect_page::BisectPage /> }
    } else {
        html! { <ProcessesPage /> }
    }
}

#[function_component(ProcessesPage)]
pub fn processes_page() -> Html {
    let installed = use_memo((), |_| install());
    let n = use_state(|| 5u32);
    let m = use_state(|| 10u32);
    let last = use_state(|| None::<(String, Processes)>);
    let notice = match (*installed).clone() {
        Err(e) => Some(e),
        Ok(()) => match run(*n, *m) {
            Ok(r) => {
                if last.as_ref() != Some(&r) {
                    last.set(Some(r));
                }
                None
            }
            Err(e) => Some(e),
        },
    };
    let set_n = { let n = n.clone(); Callback::from(move |v| n.set(v)) };
    let set_m = { let m = m.clone(); Callback::from(move |v| m.set(v)) };
    html! { <>
        { header("Processes", "One answer, processes of different shapes (SICP 1.2): the factorial by a linear recursive process and by an iterative one, Fibonacci by tree recursion and by processes that do not repeat work. Every line and number here was computed by X_eTaL, running in your browser.") }
        <main>
            <div class="controls">
                { slider("factorial of n", *n, 1, 20, set_n) }
                { slider("Fibonacci F(m)", *m, 0, 22, set_m) }
            </div>
            { for notice.iter().map(|t| html! { <p class="notice" role="status">{ t }</p> }) }
            { for last.as_ref().map(|(src, p)| html! { <>
                <p class="answers">
                    { format!("{}! = ", p.n) }<b>{ p.array }</b>
                    { format!("    F({}) = ", p.m) }<b>{ p.fib }</b>
                    { format!(" (by p_ower {}, by fast doubling {})", p.fib_power, p.fib_doubling) }
                </p>
                <div class="grid2">
                    { panel("The linear recursive process", "Each call waits for the one below it: the multiplications pile up, then are done on the way back. The count on each line is the deferred work, the space the process needs.", recursive(p)) }
                    { panel("The iterative process", "Two numbers carry the whole state; each row is one step and nothing is left waiting. (At this X_eTaL a tail call still takes a stack frame, so it is iterative in state, not in space.)", iterative(p)) }
                </div>
                { panel(&format!("Tree recursion: {} calls for F({})", p.calls, p.m), "F(m) calls F(m-1) and F(m-2), each calls two more: how often each F(k) was computed. The calls number 2 F(m+1) - 1.", tree(p)) }
                { panel("The program X_eTaL ran", "Exactly this program, with the Processes library of this repository.", source(src)) }
            </> }) }
        </main>
        { footer() }
    </> }
}
