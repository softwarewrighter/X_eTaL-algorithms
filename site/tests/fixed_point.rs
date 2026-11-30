//! The FixedPoint page's model, run natively with the pinned X_eTaL.

use algorithms_site::{fixed_point::{float, run}, install};

#[test]
fn fixed_point_page_runs_xetal() {
    install().unwrap();
    let (src, p) = run(&float("2").unwrap()).unwrap();
    assert!(src.contains("fx:s_qrtTrace"));
    assert_eq!(p.damped.first(), Some(&1.0));
    assert!((p.damped.last().unwrap() - p.builtin).abs() < 1e-9);
    assert_eq!(p.damped_counts, (5, 1));
    assert_eq!(&p.undamped[..4], &[1.0, 2.0, 1.0, 2.0]);
    assert_eq!(p.undamped_counts, (100, 0));
    assert_eq!(p.newton_counts.1, 1);
    assert!((p.half - p.builtin).abs() < 1e-9);
    assert!(p.halvings > p.newton_counts.0);
}

#[test]
fn inputs() {
    assert_eq!(float("2"), Some("2.0".into()));
    assert_eq!(float("0.5"), Some("0.5".into()));
    assert_eq!(float("-1"), None);
    assert_eq!(float("x"), None);
    install().unwrap();
    let (_, p) = run("0.25").unwrap();
    assert!((p.builtin - 0.5).abs() < 1e-12);
    assert!((p.half - 0.5).abs() < 1e-9);
}
