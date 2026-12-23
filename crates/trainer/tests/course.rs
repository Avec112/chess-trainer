mod common;

use common::trainer;

#[test]
fn the_course_has_three_openings_in_order() {
    let openings = trainer().openings().unwrap();
    let mut course: Vec<_> = openings
        .iter()
        .filter_map(|o| Some((o.course_number?, o.id.as_str())))
        .collect();
    course.sort();
    assert_eq!(
        course,
        [
            (1, "italian-game"),
            (2, "scandinavian-defense"),
            (3, "queens-pawn-game")
        ]
    );
    assert_eq!(openings.len(), 8, "the others are still in the register");
}
