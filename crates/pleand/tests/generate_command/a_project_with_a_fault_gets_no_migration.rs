use crate::helpers::{
    copy_of_the_example, faults, files_of_the_migrations, folder_of_the_test, generate_the_first,
    not_as_it_was_written, replace, run, write, write_the_state,
};

const REFERENCE_THAT_FINDS_NO_ENTRY: &str = "let a = cafe24::Category { name: \"A\" }\nmanage shop { b: cafe24::Product { code: \"B\", name: \"B\", price: 1, category: a } }\n";

#[test]
fn a_fault_of_the_state_of_the_folder_and_of_an_answer() {
    let folder = folder_of_the_test("a_fault_of_the_state_of_the_folder_and_of_an_answer");
    let of_the_state = folder.join("of_the_state");
    write_the_state(&of_the_state, &[]);
    write(
        &of_the_state,
        &[("main.pleand", REFERENCE_THAT_FINDS_NO_ENTRY)],
    );
    let run_of_the_state = run(&of_the_state, &["generate", "--name", "next"]);
    assert_eq!(run_of_the_state.status, Some(1));
    assert_eq!(run_of_the_state.err.matches("error: ").count(), 1);
    assert!(run_of_the_state.err.contains(" --> main.pleand:2:"));
    assert!(!of_the_state.join("migrations").exists());

    let of_the_folder = folder.join("of_the_folder");
    copy_of_the_example(&of_the_folder);
    replace(
        &of_the_folder.join("migrations/0001_first.migration"),
        "12000",
        "12001",
    );
    replace(&of_the_folder.join("main.pleand"), "13000", "14000");
    let files = files_of_the_migrations(&of_the_folder);
    assert_eq!(
        run(&of_the_folder, &["generate", "--name", "next"]),
        faults(&not_as_it_was_written("0001_first.migration"))
    );
    assert_eq!(files_of_the_migrations(&of_the_folder), files);

    let of_an_answer = folder.join("of_an_answer");
    generate_the_first(&of_an_answer, &[("a", "A")]);
    write_the_state(&of_an_answer, &[("a", "A"), ("b", "B")]);
    let files = files_of_the_migrations(&of_an_answer);
    assert_eq!(
        run(
            &of_an_answer,
            &["generate", "--name", "next", "--rename", "shop.a=shop.b"]
        ),
        faults(
            "error: `shop.a` cannot be renamed to `shop.b`: the project still manages `shop.a`\n"
        )
    );
    assert_eq!(files_of_the_migrations(&of_an_answer), files);
}

#[test]
fn faults_of_the_state_beside_a_migration_that_was_changed() {
    let folder = folder_of_the_test("faults_of_the_state_beside_a_migration_that_was_changed");
    copy_of_the_example(&folder);
    replace(
        &folder.join("migrations/0001_first.migration"),
        "12000",
        "12001",
    );
    let project = "environment develop { records: postgres(secret(\"A\")) }\n";
    write(
        &folder,
        &[
            ("main.pleand", REFERENCE_THAT_FINDS_NO_ENTRY),
            ("project.pleand", project),
        ],
    );
    let generated = run(&folder, &["generate", "--name", "next"]);
    assert_eq!(generated.err.matches("error: ").count(), 2);
    assert!(generated.err.contains(" --> main.pleand:2:"));
    assert!(generated.err.contains(" --> project.pleand:1:"));
    assert_eq!(generated, run(&folder, &["check"]));
}
