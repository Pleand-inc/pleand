use pleand_migrations::{Answers, Difference, Folder, Migration};

use crate::folders::{
    file_of_the_example, files_after, folder_of_the_example, history_of, text_of,
};
use crate::helpers::{providers, rename, things};

#[test]
fn the_migrations_of_the_example_project() {
    let folder = folder_of_the_example();
    let names: Vec<&str> = folder
        .migrations
        .iter()
        .map(|file| file.name.as_str())
        .collect();
    assert_eq!(names, ["0001_first", "0002_tees"]);
    for file in &folder.migrations {
        assert_eq!(
            text_of(Some(&file.bytes)),
            file_of_the_example(&format!("{}.migration", file.name))
        );
    }
}

#[test]
fn an_operation_of_each_kind() {
    let before = [
        r#"shop.a cafe24::Product { code: "S" }"#,
        r#"shop.old cafe24::Category { name: "B" }"#,
    ];
    let after = [
        r#"shop.b cafe24::Product { code: "S", stock: 40 }"#,
        r#"shop.tops cafe24::Category { name: "A" }"#,
    ];
    let difference = Difference::between(things(&before), things(&after), &providers()).unwrap();
    let answers = Answers {
        renames: vec![rename("shop.a", "shop.b")],
        deletions: true,
        ..Answers::default()
    };
    let migration = Migration {
        name: "0001_all".to_owned(),
        operations: difference.operations(&answers).unwrap(),
    };
    let [file, _, _] = history_of(&Folder::default()).files_with(&migration, &difference);
    assert_eq!(file.name, "0001_all.migration");
    assert_eq!(
        file.text,
        "migration 0001_all\nafter nothing\n\nrename shop.a => shop.b\ncreate shop.tops Category { name: \"A\" }\nupdate shop.b { stock: unmanaged => 40 }\ndelete shop.old Category { name: \"B\" }\n"
    );
}

#[test]
fn fields_that_a_person_wrote_in_another_order() {
    let after = [
        r#"shop.tops cafe24::Category { name: "A" }"#,
        r#"shop.a cafe24::Product { code: "A", price: 1, category: shop.tops }"#,
        r#"shop.b cafe24::Product { category: shop.tops, price: 1, code: "B" }"#,
    ];
    let [migration, snapshot, _] = files_after(&Folder::default(), "first", &after);
    for line in [
        r#"create shop.a Product { code: "A", price: 1, category: shop.tops }"#,
        r#"create shop.b Product { code: "B", price: 1, category: shop.tops }"#,
    ] {
        assert!(migration.text.lines().any(|other| other == line));
    }
    for line in [
        r#"shop.a cafe24::Product { code: "A", price: 1, category: shop.tops }"#,
        r#"shop.b cafe24::Product { code: "B", price: 1, category: shop.tops }"#,
    ] {
        assert!(snapshot.text.lines().any(|other| other == line));
    }
}
