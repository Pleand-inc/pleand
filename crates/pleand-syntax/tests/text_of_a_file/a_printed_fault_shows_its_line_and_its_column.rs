use std::fmt;

use pleand_syntax::{printed, read, Placed, Span};

fn printed_lines(text: &[u8]) -> Vec<String> {
    let fault = read(text).unwrap_err();
    printed(&fault, "main.pleand", text)
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn a_fault_at_the_end_of_a_line() {
    let lines = printed_lines(b"let a =");
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[1], " --> main.pleand:1:8");
    assert_eq!(lines[3], format!("{}^", " ".repeat(7)));
}

#[test]
fn a_fault_after_characters_outside_ascii() {
    let lines = printed_lines("let a = 1\nlet name = \"상의\" @\nlet b = 2".as_bytes());
    assert_eq!(
        lines,
        [
            "error: `@` starts no word",
            " --> main.pleand:2:17",
            "let name = \"상의\" @",
            &format!("{}^", " ".repeat(16)),
        ]
    );
}

#[test]
fn a_part_of_several_characters_after_a_tab() {
    let lines = printed_lines(b"\tlet big = 9223372036854775808");
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[1], " --> main.pleand:1:12");
    assert_eq!(lines[2], "\tlet big = 9223372036854775808");
    assert_eq!(lines[3], format!("\t{}{}", " ".repeat(10), "^".repeat(19)));
}

#[test]
fn a_file_that_is_not_utf8() {
    let lines = printed_lines(b"let a = \"\xff\"");
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("error: the file is not UTF-8"));
    assert_eq!(lines[1], " --> main.pleand");
}

#[test]
fn the_tree_gives_the_line_of_a_place() {
    let tree = read(b"let a = 1\r\n\nlet b = 2").unwrap();
    assert_eq!(
        [0, 9, 10, 11, 12, 21].map(|offset| tree.line_of(offset)),
        [1, 1, 1, 2, 3, 3]
    );
}

#[test]
fn a_line_that_ends_with_a_carriage_return() {
    let lines = printed_lines(b"let a = 1\r\nlet b = @\r\nlet c = 2");
    assert_eq!(lines[1], " --> main.pleand:2:9");
    assert_eq!(lines[2], "let b = @");
}

struct FaultOfAValue(Span);

impl fmt::Display for FaultOfAValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the value is a list")
    }
}

impl Placed for FaultOfAValue {
    fn span(&self) -> Option<Span> {
        Some(self.0)
    }
}

#[test]
fn a_part_that_goes_on_after_its_line() {
    for end in ["\n", "\r\n"] {
        let text = ["let a: Int = [", "1", "]", ""].join(end);
        let fault = FaultOfAValue(Span {
            start: 13,
            end: text.len() - end.len(),
        });
        let shown = printed(&fault, "main.pleand", text.as_bytes());
        assert_eq!(
            shown.lines().collect::<Vec<&str>>(),
            [
                "error: the value is a list",
                " --> main.pleand:1:14",
                "let a: Int = [",
                &format!("{}^", " ".repeat(13)),
            ],
            "with {end:?}"
        );
    }
}
