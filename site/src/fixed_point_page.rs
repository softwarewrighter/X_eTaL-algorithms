//! The FixedPoint page: the square root of the reader's x by searches
//! for a fixed point (damped and undamped), Newton's method and the
//! half-interval method, every value computed by X_eTaL.

use crate::app::{footer, header, panel, source};
use algorithms_site::fixed_point::{float, run, FixedPoint};
use web_sys::HtmlInputElement;
use yew::prelude::*;

/// Guesses as rows: step number, then the guess.
fn guesses(v: &[f64]) -> Html {
    html! {
        <table class="states">
            <tr><th>{ "step" }</th><th>{ "guess" }</th></tr>
            { for v.iter().enumerate().map(|(k, g)| html! { <tr><td>{ k }</td><td>{ format!("{g:?}") }</td></tr> }) }
        </table>
    }
}

fn settled((steps, ok): (u64, u64)) -> String {
    match ok {
        1 => format!("settled after {steps} steps"),
        _ => format!("not settled after {steps} steps"),
    }
}

fn view(src: &str, p: &FixedPoint) -> Html {
    html! { <>
        <div class="grid2">
            { panel(&format!("Damped: {}", settled(p.damped_counts)), &format!("The square root of {x:?} is the fixed point of y -> {x:?} / y. Average damping (the mean of y and {x:?} / y) makes the search settle; each guess roughly doubles the correct digits.", x = p.x), guesses(&p.damped)) }
            { panel(&format!("Newton's method: {}", settled(p.newton_counts)), &format!("A zero of y^2 - {:?} as the fixed point of y - g(y) / g'(y), the derivative taken numerically. For a square root the exact step is the damped one, so the path is nearly the same.", p.x), guesses(&p.newton)) }
        </div>
        { panel(&format!("Undamped: {}", settled(p.undamped_counts)), &format!("Without damping, y -> {:?} / y sends 1 to {:?} and back: the search swings between two guesses forever (the first ten shown).", p.x, p.x), html! {
            <div class="cells"><div class="cells-row">
                { for p.undamped.iter().map(|g| html! { <span class="cell">{ format!("{g:?}") }</span> }) }
            </div></div>
        }) }
        { panel("Four answers", "The same square root by each method, and the built-in s_qrt to compare.", html! {
            <table class="states">
                <tr><th style="text-align:left">{ "method" }</th><th>{ "result" }</th><th>{ "steps" }</th></tr>
                <tr><td style="text-align:left">{ "fixed point, damped" }</td><td>{ format!("{:?}", p.damped.last().copied().unwrap_or(0.0)) }</td><td>{ p.damped_counts.0 }</td></tr>
                <tr><td style="text-align:left">{ "Newton's method" }</td><td>{ format!("{:?}", p.newton.last().copied().unwrap_or(0.0)) }</td><td>{ p.newton_counts.0 }</td></tr>
                <tr><td style="text-align:left">{ "half-interval" }</td><td>{ format!("{:?}", p.half) }</td><td>{ p.halvings }</td></tr>
                <tr><td style="text-align:left">{ "built-in s_qrt" }</td><td>{ format!("{:?}", p.builtin) }</td><td>{ "-" }</td></tr>
            </table>
        }) }
        { panel("The program X_eTaL ran", "Exactly this program, with the FixedPoint library of this repository.", source(src)) }
    </> }
}

#[function_component(FixedPointPage)]
pub fn fixed_point_page() -> Html {
    let installed = use_memo((), |_| algorithms_site::install());
    let text = use_state(|| "2".to_string());
    let last = use_state(|| None::<(String, FixedPoint)>);
    let notice = match ((*installed).clone(), float(&text)) {
        (Err(e), _) => Some(e),
        (_, None) => Some("Type a number from 0.0001 to 1000000.".into()),
        (Ok(()), Some(x)) => match run(&x) {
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
        { header("FixedPoint", "Functions as arguments, after SICP 1.3: a fixed point of f is an x with f(x) = x, found by applying f until the guess stops changing. Average damping makes a swinging search settle; Newton's method and the half-interval method find zeros. Choose x and watch four ways to its square root; every value here was computed by X_eTaL, running in your browser.") }
        <main>
            <div class="controls">
                <label>{ "square root of" }
                    <input class="vector" type="text" value={(*text).clone()} {oninput} size="12" />
                </label>
            </div>
            { for notice.iter().map(|t| html! { <p class="notice" role="status">{ t }</p> }) }
            { for last.as_ref().map(|(src, p)| view(src, p)) }
        </main>
        { footer() }
    </> }
}
