use crate::helpers::{
    fault_of_the_text_in, faults, folder_of_the_test, lines, name_not_in_reach, run, write,
    FAULT_OF_THE_TEXT, PROJECT,
};

const NAME_THAT_IS_NOT_IN_REACH: &str = "let c = lost\n";

#[test]
fn two_files_with_a_fault_each() {
    let folder = folder_of_the_test("two_files_with_a_fault_each");
    write(
        &folder,
        &[
            ("shop/project.pleand", PROJECT),
            ("shop/main.pleand", FAULT_OF_THE_TEXT),
            ("shop/catalog/tees.pleand", FAULT_OF_THE_TEXT),
        ],
    );
    assert_eq!(
        run(&folder, &["check", "shop"]),
        faults(&format!(
            "{}{}",
            fault_of_the_text_in("catalog/tees.pleand"),
            fault_of_the_text_in("main.pleand")
        ))
    );
}

#[cfg(unix)]
#[test]
fn the_folder_of_the_project_that_cannot_be_listed() {
    use std::fs::{self, Permissions};
    use std::os::unix::fs::PermissionsExt;

    let folder = folder_of_the_test("the_folder_of_the_project_that_cannot_be_listed");
    let shop = folder.join("shop");
    write(&folder, &[("shop/project.pleand", PROJECT)]);
    fs::set_permissions(&shop, Permissions::from_mode(0o100)).unwrap();
    let reason = fs::read_dir(&shop).unwrap_err();
    let checked = run(&folder, &["check", "shop"]);
    fs::set_permissions(&shop, Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        checked,
        faults(&lines(&[
            &format!("error: the folder could not be read: {reason}"),
            " --> .",
        ]))
    );
}

#[cfg(unix)]
#[test]
fn a_file_and_a_folder_that_cannot_be_read() {
    use std::fs::{self, Permissions};
    use std::os::unix::fs::PermissionsExt;

    use crate::helpers::MODULE;

    let folder = folder_of_the_test("a_file_and_a_folder_that_cannot_be_read");
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            ("main.pleand", MODULE),
            ("catalog/tees.pleand", MODULE),
        ],
    );
    let file = folder.join("main.pleand");
    let catalog = folder.join("catalog");
    fs::set_permissions(&file, Permissions::from_mode(0o000)).unwrap();
    fs::set_permissions(&catalog, Permissions::from_mode(0o000)).unwrap();
    let reason_of_the_file = fs::read(&file).unwrap_err();
    let reason_of_the_folder = fs::read_dir(&catalog).unwrap_err();
    let checked = run(&folder, &["check"]);
    fs::set_permissions(&file, Permissions::from_mode(0o644)).unwrap();
    fs::set_permissions(&catalog, Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        checked,
        faults(&lines(&[
            &format!("error: the folder could not be read: {reason_of_the_folder}"),
            " --> catalog",
            &format!("error: the file could not be read: {reason_of_the_file}"),
            " --> main.pleand",
        ]))
    );
}

#[test]
fn faults_of_names_in_two_files() {
    let folder = folder_of_the_test("faults_of_names_in_two_files");
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            ("catalog/tees.pleand", "let a = missing\nlet b = gone\n"),
            ("main.pleand", NAME_THAT_IS_NOT_IN_REACH),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&format!(
            "{}{}{}",
            name_not_in_reach("catalog/tees.pleand:1:9", "let a = missing", "missing"),
            name_not_in_reach("catalog/tees.pleand:2:9", "let b = gone", "gone"),
            name_not_in_reach("main.pleand:1:9", "let c = lost", "lost"),
        ))
    );
}

#[test]
fn a_fault_of_a_file_without_a_place_comes_before_its_faults_of_names() {
    let folder =
        folder_of_the_test("a_fault_of_a_file_without_a_place_comes_before_its_faults_of_names");
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            ("catalog/my-tees.pleand", "let a = missing\n"),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&format!(
            "{}{}",
            lines(&[
                "error: a part of the path of a module is a name that starts with a lower-case letter, and is no keyword: `my-tees` is none",
                " --> catalog/my-tees.pleand",
            ]),
            name_not_in_reach("catalog/my-tees.pleand:1:9", "let a = missing", "missing"),
        ))
    );
}

