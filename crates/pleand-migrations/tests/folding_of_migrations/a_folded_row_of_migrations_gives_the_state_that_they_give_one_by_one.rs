use pleand_state::FieldOfAThing;

use crate::helpers::address;
use crate::short_histories::{Family, Fields};

fn nothing(_: &str) -> Vec<Fields> {
    vec![Vec::new()]
}

fn a_number_or_none(_: &str) -> Vec<Fields> {
    let with = |number| vec![("place".to_owned(), FieldOfAThing::Int(number))];
    vec![Vec::new(), with(1), with(2)]
}

fn a_number_or_none_and_a_parent_or_none(place: &str) -> Vec<Fields> {
    let other = if place == "shop.a" {
        "shop.b"
    } else {
        "shop.a"
    };
    let parent = (
        "parent".to_owned(),
        FieldOfAThing::Reference(address(other)),
    );
    a_number_or_none(place)
        .into_iter()
        .flat_map(|fields| {
            let with_a_parent = [fields.as_slice(), std::slice::from_ref(&parent)].concat();
            [fields, with_a_parent]
        })
        .collect()
}

fn a_parent_or_none(place: &str) -> Vec<Fields> {
    let others = ["shop.a", "shop.b", "shop.c"].into_iter();
    others
        .filter(|other| *other != place)
        .map(|other| {
            let parent = FieldOfAThing::Reference(address(other));
            vec![("parent".to_owned(), parent)]
        })
        .chain([Vec::new()])
        .collect()
}

#[test]
fn every_short_history_of_small_states() {
    let families = [
        (
            Family {
                addresses: &["shop.a", "shop.b"],
                contents: a_number_or_none_and_a_parent_or_none,
                length: 2,
            },
            40_582,
        ),
        (
            Family {
                addresses: &["shop.a", "shop.b", "shop.c"],
                contents: a_parent_or_none,
                length: 2,
            },
            30_725,
        ),
        (
            Family {
                addresses: &["shop.a", "shop.b"],
                contents: a_number_or_none,
                length: 3,
            },
            81_574,
        ),
        (
            Family {
                addresses: &["shop.a", "shop.b", "shop.c"],
                contents: nothing,
                length: 4,
            },
            126_464,
        ),
    ];
    for (family, count) in families {
        assert_eq!(family.count_of_the_histories_that_hold(), count);
    }
}
