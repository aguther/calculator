use calculator_core::{Action, Calculator, Mode};
fn run(mode: Mode, keys: &str) -> Calculator {
    let mut c = Calculator {
        mode,
        ..Default::default()
    };
    for key in keys.chars() {
        assert!(c.apply(Action::from_char(key).unwrap()), "{keys} at {key}");
    }
    c
}
#[test]
fn revisions_recompute_subtotals_and_reject_invalid_tapes() {
    let mut c = run(Mode::Time, "130+45=*2=");
    assert!(c.revise(0, Some("2:00")));
    assert_eq!(c.current_text(), "5:30");
    assert!(c.revise(1, None));
    assert_eq!(c.current_text(), "4:00");
    assert!(!c.revise(0, Some("1:abc")));
    let mut n = run(Mode::Number, "6/(3)=");
    let old = n.state().clone();
    assert!(!n.revise(2, None));
    assert!(!n.revise(2, Some("0")));
    assert_eq!(*n.state(), old);
    assert!(n.revise(2, Some("1,5")));
    assert_eq!(n.total(), 4.);
}
