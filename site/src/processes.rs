//! The Processes page's model: the program it runs (factorial and
//! Fibonacci by processes of different shapes) and its output read back.

use crate::{numbers, one};

/// The program the page runs for factorial of `n` and Fibonacci of `m`.
pub fn program(n: u32, m: u32) -> String {
    format!(
        "\"pc:\" u_se< \"Processes\"\n\
         n := {n}\n\
         m := {m}\n\
         # the factorial by a linear recursive process: its lines, its deferred work\n\
         lines := pc:f_actExpansion n\n\
         m_ix lines\n\
         pc:f_actDeferred lines\n\
         # by an iterative process: its state table, (counter, product) per step\n\
         r_avel pc:f_actTable n\n\
         # as an array\n\
         pc:f_actArray n\n\
         # Fibonacci by tree recursion: F(m), the calls, how often each F(k) was computed\n\
         (f, calls, times) := pc:f_ibTreeTrace m\n\
         f\n\
         calls\n\
         times\n\
         # and by processes that do not repeat work\n\
         pc:f_ibPower m\n\
         pc:f_ibDoubling m\n"
    )
}

/// What one run printed, read back.
#[derive(Clone, Debug, PartialEq)]
pub struct Processes {
    pub n: u32,
    pub m: u32,
    /// The recursive process, line by line (2n lines).
    pub expansion: Vec<String>,
    /// The deferred multiplications on each line.
    pub deferred: Vec<u64>,
    /// The iterative state table: (counter, product) per step.
    pub table: Vec<(u64, u64)>,
    /// n! as an array product.
    pub array: u64,
    /// F(m) by tree recursion, its calls, how often each F(k) was computed.
    pub fib: u64,
    pub calls: u64,
    pub times: Vec<u64>,
    /// F(m) by p_ower and by fast doubling.
    pub fib_power: u64,
    pub fib_doubling: u64,
}

/// Run the program for (n, m) and read what it printed: `n` from 1 to
/// 20 (20! is the last Int factorial), `m` from 0 to 25 (tree recursion
/// is exponential).
pub fn run(n: u32, m: u32) -> Result<(String, Processes), String> {
    let src = program(n, m);
    let text = crate::output(&src)?;
    let out: Vec<&str> = text.lines().collect();
    let k = 2 * n as usize;
    if out.len() != k + 8 {
        return Err(format!("expected {} lines of output, got {}", k + 8, out.len()));
    }
    let expansion = out[..k].iter().map(|l| l.trim_end().to_string()).collect();
    let deferred = numbers::<u64>(out[k])?;
    let flat = numbers::<u64>(out[k + 1])?;
    let table = flat.chunks(2).map(|p| (p[0], p[1])).collect();
    let p = Processes {
        n,
        m,
        expansion,
        deferred,
        table,
        array: one::<u64>(out[k + 2])?,
        fib: one::<u64>(out[k + 3])?,
        calls: one::<u64>(out[k + 4])?,
        times: numbers::<u64>(out[k + 5])?,
        fib_power: one::<u64>(out[k + 6])?,
        fib_doubling: one::<u64>(out[k + 7])?,
    };
    Ok((src, p))
}

