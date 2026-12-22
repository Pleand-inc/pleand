use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::helpers::{
    copy_of_the_example, folder_of_the_test, generate, repository, run, run_of, said, write,
};

const TEES: &str = r#"  create shop.tee_S Product { code: "TEE-S", name: "티셔츠 S", price: 9000, category: shop.tops }
  create shop.tee_M Product { code: "TEE-M", name: "티셔츠 M", price: 9000, category: shop.tops }
  create shop.tee_L Product { code: "TEE-L", name: "티셔츠 L", price: 9000, category: shop.tops }"#;

#[test]
fn a_new_environment() {
    let first_lines = r#"2 migrations to carry out (0001_first, 0002_tees)
6 operations -> 5 to send
  create shop.tops Category { name: "상의" }
  create shop.shirt Product { code: "SHIRT", name: "기본 셔츠", price: 13000, category: shop.tops }"#;
    assert_eq!(
        run(
            &repository(),
            &["plan", "examples/shop", "--after", "nothing"]
        ),
        said(&format!("{first_lines}\n{TEES}"))
    );
}

#[test]
fn an_environment_that_has_the_first_migration() {
    let plan = format!(
        "1 migration to carry out (0002_tees)\n4 operations -> 4 to send\n{TEES}\n  update shop.shirt {{ price: 12000 => 13000 }}"
    );
    assert_eq!(
        run(
            &repository(),
            &["plan", "--after", "0001_first", "examples/shop"]
        ),
        said(&plan)
    );
}

#[test]
fn more_than_ten_migrations() {
    let folder = folder_of_the_test("more_than_ten_migrations");
    let first_line = || {
        let run = run(&folder, &["plan", "--after", "nothing"]);
        run.out.lines().next().unwrap().to_owned()
    };
    for price in 1..=12 {
        let entry =
            format!("a: cafe24::Product {{ code: \"A\", name: \"A\", price: {price}, category: tops }},\ntops,");
        generate(&folder, &entry, &[]);
        if price == 10 {
            assert!(first_line().ends_with(", 0009_next, 0010_next)"));
        }
    }
    let ten: Vec<String> = (1..=10).map(|number| format!("{number:04}_next")).collect();
    assert_eq!(
        first_line(),
        format!("12 migrations to carry out ({} and 2 more)", ten.join(", "))
    );
}

#[test]
fn two_steps_in_the_folder_where_it_runs() {
    let folder = folder_of_the_test("two_steps_in_the_folder_where_it_runs");
    let tops = "tops,\n";
    let product = "sale: cafe24::Product { code: \"S\", name: \"S\", price: 1, category: tops },";
    let category = "sale: cafe24::Category { name: \"S\" },";
    generate(&folder, &format!("{tops}{product}"), &[]);
    generate(&folder, tops, &["--delete"]);
    generate(&folder, &format!("{tops}{category}"), &[]);
    let plan = r#"2 migrations to carry out (0002_next, 0003_next)
2 operations -> 2 to send
  delete shop.sale Product { code: "S", name: "S", price: 1, category: shop.tops }
  create shop.sale Category { name: "S" }"#;
    assert_eq!(run(&folder, &["plan", "--after", "0001_next"]), said(plan));
}

fn files_in(folder: &Path) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(files_in(&path));
        } else {
            let text = fs::read_to_string(&path).unwrap();
            files.insert(path.to_string_lossy().into_owned(), text);
        }
    }
    files
}

#[test]
fn the_files_and_the_variables() {
    let folder = folder_of_the_test("the_files_and_the_variables");
    copy_of_the_example(&folder);
    let files = files_in(&folder);
    let project = fs::read_to_string(folder.join("project.pleand")).unwrap();
    let names: Vec<&str> = project
        .split("secret(\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    assert!(names.len() >= 2, "{project}");
    let mut command = Command::new(env!("CARGO_BIN_EXE_pleand"));
    command
        .args(["plan", "--after", "nothing"])
        .current_dir(&folder);
    for name in &names {
        command.env_remove(name);
    }
    let without = run_of(command.output().unwrap());
    for name in &names {
        command.env(name, "a value of a secret");
    }
    let with = run_of(command.output().unwrap());
    assert_eq!(with, without);
    assert_eq!(with.status, Some(0));
    assert!(!with.out.contains("a value of a secret"));
    assert_eq!(files_in(&folder), files);
}

fn write_the_sale_in_two_services(folder: &Path, (shop, store): (&str, &str)) {
    let project = r#"environment develop {
  records: postgres(secret("RECORDS")),
  shop: cafe24::Shop { mall: "test-mall", app: secret("CAFE24_APP") },
  store: naver::Store { account: "test-store", app: secret("NAVER_APP") },
}
"#;
    let main = format!(
        r#"manage shop {{ shirt: cafe24::Product {{ code: "SHIRT", name: "기본 셔츠", {shop} }} }}
manage store {{ shirt: naver::Product {{ code: "SHIRT", name: "기본 셔츠", {store} }} }}
"#
    );
    write(
        folder,
        &[("project.pleand", project), ("main.pleand", &main)],
    );
}

#[test]
fn the_sale_of_a_product_in_two_services() {
    let folder = folder_of_the_test("the_sale_of_a_product_in_two_services");
    let on_sale = "price: 12000, selling: true";
    let stopped = "price: 12000, selling: false";
    let back = "price: 13000, selling: true";
    for (name, sales) in [
        ("first", (on_sale, on_sale)),
        ("stop", (stopped, stopped)),
        ("back", (stopped, back)),
    ] {
        write_the_sale_in_two_services(&folder, sales);
        let run = run(&folder, &["generate", "--name", name]);
        assert_eq!(run.status, Some(0), "{}", run.err);
    }
    let plan = "2 migrations to carry out (0002_stop, 0003_back)
3 operations -> 2 to send
  update shop.shirt { selling: true => false }
  update store.shirt { price: 12000 => 13000 }";
    assert_eq!(run(&folder, &["plan", "--after", "0001_first"]), said(plan));
}
