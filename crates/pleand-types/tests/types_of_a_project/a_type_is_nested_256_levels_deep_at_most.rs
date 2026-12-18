use crate::helpers::{assert_no_fault, assert_one_fault, following, only, with};

fn lines(count: usize, line: fn(usize) -> String) -> Vec<String> {
    (0..count).map(line).collect()
}

#[test]
fn a_type_that_grows_with_each_item() {
    let lists = lines(255, |number| format!("let a{} = [a{number}]", number + 1));
    let text = with("let a0 = 1", &lists.join("\n"));
    assert_no_fault(&[("main.pleand", &text)]);
    let deeper = with(&text, "let a256 = [a255]\nlet a257 = [a256]");
    assert_one_fault(&deeper, only(&deeper, "[a255]"), &["nested too deep"]);
}

#[test]
fn a_type_that_grows_with_each_line_of_a_block() {
    let lists = lines(300, |number| format!("let b{} = [b{number}]; ", number + 1));
    let text = format!("let a = {{ let b0 = 1; {}1 }}", lists.concat());
    assert_one_fault(&text, only(&text, "[b255]"), &["nested too deep"]);
}

#[test]
fn types_that_each_hold_the_next() {
    let structs = lines(300, |number| {
        format!("struct A{number} {{ next: A{} }}", number + 1)
    });
    let text = with(
        &structs.join("\n"),
        "struct A300 { last: Int }\nfn f(a: A0) -> List<A0> { [a] }",
    );
    assert_no_fault(&[("main.pleand", &text)]);
}

fn inside_lists(value: &str, levels: usize) -> String {
    format!("{}{value}{}", "[".repeat(levels), "]".repeat(levels))
}

fn a_list_whose_type_a_later_line_gives(levels: usize) -> String {
    format!(
        "let a = {{ let empty = []; let b = {}; let c = empty == [{}]; 1 }}",
        inside_lists("empty", 200),
        inside_lists("1", levels)
    )
}

#[test]
fn a_type_that_a_later_line_makes_too_deep() {
    let text = a_list_whose_type_a_later_line_gives(54);
    assert_no_fault(&[("main.pleand", &text)]);
    let text = a_list_whose_type_a_later_line_gives(100);
    let lead = format!("let b = {}", "[".repeat(45));
    assert_one_fault(
        &text,
        following(&text, &lead, &inside_lists("empty", 155)),
        &["nested too deep", "256 levels"],
    );
}
