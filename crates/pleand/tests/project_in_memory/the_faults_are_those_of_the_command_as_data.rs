use std::path::Path;

use pleand_migrations::Answers;
use pleand_project::{next_migration_in, plan_in, things_in, Fault, NameOfAMigration, Texts};
use pleand_syntax::line_and_column_of;

use crate::helpers::{
    copy_of_the_example, folder_of_the_test, make_the_sum_of_the_example_fit, replace, run,
    texts_in, write,
};

const CATEGORY_IN_PLACE_OF_THE_SHIRT: &str =
    "manage shop { shirt: cafe24::Category { name: \"S\" } }\n";

const REFERENCE_THAT_FINDS_NO_ENTRY: &str = "let a = cafe24::Category { name: \"A\" }\nmanage shop { b: cafe24::Product { code: \"B\", name: \"B\", price: 1, category: a } }\n";

struct Case {
    name: &'static str,
    change: fn(&Path),
    place: &'static str,
}

fn write_a_module(folder: &Path, text: &str) {
    write(folder, &[("a.pleand", text)]);
}

const CASES: [Case; 11] = [
    Case {
        name: "text",
        change: |folder| write_a_module(folder, "let a = @"),
        place: "a.pleand:1:9",
    },
    Case {
        name: "manage_in_a_module",
        change: |folder| write_a_module(folder, "let a = 1\nmanage shop { }"),
        place: "a.pleand:2:1",
    },
    Case {
        name: "name",
        change: |folder| write_a_module(folder, "let a = (\"셔츠\", missing)"),
        place: "a.pleand:1:16",
    },
    Case {
        name: "type",
        change: |folder| write_a_module(folder, "let a: Int = \"1\""),
        place: "a.pleand:1:14",
    },
    Case {
        name: "recursion",
        change: |folder| write_a_module(folder, "fn f(n: Int) -> Int { f(n) }"),
        place: "a.pleand:1:23",
    },
    Case {
        name: "division",
        change: |folder| write_a_module(folder, "let a = div(1, 0)"),
        place: "a.pleand:1:9",
    },
    Case {
        name: "reference",
        change: |folder| write(folder, &[("main.pleand", REFERENCE_THAT_FINDS_NO_ENTRY)]),
        place: "main.pleand:2:15",
    },
    Case {
        name: "environment",
        change: |folder| {
            replace(
                &folder.join("project.pleand"),
                "  shop:    cafe24::Shop { mall: \"real-mall\", app: secret(\"CAFE24_APP\") },\n",
                "",
            );
        },
        place: "project.pleand:7:13",
    },
    Case {
        name: "digit_of_a_migration",
        change: |folder| {
            let migration = folder.join("migrations/0001_first.migration");
            replace(&migration, "12000", "12001");
        },
        place: "migrations/0001_first.migration",
    },
    Case {
        name: "line_of_the_snapshot",
        change: |folder| {
            let snapshot = folder.join("migrations/snapshot");
            replace(&snapshot, "shop.tops cafe24::Category", "no thing");
            make_the_sum_of_the_example_fit(folder);
        },
        place: "migrations/snapshot:7:4",
    },
    Case {
        name: "other_type",
        change: |folder| write(folder, &[("main.pleand", CATEGORY_IN_PLACE_OF_THE_SHIRT)]),
        place: "main.pleand",
    },
];

fn place_of(fault: &Fault, texts: &Texts) -> String {
    match line_and_column_of(fault, &texts[&fault.file]) {
        Some(place) => format!("{}:{}:{}", fault.file, place.line, place.column),
        None => fault.file.clone(),
    }
}

fn first_two_lines(text: &str) -> Vec<&str> {
    text.lines().take(2).collect()
}

#[test]
fn a_fault_of_each_check() {
    let folder = folder_of_the_test("a_fault_of_each_check");
    let next = NameOfAMigration::read("next").unwrap();
    for case in CASES {
        let folder = folder.join(case.name);
        copy_of_the_example(&folder);
        (case.change)(&folder);
        let texts = texts_in(&folder);
        let of_the_things = things_in(&texts).unwrap_err();
        let of_the_next = next_migration_in(&texts, Some(&next), &Answers::default());
        assert_eq!(of_the_next.unwrap_err(), of_the_things);
        assert_eq!(of_the_things.len(), 1, "{of_the_things:?}");
        let fault = &of_the_things[0];
        assert_eq!(place_of(fault, &texts), case.place);
        let command = run(&folder, &["generate", "--name", "next"]);
        assert_eq!(command.err.matches("error: ").count(), 1, "{}", command.err);
        assert_eq!(
            first_two_lines(&command.err),
            [
                format!("error: {}", fault.message),
                format!(" --> {}", case.place)
            ]
        );
    }
}

#[test]
fn faults_that_only_a_plan_has() {
    let folder = folder_of_the_test("faults_that_only_a_plan_has");
    let not_held: fn(&Path) = |folder| replace(&folder.join("main.pleand"), "13000", "14000");
    let of_nothing: fn(&Path) = |folder| {
        let migration = folder.join("migrations/0002_tees.migration");
        replace(&migration, "update shop.shirt", "update shop.gone");
        make_the_sum_of_the_example_fit(folder);
    };
    let not_given: fn(&Path) = |folder| {
        for file in ["main.pleand", "migrations/snapshot"] {
            replace(&folder.join(file), "13000", "14000");
        }
        make_the_sum_of_the_example_fit(folder);
    };
    for (name, change, place) in [
        ("not_held", not_held, "migrations/snapshot"),
        (
            "of_nothing",
            of_nothing,
            "migrations/0002_tees.migration:7:1",
        ),
        ("not_given", not_given, "migrations/snapshot"),
    ] {
        let folder = folder.join(name);
        copy_of_the_example(&folder);
        change(&folder);
        let texts = texts_in(&folder);
        assert!(things_in(&texts).is_ok());
        let faults = plan_in(&texts, None).unwrap_err();
        assert_eq!(faults.len(), 1, "{faults:?}");
        assert_eq!(place_of(&faults[0], &texts), place);
        let command = run(&folder, &["plan", "--after", "nothing"]);
        assert_eq!(command.err.matches("error: ").count(), 1, "{}", command.err);
        assert_eq!(
            first_two_lines(&command.err),
            [
                format!("error: {}", faults[0].message),
                format!(" --> {place}")
            ]
        );
    }
}
