use crate::migrations::Migrations;
use crate::setting::{message_of_the_refusal_to_begin, Fate, Setting, LIMITS};

const END_EACH_OTHER_CONNECTION: &str = "select pg_terminate_backend(pid) from pg_stat_activity
where datname = current_database() and pid <> pg_backend_pid()";

const REASONS: [&str; 2] = ["connection closed", "the database gives the code 57P01"];

const WHAT_FOLLOWS_THE_REASON: &str = ". The service carried out `create shop.tee_S`, and the records do not hold it. The next run finds out what became of it";

#[test]
fn a_database_that_ends_the_connection_after_an_answer() {
    let mut setting = Setting::new("ends_the_connection");
    let migrations = Migrations::of_the_example();
    let mut client = setting.database.client();

    let run = setting.begun(&migrations);
    let mut count = 0;
    let stopped = setting.go_on(run, |_| {
        count += 1;
        if count == 3 {
            client.batch_execute(END_EACH_OTHER_CONNECTION).unwrap();
        }
        Fate::Answered
    });

    let message = stopped.unwrap_err().message();
    let reason = message
        .strip_prefix("the records could not be written: ")
        .and_then(|rest| rest.strip_suffix(WHAT_FOLLOWS_THE_REASON));
    assert!(
        reason.is_some_and(|reason| REASONS.contains(&reason)),
        "{message}"
    );
    assert_eq!(setting.service.received().len(), 3);

    setting.service.forget_what_was_received();
    setting.carry_out(&migrations).unwrap();

    assert_eq!(setting.service.looks(), 1);
    assert_eq!(
        setting.service.received_in_short(),
        ["create shop.tee_M", "create shop.tee_L"]
    );
}

#[test]
fn a_database_that_takes_no_writes() {
    let setting = Setting::new("takes_no_writes");
    setting.database.on_the_server(&format!(
        "alter database \"{}\" set default_transaction_read_only = on",
        setting.database.name
    ));
    let records = setting.read(&Migrations::of_the_example()).unwrap();

    assert_eq!(
        message_of_the_refusal_to_begin(records.begin(LIMITS)),
        "the records could not be written: the database gives the code 25006"
    );
}
