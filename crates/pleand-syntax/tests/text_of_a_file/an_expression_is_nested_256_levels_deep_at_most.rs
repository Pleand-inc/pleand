use pleand_syntax::Fault;

use crate::helpers::{fault_of, tree_of};

fn nested(levels: usize) -> String {
    format!("let a = {}1{}", "(".repeat(levels), ")".repeat(levels))
}

fn says_too_deep(fault: &Fault) -> bool {
    fault.to_string().contains("the text is nested too deep")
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
        format!(
            "let a = match b {{ {}_{} => 1 }}",
            "[".repeat(257),
            "]".repeat(257)
        ),
        format!("let a: {}Int{} = b", "List<".repeat(257), ">".repeat(257)),
    ] {
        let fault = fault_of(&text);
        assert!(says_too_deep(&fault), "{fault}");
    }
}
