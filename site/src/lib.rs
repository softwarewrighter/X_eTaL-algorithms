//! The model of the Processes page: the X_eTaL program the page runs,
//! run by the pinned xetal-play with this repository's Processes
//! library (and the X_eTaL-libraries Strings it imports) installed,
//! and its printed output read back into the values the page draws.
//! The page computes nothing itself (plan A1): every number and line
//! it shows is one X_eTaL printed.

/// The Processes library, as the CLI runs it.
pub const PROCESSES: &str = include_str!("../../libs/Processes/src/Processes.xtl");
/// X_eTaL-libraries' Strings at LIBRARIES_COMMIT (Processes imports it).
pub const STRINGS: &str = include_str!("../../work/libraries/libs/Strings/src/Strings.xtl");

/// Install an in-memory store (a browser has no file system) and the
/// libraries in it, where a run reads them (once per page).
pub fn install() -> Result<(), String> {
    xetal_store::install(std::sync::Arc::new(xetal_store::Memory::default()));
    xetal_play::add_library("Strings.xtl", STRINGS)?;
    xetal_play::add_library("Processes.xtl", PROCESSES)
}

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

fn numbers(line: &str) -> Result<Vec<u64>, String> {
    line.split_whitespace()
        .map(|w| w.parse::<u64>().map_err(|e| format!("unexpected output {line:.60}: {e}")))
        .collect()
}

fn one(line: &str) -> Result<u64, String> {
    match numbers(line)?.as_slice() {
        [x] => Ok(*x),
        _ => Err(format!("expected one number, got {line:.60}")),
    }
}

/// Run the program for (n, m) and read what it printed: `n` from 1 to
/// 20 (20! is the last Int factorial), `m` from 0 to 25 (tree recursion
/// is exponential).
pub fn run(n: u32, m: u32) -> Result<(String, Processes), String> {
    let src = program(n, m);
    let r = xetal_play::run(&src, 1);
    if !r.err.is_empty() {
        return Err(r.err);
    }
    let out: Vec<&str> = r.out.lines().collect();
    let k = 2 * n as usize;
    if out.len() != k + 8 {
        return Err(format!("expected {} lines of output, got {}", k + 8, out.len()));
    }
    let expansion = out[..k].iter().map(|l| l.trim_end().to_string()).collect();
    let deferred = numbers(out[k])?;
    let flat = numbers(out[k + 1])?;
    let table = flat.chunks(2).map(|p| (p[0], p[1])).collect();
    let p = Processes {
        n,
        m,
        expansion,
        deferred,
        table,
        array: one(out[k + 2])?,
        fib: one(out[k + 3])?,
        calls: one(out[k + 4])?,
        times: numbers(out[k + 5])?,
        fib_power: one(out[k + 6])?,
        fib_doubling: one(out[k + 7])?,
    };
    Ok((src, p))
}

/// The program drawn decorated: (text, CSS class) runs, as X_eTaL draws it.
pub fn decorated(src: &str) -> Vec<(String, String)> {
    xetal_play::decorated(src)
        .into_iter()
        .map(|s| (s.text, format!("x-{:?}", s.class).to_lowercase()))
        .collect()
}
