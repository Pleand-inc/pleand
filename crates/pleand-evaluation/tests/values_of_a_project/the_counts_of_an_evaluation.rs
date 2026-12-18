use pleand_evaluation::Limits;

use crate::helpers::{evaluated_within, MAIN};

const MOST: usize = 100_000;

fn least(passes: impl Fn(usize) -> bool) -> usize {
    let mut low = 0;
    let mut high = MOST;
    while low < high {
        let middle = usize::midpoint(low, high);
        if passes(middle) {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    low
}

fn steps_of(text: &str) -> usize {
    least(|steps| {
        let limits = Limits {
            steps,
            values: MOST,
        };
        evaluated_within(limits, &[(MAIN, text)]).is_ok()
    })
}

fn values_of(text: &str) -> usize {
    least(|values| {
        let limits = Limits {
            steps: MOST,
            values,
        };
        evaluated_within(limits, &[(MAIN, text)]).is_ok()
    })
}

fn with_a_text_of(bytes: usize, rest: &str) -> String {
    let text = "x".repeat(bytes);
    format!("let one = \"{text}\"\nlet two = \"{text}\"\nlet a = {rest}")
}

#[test]
fn each_expression_is_a_step() {
    let constant = steps_of("let a = 1");
    for (value, expressions) in [
        ("{ 1 }", 2),
        ("-1", 2),
        ("1 + 1", 3),
        ("[1, 1].len()", 4),
        ("(1, 1)", 3),
        ("if true { 1 } else { 1 }", 4),
        ("match 1 { _ => 1 }", 3),
    ] {
        let steps = steps_of(&format!("let a = {value}"));
        assert!(
            steps + 1 >= constant + expressions,
            "{value} took {steps} steps, and a number {constant}"
        );
    }
}

#[test]
fn each_32_bytes_of_a_text_that_is_compared_are_a_step() {
    for comparison in ["one == two", "one < two"] {
        let of = |bytes| steps_of(&with_a_text_of(bytes, comparison));
        assert_eq!(of(63) + 1, of(64), "{comparison}");
        assert_eq!(of(63), of(32), "{comparison}");
    }
}

#[test]
fn each_value_that_is_compared_is_a_step() {
    let of = |value: &str| {
        steps_of(&format!(
            "let one = range(0, 9).map(|n| {value})\nlet two = range(0, 9).map(|n| {value})\nlet a = one == two"
        ))
    };
    let alone = steps_of("let one = range(0, 9).map(|n| n)\nlet two = range(0, 9).map(|n| n)");
    assert!(of("n") >= alone + 9);
    let of_lists = |length: usize| {
        let list = format!("range(0, {length})");
        steps_of(&format!(
            "let one = {list}\nlet two = {list}\nlet a = one == two"
        ))
    };
    assert_eq!(of_lists(10) + 30, of_lists(20));
}

#[test]
fn each_value_that_a_function_over_a_list_puts_together_is_a_step() {
    let of = |value: &str, length: usize| {
        steps_of(&format!("let n = range(0, {length})\nlet a = {value}"))
    };
    let range = |length| of("1", length);
    assert_eq!(range(10) + 10, range(20));
    assert_eq!(
        steps_of("let a = range(0, 10)"),
        steps_of("let a = range(5, 15)")
    );
    for value in ["n.zip(n)", "[1].flat_map(|x| n)"] {
        assert_eq!(of(value, 10) + 20, of(value, 20), "{value}");
    }
}

#[test]
fn each_name_after_the_points_is_a_step_with_each_32_bytes_of_it() {
    let of = |bytes: usize| {
        steps_of(&format!(
            "manage shop {{ ..[(\"{}\", cafe24::Category {{ name: \"A\" }})] }}",
            "x".repeat(bytes)
        ))
    };
    assert_eq!(of(31) + 1, of(32));
    assert!(of(1) > steps_of("let a = [(\"x\", cafe24::Category { name: \"A\" })]"));
}

#[test]
fn a_text_is_a_value_and_one_more_for_each_32_bytes() {
    let written = |bytes| values_of(&with_a_text_of(bytes, "1"));
    assert_eq!(written(31) + 2, written(32));
    assert_eq!(written(32), written(63));
    assert_eq!(values_of("let a = 1") + 2, written(1));
    let made = |bytes| values_of(&with_a_text_of(bytes, "\"{one}{two}\"")) - written(bytes);
    assert_eq!(made(15) + 1, made(16));
}

#[test]
fn each_value_that_another_holds_is_counted_before_it_is_made() {
    let of = |value: &str, length: usize| {
        values_of(&format!("let n = range(0, {length})\nlet a = {value}"))
    };
    let range = |length| of("1", length);
    assert_eq!(range(10) + 10, range(20));
    assert_eq!(of("n.zip(n)", 10) + 40, of("n.zip(n)", 20));
    assert_eq!(of("n.map(|x| x)", 10) + 20, of("n.map(|x| x)", 20));
    let texts = r#"n.map(|x| "{x}")"#;
    assert_eq!(of(texts, 10) + 30, of(texts, 20));
    assert_eq!(of("n.map(|x| [x])", 10) + 30, of("n.map(|x| [x])", 20));
}

#[test]
fn a_call_that_waits_is_counted_while_it_waits() {
    let total =
        "fn total(n: List<Int>) -> Int { match n { [] => 0, [_, ..rest] => 1 + total(rest) } }";
    let deep = |calls: usize| values_of(&format!("{total}\nlet a = total(range(0, {calls}))"));
    assert!(deep(20) >= deep(10) + 10 * 5);
    let twice = values_of(&format!(
        "{total}\nlet many = range(0, 20)\nlet a = total(many)\nlet b = total(many)"
    ));
    assert!(twice <= deep(20) + 2, "{twice} and {}", deep(20));
}

fn values_of_two_chains(fields: &str, last: &str) -> usize {
    let chain =
        "range(0, 100).fold(Link { number: 0 }, |link, n| Link { next: Some(link), number: 0 })";
    values_of(&format!(
        "struct Link {{ {fields} }}\nlet one = {chain}\nlet two = {chain}\nlet a = {last}"
    ))
}

#[test]
fn a_comparison_holds_the_parts_that_wait_and_no_link_that_is_done() {
    let next_last = "number: Int, next: Option<Link>";
    let next_first = "next: Option<Link>, number: Int";
    assert_eq!(
        values_of_two_chains(next_last, "one == two"),
        values_of_two_chains(next_last, "1 == 2")
    );
    assert!(
        values_of_two_chains(next_first, "one == two")
            >= values_of_two_chains(next_first, "1 == 2") + 90
    );
}

#[test]
fn one_number_takes_two_steps_and_three_values_while_its_item_is_open() {
    assert_eq!(steps_of("let a = 1"), 2);
    assert_eq!(values_of("let a = 1"), 3);
}

#[test]
fn a_function_over_a_list_that_waits_is_counted_while_it_waits() {
    let of = |levels: usize| {
        values_of(&format!(
            "struct Tree {{ children: List<Tree> }}
fn depth(of: Tree) -> Int {{ of.children.map(|child| depth(child)).fold(1, |all, x| all + x) }}
let tree = range(0, {levels}).fold(Tree {{ children: [] }}, |child, x| Tree {{ children: [child] }})
let a = depth(tree)"
        ))
    };
    assert_eq!(of(10) + 100, of(20));
}
