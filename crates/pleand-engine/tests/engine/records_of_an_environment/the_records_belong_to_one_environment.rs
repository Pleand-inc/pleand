use crate::migrations::{Migrations, TEES};
use crate::setting::{environment, message_of_the_refusal, read_in, Setting};

#[test]
fn a_copy_of_the_database_of_another_environment() {
    let mut main = Setting::new("main");
    main.environment = environment("main");
    let migrations = Migrations::of_the_example();
    main.carry_out(&migrations).unwrap();
    let copy = main.database.copy("copy");
    let before = copy.every_row();

    let read = read_in(&copy, environment("develop"), &migrations);

    assert_eq!(
        message_of_the_refusal(read),
        "the records are those of the environment `main` and not of `develop`"
    );
    assert_eq!(copy.every_row(), before);
}

#[test]
fn an_older_copy_of_the_same_environment() {
    let mut main = Setting::new("newer");
    main.environment = environment("main");
    main.carry_out(&Migrations::first_of_the_example()).unwrap();
    let older = main.database.copy("older");
    let migrations = Migrations::of_the_example();
    main.carry_out(&migrations).unwrap();

    let records = read_in(&older, environment("main"), &migrations).unwrap();

    assert_eq!(records.plan().migrations, [TEES]);
}
