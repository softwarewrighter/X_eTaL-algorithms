//! The Prefix page's model, run natively with the pinned X_eTaL.

use algorithms_site::{install, prefix::{run, vector}};

#[test]
fn prefix_page_runs_xetal() {
    install().unwrap();
    let v = vector("3 1 4 1 5 9 2 6").unwrap();
    let (src, p) = run(&v).unwrap();
    assert!(src.contains("px:h_illisSteele"));
    assert_eq!(p.inclusive, vec![3, 4, 8, 9, 14, 23, 25, 31]);
    assert_eq!(p.exclusive, vec![0, 3, 4, 8, 9, 14, 23, 25]);
    assert_eq!(p.suffix.first(), Some(&31));
    assert_eq!(p.hs_states.len(), 4);
    assert_eq!(p.hs_states.last().unwrap(), &p.inclusive);
    assert_eq!(p.hs_counts, (17, 3));
    assert_eq!(p.blelloch, p.exclusive);
    assert_eq!(p.bl_counts, (14, 6));
    assert_eq!(p.bl_states.len(), 8);
}

#[test]
fn input_is_only_numbers() {
    assert_eq!(vector("1, 2; -3 x"), Some("1 2 -3".into()));
    assert_eq!(vector("p_rint! 1"), Some("1".into()));
    assert_eq!(vector("abc"), None);
    install().unwrap();
    let (_, p) = run(&vector("-5 7 0").unwrap()).unwrap();
    assert_eq!(p.inclusive, vec![-5, 2, 2]);
    assert_eq!(p.bl_counts, (6, 4));
}
