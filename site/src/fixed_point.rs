//! The FixedPoint page's model: the program it runs for the square root
//! of the reader's x by four searches, and its output read back.

use crate::{numbers, one, output};

/// The reader's x as an X_eTaL Float literal, if it is a number from
/// 0.0001 to 1000000 (the shortest form that reads back exactly).
pub fn float(text: &str) -> Option<String> {
    let x: f64 = text.trim().parse().ok()?;
    (0.0001..=1_000_000.0).contains(&x).then(|| format!("{x:?}"))
}

/// The program the page runs for x (an X_eTaL Float literal).
pub fn program(x: &str) -> String {
    format!(
        "\"fx:\" u_se< \"FixedPoint\"\n\
         x := {x}\n\
         # the fixed point of y -> x / y, average-damped: every guess, then (steps, settled)\n\
         (r, rows, k) := fx:s_qrtTrace x\n\
         r_avel rows\n\
         k\n\
         # the same search without damping: it swings and never settles\n\
         (u, urows, uk) := fx:s_qrtUndampedTrace x\n\
         10 t_ake r_avel urows\n\
         uk\n\
         # Newton's method on y -> y^2 - x from 1.0\n\
         (n, nrows, nk) := '{{ y -> (y * y) - x }} fx:n_ewtonTrace 1.0\n\
         r_avel nrows\n\
         nk\n\
         # the half-interval method between 0 and the larger of x and 1: (zero, halvings)\n\
         (h, hk) := '{{ y -> (y * y) - x }} fx:h_alfInterval (0.0, x m_ax 1.0)\n\
         h\n\
         hk\n\
         # the built-in, to compare\n\
         s_qrt x\n"
    )
}

/// What one run printed, read back.
#[derive(Clone, Debug, PartialEq)]
pub struct FixedPoint {
    pub x: f64,
    pub damped: Vec<f64>,
    pub damped_counts: (u64, u64),
    pub undamped: Vec<f64>,
    pub undamped_counts: (u64, u64),
    pub newton: Vec<f64>,
    pub newton_counts: (u64, u64),
    pub half: f64,
    pub halvings: u64,
    pub builtin: f64,
}

fn pair(line: &str) -> Result<(u64, u64), String> {
    match numbers::<u64>(line)?.as_slice() {
        [a, b] => Ok((*a, *b)),
        _ => Err(format!("expected two counts, got {line:.60}")),
    }
}

/// Run the program for x (from `float`) and read it back.
pub fn run(x: &str) -> Result<(String, FixedPoint), String> {
    let src = program(x);
    let text = output(&src)?;
    let out: Vec<&str> = text.lines().collect();
    if out.len() != 9 {
        return Err(format!("expected 9 lines of output, got {}", out.len()));
    }
    Ok((
        src,
        FixedPoint {
            x: x.parse().map_err(|e| format!("{e}"))?,
            damped: numbers(out[0])?,
            damped_counts: pair(out[1])?,
            undamped: numbers(out[2])?,
            undamped_counts: pair(out[3])?,
            newton: numbers(out[4])?,
            newton_counts: pair(out[5])?,
            half: one(out[6])?,
            halvings: one(out[7])?,
            builtin: one(out[8])?,
        },
    ))
}
