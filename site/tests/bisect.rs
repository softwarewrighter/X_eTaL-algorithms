//! The Bisect page's model, run natively with the pinned X_eTaL.

use algorithms_site::{bisect::{query, run}, install, prefix::vector};

#[test]
fn bisect_page_runs_xetal() {
    install().unwrap();
    let v = vector("70 10 20 60 20 30 50 40").unwrap();
    let (src, b) = run(&v, &query("70").unwrap()).unwrap();
    assert!(src.contains("bi:b_inaryTrace"));
    assert_eq!(b.v, vec![10, 20, 20, 30, 40, 50, 60, 70]);
    assert_eq!(b.found, 8);
    assert_eq!(b.probes, vec![(1, 8, 4), (5, 8, 6), (7, 8, 7), (8, 8, 8)]);
    assert_eq!((b.linear, b.lower, b.upper), (8, 8, 9));
    assert_eq!(b.below, vec![1, 1, 1, 1, 1, 1, 1, 0]);
    assert_eq!(b.exponential, (8, 6));
    assert_eq!(b.interpolation.0, 8);
}

#[test]
fn absent_and_outside() {
    install().unwrap();
    let v = vector("5 1 3").unwrap();
    let (_, b) = run(&v, "2").unwrap();
    assert_eq!((b.found, b.lower, b.upper), (0, 2, 2));
    let (_, b) = run(&v, "99").unwrap();
    assert_eq!((b.found, b.lower, b.interpolation), (0, 4, (0, 0)));
    assert_eq!(query("x"), None);
}
