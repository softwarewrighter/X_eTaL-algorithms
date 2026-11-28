//! The Prefix page's model: the program it runs on a vector the reader
//! types (the scans, then Hillis-Steele and Blelloch level by level)
//! and its output read back.

use crate::{numbers, output};

/// The reader's text as an X_eTaL vector of Ints: only digits, minus
/// signs and spaces are kept (1 to 32 numbers), so nothing else can be
/// run; None when there are no numbers or too many.
pub fn vector(text: &str) -> Option<String> {
    let v: Vec<i64> = text
        .split(|c: char| !(c.is_ascii_digit() || c == '-'))
        .filter_map(|w| w.parse().ok())
        .collect();
    match v.len() {
        1..=32 => Some(v.iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(" ")),
        _ => None,
    }
}

/// The program the page runs on the vector `v` (X_eTaL text).
pub fn program(v: &str) -> String {
    format!(
        "\"px:\" u_se< \"Prefix\"\n\
         v := {v}\n\
         # the scan written out: the textbook loop, a running total carried along\n\
         px:s_umsLoop v\n\
         px:e_xclusive v\n\
         px:s_uffix v\n\
         # Hillis-Steele: every item adds the one d places before it, d = 1, 2, 4, ...\n\
         (hs, hsStates, hsCounts) := px:h_illisSteele v\n\
         s_hape hsStates\n\
         r_avel hsStates\n\
         hsCounts\n\
         # Blelloch: up-sweep, root cleared, down-sweep (exclusive; padded to a power of 2)\n\
         (bl, blStates, blCounts) := px:b_lelloch v\n\
         bl\n\
         s_hape blStates\n\
         r_avel blStates\n\
         blCounts\n"
    )
}

/// What one run printed, read back.
#[derive(Clone, Debug, PartialEq)]
pub struct Prefix {
    pub input: Vec<i64>,
    pub inclusive: Vec<i64>,
    pub exclusive: Vec<i64>,
    pub suffix: Vec<i64>,
    /// Hillis-Steele: the vector after each level (the input first),
    /// (additions, levels).
    pub hs_states: Vec<Vec<i64>>,
    pub hs_counts: (u64, u64),
    /// Blelloch: the exclusive result, the padded vector after each
    /// level (the input first), (additions, levels).
    pub blelloch: Vec<i64>,
    pub bl_states: Vec<Vec<i64>>,
    pub bl_counts: (u64, u64),
}

fn rows(shape: &str, items: &str) -> Result<Vec<Vec<i64>>, String> {
    let dims: Vec<usize> = numbers(shape)?;
    let flat: Vec<i64> = numbers(items)?;
    match dims.as_slice() {
        [r, c] if r * c == flat.len() && *c > 0 => Ok(flat.chunks(*c).map(<[i64]>::to_vec).collect()),
        _ => Err(format!("unexpected shape {shape}")),
    }
}

fn pair(line: &str) -> Result<(u64, u64), String> {
    match numbers::<u64>(line)?.as_slice() {
        [a, b] => Ok((*a, *b)),
        _ => Err(format!("expected two counts, got {line:.60}")),
    }
}

/// Run the program on `v` (X_eTaL text, from `vector`) and read it back.
pub fn run(v: &str) -> Result<(String, Prefix), String> {
    let src = program(v);
    let text = output(&src)?;
    let out: Vec<&str> = text.lines().collect();
    if out.len() != 10 {
        return Err(format!("expected 10 lines of output, got {}", out.len()));
    }
    Ok((
        src,
        Prefix {
            input: numbers(v)?,
            inclusive: numbers(out[0])?,
            exclusive: numbers(out[1])?,
            suffix: numbers(out[2])?,
            hs_states: rows(out[3], out[4])?,
            hs_counts: pair(out[5])?,
            blelloch: numbers(out[6])?,
            bl_states: rows(out[7], out[8])?,
            bl_counts: pair(out[9])?,
        },
    ))
}
