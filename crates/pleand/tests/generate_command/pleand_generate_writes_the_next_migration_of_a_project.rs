use std::fs;

use crate::helpers::{
    files_of_the_migrations, folder_of_the_test, generate_the_first, operations_in, replace, run,
    said, write, write_the_state, PROJECT,
};

#[test]
fn the_first_migration_of_a_project() {
    let folder = folder_of_the_test("the_first_migration_of_a_project");
    write_the_state(&folder.join("shop"), &[("a", "A"), ("b", "B")]);
    assert_eq!(
        run(&folder, &["generate", "shop", "--name", "first"]),
        said("wrote migrations/0001_first.migration: 2 to make")
    );
    let files = files_of_the_migrations(&folder.join("shop"));
    let names: Vec<&String> = files.keys().collect();
    assert_eq!(names, ["0001_first.migration", "snapshot", "sum"]);
    assert_eq!(
        files["0001_first.migration"],
        "migration 0001_first\nafter nothing\n\ncreate shop.a Category { name: \"A\" }\ncreate shop.b Category { name: \"B\" }\n"
    );
    assert_eq!(
        run(&folder, &["check", "shop"]),
        said("checked 2 files, which manage 2 things, and 1 migration")
    );
}

#[test]
fn a_migration_with_an_operation_of_each_kind() {
    let folder = folder_of_the_test("a_migration_with_an_operation_of_each_kind");
    generate_the_first(
        &folder,
        &[("a", "A"), ("c", "C"), ("d", "D"), ("gone", "G")],
    );
    write_the_state(
        &folder,
        &[("b", "A"), ("c", "C2"), ("d", "D2"), ("new", "N")],
    );
    let arguments = [
        "generate",
        "--name",
        "next",
        "--rename",
        "shop.a=shop.b",
        "--delete",
    ];
    assert_eq!(
        run(&folder, &arguments),
        said("wrote migrations/0002_next.migration: 1 to rename, 1 to make, 2 to change, 1 to delete")
    );
    assert_eq!(
        operations_in(&folder, "0002_next.migration"),
        [
            "rename shop.a => shop.b",
            "create shop.new Category { name: \"N\" }",
            "update shop.c { name: \"C\" => \"C2\" }",
            "update shop.d { name: \"D\" => \"D2\" }",
            "delete shop.gone Category { name: \"G\" }",
        ]
    );
    assert_eq!(run(&folder, &["check"]).status, Some(0));
}

#[test]
fn a_branch_that_writes_its_migration_again() {
    let folder = folder_of_the_test("a_branch_that_writes_its_migration_again");
    let [one, other] = ["one", "other"].map(|branch| folder.join(branch));
    for branch in [&one, &other] {
        generate_the_first(branch, &[("a", "A")]);
        write_the_state(branch, &[("a", "A"), ("b", "B")]);
        run(branch, &["generate", "--name", "second"]);
    }
    write_the_state(&one, &[("a", "A"), ("b", "B"), ("sale", "S")]);
    run(&one, &["generate", "--name", "sale"]);
    write_the_state(&other, &[("a", "A2"), ("b", "B"), ("winter", "W")]);
    run(&other, &["generate", "--name", "winter"]);
    fs::remove_dir_all(other.join("migrations")).unwrap();
    for (name, text) in files_of_the_migrations(&one) {
        write(&other, &[(&format!("migrations/{name}"), &text)]);
    }
    write_the_state(
        &other,
        &[("a", "A2"), ("b", "B"), ("sale", "S"), ("winter", "W")],
    );
    assert_eq!(
        run(&other, &["generate", "--name", "winter"]),
        said("wrote migrations/0004_winter.migration: 1 to make, 1 to change")
    );
    assert_eq!(
        operations_in(&other, "0004_winter.migration"),
        [
            "create shop.winter Category { name: \"W\" }",
            "update shop.a { name: \"A\" => \"A2\" }",
        ]
    );
}

#[test]
fn the_same_things_in_another_order_computed_in_another_way() {
    let folder = folder_of_the_test("the_same_things_in_another_order_computed_in_another_way");
    generate_the_first(
        &folder,
        &[("top_A", "top A"), ("top_B", "top B"), ("c", "C")],
    );
    let main = "fn top(letter: Text) -> cafe24::Category { cafe24::Category { name: \"top {letter}\" } }\nmanage shop { c: cafe24::Category { name: \"C\" }, ..[\"B\", \"A\"].map(|letter| (\"top_{letter}\", top(letter))) }\n";
    write(&folder, &[("main.pleand", main)]);
    assert_eq!(
        run(&folder, &["check"]),
        said("checked 2 files, which manage 3 things, and 1 migration")
    );
}

#[test]
fn an_address_whose_thing_was_deleted_before() {
    let folder = folder_of_the_test("an_address_whose_thing_was_deleted_before");
    let product = "manage shop { sale: cafe24::Product { code: \"S\", name: \"S\", price: 1 } }\n";
    write(
        &folder,
        &[("project.pleand", PROJECT), ("main.pleand", product)],
    );
    run(&folder, &["generate", "--name", "first"]);
    write_the_state(&folder, &[]);
    assert_eq!(
        run(&folder, &["generate", "--name", "none", "--delete"]),
        said("wrote migrations/0002_none.migration: 1 to delete")
    );
    write_the_state(&folder, &[("sale", "S")]);
    assert_eq!(
        run(&folder, &["generate", "--name", "sale"]),
        said("wrote migrations/0003_sale.migration: 1 to make")
    );
    replace(&folder.join("main.pleand"), "\"S\"", "\"T\"");
    assert_eq!(
        run(&folder, &["generate", "--name", "name"]),
        said("wrote migrations/0004_name.migration: 1 to change")
    );
}