#[test]
fn a_fault_of_another_kind_keeps_the_names_from_being_checked() {
    let folder = folder_of_the_test("a_fault_of_another_kind_keeps_the_names_from_being_checked");
    for (tees, fault) in [
        (
            "let a = @\n",
            lines(&[
                "error: `@` starts no word",
                " --> catalog/tees.pleand:1:9",
                "let a = @",
                "        ^",
            ]),
        ),
        (
            "manage shop { }\n",
            lines(&[
                "error: a `manage` block stands in `main.pleand` at the top of the project",
                " --> catalog/tees.pleand:1:1",
                "manage shop { }",
                "^^^^^^",
            ]),
        ),
    ] {
        write(
            &folder,
            &[
                ("project.pleand", PROJECT),
                ("main.pleand", NAME_THAT_IS_NOT_IN_REACH),
                ("catalog/tees.pleand", tees),
            ],
        );
        assert_eq!(run(&folder, &["check"]), faults(&fault));
    }
    #[cfg(unix)]
    {
        use std::fs::{self, Permissions};
        use std::os::unix::fs::PermissionsExt;

        let tees = folder.join("catalog/tees.pleand");
        fs::write(&tees, "let a = 1\n").unwrap();
        fs::set_permissions(&tees, Permissions::from_mode(0o000)).unwrap();
        let reason = fs::read(&tees).unwrap_err();
        let checked = run(&folder, &["check"]);
        fs::set_permissions(&tees, Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            checked,
            faults(&lines(&[
                &format!("error: the file could not be read: {reason}"),
                " --> catalog/tees.pleand",
            ]))
        );
    }
}

#[test]
fn faults_of_types_in_two_files() {
    let folder = folder_of_the_test("faults_of_types_in_two_files");
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            ("catalog/tees.pleand", "let a: Int = \"1\"\n"),
            (
                "main.pleand",
                "let b = match true { true => 1 }\nlet c: Text = 1\n",
            ),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            "error: this place takes `Int`, and the value is `Text`",
            " --> catalog/tees.pleand:1:14",
            "let a: Int = \"1\"",
            "             ^^^",
            "error: no case of this `match` takes `false`",
            " --> main.pleand:1:15",
            "let b = match true { true => 1 }",
            "              ^^^^",
            "error: this place takes `Text`, and the value is `Int`",
            " --> main.pleand:2:15",
            "let c: Text = 1",
            "              ^",
        ]))
    );
}

#[test]
fn a_fault_of_a_name_keeps_the_types_from_being_checked() {
    let folder = folder_of_the_test("a_fault_of_a_name_keeps_the_types_from_being_checked");
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            ("catalog/tees.pleand", "let a = missing\n"),
            ("main.pleand", "let b: Int = \"1\"\n"),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&name_not_in_reach(
            "catalog/tees.pleand:1:9",
            "let a = missing",
            "missing"
        ))
    );
}

#[test]
fn faults_of_the_recursion_in_two_files() {
    let folder = folder_of_the_test("faults_of_the_recursion_in_two_files");
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            ("catalog/tees.pleand", "struct Loop { next: fn(Loop) -> Int }\n"),
            (
                "main.pleand",
                "fn f(n: Int) -> Int { f(n) }\nstruct Loop { next: fn(Loop) -> Int }\nfn g(n: Int) -> Int { let again = g; 1 }\n",
            ),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            "error: a type does not hold itself in a parameter of a function, and `Loop` does here",
            " --> catalog/tees.pleand:1:24",
            "struct Loop { next: fn(Loop) -> Int }",
            "                       ^^^^",
            "error: `f` calls itself, and this call gives no parameter a part of what it holds, such as the rest of a list",
            " --> main.pleand:1:23",
            "fn f(n: Int) -> Int { f(n) }",
            "                      ^^^^",
            "error: a type does not hold itself in a parameter of a function, and `Loop` does here",
            " --> main.pleand:2:24",
            "struct Loop { next: fn(Loop) -> Int }",
            "                       ^^^^",
            "error: `g` uses its own name without calling it",
            " --> main.pleand:3:35",
            "fn g(n: Int) -> Int { let again = g; 1 }",
            "                                  ^",
        ]))
    );
}

#[test]
fn a_fault_of_another_check_keeps_the_recursion_from_being_checked() {
    let folder =
        folder_of_the_test("a_fault_of_another_check_keeps_the_recursion_from_being_checked");
    for text in [
        "let a: Int = \"1\"\n",
        "let a = match true { true => 1 }\n",
        "let a = missing\n",
        "let a = @\n",
    ] {
        write(
            &folder,
            &[
                ("project.pleand", PROJECT),
                ("catalog/tees.pleand", text),
                ("main.pleand", "fn f(n: Int) -> Int { f(n) }\n"),
            ],
        );
        let run = run(&folder, &["check"]);
        assert_eq!(run.status, Some(1), "{text:?} gave {run:?}");
        assert_eq!(
            run.err.matches(" --> ").count(),
            1,
            "{text:?} gave {:?}",
            run.err
        );
        assert!(
            run.err.contains(" --> catalog/tees.pleand:1:"),
            "{text:?} gave {:?}",
            run.err
        );
    }
}

