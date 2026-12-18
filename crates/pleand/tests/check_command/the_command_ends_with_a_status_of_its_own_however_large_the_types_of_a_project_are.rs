use std::fmt::Write;

use crate::helpers::{checked, folder_of_the_test, run, write, Run, PROJECT};

const ITEMS: usize = 10_000;

const DOUBLINGS: usize = 100;

fn rows(count: usize, row: impl Fn(usize) -> String) -> String {
    (0..count).fold(String::new(), |mut text, place| {
        writeln!(text, "{}", row(place)).unwrap();
        text
    })
}

fn doubling_types() -> String {
    format!(
        "let a0 = (1, 1)\n{}",
        rows(DOUBLINGS, |place| format!(
            "let a{} = (a{place}, a{place})",
            place + 1
        ))
    )
}

fn run_on(test: &str, main: &str) -> Run {
    let folder = folder_of_the_test(test);
    write(
        &folder,
        &[("project.pleand", PROJECT), ("main.pleand", main)],
    );
    run(&folder, &["check"])
}

#[test]
fn a_type_that_doubles_with_each_line() {
    let main = format!("{}let same = a100 == a100\n", doubling_types());
    assert_eq!(
        run_on("a_type_that_doubles_with_each_line", &main),
        checked("2 files, which manage 0 things")
    );
}

#[test]
fn a_fault_that_names_such_a_type() {
    let main = format!("{}let b: Int = a100\n", doubling_types());
    let run = run_on("a_fault_that_names_such_a_type", &main);
    assert_eq!((run.status, run.out.as_str()), (Some(1), ""));
    let lines: Vec<&str> = run.err.lines().collect();
    assert_eq!(lines.len(), 4, "{lines:?}");
    assert!(lines[0].starts_with("error: ") && lines[0].len() < 1000);
    assert_eq!(
        &lines[1..],
        [
            " --> main.pleand:102:14",
            "let b: Int = a100",
            "             ^^^^"
        ]
    );
}

#[test]
fn ten_thousand_items_that_each_name_the_next() {
    let main = format!(
        "{}let a{ITEMS} = 1\n",
        rows(ITEMS, |place| format!("let a{place} = a{}", place + 1))
    );
    assert_eq!(
        run_on("ten_thousand_items_that_each_name_the_next", &main),
        checked("2 files, which manage 0 things")
    );
}

#[test]
fn ten_thousand_types_that_each_hold_the_next() {
    let main = format!(
        "{}struct A{ITEMS} {{ last: Int }}\nfn same(one: A0, other: A0) -> Bool {{ one == other }}\n",
        rows(ITEMS, |place| format!(
            "struct A{place} {{ next: A{} }}",
            place + 1
        ))
    );
    assert_eq!(
        run_on("ten_thousand_types_that_each_hold_the_next", &main),
        checked("2 files, which manage 0 things")
    );
}
