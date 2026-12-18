#![cfg(test)]

use pleand_syntax::{ExprKind, Fault, Item, Span};

use crate::depths::{deepest_any, deepest_name, deepest_type_name, operators};
use crate::helpers::{fault_of, tree_of, value_tree};

const PARTS_OF_A_ROW: [&str; 4] = [" + b", ".x", "()", ".m()"];

fn nested(levels: usize) -> String {
    format!("let a = {}1{}", "(".repeat(levels), ")".repeat(levels))
}

fn row(part: &str, parts: usize) -> String {
    format!("let a = b{}", part.repeat(parts))
}

fn says_too_deep(fault: &Fault) -> bool {
    fault.to_string().contains("the text is nested too deep")
}

fn assert_too_deep(text: &str) -> Fault {
    let fault = fault_of(text);
    assert!(says_too_deep(&fault), "{fault}");
    fault
}

fn assert_too_deep_within(text: &str, part: Span) {
    let fault = assert_too_deep(text);
    let at = fault.span().unwrap();
    assert!(
        part.start <= at.start && at.end <= part.end,
        "the fault stands at {at:?}, outside the part at {part:?}"
    );
}

fn list_pattern(levels: usize) -> String {
    format!("{}_{}", "[".repeat(levels), "]".repeat(levels))
}

fn list_type(levels: usize) -> String {
    format!("{}Int{}", "List<".repeat(levels), ">".repeat(levels))
}

fn closures(levels: usize) -> String {
    (0..levels)
        .map(|name| ["|x", &name.to_string(), "| "].concat())
        .collect()
}

fn ways_of_nesting(levels: usize) -> [String; 4] {
    [
        format!("let a = {}b", "!".repeat(levels)),
        format!("let a = {}b", "- ".repeat(levels)),
        format!("let a = {}1", closures(levels)),
        format!("let a: {}Int = b", "fn() -> ".repeat(levels)),
    ]
}

fn ifs_after_else(levels: usize) -> String {
    format!("let a = {}{{ 1 }}", "if b { 1 } else ".repeat(levels))
}

fn blocks_after_else(levels: usize) -> String {
    format!(
        "let a = {}c{}",
        "if b { 1 } else { ".repeat(levels),
        " }".repeat(levels)
    )
}

fn case_of(pattern: &str) -> String {
    format!("let a = match b {{ {pattern} => 1 }}")
}

#[test]
fn levels_256() {
    assert_eq!(tree_of(&nested(256)).items.len(), 1);
}

#[test]
fn values_side_by_side_are_not_nested() {
    let values = vec!["(1)"; 300].join(", ");
    assert_eq!(
        tree_of(&format!("let a = [{values}]\nlet b: (Int, Int) = c"))
            .items
            .len(),
        2
    );
}

#[test]
fn levels_257_of_an_expression_of_a_pattern_and_of_a_type() {
    for text in [
        nested(257),
        format!("let a = match b {{ {} => 1 }}", list_pattern(257)),
        format!("let a: {} = b", list_type(257)),
    ] {
        assert_too_deep(&text);
    }
}

#[test]
fn levels_256_of_a_type() {
    let text = format!("let a: {} = b", list_type(256));
    let Some(Item::Let(line)) = tree_of(&text).items.pop() else {
        panic!("{text:?} ends with no let");
    };
    assert_eq!(deepest_type_name(&line.ty.unwrap(), "Int"), Some(256));
}

#[test]
fn a_pattern_stands_one_level_below_its_match() {
    let text = case_of(&list_pattern(255));
    let ExprKind::Match(choice) = value_tree(&text, "a").kind else {
        panic!("{text:?} gives no match");
    };
    assert_eq!(deepest_any(&choice.cases[0].pattern), Some(255));
    assert_too_deep(&case_of(&list_pattern(256)));
}

#[test]
fn a_block_after_else_is_a_level_and_its_value_another() {
    let value = value_tree(&blocks_after_else(128), "a");
    assert_eq!(deepest_name(&value, "c"), Some(256));
    assert_too_deep(&blocks_after_else(129));
}

#[test]
fn levels_256_and_257_in_each_other_way() {
    for text in ways_of_nesting(256) {
        assert_eq!(tree_of(&text).items.len(), 1);
    }
    for text in ways_of_nesting(257) {
        assert_too_deep(&text);
    }
}

#[test]
fn an_if_after_else_many_times() {
    assert_eq!(tree_of(&ifs_after_else(100)).items.len(), 1);
    assert_too_deep(&ifs_after_else(257));
}

#[test]
fn a_row_of_256_parts() {
    for part in PARTS_OF_A_ROW {
        let value = value_tree(&row(part, 256), "a");
        assert_eq!(deepest_name(&value, "b"), Some(256), "{part:?}");
    }
}

#[test]
fn a_row_of_257_parts() {
    for part in PARTS_OF_A_ROW {
        let start = row(part, 256).len();
        assert_too_deep_within(
            &row(part, 257),
            Span {
                start,
                end: start + part.len(),
            },
        );
    }
}

#[test]
fn a_row_inside_parentheses() {
    let before = format!("let a = {}b{}", "(".repeat(200), " + b".repeat(56));
    let text = format!("{before} + b{}", ")".repeat(200));
    assert_too_deep_within(
        &text,
        Span {
            start: before.len(),
            end: before.len() + " + b".len(),
        },
    );
}

#[test]
fn a_row_over_a_value_nested_after_not_counts_the_levels_of_that_value() {
    let before = format!("let a = ({}b){}", "!".repeat(200), ".x".repeat(55));
    let tree = value_tree(&before, "a");
    assert_eq!(deepest_name(&tree, "b"), Some(255));
    assert_too_deep_within(
        &format!("{before}.x"),
        Span {
            start: before.len(),
            end: before.len() + ".x".len(),
        },
    );
}

#[test]
fn a_row_of_two_kinds_of_operators() {
    let value = value_tree(&format!("let a = b * b{}", " + b * b".repeat(150)), "a");
    assert_eq!(operators(&value), 301);
    assert_eq!(deepest_name(&value, "b"), Some(151));
}

#[test]
fn rows_that_stand_beside_each_other() {
    let text = format!(
        "let a = [{}]\n{}",
        "b + b + b,".repeat(300),
        "let c = b.x.x.x\n".repeat(300)
    );
    assert_eq!(tree_of(&text).items.len(), 301);
}
