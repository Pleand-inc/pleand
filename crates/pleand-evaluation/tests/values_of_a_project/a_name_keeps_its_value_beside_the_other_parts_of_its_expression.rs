use crate::helpers::assert_values;

const BEFORE: &str = "let n = [4, 5]
fn both(one: Int, other: Int) -> Int { one + other }
";

#[test]
fn a_block_after_a_part_of_each_kind() {
    for (part, value) in [
        ("1", "1"),
        ("n", "[4, 5]"),
        ("-(1)", "-1"),
        ("!true", "false"),
        ("1 + 2", "3"),
        ("1 < 2", "true"),
        ("true && false", "false"),
        ("false || true", "true"),
        ("both(1, 2)", "3"),
        ("n.len()", "2"),
        ("n.contains(4)", "true"),
        ("n.zip(n)", "[(4, 4), (5, 5)]"),
        ("n.map(|x| x + 1)", "[5, 6]"),
        ("n.filter(|x| x > 4)", "[5]"),
        ("n.flat_map(|x| [x, x])", "[4, 4, 5, 5]"),
        ("n.fold(1, |all, x| all + x)", "10"),
        ("[1, 2, 3]", "[1, 2, 3]"),
        ("(1, 2)", "(1, 2)"),
        (r#""{1}{2}""#, r#""12""#),
        ("Some(1)", "Some(1)"),
        (
            r#"cafe24::Category { name: "A" }"#,
            r#"cafe24::Category { name: "A" }"#,
        ),
        (r#"cafe24::Category { name: "A" }.name"#, r#""A""#),
        ("if true { 1 } else { 2 }", "1"),
        ("if false { 1 } else { 2 }", "2"),
        ("match (1, 2) { (b, c) => b + c }", "3"),
        ("{ let b = 1; let c = 2; b + c }", "3"),
    ] {
        assert_values(
            &format!("{BEFORE}let a = (7, {part}, {{ let d = 8; let e = 9; (d, e) }})"),
            &[("a", &format!("(7, {value}, (8, 9))"))],
        );
    }
}

#[test]
fn a_block_on_the_right_side_of_and_and_or() {
    assert_values(
        "let a = (7, true && { let d = false; let e = true; e }, 8)
let b = (7, false || { let d = true; let e = false; e }, 8)",
        &[("a", "(7, true, 8)"), ("b", "(7, false, 8)")],
    );
}

#[test]
fn the_names_of_a_pattern_after_other_parts() {
    assert_values(
        "let a = (7, 8, match (1, 2, 3) { (b, c, d) => { let e = 4; [b, c, d, e] } })",
        &[("a", "(7, 8, [1, 2, 3, 4])")],
    );
}

#[test]
fn a_function_between_pipes_that_is_written_after_other_parts() {
    assert_values(
        "let a = { let b = 1; let c = 2; (7, [3].map(|x| { let d = 4; [b, c, x, d] }), { let e = 5; e }) }",
        &[("a", "(7, [[1, 2, 3, 4]], 5)")],
    );
}