#[test]
fn faults_of_the_values_in_two_files() {
    let folder = folder_of_the_test("faults_of_the_values_in_two_files");
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            ("catalog/tees.pleand", "let a = div(1, 0)\n"),
            (
                "main.pleand",
                "let b = 9223372036854775807 + 1\nmanage shop { ..[(\"Tee\", cafe24::Category { name: \"A\" })] }\n",
            ),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            "error: `div(1, 0)` divides by zero",
            " --> catalog/tees.pleand:1:9",
            "let a = div(1, 0)",
            "        ^^^^^^^^^",
            "error: the result of `9223372036854775807 + 1` leaves the 64 bits of an `Int`",
            " --> main.pleand:1:9",
            "let b = 9223372036854775807 + 1",
            "        ^^^^^^^^^^^^^^^^^^^^^^^",
            "error: an entry cannot have the name \"Tee\": it starts with a lower-case letter or `_`, goes on with letters of ASCII, digits and `_`, and is no word of the language",
            " --> main.pleand:2:17",
            "manage shop { ..[(\"Tee\", cafe24::Category { name: \"A\" })] }",
            "                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^",
        ]))
    );
}

#[test]
fn a_fault_in_a_function_that_stands_after_another_fault() {
    let folder = folder_of_the_test("a_fault_in_a_function_that_stands_after_another_fault");
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            (
                "main.pleand",
                "let a = f(1)\nlet b = div(2, 0)\nfn f(n: Int) -> Int { div(n, 0) }\n",
            ),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            "error: `div(2, 0)` divides by zero",
            " --> main.pleand:2:9",
            "let b = div(2, 0)",
            "        ^^^^^^^^^",
            "error: `div(1, 0)` divides by zero, in the value of `a` in main.pleand",
            " --> main.pleand:3:23",
            "fn f(n: Int) -> Int { div(n, 0) }",
            "                      ^^^^^^^^^",
        ]))
    );
}

#[test]
fn a_fault_of_the_recursion_keeps_the_project_from_being_evaluated() {
    let folder =
        folder_of_the_test("a_fault_of_the_recursion_keeps_the_project_from_being_evaluated");
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            ("catalog/tees.pleand", "fn f(n: Int) -> Int { f(n) }\n"),
            ("main.pleand", "let a = div(1, 0)\n"),
        ],
    );
    let run = run(&folder, &["check"]);
    assert_eq!(run.status, Some(1), "{run:?}");
    assert_eq!(run.err.matches(" --> ").count(), 1, "{run:?}");
    assert!(run.err.contains(" --> catalog/tees.pleand:1:23"), "{run:?}");
}

#[test]
fn faults_of_the_references_and_of_the_environments() {
    let folder = folder_of_the_test("faults_of_the_references_and_of_the_environments");
    let project = r#"environment develop { shop: cafe24::Shop { mall: "m", app: secret("B") } }"#;
    write(
        &folder,
        &[
            ("project.pleand", project),
            (
                "main.pleand",
                r#"let tops = cafe24::Category { name: "A" }
fn tee(code: Text, category: Text) -> cafe24::Product { cafe24::Product { code: code, name: code, price: 1, category: cafe24::Category { name: category } } }
manage shop {
  tops,
  one: tee("1", "B"),
  more: tops,
  two: tee("2", "C"),
}
"#,
            ),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            "error: the field `category` of `shop.one` holds `Category { name: \"B\" }`, and no entry of `shop` is equal to it",
            " --> main.pleand:5:3",
            "  one: tee(\"1\", \"B\"),",
            "  ^^^",
            "error: `shop.more` is equal to `shop.tops`, and a block holds a thing once",
            " --> main.pleand:6:9",
            "  more: tops,",
            "        ^^^^",
            "error: the field `category` of `shop.two` holds `Category { name: \"C\" }`, and no entry of `shop` is equal to it",
            " --> main.pleand:7:3",
            "  two: tee(\"2\", \"C\"),",
            "  ^^^",
            "error: the environment `develop` does not name `records`",
            " --> project.pleand:1:13",
            project,
            "            ^^^^^^^",
        ]))
    );
}

#[test]
fn a_fault_of_a_value_keeps_the_references_and_the_environments_from_being_checked() {
    let folder = folder_of_the_test(
        "a_fault_of_a_value_keeps_the_references_and_the_environments_from_being_checked",
    );
    write(
        &folder,
        &[
            ("project.pleand", "environment develop { }\n"),
            (
                "main.pleand",
                r#"let a = div(1, 0)
manage shop { one: cafe24::Product { code: "1", name: "1", price: 1, category: cafe24::Category { name: "B" } } }
"#,
            ),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            "error: `div(1, 0)` divides by zero",
            " --> main.pleand:1:9",
            "let a = div(1, 0)",
            "        ^^^^^^^^^",
        ]))
    );
}
