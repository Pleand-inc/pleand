use std::thread;

use pleand_engine::{EnvironmentOfTheRecords, LastRun};

use crate::database::Database;
use crate::migrations::Migrations;
use crate::setting::{environment, read_in, store_at, Fate, Setting, LIMITS};

const ROLE: (&str, &str) = ("pleand_tests_guest", "of-the-guest");

const APPLICATION: &str = "create table public.products (name text);
insert into public.products values ('of the application')";

#[test]
fn a_new_environment_beside_the_tables_of_an_application() {
    let (role, password) = ROLE;
    let mut setting = Setting::new("beside");
    setting.database.execute(&format!(
        "{APPLICATION};
         do $$ begin create role {role} login; exception when duplicate_object then null; end $$;
         alter role {role} password '{password}';
         grant create on database \"{}\" to {role}",
        setting.database.name
    ));
    let address = setting.database.address_for(ROLE);
    let migrations = Migrations::of_the_example();
    let read = || {
        EnvironmentOfTheRecords::read(
            store_at(&address),
            setting.environment.clone(),
            migrations.past(),
        )
        .unwrap()
    };

    let records = read();

    assert_eq!(records.last_run(), LastRun::None);
    assert!(!setting.database.has_the_schema());

    let run = read().begin(LIMITS).unwrap();
    setting.go_on(run, |_| Fate::Answered).unwrap();

    assert!(setting.database.has_the_schema());
    assert_eq!(
        setting.database.column("select name from public.products"),
        ["of the application"]
    );
    let mut client = setting.database.client();
    client.batch_execute(&format!("set role {role}")).unwrap();
    assert!(client.query("select * from public.products", &[]).is_err());
}

fn reads_until_there_are_records(database: &Database, migrations: &Migrations) {
    loop {
        let records = read_in(database, environment("develop"), migrations);
        match records.unwrap().last_run() {
            LastRun::None => {}
            LastRun::Ended | LastRun::NotEnded { .. } => return,
        }
    }
}

#[test]
fn records_that_are_read_while_another_run_makes_them() {
    let migrations = Migrations::of_the_example();
    for round in 0..10 {
        let setting = Setting::new(&format!("read_meanwhile_{round}"));
        let records = setting.read(&migrations).unwrap();
        thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| reads_until_there_are_records(&setting.database, &migrations));
            }
            scope.spawn(|| records.begin(LIMITS).unwrap());
        });
    }
}
