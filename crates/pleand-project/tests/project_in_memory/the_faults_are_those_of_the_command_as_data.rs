use pleand_migrations::Answers;
use pleand_project::{next_migration_in, things_in};

use crate::helpers::{name, places_of, texts, PROJECT};

#[test]
fn several_faults_and_one_that_a_check_before_it_hides() {
    let texts = texts(&[
        ("project.pleand", PROJECT),
        ("catalog/tees.pleand", "let a = missing\nlet b = gone\n"),
        ("main.pleand", "let c = lost\nlet d: Int = \"1\"\n"),
    ]);
    let of_the_things = things_in(&texts).unwrap_err();
    assert_eq!(
        places_of(&of_the_things, &texts),
        [
            "catalog/tees.pleand:1:9",
            "catalog/tees.pleand:2:9",
            "main.pleand:1:9",
        ]
    );
    let of_the_next = next_migration_in(&texts, Some(&name("next")), &Answers::default());
    assert_eq!(of_the_next.unwrap_err(), of_the_things);
}
