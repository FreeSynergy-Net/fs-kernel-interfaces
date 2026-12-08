//! The Kleene logic, as it moved here: the whole 3 x 3 table.

use fs_kernel_decision::Answer::{self, No, Open, Yes};

const ALL: [Answer; 3] = [Yes, No, Open];

#[test]
fn and_or_not_are_kleene() {
    let and = [[Yes, No, Open], [No, No, No], [Open, No, Open]];
    let or = [[Yes, Yes, Yes], [Yes, No, Open], [Yes, Open, Open]];
    for (i, a) in ALL.into_iter().enumerate() {
        for (j, b) in ALL.into_iter().enumerate() {
            assert_eq!(a.and(b), and[i][j], "{a:?} and {b:?}");
            assert_eq!(a.or(b), or[i][j], "{a:?} or {b:?}");
        }
    }
    assert_eq!(ALL.map(Answer::not), [No, Yes, Open]);
}
