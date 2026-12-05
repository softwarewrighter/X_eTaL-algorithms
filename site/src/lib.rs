//! The site's models: for each library page, the X_eTaL program the
//! page runs (by the pinned xetal-play, with this repository's
//! libraries and the X_eTaL-libraries Strings that Processes imports
//! installed) and its printed output read back into the values the
//! page draws. The pages compute nothing themselves (plan A1): every
//! number and line they show is one X_eTaL printed.

pub mod bisect;
pub mod fixed_point;
pub mod prefix;
pub mod processes;
pub mod sorting;
pub mod windows;

/// The libraries, as the CLI runs them.
pub const PROCESSES: &str = include_str!("../../libs/Processes/src/Processes.xtl");
pub const PREFIX: &str = include_str!("../../libs/Prefix/src/Prefix.xtl");
pub const BISECT: &str = include_str!("../../libs/Bisect/src/Bisect.xtl");
pub const FIXED_POINT: &str = include_str!("../../libs/FixedPoint/src/FixedPoint.xtl");
pub const SORTING: &str = include_str!("../../libs/Sorting/src/Sorting.xtl");
pub const WINDOWS: &str = include_str!("../../libs/Windows/src/Windows.xtl");
/// X_eTaL-data-structures' Deque at DATA_STRUCTURES_COMMIT (Windows imports it).
pub const DEQUE: &str = include_str!("../../work/data-structures/libs/Deque/src/Deque.xtl");
/// X_eTaL-libraries' Strings at LIBRARIES_COMMIT (Processes imports it).
pub const STRINGS: &str = include_str!("../../work/libraries/libs/Strings/src/Strings.xtl");

/// Install an in-memory store (a browser has no file system) and the
/// libraries in it, where a run reads them (once per page).
pub fn install() -> Result<(), String> {
    xetal_store::install(std::sync::Arc::new(xetal_store::Memory::default()));
    xetal_play::add_library("Strings.xtl", STRINGS)?;
    xetal_play::add_library("Processes.xtl", PROCESSES)?;
    xetal_play::add_library("Prefix.xtl", PREFIX)?;
    xetal_play::add_library("Bisect.xtl", BISECT)?;
    xetal_play::add_library("FixedPoint.xtl", FIXED_POINT)?;
    xetal_play::add_library("Sorting.xtl", SORTING)?;
    xetal_play::add_library("Deque.xtl", DEQUE)?;
    xetal_play::add_library("Windows.xtl", WINDOWS)
}

/// Run `src` (seed 1) and return what it printed, or X_eTaL's error.
pub fn output(src: &str) -> Result<String, String> {
    let r = xetal_play::run(src, 1);
    match r.err.is_empty() {
        true => Ok(r.out),
        false => Err(r.err),
    }
}

/// The numbers of one printed line.
pub fn numbers<T: std::str::FromStr>(line: &str) -> Result<Vec<T>, String>
where
    T::Err: std::fmt::Display,
{
    line.split_whitespace()
        .map(|w| w.parse::<T>().map_err(|e| format!("unexpected output {line:.60}: {e}")))
        .collect()
}

/// The one number of a printed line.
pub fn one<T: std::str::FromStr + Copy>(line: &str) -> Result<T, String>
where
    T::Err: std::fmt::Display,
{
    match numbers::<T>(line)?.as_slice() {
        [x] => Ok(*x),
        _ => Err(format!("expected one number, got {line:.60}")),
    }
}

/// The program drawn decorated: (text, CSS class) runs, as X_eTaL draws it.
pub fn decorated(src: &str) -> Vec<(String, String)> {
    xetal_play::decorated(src)
        .into_iter()
        .map(|s| (s.text, format!("x-{:?}", s.class).to_lowercase()))
        .collect()
}
