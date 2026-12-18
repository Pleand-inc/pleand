use crate::helpers::assert_values;

#[test]
fn each_function() {
    assert_values(
        r#"let n = [1, 2, 3]
let a = n.map(|x| x * 2)
let b = n.filter(|x| x != 2)
let c = n.flat_map(|x| [x, -x])
let d = n.fold("0", |all, x| "{all}{x}")
let e = n.zip(["a", "b", "c"])
let f = [n.contains(3), n.contains(4)]
let g = n.len()"#,
        &[
            ("a", "[2, 4, 6]"),
            ("b", "[1, 3]"),
            ("c", "[1, -1, 2, -2, 3, -3]"),
            ("d", r#""0123""#),
            ("e", r#"[(1, "a"), (2, "b"), (3, "c")]"#),
            ("f", "[true, false]"),
            ("g", "3"),
        ],
    );
}

#[test]
fn an_empty_list() {
    assert_values(
        "let n: List<Int> = []
let a = n.map(|x| div(x, 0))
let b = n.filter(|x| true)
let c = n.flat_map(|x| [x])
let d = n.fold(5, |sum, x| sum + x)
let e = n.zip(n)
let f = n.contains(1)
let g = n.len()",
        &[
            ("a", "[]"),
            ("b", "[]"),
            ("c", "[]"),
            ("d", "5"),
            ("e", "[]"),
            ("f", "false"),
            ("g", "0"),
        ],
    );
}

#[test]
fn a_list_of_a_list() {
    assert_values(
        "let a = [[1, 2], [], [3]].flat_map(|x| x)",
        &[("a", "[1, 2, 3]")],
    );
}
