use crate::helpers::{assert_one_fault, following};

#[test]
fn a_second_list_that_is_shorter_and_one_that_is_longer() {
    for (call, lengths) in [
        (r#"[1, 2, 3].zip(["a"])"#, "hold 3 and 1"),
        (r#"[1].zip(["a", "b", "c"])"#, "hold 1 and 3"),
        ("range(0, 100).zip(range(0, 1000))", "hold 100 and 1,000"),
    ] {
        let text = format!("let a = {call}");
        assert_one_fault(&text, following(&text, "let a = ", call), &[lengths]);
    }
}
