//! The Sorting page's model, run natively with the pinned X_eTaL.

use algorithms_site::{install, prefix::vector, sorting::run};

#[test]
fn sorting_page_runs_xetal() {
    install().unwrap();
    let v = vector("5 2 4 6 1 3").unwrap();
    let (src, s) = run(&v).unwrap();
    assert!(src.contains("so:s_hellTrace"));
    assert_eq!(s.v, vec![5, 2, 4, 6, 1, 3]);
    let sorted = vec![1, 2, 3, 4, 5, 6];
    for t in &s.traces {
        assert_eq!(t.states.first(), Some(&s.v), "{}", t.title);
        assert_eq!(t.states.last(), Some(&sorted), "{}", t.title);
    }
    let counts: Vec<(usize, usize)> = s.traces.iter().map(|t| (t.comparisons, t.swaps)).collect();
    assert_eq!(counts[..4], [(15, 9), (15, 3), (12, 9), (14, 9)]);
    assert_eq!(s.traces.len(), 8);
    assert_eq!(s.traces[3].states.len(), 9);
    assert_eq!((s.traces[7].title, s.traces[7].unit, s.traces[7].comparisons), ("Radix sort", "moves", 0));
    assert_eq!(s.inversions, 9);
    assert_eq!((s.rank_sorted.clone(), s.builtin.clone()), (sorted.clone(), sorted));
}

#[test]
fn stability_and_one_item() {
    install().unwrap();
    let (_, s) = run(&vector("2 2 1").unwrap()).unwrap();
    assert_eq!(s.stable, vec![3, 1, 2]);
    assert_eq!(s.unstable, vec![3, 2, 1]);
    let (_, s) = run(&vector("7").unwrap()).unwrap();
    assert!(s.traces.iter().all(|t| t.states.last() == Some(&vec![7])));
}

#[test]
fn negatives_skip_radix() {
    install().unwrap();
    let (src, s) = run(&vector("3 -1 2").unwrap()).unwrap();
    assert!(!src.contains("so:r_adixTrace"));
    assert_eq!(s.traces.len(), 7);
    assert!(s.traces.iter().all(|t| t.states.last() == Some(&vec![-1, 2, 3])));
}
