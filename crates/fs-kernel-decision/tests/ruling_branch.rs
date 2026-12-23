//! The four answers asked by name and turned into a `Result`: no caller needs to match a ruling to branch.
//!
//! Pattern: Specification test over `Ruling::is_*` and `Ruling::into_result`.

use fs_kernel_decision::{Pending, Ruling};
use fs_kernel_types::Utc;

type Said = Ruling<u8, &'static str>;

fn pending() -> Pending {
    Pending::until(Utc::from_millis(7))
}

#[test]
fn each_answer_says_which_one_it_is() {
    let all: [(Said, [bool; 4]); 4] = [
        (Ruling::Yes(1), [true, false, false, false]),
        (Ruling::No("because"), [false, true, false, false]),
        (Ruling::Nothing, [false, false, true, false]),
        (Ruling::NotYet(pending()), [false, false, false, true]),
    ];
    for (ruling, [yes, no, nothing, not_yet]) in all {
        assert_eq!(ruling.is_yes(), yes);
        assert_eq!(ruling.is_no(), no);
        assert_eq!(ruling.is_nothing(), nothing);
        assert_eq!(ruling.is_not_yet(), not_yet);
    }
}

#[test]
fn only_the_yes_passes_and_every_other_answer_is_its_own_error() {
    let into = |ruling: Said| {
        ruling.into_result(
            |why| format!("no:{why}"),
            || "nothing".to_owned(),
            |wait| format!("not-yet:{:?}", wait.wake().0),
        )
    };
    assert_eq!(into(Ruling::Yes(5)), Ok(5));
    assert_eq!(into(Ruling::No("rule")), Err("no:rule".to_owned()));
    assert_eq!(into(Ruling::Nothing), Err("nothing".to_owned()));
    assert_eq!(
        into(Ruling::NotYet(pending())),
        Err(format!("not-yet:{:?}", Some(Utc::from_millis(7))))
    );
}
