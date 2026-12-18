use crate::helpers::{assert_no_fault, assert_one_fault, following};

const PARTS: usize = 61;

fn case_with(word: &str, places: &[usize]) -> String {
    let parts: Vec<&str> = (1..=PARTS)
        .map(|place| if places.contains(&place) { word } else { "_" })
        .collect();
    format!("({}) => 1", parts.join(", "))
}

#[test]
fn a_match_whose_rows_double() {
    let mut cases: Vec<String> = (1..=30)
        .flat_map(|place| {
            let both = [place, place + 30];
            [case_with("true", &both), case_with("false", &both)]
        })
        .collect();
    cases.push(case_with("true", &[PARTS]));
    cases.push(case_with("false", &[PARTS]));
    let text = format!(
        "fn f(a: ({})) -> Int {{ match a {{ {} }} }}",
        ["Bool"; PARTS].join(", "),
        cases.join(", ")
    );
    assert_one_fault(
        &text,
        following(&text, "match ", "a"),
        &["too many cases to check together", "to be split"],
    );
}

#[test]
fn a_match_of_many_variants() {
    let variants: Vec<String> = (1..=1000).map(|number| format!("V{number}")).collect();
    let cases: Vec<String> = variants
        .iter()
        .map(|variant| format!("{variant} => 1"))
        .collect();
    let text = format!(
        "enum Many {{ {} }}\nfn f(a: Many) -> Int {{ match a {{ {} }} }}",
        variants.join(", "),
        cases.join(", ")
    );
    assert_no_fault(&[("main.pleand", &text)]);
}

#[test]
fn many_cases_beside_a_long_one() {
    let count = 4000;
    let long = vec!["1"; count].join(", ");
    let pairs: Vec<String> = (1..=count)
        .map(|number| format!("(_, {number}) => 1"))
        .collect();
    let lists: Vec<String> = (1..=count)
        .map(|number| format!("[{number}] => 1"))
        .collect();
    for (ty, first, others) in [
        (
            format!("(({}), Int)", vec!["Int"; count].join(", ")),
            format!("(({long}), 0) => 1"),
            pairs.join(", "),
        ),
        (
            "List<Int>".to_owned(),
            format!("[{long}] => 1"),
            lists.join(", "),
        ),
    ] {
        let text = format!("fn f(a: {ty}) -> Int {{ match a {{ {first}, {others}, _ => 2 }} }}");
        assert_one_fault(
            &text,
            following(&text, "match ", "a"),
            &["too many cases to check together", "to be split"],
        );
    }
}

#[test]
fn rows_that_would_double_after_each_case_was_reached() {
    let cases: Vec<String> = (1..=30)
        .flat_map(|place| {
            let both = [place, place + 30];
            [case_with("true", &both), case_with("false", &both)]
        })
        .collect();
    let text = format!(
        "fn f(a: ({})) -> Int {{ match a {{ {}, _ => 2 }} }}",
        ["Bool"; PARTS].join(", "),
        cases.join(", ")
    );
    assert_no_fault(&[("main.pleand", &text)]);
}
