//! The Processes page: factorial and Fibonacci by processes of
//! different shapes, every value computed by X_eTaL in the browser.

mod app;

fn main() {
    console_error_panic_hook::set_once();
    yew::Renderer::<app::App>::new().render();
}
