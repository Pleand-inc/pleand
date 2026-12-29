use std::net::TcpListener;
use std::path::Path;

use crate::database::TABLES;
use crate::helpers::{
    faults, folder_of_the_test, make_the_sum_fit, replace, repository, run, write,
};
use crate::shop::{example, planned_at, Shop, VARIABLE};

fn write_with_targets(project: &Path, targets: &[&str]) {
    let of_each = |line: fn(&str) -> String| {
        let lines: Vec<String> = targets.iter().map(|name| line(name)).collect();
        lines.join("\n")
    };
    let named = of_each(|name| {
        format!("{name}: cafe24::Shop {{ mall: \"test-mall\", app: secret(\"CAFE24_APP\") }},")
    });
    let managed = of_each(|name| {
        format!("manage {name} {{ {name}_tops: cafe24::Category {{ name: \"T\" }} }}")
    });
    let project_file =
        format!("environment develop {{ records: postgres(secret(\"{VARIABLE}\")),\n{named}\n}}\n");
    write(
        project,
        &[("project.pleand", &project_file), ("main.pleand", &managed)],
    );
}

#[test]
fn a_variable_that_is_not_there() {
    assert_eq!(
        run(
            &repository(),
            &["plan", "examples/shop", "--env", "develop"]
        ),
        faults("error: the address of the records is to stand in the variable `DEVELOP_RECORDS_URL`, which is not there\n")
    );
}

#[test]
fn records_that_are_refused_and_a_target_that_is_not_named() {
    let project = example("records_that_are_refused_by_plan_env");
    let mut shop = Shop::new("plan_env_refused");
    shop.carry_out(&project);
    let changes = [
        (
            "update pleand.environment set name = 'main'",
            "the records are those of the environment `main` and not of `develop`",
        ),
        (
            "update pleand.migrations set hash = 'other' where name = '0002_tees'",
            "`0002_tees` was carried out with other text than the folder has",
        ),
        (
            "update pleand.targets set fields = fields || '{\"mall\": \"other\"}'",
            "the target `shop` is another account: the records hold `other` as its `mall`, and the environment names `test-mall`",
        ),
        (
            "delete from pleand.things where address = 'shop.tops'",
            "the records lack `shop.tops`, which their migrations make",
        ),
    ];
    for (change, message) in changes {
        shop.database.execute("create schema before");
        for table in TABLES {
            shop.database.execute(&format!(
                "create table before.{table} as select * from pleand.{table}"
            ));
        }
        shop.database.execute(change);
        assert_eq!(
            shop.planned(&project),
            faults(&format!("error: {message}\n"))
        );
        for table in TABLES {
            shop.database.execute(&format!(
                "truncate pleand.{table}; insert into pleand.{table} overriding system value select * from before.{table}"
            ));
        }
        shop.database.execute("drop schema before cascade");
    }

    let project = folder_of_the_test("a_target_that_is_not_named_by_plan_env");
    let mut shop = Shop::with("plan_env_not_named", &["shop", "old"]);
    write_with_targets(&project, &["shop", "old"]);
    assert_eq!(run(&project, &["generate", "--name", "first"]).err, "");
    shop.carry_out(&project);
    write_with_targets(&project, &["shop"]);
    let without = run(&project, &["generate", "--name", "without", "--delete"]);
    assert_eq!(without.err, "");
    assert_eq!(
        shop.planned(&project),
        faults("error: the environment `develop` names no target `old`, and the migrations to carry out change things there\n")
    );
}

#[test]
fn a_project_with_a_fault() {
    let changed = example("a_price_that_was_changed_of_plan_env");
    replace(&changed.join("main.pleand"), "13000", "14000");
    let not_fitting = example("a_migration_that_does_not_fit_of_plan_env");
    replace(
        &not_fitting.join("migrations/0002_tees.migration"),
        "update shop.shirt",
        "update shop.gone",
    );
    make_the_sum_fit(&not_fitting, &["0001_first", "0002_tees"]);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();

    for project in [changed, not_fitting] {
        let fault = run(&project, &["plan", "--after", "nothing"]);
        assert_eq!(fault.status, Some(1));
        assert!(!fault.err.contains("DEVELOP_RECORDS_URL"));

        assert_eq!(run(&project, &["plan", "--env", "develop"]), fault);
        let address = format!("postgres://a:b@127.0.0.1:{port}/c");
        assert_eq!(planned_at(&project, &address), fault);
    }
    assert!(listener.accept().is_err());
}
