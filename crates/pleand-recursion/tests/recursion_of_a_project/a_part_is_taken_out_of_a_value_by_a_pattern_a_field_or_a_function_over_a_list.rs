#![cfg(test)]

use crate::helpers::{assert_faults, assert_no_fault, following, only, BRANCH, CUT};

const GIVES_NO_PART: &str = "gives no parameter a part";

fn over_a_list(body: &str) -> String {
    format!("{CUT}fn f(a: List<Int>) -> Int {{ {body} }}")
}

fn over_a_branch(body: &str) -> String {
    format!("{BRANCH}fn f(branch: Branch) -> Int {{ {body} }}")
}

#[test]
fn what_a_pattern_names() {
    assert_no_fault(
        "enum Tree { Leaf, Node(Tree, (Int, Tree)) }\nfn f(tree: Tree) -> Int { match tree { Leaf => 1, Node(left, (_, right)) => f(left) + f(right) } }",
    );
    assert_no_fault(
        "enum Many { Of(List<Many>) }\nfn g(many: Many) -> Int { match many { Of([]) => 1, Of([first, ..others]) => g(first) } }",
    );
}

#[test]
fn the_rest_after_two_values() {
    assert_no_fault(&over_a_list(
        "match a { [_, _, ..rest] => f(rest), _ => 0 }",
    ));
}

#[test]
fn a_part_of_a_part() {
    assert_no_fault(&over_a_list(
        "match a { [] => 0, [_, ..rest] => match rest { [] => 1, [_, ..more] => f(more) } }",
    ));
}

#[test]
fn a_field() {
    assert_no_fault(
        "struct Branch { name: Text, up: Option<Branch> }\nfn height(branch: Branch) -> Int { match branch.up { None => 1, Some(up) => 1 + height(up) } }",
    );
}

#[test]
fn the_values_of_a_list_in_a_function_between_pipes() {
    for body in [
        "branch.children.map(|child| f(child)).len()",
        "branch.children.filter(|child| f(child) == 1).len()",
        "branch.children.flat_map(|child| [f(child)]).len()",
        "branch.children.fold(1, |sum, child| sum + f(child))",
    ] {
        assert_no_fault(&over_a_branch(body));
    }
}

#[test]
fn the_sum_of_a_fold() {
    let text = format!(
        "{BRANCH}fn f(branch: Branch) -> Branch {{ branch.children.fold(branch, |sum, child| f(sum)) }}"
    );
    assert_faults(&text, &[only(&text, "f(sum)")], &[GIVES_NO_PART]);
}

#[test]
fn a_let_line() {
    assert_no_fault(&over_a_list(
        "match a { [] => 0, [_, ..rest] => { let more = rest; f(more) } }",
    ));
    assert_no_fault(&over_a_list(
        "let b = a; match b { [] => 0, [_, ..rest] => f(rest) }",
    ));
}

#[test]
fn a_name_that_a_pattern_gives_to_the_whole() {
    assert_no_fault(&over_a_list(
        "match a { all => match all { [] => 0, [_, ..rest] => f(rest) } }",
    ));
    assert_no_fault(&over_a_list(
        "match a { [] => 0, [_, ..rest] => match rest { more => f(more) } }",
    ));
}

#[test]
fn two_parameters_in_the_value_of_a_match() {
    assert_no_fault(
        "fn same(a: List<Int>, b: List<Int>) -> Bool { match (a, b) { ([], []) => true, ([x, ..p], [y, ..q]) => x == y && same(p, q), _ => false } }",
    );
}

#[test]
fn the_whole_under_another_name() {
    for (body, call) in [
        ("match a { all => f(all) }", "f(all)"),
        ("match a { [..rest] => f(rest) }", "f(rest)"),
        ("let b = a; f(b)", "f(b)"),
    ] {
        let text = over_a_list(body);
        assert_faults(&text, &[only(&text, call)], &[GIVES_NO_PART]);
    }
}

#[test]
fn what_something_else_gives() {
    for given in [
        "cut(rest)",
        "rest.filter(|n| n > 0)",
        "rest.map(|n| n)",
        "rest.flat_map(|n| [n])",
        "rest.fold(rest, |sum, n| sum)",
        "if true { rest } else { rest }",
        "match rest { all => all }",
        "{ rest }",
    ] {
        let call = format!("f({given})");
        let text = over_a_list(&format!("match a {{ [] => 0, [_, ..rest] => {call} }}"));
        assert_faults(
            &text,
            &[following(&text, "..rest] => ", &call)],
            &[GIVES_NO_PART],
        );
    }
    let text = "fn f(n: Int) -> Int { f(n - 1) }";
    assert_faults(text, &[only(text, "f(n - 1)")], &[GIVES_NO_PART]);
}

#[test]
fn a_pattern_a_field_and_a_function_over_a_list_over_what_a_call_gives() {
    let text = over_a_list("match cut(a) { [] => 0, [_, ..rest] => f(rest) }");
    assert_faults(&text, &[only(&text, "f(rest)")], &[GIVES_NO_PART]);
    let text = format!(
        "fn twin(branch: Branch) -> Branch {{ branch }}\n{}",
        over_a_branch("twin(branch).children.map(|child| f(child)).len()")
    );
    assert_faults(&text, &[only(&text, "f(child)")], &[GIVES_NO_PART]);
}
