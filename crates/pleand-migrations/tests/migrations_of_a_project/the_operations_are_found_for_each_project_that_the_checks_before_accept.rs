use pleand_migrations::{Answers, Difference, Open};
use pleand_state::{FieldOfAThing, Thing};

use crate::helpers::{address, agreed, providers};

fn products(start_of_the_name: &str, price: i64) -> Vec<Thing> {
    (0..100_000)
        .map(|number| Thing {
            address: address(&format!("shop.{start_of_the_name}{number}")),
            provider: "cafe24".to_owned(),
            ty: "Product".to_owned(),
            fields: vec![
                ("code".to_owned(), FieldOfAThing::Text(number.to_string())),
                ("price".to_owned(), FieldOfAThing::Int(price)),
            ],
        })
        .collect()
}

fn written(difference: &Difference) -> Vec<String> {
    difference
        .operations(&Answers::default())
        .unwrap()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn things_100_000_that_each_change() {
    let difference = Difference::between(products("p", 1), products("p", 2), &providers()).unwrap();
    let operations = written(&difference);
    assert_eq!(operations.len(), 100_000);
    assert_eq!(operations[2], "update shop.p2 { price: 1 => 2 }");
    assert_eq!(operations[99_999], "update shop.p99999 { price: 1 => 2 }");
}

#[test]
fn things_100_000_that_are_gone_beside_as_many_equal_ones_that_are_new() {
    let difference = Difference::between(products("p", 1), products("q", 1), &providers()).unwrap();
    let Err(Open::Questions(questions)) = difference.operations(&agreed()) else {
        panic!("each pair is a question");
    };
    assert_eq!(questions.renames.len(), 100_000);
    assert!(questions
        .renames
        .iter()
        .all(|pair| pair.from.name.replace('p', "q") == pair.to.name));
}

#[test]
fn a_thing_that_refers_to_others_100_000_levels_deep() {
    let deepest = 100_000;
    let chain = (0..=deepest)
        .map(|number| {
            let mut fields = vec![("name".to_owned(), FieldOfAThing::Text(number.to_string()))];
            if number < deepest {
                let parent = address(&format!("shop.c{}", number + 1));
                fields.push(("parent".to_owned(), FieldOfAThing::Reference(parent)));
            }
            Thing {
                address: address(&format!("shop.c{number}")),
                provider: "cafe24".to_owned(),
                ty: "Category".to_owned(),
                fields,
            }
        })
        .collect();
    let operations = written(&Difference::between(Vec::new(), chain, &providers()).unwrap());
    assert_eq!(operations.len(), 100_001);
    assert!(operations[0].starts_with("create shop.c100000 "));
    assert!(operations[100_000].starts_with("create shop.c0 "));
}
