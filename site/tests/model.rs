//! The page's model, run natively: the program runs with the pinned
//! X_eTaL and the Processes library, and what it prints obeys the laws
//! the library's tests check at the command line.

use algorithms_site::{decorated, install, processes::run};

#[test]
fn processes_page_runs_xetal() {
    install().unwrap();
    let (src, p) = run(5, 10).unwrap();
    assert!(src.contains("pc:f_actExpansion"));
    assert_eq!(p.expansion.first().unwrap(), "f 5");
    assert_eq!(p.expansion.last().unwrap(), "120");
    assert_eq!(p.expansion.len(), 10);
    assert_eq!(p.deferred, vec![0, 1, 2, 3, 4, 4, 3, 2, 1, 0]);
    assert_eq!(p.table, vec![(5, 1), (4, 5), (3, 20), (2, 60), (1, 120), (0, 120)]);
    assert_eq!(p.array, 120);
    assert_eq!((p.fib, p.fib_power, p.fib_doubling), (55, 55, 55));
    assert_eq!(p.calls, 2 * 89 - 1);
    assert_eq!(p.times.len(), 11);
    assert_eq!(p.times[1], 55); // F(1) is computed F(10) times
}

#[test]
fn limits() {
    install().unwrap();
    let (_, p) = run(20, 0).unwrap();
    assert_eq!(p.array, 2432902008176640000);
    assert_eq!(p.fib, 0);
    let (_, p) = run(1, 1).unwrap();
    assert_eq!(p.expansion, vec!["f 1", "1"]);
}

#[test]
fn source_is_drawn() {
    install().unwrap();
    let (src, _) = run(3, 3).unwrap();
    let segs = decorated(&src);
    let text: String = segs.iter().map(|(t, _)| t.as_str()).collect();
    assert!(!segs.is_empty());
    assert!(text.contains("Processes"));
}
