//! The Windows page's model: the program it runs on the reader's
//! numbers, window length and target (the deque sliding maximum traced,
//! the moving sums, Kadane's loop traced, the pair search on the sorted
//! numbers traced) and its output read back.

use crate::{numbers, one, output};

/// The program the page runs on the vector `v`, window `k` and target
/// `t` (X_eTaL text).
pub fn program(v: &str, k: usize, t: &str) -> String {
    format!(
        "\"wi:\" u_se< \"Windows\"\n\
         v := r_avel {v}\n\
         k := {k}\n\
         v\n\
         # the sliding maximum by a deque: maxima, one row per item\n\
         # (position, the deque's positions, 0 for none), (pushes, pops)\n\
         (mx, rows, counts) := k wi:m_axesTrace v\n\
         mx\n\
         r_avel rows\n\
         counts\n\
         # the same by the built-in window reduction, and the sums\n\
         k wi:m_axesNwise v\n\
         k wi:s_ums v\n\
         # Kadane: (sum, first, last); a row per item (best ending\n\
         # there, best so far)\n\
         ((bs, lo, hi), krows, kc) := wi:k_adaneTrace v\n\
         bs c_at lo c_at hi\n\
         r_avel krows\n\
         wi:m_axSubarrayScan v\n\
         # two pointers on the sorted numbers: the pair, each probe (i, j)\n\
         s := s_ort v\n\
         s\n\
         (pair, probes, steps) := s wi:p_airSumTrace {t}\n\
         pair\n\
         r_avel probes\n"
    )
}

/// What one run printed, read back.
#[derive(Clone, Debug, PartialEq)]
pub struct Windows {
    pub v: Vec<i64>,
    pub k: usize,
    pub t: i64,
    /// The deque's maxima and states: (position, the deque's positions).
    pub maxima: Vec<i64>,
    pub states: Vec<(usize, Vec<usize>)>,
    pub pushes: usize,
    pub pops: usize,
    pub nwise: Vec<i64>,
    pub sums: Vec<i64>,
    /// Kadane: (sum, first, last), and (best ending here, best so far)
    /// per item; the scan form's sum.
    pub best: (i64, usize, usize),
    pub kadane: Vec<(i64, i64)>,
    pub scan: i64,
    /// The sorted numbers, the pair found (0 0: none) and the probes.
    pub sorted: Vec<i64>,
    pub pair: (usize, usize),
    pub probes: Vec<(usize, usize)>,
}

/// Run the program on `v` (from prefix::vector), window `k` and target `t`.
pub fn run(v: &str, k: usize, t: &str) -> Result<(String, Windows), String> {
    let src = program(v, k, t);
    let text = output(&src)?;
    let out: Vec<&str> = text.lines().collect();
    if out.len() != 12 {
        return Err(format!("expected 12 lines of output, got {}", out.len()));
    }
    let flat: Vec<usize> = numbers(out[2])?;
    let counts: Vec<usize> = numbers(out[3])?;
    let best: Vec<i64> = numbers(out[6])?;
    let kad: Vec<i64> = numbers(out[7])?;
    let pair: Vec<usize> = numbers(out[10])?;
    let probes: Vec<usize> = numbers(out[11])?;
    if counts.len() != 2 || best.len() != 3 || pair.len() != 2 {
        return Err("unexpected output".into());
    }
    Ok((
        src,
        Windows {
            v: numbers(out[0])?,
            k,
            t: t.parse().map_err(|e| format!("{e}"))?,
            maxima: numbers(out[1])?,
            states: flat.chunks(k + 1).map(|r| (r[0], r[1..].iter().copied().filter(|&p| p > 0).collect())).collect(),
            pushes: counts[0],
            pops: counts[1],
            nwise: numbers(out[4])?,
            sums: numbers(out[5])?,
            best: (best[0], best[1] as usize, best[2] as usize),
            kadane: kad.chunks(2).map(|r| (r[0], r[1])).collect(),
            scan: one(out[8])?,
            sorted: numbers(out[9])?,
            pair: (pair[0], pair[1]),
            probes: probes.chunks(2).map(|r| (r[0], r[1])).collect(),
        },
    ))
}
