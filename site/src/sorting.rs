//! The Sorting page's model: the program it runs on the reader's
//! numbers (every elementary sort traced, the keyed sorts, the rank
//! sort and the built-in s_ort beside them) and its output read back.

use crate::{numbers, one, output};

/// The sorts the page traces: (title, the traced function).
pub const SORTS: [(&str, &str); 4] = [
    ("Bubble sort", "so:b_ubbleTrace"),
    ("Selection sort", "so:s_electionTrace"),
    ("Insertion sort", "so:i_nsertionTrace"),
    ("Shell sort", "so:s_hellTrace"),
];

/// The program the page runs on the vector `v` (X_eTaL text).
pub fn program(v: &str) -> String {
    let mut s = format!("\"so:\" u_se< \"Sorting\"\nv := r_avel {v}\nv\n");
    for (k, (title, f)) in SORTS.iter().enumerate() {
        s += &format!(
            "# {title}: every state, raveled, then (comparisons, swaps)\n\
             (w{k}, states{k}, counts{k}) := {f} v\n\
             r_avel states{k}\n\
             counts{k}\n"
        );
    }
    s += "# the swaps bubble and insertion sort make: the inversions\n\
          so:i_nversions v\n\
          # the array form, and the built-in it must agree with\n\
          so:r_ankSort v\n\
          s_ort v\n\
          # keyed by v, items 1 2 3 ...: where each item went\n\
          (ik, stable) := so:i_nsertionBy (v, r_ange t_ally v)\n\
          stable\n\
          (sk, unstable) := so:s_electionBy (v, r_ange t_ally v)\n\
          unstable\n";
    s
}

/// One sort's trace: its states (the input first) and counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Trace {
    pub title: &'static str,
    pub states: Vec<Vec<i64>>,
    pub comparisons: usize,
    pub swaps: usize,
}

/// What one run printed, read back.
#[derive(Clone, Debug, PartialEq)]
pub struct Sorting {
    pub v: Vec<i64>,
    pub traces: Vec<Trace>,
    pub inversions: usize,
    pub rank_sorted: Vec<i64>,
    pub builtin: Vec<i64>,
    /// The original positions in key order: insertion sort (stable)
    /// and selection sort (not).
    pub stable: Vec<usize>,
    pub unstable: Vec<usize>,
}

/// Run the program on `v` (from prefix::vector).
pub fn run(v: &str) -> Result<(String, Sorting), String> {
    let src = program(v);
    let text = output(&src)?;
    let out: Vec<&str> = text.lines().collect();
    if out.len() != 14 {
        return Err(format!("expected 14 lines of output, got {}", out.len()));
    }
    let v: Vec<i64> = numbers(out[0])?;
    let n = v.len();
    let mut traces = Vec::new();
    for (k, (title, _)) in SORTS.iter().enumerate() {
        let flat: Vec<i64> = numbers(out[1 + 2 * k])?;
        let counts: Vec<usize> = numbers(out[2 + 2 * k])?;
        if counts.len() != 2 || n == 0 || flat.len() % n != 0 {
            return Err(format!("unexpected trace for {title}"));
        }
        traces.push(Trace {
            title,
            states: flat.chunks(n).map(<[i64]>::to_vec).collect(),
            comparisons: counts[0],
            swaps: counts[1],
        });
    }
    Ok((
        src,
        Sorting {
            v,
            traces,
            inversions: one(out[9])?,
            rank_sorted: numbers(out[10])?,
            builtin: numbers(out[11])?,
            stable: numbers(out[12])?,
            unstable: numbers(out[13])?,
        },
    ))
}
