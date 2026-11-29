//! The Bisect page's model: the program it runs on the reader's numbers
//! (sorted by X_eTaL) and query, and its output read back.

use crate::{numbers, one, output};

/// The reader's query as an X_eTaL Int, if it is one.
pub fn query(text: &str) -> Option<String> {
    text.trim().parse::<i64>().ok().map(|x| x.to_string())
}

/// The program the page runs on the vector `v` and query `x` (X_eTaL text).
pub fn program(v: &str, x: &str) -> String {
    format!(
        "\"bi:\" u_se< \"Bisect\"\n\
         v := s_ort {v}\n\
         x := {x}\n\
         v\n\
         # binary search: one row (lo, hi, mid) per probe\n\
         (p, probes, counts) := v bi:b_inaryTrace x\n\
         p\n\
         r_avel probes\n\
         # linear search's comparisons, the bounds, the whole-array mask\n\
         v bi:l_inearCount x\n\
         v bi:l_ower x\n\
         v bi:u_pper x\n\
         v < x\n\
         # exponential and interpolation search: (position, probes)\n\
         (ep, ek) := v bi:e_xponential x\n\
         ep\n\
         ek\n\
         (ip, ik) := v bi:i_nterpolation x\n\
         ip\n\
         ik\n"
    )
}

/// What one run printed, read back.
#[derive(Clone, Debug, PartialEq)]
pub struct Bisect {
    pub v: Vec<i64>,
    pub x: i64,
    /// Binary search's answer (0: absent) and its probes (lo, hi, mid).
    pub found: usize,
    pub probes: Vec<(usize, usize, usize)>,
    pub linear: usize,
    pub lower: usize,
    pub upper: usize,
    pub below: Vec<u8>,
    pub exponential: (usize, usize),
    pub interpolation: (usize, usize),
}

/// Run the program on `v` (from prefix::vector) and `x` (from query).
pub fn run(v: &str, x: &str) -> Result<(String, Bisect), String> {
    let src = program(v, x);
    let text = output(&src)?;
    let out: Vec<&str> = text.lines().collect();
    if out.len() != 11 {
        return Err(format!("expected 11 lines of output, got {}", out.len()));
    }
    let flat: Vec<usize> = numbers(out[2])?;
    Ok((
        src,
        Bisect {
            v: numbers(out[0])?,
            x: x.parse().map_err(|e| format!("{e}"))?,
            found: one(out[1])?,
            probes: flat.chunks(3).map(|c| (c[0], c[1], c[2])).collect(),
            linear: one(out[3])?,
            lower: one(out[4])?,
            upper: one(out[5])?,
            below: numbers(out[6])?,
            exponential: (one(out[7])?, one(out[8])?),
            interpolation: (one(out[9])?, one(out[10])?),
        },
    ))
}
