//! The site's pages (Processes, Prefix), every value computed by X_eTaL
//! in the browser.

mod app;
mod bisect_page;
mod prefix_page;

fn main() {
    console_error_panic_hook::set_once();
    yew::Renderer::<app::App>::new().render();
}
