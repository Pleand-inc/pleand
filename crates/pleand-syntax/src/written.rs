#[must_use]
pub fn written_text(text: &str) -> String {
    let mut written = String::from("\"");
    for character in text.chars() {
        match character {
            '\n' => written.push_str("\\n"),
            '{' | '}' | '"' | '\\' => written.extend(['\\', character]),
            other => written.push(other),
        }
    }
    written.push('"');
    written
}
