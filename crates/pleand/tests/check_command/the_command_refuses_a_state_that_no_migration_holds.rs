use std::fs;

use crate::helpers::{copy_of_the_example, faults, folder_of_the_test, lines, replace, run};

#[test]
fn a_state_that_no_migration_holds() {
    let folder = folder_of_the_test("a_state_that_no_migration_holds");
    let shop = folder.join("shop");
    copy_of_the_example(&shop);
    let refused = faults(&lines(&[
        "error: the project has changes that no migration holds, and `pleand generate` writes them",
        " --> migrations/snapshot",
    ]));
    replace(&shop.join("main.pleand"), "13000", "14000");
    replace(
        &shop.join("main.pleand"),
        "  tops,\n  shirt",
        "  top_wear: tops,\n  shirt",
    );
    assert_eq!(run(&folder, &["check", "shop"]), refused);
    copy_of_the_example(&shop);
    fs::remove_dir_all(shop.join("migrations")).unwrap();
    assert_eq!(run(&folder, &["check", "shop"]), refused);
}

#[test]
fn a_thing_of_another_type_at_an_address() {
    let folder = folder_of_the_test("a_thing_of_another_type_at_an_address");
    copy_of_the_example(&folder);
    replace(
        &folder.join("main.pleand"),
        "  shirt,\n",
        "  shirt: cafe24::Category { name: \"A\" },\n",
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            "error: `shop.shirt` is a `Product` in the migrations and a `Category` now, and a thing of another type gets another name",
            " --> main.pleand",
        ]))
    );
}
