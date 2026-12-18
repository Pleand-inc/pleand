use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::helpers::{
    faults, files_of_the_migrations, folder_of_the_test, generate_the_first, lines, operations_in,
    run, run_of, said, write_the_state,
};

const MISSING: &str = "error: nothing was written, because answers are missing";
const NAME: &str = "  --name <name>: the name of the migration, such as `first`";
const NO_RENAME: &str = "  --no-rename: each such pair without a `--rename` is two things, and the first is deleted, which needs `--delete` too";

fn pair(old: &str, new: &str) -> String {
    format!("  --rename {old}={new}: the first is gone, and the second is new and equal to it")
}

fn generate_with_each_question(folder: &Path) {
    generate_the_first(folder, &[("tops", "A"), ("shirt", "S")]);
    write_the_state(folder, &[("top_wear", "A")]);
}

fn each_answer_is_missing() -> String {
    lines(&[
        MISSING,
        NAME,
        "  --delete: deletes `shop.shirt`",
        &pair("shop.tops", "shop.top_wear"),
        NO_RENAME,
    ])
}

#[test]
fn all_answers_are_missing() {
    let folder = folder_of_the_test("all_answers_are_missing");
    generate_with_each_question(&folder);
    let files = files_of_the_migrations(&folder);
    assert_eq!(
        run(&folder, &["generate"]),
        faults(&each_answer_is_missing())
    );
    assert_eq!(files_of_the_migrations(&folder), files);
    write_the_state(&folder, &[("tops", "B"), ("shirt", "S")]);
    assert_eq!(
        run(&folder, &["generate"]),
        faults(&lines(&[MISSING, NAME]))
    );
}

#[test]
fn the_answers_are_given() {
    let folder = folder_of_the_test("the_answers_are_given");
    generate_with_each_question(&folder);
    let arguments = [
        "generate",
        "--name",
        "wear",
        "--rename",
        "shop.tops=shop.top_wear",
        "--delete",
    ];
    assert_eq!(
        run(&folder, &arguments),
        said("wrote migrations/0002_wear.migration: 1 to rename, 1 to delete")
    );
}

fn numbered(start: &str, count: usize) -> Vec<(String, String)> {
    (0..count)
        .map(|number| (format!("{start}{number:02}"), format!("{number:02}")))
        .collect()
}

fn borrowed(entries: &[(String, String)]) -> Vec<(&str, &str)> {
    entries
        .iter()
        .map(|(entry, name)| (entry.as_str(), name.as_str()))
        .collect()
}

#[test]
fn more_than_ten_deletions() {
    let folder = folder_of_the_test("more_than_ten_deletions");
    for (count, in_short) in [
        (12, "`shop.a00`, `shop.a01`, `shop.a02`, `shop.a03`, `shop.a04`, `shop.a05`, `shop.a06`, `shop.a07`, `shop.a08`, `shop.a09` and 2 more"),
        (10, "`shop.a00`, `shop.a01`, `shop.a02`, `shop.a03`, `shop.a04`, `shop.a05`, `shop.a06`, `shop.a07`, `shop.a08` and `shop.a09`"),
    ] {
        let folder = folder.join(count.to_string());
        generate_the_first(&folder, &borrowed(&numbered("a", count)));
        write_the_state(&folder, &[]);
        assert_eq!(
            run(&folder, &["generate", "--name", "less"]),
            faults(&lines(&[MISSING, &format!("  --delete: deletes {in_short}")]))
        );
    }
}

#[test]
fn more_than_ten_pairs_that_may_be_a_rename() {
    let folder = folder_of_the_test("more_than_ten_pairs_that_may_be_a_rename");
    generate_the_first(&folder, &borrowed(&numbered("a", 12)));
    write_the_state(&folder, &borrowed(&numbered("b", 12)));
    let pairs: Vec<String> = (0..12)
        .map(|number| pair(&format!("shop.a{number:02}"), &format!("shop.b{number:02}")))
        .collect();
    let mut said: Vec<&str> = vec![MISSING];
    said.extend(pairs.iter().map(String::as_str));
    said.push(NO_RENAME);
    assert_eq!(
        run(&folder, &["generate", "--name", "more"]),
        faults(&lines(&said))
    );
}

#[test]
fn one_rename_and_no_other() {
    let folder = folder_of_the_test("one_rename_and_no_other");
    generate_the_first(&folder, &[("tops", "A"), ("old", "B")]);
    write_the_state(&folder, &[("top_wear", "A"), ("new", "B")]);
    let arguments = [
        "generate",
        "--name",
        "wear",
        "--rename",
        "shop.tops=shop.top_wear",
        "--no-rename",
        "--delete",
    ];
    assert_eq!(run(&folder, &arguments).status, Some(0));
    assert_eq!(
        operations_in(&folder, "0002_wear.migration"),
        [
            "rename shop.tops => shop.top_wear",
            "create shop.new Category { name: \"B\" }",
            "delete shop.old Category { name: \"B\" }",
        ]
    );
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn in_a_terminal(program: &str) -> Command {
    let mut command = Command::new("script");
    if cfg!(target_os = "macos") {
        command.args(["-q", "/dev/null", program, "generate"]);
    } else {
        command.args(["-qec", &format!("{program} generate"), "/dev/null"]);
    }
    command
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_terminal_and_an_input_that_holds_an_answer() {
    let folder = folder_of_the_test("a_terminal_and_an_input_that_holds_an_answer");
    generate_with_each_question(&folder);
    let program = env!("CARGO_BIN_EXE_pleand");
    let mut child = Command::new(program)
        .arg("generate")
        .current_dir(&folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"y\n").unwrap();
    assert_eq!(
        run_of(child.wait_with_output().unwrap()),
        faults(&each_answer_is_missing())
    );
    let shown = in_a_terminal(program)
        .current_dir(&folder)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(shown.status.code(), Some(1));
    let shown = String::from_utf8(shown.stdout)
        .unwrap()
        .replace("\r\n", "\n");
    assert!(shown.ends_with(&each_answer_is_missing()), "{shown:?}");
}
