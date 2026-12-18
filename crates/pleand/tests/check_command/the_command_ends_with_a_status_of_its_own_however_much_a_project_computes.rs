use crate::helpers::{checked, faults, folder_of_the_test, lines, run, write, PROJECT};

#[test]
fn a_project_that_asks_for_too_much() {
    let folder = folder_of_the_test("a_project_that_asks_for_too_much");
    let line = "let a = range(1, 9000000000000000000)";
    write(
        &folder,
        &[("project.pleand", PROJECT), ("main.pleand", line)],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            "error: the evaluation of the project holds more than 10,000,000 values",
            " --> main.pleand:1:9",
            line,
            "        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^",
        ]))
    );
}

#[test]
fn a_value_of_1_000_000_levels_and_a_recursion_of_1_000_000_calls() {
    let folder =
        folder_of_the_test("a_value_of_1_000_000_levels_and_a_recursion_of_1_000_000_calls");
    let links = "range(0, 1000000).fold(Link { }, |link, n| Link { next: Some(link) })";
    for rest in [
        format!("let other = {links}\nlet same = chain == other\n"),
        "fn depth(link: Link) -> Int { match link.next { None => 0, Some(next) => 1 + depth(next) } }\nlet deep = depth(chain)\n".to_owned(),
    ] {
        let main = format!("struct Link {{ next: Option<Link> }}\nlet chain = {links}\n{rest}");
        write(
            &folder,
            &[("project.pleand", PROJECT), ("main.pleand", &main)],
        );
        assert_eq!(
            run(&folder, &["check"]),
            checked("2 files, which manage 0 things"),
            "{rest}"
        );
    }
}
