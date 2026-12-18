use crate::migrations::Migrations;
use crate::setting::{message_of_the_refusal, Setting};

const SCHEMA_OF_ANOTHER_PROGRAM: &str = "create schema pleand;
create table pleand.environment (name text);
insert into pleand.environment values ('develop')";

#[test]
fn records_of_a_later_version_and_a_schema_that_something_else_made() {
    let migrations = Migrations::of_the_example();
    let mut later = Setting::new("later");
    later.carry_out(&migrations).unwrap();
    later
        .database
        .execute("update pleand.environment set form = form + 1");
    let before = later.database.every_row();

    assert_eq!(
        message_of_the_refusal(later.read(&migrations)),
        "the records have the form 2, and this version of the tool knows the form 1"
    );
    assert_eq!(later.database.every_row(), before);

    let another = Setting::new("another_program");
    another.database.execute(SCHEMA_OF_ANOTHER_PROGRAM);

    assert_eq!(
        message_of_the_refusal(another.read(&migrations)),
        "the database has a schema `pleand` that holds no records of this tool"
    );
    assert_eq!(
        another.database.column(
            "select relname::text from pg_class where relnamespace = 'pleand'::regnamespace"
        ),
        ["environment"]
    );
    assert_eq!(
        another.database.one("select name from pleand.environment"),
        "develop"
    );
}
