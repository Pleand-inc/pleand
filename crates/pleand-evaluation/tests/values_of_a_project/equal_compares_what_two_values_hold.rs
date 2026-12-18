use crate::helpers::assert_values;

#[test]
fn values_that_hold_no_other() {
    assert_values(
        r#"let a = [1 == 1, 1 == 2, 1 != 1, 1 != 2]
let b = [9.90 == 9.9, 9.9 == 9.8]
let c = ["a" == "a", "a" == "A"]
let d = [true == true, true == false, Fail == Fail, Fail == Revert]"#,
        &[
            ("a", "[true, false, false, true]"),
            ("b", "[true, false]"),
            ("c", "[true, false]"),
            ("d", "[true, false, true, false]"),
        ],
    );
}

#[test]
fn values_that_hold_others() {
    assert_values(
        r#"struct Price { amount: Int, discount: Option<Int> }
let a = [(1, "a")] == [(1, "a")]
let b = [1, 2] == [2, 1]
let c = [1] == [1, 1]
let d = [Some(1) == None, Some(1) == Some(1), Some(1) == Some(2)]
let e = [(1, 2) == (1, 3), (1, 2) == (2, 1)]
let f = Price { amount: 1 } == Price { amount: 1, discount: None }
let g = Price { amount: 1 } == Price { amount: 2 }"#,
        &[
            ("a", "true"),
            ("b", "false"),
            ("c", "false"),
            ("d", "[false, true, false]"),
            ("e", "[false, false]"),
            ("f", "true"),
            ("g", "false"),
        ],
    );
}

#[test]
fn things() {
    assert_values(
        r#"let tee = cafe24::Product { code: "T", name: "T", price: 1 }
let a = tee == cafe24::Product { code: "T", name: "T", price: 1 }
let b = tee == cafe24::Product { code: "T", name: "T", price: 1, stock: 0 }
let c = tee == cafe24::Product { code: "T", name: "T", price: 2 }"#,
        &[("a", "true"), ("b", "false"), ("c", "false")],
    );
}
