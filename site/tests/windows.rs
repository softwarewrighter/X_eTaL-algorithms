//! The Windows page's model, run natively with the pinned X_eTaL and
//! X_eTaL-data-structures' Deque.

use algorithms_site::{install, prefix::vector, windows::run};

#[test]
fn windows_page_runs_xetal() {
    install().unwrap();
    let v = vector("1 3 -1 -3 5 3 6 7").unwrap();
    let (src, w) = run(&v, 3, "8").unwrap();
    assert!(src.contains("wi:m_axesTrace"));
    assert_eq!(w.maxima, vec![3, 3, 5, 5, 6, 7]);
    assert_eq!(w.nwise, w.maxima);
    assert_eq!((w.pushes, w.pops), (8, 7));
    assert_eq!(w.states[3], (4, vec![2, 3, 4]));
    assert_eq!(w.sums, vec![3, -1, 1, 5, 14, 16]);
    assert_eq!(w.best, (21, 5, 8));
    assert_eq!(w.scan, 21);
    assert_eq!(w.kadane.len(), 8);
    assert_eq!(w.sorted, vec![-3, -1, 1, 3, 3, 5, 6, 7]);
    let (i, j) = w.pair;
    assert_eq!(w.sorted[i - 1] + w.sorted[j - 1], 8);
    assert_eq!(w.probes.last(), Some(&w.pair));
}

#[test]
fn no_pair_and_window_of_one() {
    install().unwrap();
    let (_, w) = run(&vector("4 2 9").unwrap(), 1, "100").unwrap();
    assert_eq!(w.maxima, vec![4, 2, 9]);
    assert_eq!(w.pair, (0, 0));
}
