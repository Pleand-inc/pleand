#![cfg(test)]

use std::path::Path;

use pleand_migrations::{Answers, Rename};
use pleand_project::{address_of, next_migration_in, NextMigration};

use crate::helpers::{
    copy_of_the_example, faults, folder_of_the_test, run, texts_in, write, PROJECT,
};

const BEFORE: &str = r#"manage shop {
  gone: cafe24::Category { name: "gone" },
  lost: cafe24::Category { name: "lost" },
  kept: cafe24::Category { name: "kept" },
  other: cafe24::Category { name: "other" },
}
"#;

const AFTER: &str = r#"manage shop {
  kept: cafe24::Category { name: "kept" },
  other: cafe24::Category { name: "other" },
  new: cafe24::Category { name: "new" },
  more: cafe24::Category { name: "more" },
  product: cafe24::Product { code: "P", name: "P", price: 1 },
}
manage stock { new: cafe24::Category { name: "new" } }
"#;

fn options_of(pairs: &[[&str; 2]]) -> Vec<String> {
    pairs
        .iter()
        .flat_map(|[from, to]| ["--rename".to_owned(), format!("{from}={to}")])
        .collect()
}

fn refused_in(folder: &Path, pairs: &[[&str; 2]]) -> Vec<(Rename, String)> {
    let renames = pairs.iter().map(|[from, to]| Rename {
        from: address_of(from).unwrap(),
        to: address_of(to).unwrap(),
    });
    let answers = Answers {
        renames: renames.collect(),
        ..Answers::default()
    };
    let next = next_migration_in(&texts_in(folder), None, &answers).unwrap();
    let NextMigration::Refused(refused) = next else {
        panic!("{pairs:?} gave {next:?}");
    };
    refused
        .into_iter()
        .map(|refused| (refused.rename.clone(), refused.to_string()))
        .collect()
}

fn assert_that_both_refuse(folder: &Path, pairs: &[[&str; 2]], refused: &[([&str; 2], &str)]) {
    let expected: Vec<(Rename, String)> = refused
        .iter()
        .map(|([from, to], reason)| {
            let rename = Rename {
                from: address_of(from).unwrap(),
                to: address_of(to).unwrap(),
            };
            let message = format!("`{from}` cannot be renamed to `{to}`: {reason}");
            (rename, message)
        })
        .collect();
    assert_eq!(refused_in(folder, pairs), expected);
    let options = options_of(pairs);
    let mut arguments = vec!["generate"];
    arguments.extend(options.iter().map(String::as_str));
    let printed: Vec<String> = expected
        .iter()
        .map(|(_, message)| format!("error: {message}\n"))
        .collect();
    assert_eq!(run(folder, &arguments), faults(&printed.concat()));
}

#[test]
fn a_rename_that_is_refused() {
    let folder = folder_of_the_test("a_rename_that_is_refused");
    let shop = folder.join("shop");
    copy_of_the_example(&shop);
    let pairs = [["shop.shirt", "shop.top_wear"], ["shop.cap", "shop.hat"]];
    assert_that_both_refuse(
        &shop,
        &pairs,
        &[
            (pairs[0], "the project still manages `shop.shirt`"),
            (pairs[1], "no migration made `shop.cap`"),
        ],
    );

    let each = folder.join("each");
    write(
        &each,
        &[("project.pleand", PROJECT), ("main.pleand", BEFORE)],
    );
    let first = run(&each, &["generate", "--name", "first"]);
    assert_eq!(first.status, Some(0), "{}", first.err);
    write(&each, &[("main.pleand", AFTER)]);
    let cases: [(&[[&str; 2]], &str); 8] = [
        (
            &[["shop.kept", "shop.new"]],
            "the project still manages `shop.kept`",
        ),
        (
            &[["shop.none", "shop.new"]],
            "no migration made `shop.none`",
        ),
        (
            &[["shop.gone", "shop.other"]],
            "`shop.other` is there already and is no new address",
        ),
        (
            &[["shop.gone", "shop.none"]],
            "the project does not manage `shop.none`",
        ),
        (&[["shop.gone", "stock.new"]], "a thing stays in its block"),
        (
            &[["shop.gone", "shop.product"]],
            "the first is a `Category` and the second is a `Product`",
        ),
        (
            &[["shop.gone", "shop.new"], ["shop.gone", "shop.more"]],
            "`shop.gone` is renamed twice",
        ),
        (
            &[["shop.gone", "shop.new"], ["shop.lost", "shop.new"]],
            "two things are renamed to `shop.new`",
        ),
    ];
    for (pairs, reason) in cases {
        assert_that_both_refuse(&each, pairs, &[(pairs[pairs.len() - 1], reason)]);
    }
}
